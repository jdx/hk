setup() {
    load 'test_helper/common_setup'
    _common_setup
}

teardown() {
    _common_teardown
}

# `lint` passes unless a file contains BAD; `fmt` runs after it and appends
# `$1` to each file.
_config() {
    cat <<EOF > hk.pkl
amends "$PKL_PATH/Config.pkl"
recheck_after_fix = true
local linters = new Mapping<String, Step> {
    ["lint"] {
        glob = "*.txt"
        check = "echo ran >> '$BATS_TEST_TMPDIR/lint-runs'; ! grep -l BAD {{files}}"
    }
    ["fmt"] {
        glob = "*.txt"
        depends = "lint"
        fix = "for f in {{files}}; do printf '$1' >> \"\$f\"; done"
    }
}
hooks {
    ["check"] { steps = linters }
    ["fix"] { fix = true; steps = linters }
    ["pre-commit"] { fix = true; steps = linters }
}
EOF
    git add hk.pkl
    git commit -qm "initial commit"
}

_lint_runs() {
    wc -l < "$BATS_TEST_TMPDIR/lint-runs" | tr -d ' '
}

@test "a check that passed runs again when a later fix changes its files, and fails" {
    _config 'BAD\\n'
    echo ok > a.txt
    git add a.txt

    run hk fix
    assert_failure
    assert_output --partial "a.txt"
    assert_equal "$(_lint_runs)" 2
}

@test "the commit is blocked when a fix breaks a check that already passed" {
    _config 'BAD\\n'
    hk install
    echo ok > a.txt
    git add a.txt

    run git commit -m "add a"
    assert_failure
    assert_equal "$(_lint_runs)" 2
    run git log --format=%s -1
    assert_output "initial commit"
}

@test "the check runs again and passes when the fix keeps its files passing" {
    _config 'fine\\n'
    echo ok > a.txt
    git add a.txt

    hk fix
    assert_equal "$(_lint_runs)" 2
    assert_equal "$(cat a.txt)" "$(printf 'ok\nfine')"
}

@test "a fix that leaves the files unchanged does not run the check again" {
    _config ''
    echo ok > a.txt
    git add a.txt

    hk fix
    assert_equal "$(_lint_runs)" 1
}

@test "checks do not run again unless recheck_after_fix is on" {
    _config 'BAD\\n'
    echo ok > a.txt
    git add a.txt

    HK_RECHECK_AFTER_FIX=0 hk fix
    assert_equal "$(_lint_runs)" 1
    sed -i.bak '/^recheck_after_fix/d' hk.pkl
    echo ok > a.txt
    git add a.txt
    rm "$BATS_TEST_TMPDIR/lint-runs"
    hk fix
    assert_equal "$(_lint_runs)" 1
}

@test "hk check does not run checks twice" {
    _config 'BAD\\n'
    echo ok > a.txt
    git add a.txt

    hk check
    assert_equal "$(_lint_runs)" 1
}

@test "a check runs again after the checks it depends on run again" {
    # Read-effect checks share their file locks, so only the scheduling keeps
    # their second runs apart.
    cat <<EOF > hk.pkl
amends "$PKL_PATH/Config.pkl"
recheck_after_fix = true
hooks {
    ["fix"] {
        fix = true
        steps {
            ["slow"] {
                glob = "*.txt"
                check = new CommandSpec { command = "sleep 0.5; echo slow >> '$BATS_TEST_TMPDIR/log'"; effect = "read" }
            }
            ["after_slow"] {
                glob = "*.txt"
                depends = "slow"
                check = new CommandSpec { command = "echo after_slow >> '$BATS_TEST_TMPDIR/log'"; effect = "read" }
            }
            ["fmt"] {
                glob = "*.txt"
                depends = List("slow", "after_slow")
                fix = "for f in {{files}}; do echo fixed >> \"\$f\"; done"
            }
        }
    }
}
EOF
    git add hk.pkl
    git commit -qm "initial commit"
    echo ok > a.txt
    git add a.txt

    hk fix
    assert_equal "$(cat "$BATS_TEST_TMPDIR/log")" "$(printf 'slow\nafter_slow\nslow\nafter_slow')"
}

@test "exclusive checks run again one at a time" {
    cat <<EOF > hk.pkl
amends "$PKL_PATH/Config.pkl"
recheck_after_fix = true
hooks {
    ["fix"] {
        fix = true
        steps {
            ["one"] {
                glob = "*.txt"
                exclusive = true
                check = new CommandSpec { command = "echo one start >> '$BATS_TEST_TMPDIR/log'; sleep 0.5; echo one end >> '$BATS_TEST_TMPDIR/log'"; effect = "read" }
            }
            ["two"] {
                glob = "*.txt"
                exclusive = true
                check = new CommandSpec { command = "echo two start >> '$BATS_TEST_TMPDIR/log'; sleep 0.5; echo two end >> '$BATS_TEST_TMPDIR/log'"; effect = "read" }
            }
            ["fmt"] {
                glob = "*.txt"
                fix = "for f in {{files}}; do echo fixed >> \"\$f\"; done"
            }
        }
    }
}
EOF
    git add hk.pkl
    git commit -qm "initial commit"
    echo ok > a.txt
    git add a.txt

    hk fix
    local once
    once="$(printf 'one start\none end\ntwo start\ntwo end')"
    assert_equal "$(cat "$BATS_TEST_TMPDIR/log")" "$once"$'\n'"$once"
}

@test "a check runs again when a patch changes its file outside the patching job" {
    cat <<'SCRIPT' > patch-b.sh
#!/usr/bin/env bash
printf -- '--- a/b.txt\n+++ b/b.txt\n@@ -1 +1,2 @@\n ok\n+BAD\n'
exit 1
SCRIPT
    chmod +x patch-b.sh
    cat <<EOF > hk.pkl
amends "$PKL_PATH/Config.pkl"
recheck_after_fix = true
hooks {
    ["fix"] {
        fix = true
        steps {
            ["lint"] {
                glob = "b.txt"
                check = "echo ran >> '$BATS_TEST_TMPDIR/lint-runs'; ! grep -l BAD {{files}}"
            }
            ["patcher"] {
                glob = "a.txt"
                depends = "lint"
                check_diff = "./patch-b.sh"
                fix = "true"
            }
        }
    }
}
EOF
    git add hk.pkl patch-b.sh
    git commit -qm "initial commit"
    echo ok > a.txt
    echo ok > b.txt
    git add a.txt b.txt

    run hk fix
    assert_failure
    assert_equal "$(cat b.txt)" "$(printf 'ok\nBAD')"
    assert_equal "$(_lint_runs)" 2
}

@test "a check runs again when a patch applied in the step's dir changes its file" {
    # The patcher runs in pkg and prints a path relative to the root. That path
    # names its own pkg/a.txt, but the patch is applied in pkg, where it names
    # pkg/pkg/a.txt, the file lint checks.
    cat <<'SCRIPT' > patch-nested.sh
#!/usr/bin/env bash
printf -- '--- pkg/a.txt\n+++ pkg/a.txt\n@@ -1 +1,2 @@\n ok\n+BAD\n'
exit 1
SCRIPT
    chmod +x patch-nested.sh
    cat <<EOF > hk.pkl
amends "$PKL_PATH/Config.pkl"
recheck_after_fix = true
hooks {
    ["fix"] {
        fix = true
        steps {
            ["lint"] {
                glob = "pkg/pkg/a.txt"
                check = "echo ran >> '$BATS_TEST_TMPDIR/lint-runs'; ! grep -l BAD {{files}}"
            }
            ["patcher"] {
                dir = "pkg"
                glob = "a.txt"
                depends = "lint"
                check_diff = "../patch-nested.sh"
                fix = "true"
            }
        }
    }
}
EOF
    git add hk.pkl patch-nested.sh
    git commit -qm "initial commit"
    mkdir -p pkg/pkg
    echo ok > pkg/a.txt
    echo ok > pkg/pkg/a.txt
    git add pkg

    run hk fix
    assert_failure
    assert_equal "$(cat pkg/pkg/a.txt)" "$(printf 'ok\nBAD')"
    assert_equal "$(_lint_runs)" 2
}

@test "a check runs again when a patch applied in a symlinked step dir changes its file" {
    # As above, but the patcher's dir is `alias`, a link to pkg: the patch
    # names alias/alias/a.txt there, which is pkg/alias/a.txt.
    cat <<'SCRIPT' > patch-nested.sh
#!/usr/bin/env bash
printf -- '--- alias/a.txt\n+++ alias/a.txt\n@@ -1 +1,2 @@\n ok\n+BAD\n'
exit 1
SCRIPT
    chmod +x patch-nested.sh
    cat <<EOF > hk.pkl
amends "$PKL_PATH/Config.pkl"
recheck_after_fix = true
hooks {
    ["fix"] {
        fix = true
        steps {
            ["lint"] {
                glob = "pkg/alias/a.txt"
                check = "echo ran >> '$BATS_TEST_TMPDIR/lint-runs'; ! grep -l BAD {{files}}"
            }
            ["patcher"] {
                dir = "alias"
                glob = "a.txt"
                depends = "lint"
                check_diff = "../patch-nested.sh"
                fix = "true"
            }
        }
    }
}
EOF
    git add hk.pkl patch-nested.sh
    git commit -qm "initial commit"
    mkdir -p pkg/alias
    ln -s pkg alias
    echo ok > pkg/a.txt
    echo ok > pkg/alias/a.txt

    run hk fix alias/a.txt pkg/alias/a.txt
    assert_failure
    assert_equal "$(cat pkg/alias/a.txt)" "$(printf 'ok\nBAD')"
    assert_equal "$(_lint_runs)" 2
}

@test "with fail_fast, a stale check that never runs again is not reported as passed" {
    cat <<EOF > hk.pkl
amends "$PKL_PATH/Config.pkl"
recheck_after_fix = true
fail_fast = true
hooks {
    ["fix"] {
        fix = true
        steps {
            ["one"] { glob = "*.txt"; exclusive = true; check = "! grep -l BAD {{files}}" }
            ["two"] { glob = "*.txt"; exclusive = true; check = "! grep -l BAD {{files}}" }
            ["fmt"] {
                glob = "*.txt"
                fix = "for f in {{files}}; do echo BAD >> \"\$f\"; done"
            }
        }
    }
}
EOF
    git add hk.pkl
    git commit -qm "initial commit"
    echo ok > a.txt
    git add a.txt

    run bash -c "hk --format json fix 2>/dev/null"
    assert_failure
    run jq -r '.steps[] | "\(.name) \(.status)"' <<<"$output"
    assert_output "$(printf 'one failed\ntwo cancelled\nfmt passed')"
}
