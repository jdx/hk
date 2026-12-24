#!/usr/bin/env bats

setup() {
    load 'test_helper/common_setup'
    _common_setup
}

teardown() {
    _common_teardown
}

write_config() {
    cat <<EOF > hk.pkl
amends "$PKL_PATH/Config.pkl"
hooks {
    ["check"] {
        steps {
            ["compiler"] {
                check = "printf 'src/main.c:2:4: warning: first line [W1]\\n  second line\\n' >&2; exit 1"
                output_summary = "combined"
                diagnostic_format = "gcc"
                diagnostic_tool = "cc"
            }
        }
    }
}
EOF
    touch input.txt
    git add .
    git commit -m init
}

@test "structured output contains normalized diagnostics and raw output" {
    write_config

    run bash -c "hk --format json check --all 2>/dev/null"
    assert_failure
    run jq -r '.steps[0] | [.diagnostics[0].step, .diagnostics[0].tool, .diagnostics[0].severity, .diagnostics[0].path, .diagnostics[0].range.start.line, .diagnostics[0].rule, (.diagnostics[0].message | contains("second line")), (.output | contains("first line"))] | @tsv' <<<"$output"
    assert_success
    assert_output $'compiler\tcc\twarning\tsrc/main.c\t2\tW1\ttrue\ttrue'
}

@test "SARIF export works independently of the human output format" {
    write_config

    run hk check --all --sarif diagnostics.sarif
    assert_failure
    assert_file_exists diagnostics.sarif
    run jq -r '[.version, .runs[0].tool.driver.name, .runs[0].results[0].ruleId] | @tsv' diagnostics.sarif
    assert_success
    assert_output $'2.1.0\thk\tW1'
}

@test "SARIF write errors are reported even when the hook also fails" {
    write_config

    run bash -c "hk --format json check --all --sarif hk.pkl/diagnostics.sarif 2>machine-errors.log"
    assert_failure
    run jq -e '.schema_version == 1 and .status == "failed"' <<<"$output"
    assert_success
    run grep -F "failed to emit result after hook also failed" machine-errors.log
    assert_success
    assert_file_not_exists hk.pkl/diagnostics.sarif
}

@test "setup failures emit JSON before reporting a SARIF write error" {
    write_config
    mv .git .git.saved

    run bash -c "hk --format json check --all --sarif hk.pkl/diagnostics.sarif 2>machine-errors.log"
    assert_failure
    run jq -e '.schema_version == 1 and .status == "failed"' <<<"$output"
    assert_success
    run grep -F "hook setup also failed" machine-errors.log
    assert_success
    assert_file_not_exists hk.pkl/diagnostics.sarif
}

@test "malformed diagnostic data reports parse warnings without dropping raw output" {
    cat <<EOF > hk.pkl
amends "$PKL_PATH/Config.pkl"
hooks {
    ["check"] {
        steps {
            ["eslint"] {
                check = "printf '{bad json' >&2; exit 1"
                output_summary = "combined"
                diagnostic_format = "eslint-json"
            }
        }
    }
}
EOF
    touch input.txt
    git add .
    git commit -m init

    run bash -c "hk --format json check --all 2>/dev/null"
    assert_failure
    run jq -r '[(.steps[0].diagnostics | length), (.steps[0].parse_warnings | length), (.steps[0].output | contains("bad json"))] | @tsv' <<<"$output"
    assert_success
    assert_output $'0\t1\ttrue'
}

@test "steps without captured output do not report parse warnings" {
    cat <<EOF > hk.pkl
amends "$PKL_PATH/Config.pkl"
hooks {
    ["check"] {
        steps {
            ["quiet"] {
                check = "true"
                diagnostic_format = "eslint-json"
            }
        }
    }
}
EOF
    touch input.txt
    git add .
    git commit -m init

    run bash -c "hk --format json check --all 2>/dev/null"
    assert_success
    run jq -e '(.steps[0].parse_warnings // []) == [] and .steps[0].diagnostics == []' <<<"$output"
    assert_success
}

@test "early no-op runs still write an empty SARIF report" {
    cat <<EOF > hk.pkl
amends "$PKL_PATH/Config.pkl"
hooks {
    ["check"] { steps {} }
}
EOF
    git add .
    git commit -m init

    run hk check --all --sarif diagnostics.sarif
    assert_success
    assert_file_exists diagnostics.sarif
    run jq -e '.version == "2.1.0" and .runs[0].results == []' diagnostics.sarif
    assert_success
}

@test "early no-op runs emit JSON before reporting a SARIF write error" {
    cat <<EOF > hk.pkl
amends "$PKL_PATH/Config.pkl"
hooks {
    ["check"] { steps {} }
}
EOF
    git add .
    git commit -m init

    run bash -c "hk --format json check --all --sarif hk.pkl/diagnostics.sarif 2>/dev/null"
    assert_failure
    run jq -e '.schema_version == 1 and .status == "passed"' <<<"$output"
    assert_success
    assert_file_not_exists hk.pkl/diagnostics.sarif
}

@test "safe preflight failures still write an empty SARIF report" {
    cat <<EOF > hk.pkl
amends "$PKL_PATH/Config.pkl"
hooks {
    ["check"] {
        steps {
            ["unsafe"] {
                check = new CommandSpec {
                    command = "true"
                    effect = "destructive"
                }
            }
        }
    }
}
EOF
    touch input.txt
    git add .
    git commit -m init

    run hk check --all --safe --sarif diagnostics.sarif
    assert_failure
    assert_file_exists diagnostics.sarif
    run jq -e '.version == "2.1.0" and .runs[0].results == []' diagnostics.sarif
    assert_success
}

# A scanner that cannot reach its advisory database: warnings on stderr, no
# report on stdout, exit 1. `mise audit --format sarif` and `osv-scanner` do
# this without network access.
write_offline_scan_config() {
    cat <<'SH' > scan.sh
#!/bin/sh
echo "warning: failed to fetch advisories: network is unreachable" >&2
exit 1
SH
    chmod +x scan.sh
    cat <<EOF > hk.pkl
amends "$PKL_PATH/Config.pkl"
hooks {
    ["check"] {
        steps {
            ["audit"] {
                check = "./scan.sh"
                diagnostic_format = "sarif"
                allow_failure = true
            }
        }
    }
}
EOF
    git add .
    git commit -m init
}

@test "--sarif fails instead of writing a report without a failed SARIF step's findings" {
    write_offline_scan_config
    # A report from an earlier run, as a CI workspace can hold.
    echo '{"version":"2.1.0","runs":[{"results":[{"ruleId":"OLD"}]}]}' > diagnostics.sarif

    # Without --sarif, allow_failure lets the run pass as before.
    run hk check --all
    assert_success
    run bash -c "hk --format json check --all 2>/dev/null"
    assert_success
    run jq -e '.status == "passed" and .steps[0].status == "failed" and .steps[0].failure_allowed and (.steps[0].parse_warnings | length) == 1' <<<"$output"
    assert_success
    assert_file_exists diagnostics.sarif

    run hk check --all --sarif diagnostics.sarif
    assert_failure
    assert_output --partial '--sarif report not written to diagnostics.sarif'
    assert_output --partial 'step "audit" failed without printing a SARIF log'
    assert_file_not_exists diagnostics.sarif
}

@test "an incomplete --sarif report still emits the JSON result and the other reports" {
    write_offline_scan_config

    run bash -c "hk --format json check --all --sarif diagnostics.sarif --junit-xml junit.xml 2>machine-errors.log"
    assert_failure
    run jq -e '.schema_version == 1 and .status == "passed" and .steps[0].failure_allowed' <<<"$output"
    assert_success
    run grep -F 'step "audit" failed without printing a SARIF log' machine-errors.log
    assert_success
    assert_file_not_exists diagnostics.sarif
    assert_file_exists junit.xml
}

@test "--sarif fails when a SARIF step fails with no output, whether or not its failure is allowed" {
    cat <<EOF > hk.pkl
amends "$PKL_PATH/Config.pkl"
hooks {
    ["check"] {
        steps {
            ["audit"] { check = "exit 1"; diagnostic_format = "sarif" }
        }
    }
}
EOF
    git add .
    git commit -m init

    run hk check --all --sarif diagnostics.sarif
    assert_failure
    assert_output --partial 'step "audit" failed without printing a SARIF log'
    assert_file_not_exists diagnostics.sarif
}

@test "--sarif fails when one workspace of a SARIF step fails without a report" {
    cat <<'SH' > scan.sh
#!/bin/sh
case "$(basename "$PWD")" in
    api)
        echo '{"version":"2.1.0","runs":[{"results":[{"ruleId":"A1","message":{"text":"bad"}}]}]}'
        exit 1
        ;;
    web)
        echo "warning: failed to fetch advisories" >&2
        exit 1
        ;;
esac
SH
    chmod +x scan.sh
    cat <<EOF > hk.pkl
amends "$PKL_PATH/Config.pkl"
hooks {
    ["check"] {
        steps {
            ["audit"] {
                glob = "**/*.mod"
                workspace_indicator = "module.toml"
                dir = "{{workspace}}"
                check = "$(pwd)/scan.sh"
                diagnostic_format = "sarif"
                allow_failure = true
            }
        }
    }
}
EOF
    mkdir -p services/api services/web
    touch services/api/module.toml services/web/module.toml
    echo a > services/api/a.mod
    echo b > services/web/b.mod
    git add .
    git commit -m init

    run hk check --all --sarif diagnostics.sarif
    assert_failure
    assert_output --partial 'step "audit" failed without printing a SARIF log'
    assert_file_not_exists diagnostics.sarif
}

@test "--sarif fails when a failed SARIF step prints a log without results" {
    cat <<'SH' > scan.sh
#!/bin/sh
echo '{"version":"2.1.0","runs":[{"invocations":[{"executionSuccessful":false}],"results":null}]}'
exit 1
SH
    chmod +x scan.sh
    cat <<EOF > hk.pkl
amends "$PKL_PATH/Config.pkl"
hooks {
    ["check"] {
        steps {
            ["audit"] { check = "./scan.sh"; diagnostic_format = "sarif"; allow_failure = true }
        }
    }
}
EOF
    git add .
    git commit -m init

    run hk check --all --sarif diagnostics.sarif
    assert_failure
    assert_output --partial 'step "audit" failed without printing a SARIF log'
    assert_file_not_exists diagnostics.sarif
}

@test "--sarif fails when a SARIF step's check cannot start in one workspace" {
    cat <<'SH' > scan.sh
#!/bin/sh
echo '{"version":"2.1.0","runs":[{"results":[{"ruleId":"A1","message":{"text":"bad"}}]}]}'
exit 1
SH
    chmod +x scan.sh
    cat <<EOF > hk.pkl
amends "$PKL_PATH/Config.pkl"
hooks {
    ["check"] {
        steps {
            ["audit"] {
                glob = "**/*.mod"
                workspace_indicator = "module.toml"
                dir = "{{workspace}}/scan"
                check = "$(pwd)/scan.sh"
                diagnostic_format = "sarif"
                allow_failure = true
            }
        }
    }
}
EOF
    # Only the api workspace has the directory the check runs in.
    mkdir -p services/api/scan services/web
    touch services/api/module.toml services/web/module.toml services/api/scan/.keep
    echo a > services/api/a.mod
    echo b > services/web/b.mod
    git add .
    git commit -m init

    run hk check --all --no-fail-fast --sarif diagnostics.sarif
    assert_failure
    assert_output --partial 'working directory does not exist'
    assert_output --partial 'step "audit" failed without printing a SARIF log'
    assert_file_not_exists diagnostics.sarif
}

@test "--sarif fails when an ESLint JSON step fails without a report" {
    cat <<EOF > hk.pkl
amends "$PKL_PATH/Config.pkl"
hooks {
    ["check"] {
        steps {
            ["eslint"] {
                check = "echo 'Oops! Something went wrong!' >&2; exit 2"
                diagnostic_format = "eslint-json"
                allow_failure = true
            }
        }
    }
}
EOF
    git add .
    git commit -m init

    run hk check --all --sarif diagnostics.sarif
    assert_failure
    assert_output --partial 'step "eslint" failed without printing an ESLint JSON report'
    assert_file_not_exists diagnostics.sarif
}

@test "--sarif is written when failed steps printed their report or have a line-based format" {
    cat <<'SH' > scan.sh
#!/bin/sh
echo "scanning" >&2
echo '{"version":"2.1.0","runs":[{"results":[{"ruleId":"V1","message":{"text":"bad"}}]}]}'
exit 1
SH
    chmod +x scan.sh
    cat <<EOF > hk.pkl
amends "$PKL_PATH/Config.pkl"
hooks {
    ["check"] {
        steps {
            // Findings: the report and a non-zero exit.
            ["findings"] { check = "./scan.sh"; diagnostic_format = "sarif"; allow_failure = true }
            // Nothing to report: no output and exit 0.
            ["quiet"] { check = "true"; diagnostic_format = "sarif" }
            // A line-based format cannot tell a tool failure from a finding it did not parse.
            ["text"] { check = "echo oops; exit 1"; diagnostic_format = "gcc"; allow_failure = true }
            ["plain"] { check = "exit 1"; allow_failure = true }
        }
    }
}
EOF
    git add .
    git commit -m init

    run hk check --all --sarif diagnostics.sarif
    assert_success
    run jq -r '[.runs[0].results[].ruleId] | join(",")' diagnostics.sarif
    assert_success
    assert_output 'V1'
}

@test "structured output preserves check-first diagnostics after a successful fix" {
    cat <<EOF > hk.pkl
amends "$PKL_PATH/Config.pkl"
hooks {
    ["check"] {
        steps {
            ["compiler"] {
                check_diff = "printf 'src/main.c:2:4: warning: fixed issue [W1]\\n' >&2; exit 1"
                fix = "true"
                output_summary = "combined"
                diagnostic_format = "gcc"
            }
        }
    }
}
EOF
    touch input.txt
    git add .
    git commit -m init

    run bash -c "HK_CHECK_FIRST=1 hk --format json check --fix --all 2>/dev/null"
    assert_success
    run jq -r '.steps[0] | [.status, .diagnostics[0].rule, (.output | contains("fixed issue"))] | @tsv' <<<"$output"
    assert_success
    assert_output $'passed\tW1\ttrue'
}

@test "human output preserves check-first diagnostics when the fixer is cancelled" {
    cat <<EOF > hk.pkl
amends "$PKL_PATH/Config.pkl"
hooks {
    ["check"] {
        steps {
            ["compiler"] {
                glob = "compiler.txt"
                check_diff = "printf 'src/main.c:2:4: warning: cancelled fix [W1]\\n' >&2; touch ready; exit 1"
                fix = "sleep 5"
                output_summary = "combined"
                diagnostic_format = "gcc"
            }
            ["stop"] {
                glob = "stop.txt"
                check = "while [ ! -f ready ]; do sleep 0.01; done; exit 1"
            }
        }
    }
}
EOF
    touch compiler.txt stop.txt
    git add .
    git commit -m init

    HK_CHECK_FIRST=1 HK_FAIL_FAST=1 HK_SUMMARY_TEXT=1 run hk check --fix --all
    assert_failure
    assert_output --partial "cancelled fix"
}

@test "check-first JSON remains parseable after fixer output" {
    cat <<EOF > hk.pkl
amends "$PKL_PATH/Config.pkl"
hooks {
    ["check"] {
        steps {
            ["eslint"] {
                check_diff = #"printf '%b' '[{\\042filePath\\042:\\042input.js\\042,\\042messages\\042:[{\\042ruleId\\042:\\042demo\\042,\\042severity\\042:2,\\042message\\042:\\042fix me\\042,\\042line\\042:1,\\042column\\042:1}]}]'; exit 1"#
                fix = "echo fixer chatter"
                output_summary = "combined"
                diagnostic_format = "eslint-json"
            }
        }
    }
}
EOF
    touch input.js
    git add .
    git commit -m init

    run bash -c "HK_CHECK_FIRST=1 hk --format json check --fix --all 2>/dev/null"
    assert_success
    run jq -r '.steps[0] | [(.diagnostics | length), .diagnostics[0].rule, (.output | contains("fixer chatter"))] | @tsv' <<<"$output"
    assert_success
    assert_output $'1\tdemo\ttrue'
}

@test "hidden check-first diagnostics remain available to structured output" {
    cat <<EOF > hk.pkl
amends "$PKL_PATH/Config.pkl"
hooks {
    ["check"] {
        steps {
            ["compiler"] {
                check_diff = "printf 'input.c:1:1: warning: hidden issue [W1]\\n' >&2; exit 1"
                fix = "true"
                output_summary = "hide"
                diagnostic_format = "gcc"
            }
        }
    }
}
EOF
    touch input.c
    git add .
    git commit -m init

    run bash -c "HK_CHECK_FIRST=1 hk --format json check --fix --all 2>/dev/null"
    assert_success
    run jq -r '.steps[0] | [(.diagnostics | length), .diagnostics[0].rule, (.output | contains("hidden issue"))] | @tsv' <<<"$output"
    assert_success
    assert_output $'1\tW1\ttrue'
}

@test "hidden ordinary diagnostics remain available to structured output" {
    cat <<EOF > hk.pkl
amends "$PKL_PATH/Config.pkl"
hooks {
    ["check"] {
        steps {
            ["compiler"] {
                check = "printf 'input.c:1:1: warning: hidden issue [W1]\\n' >&2; exit 1"
                output_summary = "hide"
                diagnostic_format = "gcc"
            }
        }
    }
}
EOF
    touch input.c
    git add .
    git commit -m init

    run bash -c "hk --format json check --all 2>/dev/null"
    assert_failure
    run jq -r '.steps[0] | [(.diagnostics | length), .diagnostics[0].rule, (.output | contains("hidden issue"))] | @tsv' <<<"$output"
    assert_success
    assert_output $'1\tW1\ttrue'
}

@test "cancelled focused checks retain their listing diagnostics" {
    cat <<EOF > hk.pkl
amends "$PKL_PATH/Config.pkl"
hooks {
    ["check"] {
        steps {
            ["focused"] {
                check_first = true
                check_failed_files = true
                check_list_files = "printf 'input.txt\\n'; printf 'listing diagnostic\\n' >&2; exit 1"
                check = "touch ready; while :; do sleep 1; done"
                output_summary = "combined"
            }
            ["stop"] {
                check = "while [ ! -f ready ]; do sleep 0.01; done; exit 1"
            }
        }
    }
}
EOF
    touch input.txt
    git add .
    git commit -m init

    run bash -c "HK_FAIL_FAST=1 hk --format json check --all 2>/dev/null"
    assert_failure
    run jq -r '.steps[] | select(.name == "focused") | [.status, (.output | contains("listing diagnostic"))] | @tsv' <<<"$output"
    assert_success
    assert_output $'cancelled\ttrue'
}

# Two workspaces become two jobs of one step, run in parallel. The `api` job
# fails at once; the `web` job takes `$WEB_DELAY` seconds to report its finding.
write_failing_sibling_config() {
    cat <<'EOF_SCRIPT' > check.sh
case "$(basename "$PWD")" in
    api)
        echo 'api.c:1:1: error: api finding [A1]' >&2
        exit 1
        ;;
    web)
        sleep "$WEB_DELAY"
        echo 'web.c:2:1: error: web finding [W1]' >&2
        exit 1
        ;;
esac
EOF_SCRIPT
    write_workspace_config "sh $(pwd)/check.sh"
}

# Writes a two-module workspace config. The optional argument is the step's check
# command; the default reports diagnostics with paths relative to each module.
write_workspace_config() {
    local check_cmd=${1:-"printf 'src/main.c:2:4: warning: first line [W1]\\\\n../shared/util.c:7:1: error: second [W2]\\\\n' >&2"}
    cat <<EOF > hk.pkl
amends "$PKL_PATH/Config.pkl"
hooks {
    ["check"] {
        steps {
            ["vet"] {
                glob = "**/*.mod"
                workspace_indicator = "module.toml"
                dir = "{{workspace}}"
                check = "$check_cmd"
                diagnostic_format = "gcc"
                diagnostic_tool = "cc"
            }
        }
    }
}
EOF
    mkdir -p services/api services/web
    touch services/api/module.toml services/web/module.toml
    echo a > services/api/a.mod
    echo b > services/web/b.mod
    git add .
    git commit -m init
}

@test "--no-fail-fast keeps diagnostics from a job that is still running when another fails" {
    write_failing_sibling_config
    export WEB_DELAY=0.3
    for libgit2 in 1 0; do
        rm -f diagnostics.sarif
        HK_LIBGIT2=$libgit2 run hk check --all --no-fail-fast --sarif diagnostics.sarif
        assert_failure
        run jq -r '[.runs[0].results[].ruleId] | sort | join(",")' diagnostics.sarif
        assert_success
        assert_output 'A1,W1'
    done
}

@test "--no-fail-fast keeps diagnostics from every job in JSON output" {
    write_failing_sibling_config
    export WEB_DELAY=0.3
    for libgit2 in 1 0; do
        HK_LIBGIT2=$libgit2 run bash -c "hk --format json check --all --no-fail-fast 2>/dev/null"
        assert_failure
        run jq -r '[.steps[] | select(.name == "vet") | .diagnostics[].rule] | sort | join(",")' <<<"$output"
        assert_success
        assert_output 'A1,W1'
    done
}

@test "fail-fast keeps the failing job's diagnostics and stops running siblings promptly" {
    write_failing_sibling_config
    export WEB_DELAY=30
    for libgit2 in 1 0; do
        rm -f diagnostics.sarif
        start=$SECONDS
        HK_LIBGIT2=$libgit2 run hk check --all --fail-fast --sarif diagnostics.sarif
        assert_failure
        # The sibling sleeps for 30s; it must be killed, not waited for.
        assert [ $((SECONDS - start)) -lt 15 ]
        run jq -r '[.runs[0].results[].ruleId] | sort | join(",")' diagnostics.sarif
        assert_success
        assert_output 'A1'
    done
}

@test "diagnostics from a step run in a workspace are relative to the repository root" {
    write_workspace_config
    # The check exits 0: a failing job aborts its sibling jobs, so which workspace's
    # diagnostics get recorded would otherwise depend on timing.

    run hk check --all --sarif diagnostics.sarif
    assert_success
    run jq -r '[.runs[0].results[] | .locations[0].physicalLocation.artifactLocation.uri] | unique | .[]' diagnostics.sarif
    assert_success
    # Each module reports under its own directory, with `..` resolved.
    assert_line 'services/api/src/main.c'
    assert_line 'services/web/src/main.c'
    assert_line 'services/shared/util.c'
    refute_line --partial '..'
    assert_equal "${#lines[@]}" 3
}

@test "structured output rebases paths for a step with an explicit dir" {
    cat <<EOF > hk.pkl
amends "$PKL_PATH/Config.pkl"
hooks {
    ["check"] {
        steps {
            ["compiler"] {
                dir = "sub/pkg"
                check = "printf './main.c:2:4: warning: first line [W1]\\\\n' >&2; exit 1"
                diagnostic_format = "gcc"
            }
        }
    }
}
EOF
    mkdir -p sub/pkg
    touch sub/pkg/main.c
    git add .
    git commit -m init

    run bash -c "hk --format json check --all 2>/dev/null"
    assert_failure
    run jq -r '.steps[0].diagnostics[0].path' <<<"$output"
    assert_success
    assert_output 'sub/pkg/main.c'
}

@test "GitHub annotations and job summary report findings" {
    write_config

    GITHUB_STEP_SUMMARY="$PWD/summary.md" run bash -c "hk check --all --github-annotations 2>/dev/null"
    assert_failure
    assert_output --partial "::warning file=src/main.c,line=2,col=4,title=cc (W1)::first line"
    run cat summary.md
    assert_output --partial "## ❌ hk check: failed"
    assert_output --partial "| compiler | ❌ failed |"
    assert_output --partial "| <code>src/main.c:2:4</code> | warning | cc (W1) | first line"
}

@test "GitHub annotations go to stderr when stdout carries JSON" {
    write_config

    run bash -c "hk --format json check --all --github-annotations 2>annotations.log"
    assert_failure
    run jq -e '.status == "failed"' <<<"$output"
    assert_success
    run grep -c '^::warning file=src/main.c' annotations.log
    assert_output 1
}

@test "GitHub annotations report failed steps without diagnostics" {
    cat <<EOF > hk.pkl
amends "$PKL_PATH/Config.pkl"
hooks {
    ["check"] {
        steps {
            ["fails"] { check = "echo 'something broke' >&2; exit 1" }
        }
    }
}
EOF
    touch input.txt
    git add hk.pkl input.txt
    git commit -m init

    run bash -c "hk check --all --github-annotations 2>/dev/null"
    assert_failure
    assert_output --partial "::error title=hk%3A fails::hk step \`fails\` failed%0A%0Asomething broke"
}

@test "GitHub Actions gets annotations and a job summary without the flag" {
    write_config
    export GITHUB_ACTIONS=true GITHUB_STEP_SUMMARY="$PWD/summary.md"

    run bash -c "hk check --all 2>/dev/null"
    assert_failure
    assert_output --partial "::warning file=src/main.c,line=2,col=4,title=cc (W1)::first line"
    assert_file_contains summary.md "hk check: failed"
}

@test "a job summary that cannot be written does not fail a passing check" {
    cat <<EOF > hk.pkl
amends "$PKL_PATH/Config.pkl"
hooks { ["check"] { steps { ["clean"] { check = "true" } } } }
EOF
    git add hk.pkl
    git commit -m init
    export GITHUB_ACTIONS=true GITHUB_STEP_SUMMARY="$PWD/missing/summary.md"

    run hk check --all
    assert_success
    assert_output --partial "failed to write the GitHub Actions job summary"
}

@test "no annotations outside GitHub Actions without the flag" {
    write_config

    run bash -c "hk check --all 2>&1"
    assert_failure
    refute_output --partial "::warning"
}

@test "automatic GitHub annotations can be turned off" {
    write_config
    export GITHUB_ACTIONS=true GITHUB_STEP_SUMMARY="$PWD/summary.md"

    run bash -c "hk check --all --no-github-annotations 2>&1"
    assert_failure
    refute_output --partial "::warning"

    HK_GITHUB_ANNOTATIONS=0 run bash -c "hk check --all 2>&1"
    assert_failure
    refute_output --partial "::warning"

    git config hk.githubAnnotations false
    run bash -c "hk check --all 2>&1"
    assert_failure
    refute_output --partial "::warning"
    git config --unset hk.githubAnnotations

    echo 'github_annotations = false' >> hk.pkl
    run bash -c "hk check --all 2>&1"
    assert_failure
    refute_output --partial "::warning"
    assert_file_not_exists summary.md

    # The flag outranks the setting.
    run bash -c "hk check --all --github-annotations 2>/dev/null"
    assert_failure
    assert_output --partial "::warning file=src/main.c"
}

@test "installed git hooks and JSON output get no automatic GitHub annotations" {
    write_config
    export GITHUB_ACTIONS=true GITHUB_STEP_SUMMARY="$PWD/summary.md"

    run bash -c "hk run check --all --from-hook 2>&1"
    assert_failure
    refute_output --partial "::warning"

    run bash -c "hk --format json check --all 2>&1 >/dev/null"
    assert_failure
    refute_output --partial "::warning"
    assert_file_not_exists summary.md
}

@test "GitHub Actions annotates a run that fails before the hook starts" {
    printf 'this is not pkl {\n' > hk.pkl
    git add hk.pkl
    git commit -m init
    export GITHUB_ACTIONS=true

    run bash -c "hk check --all 2>/dev/null"
    assert_failure
    assert_output --partial "::error title=hk check::"

    HK_GITHUB_ANNOTATIONS=0 run bash -c "hk check --all 2>/dev/null"
    assert_failure
    refute_output --partial "::error"
}

@test "GitHub annotations honor opt-outs and JSON output when the settings fail to load" {
    write_config
    export GITHUB_ACTIONS=true HK_JOBS=many

    run bash -c "hk check --all 2>/dev/null"
    assert_failure
    assert_output --partial "::error title=hk check::"

    HK_GITHUB_ANNOTATIONS=0 run bash -c "hk check --all 2>&1"
    assert_failure
    refute_output --partial "::error"

    git config hk.githubAnnotations false
    run bash -c "hk check --all 2>&1"
    assert_failure
    refute_output --partial "::error"
    git config --unset hk.githubAnnotations

    # This fails before hk records the output format in its settings.
    run bash -c "hk --cd /nonexistent --format json check --all 2>&1"
    assert_failure
    refute_output --partial "::error"
}

@test "GitLab Code Quality report lists findings" {
    write_config

    run hk check --all --gitlab-code-quality gl-code-quality.json
    assert_failure
    run jq -r '.[0] | [.check_name, .severity, .location.path, .location.lines.begin, (.fingerprint | length > 0)] | @tsv' gl-code-quality.json
    assert_success
    assert_output $'cc/W1\tminor\tsrc/main.c\t2\ttrue'
}

@test "GitLab Code Quality report is empty for a clean run" {
    cat <<EOF > hk.pkl
amends "$PKL_PATH/Config.pkl"
hooks {
    ["check"] {
        steps {
            ["clean"] { check = "true"; diagnostic_format = "gcc" }
        }
    }
}
EOF
    touch input.txt
    git add hk.pkl input.txt
    git commit -m init

    run hk check --all --gitlab-code-quality gl-code-quality.json
    assert_success
    run jq -e '. == []' gl-code-quality.json
    assert_success
}

@test "GitHub annotations and reports cover a run that fails before the hook starts" {
    printf 'this is not pkl {\n' > hk.pkl
    git add hk.pkl
    git commit -m init

    GITHUB_STEP_SUMMARY="$PWD/summary.md" run bash -c "hk check --all --github-annotations --gitlab-code-quality gl-code-quality.json 2>/dev/null"
    assert_failure
    assert_output --partial "::error title=hk check::"
    run cat summary.md
    assert_output --partial "## ❌ hk check: failed"
    run jq -e '. == []' gl-code-quality.json
    assert_success
}

@test "SARIF on stdout is parsed despite stderr logs, with file URIs made repo-relative" {
    mkdir web
    cat <<'SH' > scan.sh
#!/bin/sh
echo "scanning web" >&2
printf '{"version":"2.1.0","runs":[{"results":[{"ruleId":"V1","level":"warning","message":{"text":"vulnerable lib"},"locations":[{"physicalLocation":{"artifactLocation":{"uri":"file://%s/lock.json"}}}]}]}]}\n' "$PWD"
echo "scan finished" >&2
exit 1
SH
    chmod +x scan.sh
    cat <<EOF > hk.pkl
amends "$PKL_PATH/Config.pkl"
hooks {
    ["check"] {
        steps {
            ["scan"] {
                dir = "web"
                check = "../scan.sh"
                diagnostic_format = "sarif"
            }
        }
    }
}
EOF
    touch web/lock.json
    git add .
    git commit -m init

    run bash -c "hk --format json check --all 2>/dev/null"
    assert_failure
    run jq -r '.steps[0] | [(.diagnostics | length), .diagnostics[0].path, .parse_warnings == null, (.output | contains("scanning web"))] | @tsv' <<<"$output"
    assert_success
    assert_output $'1\tweb/lock.json\ttrue\ttrue'

    run bash -c "hk check --all --github-annotations 2>/dev/null"
    assert_failure
    assert_output --partial "::warning file=web/lock.json,"

    # The summary keeps the logs and shows the finding in place of the report.
    HK_SUMMARY_TEXT=1 run hk check --all
    assert_failure
    summary="${output#*scan stderr:}"
    [[ $summary == *"scanning web"* ]]
    [[ $summary == *"scan finished"* ]]
    [[ $summary == *"web/lock.json: warning: vulnerable lib [V1]"* ]]
    [[ $summary != *'"runs"'* ]]
}

@test "SARIF printed on stderr is still parsed" {
    cat <<'SH' > scan.sh
#!/bin/sh
echo '{"version":"2.1.0","runs":[{"results":[{"ruleId":"V1","message":{"text":"bad"}}]}]}' >&2
exit 1
SH
    chmod +x scan.sh
    cat <<EOF > hk.pkl
amends "$PKL_PATH/Config.pkl"
hooks {
    ["check"] {
        steps {
            ["scan"] { check = "./scan.sh"; diagnostic_format = "sarif" }
        }
    }
}
EOF
    git add .
    git commit -m init

    run bash -c "hk --format json check --all 2>/dev/null"
    assert_failure
    run jq -r '.steps[0].diagnostics[0].rule' <<<"$output"
    assert_output "V1"
}

@test "SARIF report keeps the rule titles and security severity a SARIF step reports" {
    cat <<'SH' > scan.sh
#!/bin/sh
cat <<'JSON'
{"version":"2.1.0","runs":[{"tool":{"driver":{"name":"scanner","rules":[
  {"id":"CVE-1","shortDescription":{"text":"Command Injection in lib"},"helpUri":"https://example.test/CVE-1","properties":{"security-severity":"9.8"}},
  {"id":"CVE-2","shortDescription":{"text":"ReDoS in lib"},"properties":{"security-severity":"5.3"}}]}},
  "results":[
  {"ruleId":"CVE-1","ruleIndex":0,"level":"warning","message":{"text":"lib 1.0 is vulnerable to CVE-1"},"locations":[{"physicalLocation":{"artifactLocation":{"uri":"lock.json"}}}]},
  {"ruleId":"CVE-2","ruleIndex":1,"level":"warning","message":{"text":"lib 1.0 is vulnerable to CVE-2"},"locations":[{"physicalLocation":{"artifactLocation":{"uri":"lock.json"}}}]}]}]}
JSON
exit 1
SH
    chmod +x scan.sh
    cat <<EOF > hk.pkl
amends "$PKL_PATH/Config.pkl"
hooks {
    ["check"] {
        steps {
            ["scan"] { check = "./scan.sh"; diagnostic_format = "sarif" }
            ["lint"] { check = "echo 'a.c:1:1: warning: unused [W1]'; exit 1"; diagnostic_format = "gcc" }
        }
    }
}
EOF
    touch lock.json a.c
    git add .
    git commit -m init

    run bash -c "hk --format json check --all --no-fail-fast --sarif hk.sarif 2>/dev/null"
    assert_failure
    run jq -r '.steps[] | select(.name == "scan") | .diagnostics[] | [.rule, .rule_title, .security_severity, .help_url // "-"] | @tsv' <<<"$output"
    assert_success
    assert_output $'CVE-1\tCommand Injection in lib\t9.8\thttps://example.test/CVE-1\nCVE-2\tReDoS in lib\t5.3\t-'

    # One run named hk, with a rule for each finding that has a title or a score.
    run jq -c '[(.runs | length), .runs[0].tool.driver.name]' hk.sarif
    assert_output '[1,"hk"]'
    run jq -cS '.runs[0].tool.driver.rules[]' hk.sarif
    assert_output '{"helpUri":"https://example.test/CVE-1","id":"CVE-1","properties":{"security-severity":"9.8"},"shortDescription":{"text":"Command Injection in lib"}}
{"id":"CVE-2","properties":{"security-severity":"5.3"},"shortDescription":{"text":"ReDoS in lib"}}'
    run jq -r '.runs[0].results | sort_by(.ruleId)[] | [.ruleId, .ruleIndex // "-", .properties.step] | @tsv' hk.sarif
    assert_output $'CVE-1\t0\tscan\nCVE-2\t1\tscan\nW1\t-\tlint'
}
