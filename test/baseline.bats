#!/usr/bin/env bats

setup() {
    load 'test_helper/common_setup'
    _common_setup
    # A linter that reports each TODO in its files in gcc format and exits 1
    # when it finds one, or exits 2 without findings when CRASH is set.
    cat <<'EOF' > lint.sh
#!/bin/sh
if [ -n "$HOLD" ]; then
    # Say it started, then wait to be let go, for a minute at most.
    touch "$HOLD.ready"
    i=0
    while [ ! -e "$HOLD.go" ] && [ "$i" -lt 600 ]; do
        sleep 0.1
        i=$((i + 1))
    done
fi
if [ -n "$CRASH" ]; then
    echo "lint: config error" >&2
    exit 2
fi
status=0
for f in "$@"; do
    grep -n TODO "$f" | while IFS=: read -r line _; do
        echo "$f:$line:1: error: TODO left in code [todo]"
    done
    if grep -q TODO "$f"; then status=1; fi
done
exit $status
EOF
    cat <<EOF > hk.pkl
amends "$PKL_PATH/Config.pkl"
hooks {
    ["check"] {
        steps {
            ["todo"] {
                glob = "*.txt"
                check = "sh lint.sh {{files}}"
                diagnostic_format = "gcc"
                batch = true
                batch_min_files = 1
            }
            ["plain"] {
                glob = "*.txt"
                check = "! grep -q FIXME {{files}}"
            }
        }
    }
}
EOF
    printf 'one\nTODO a\n' > a.txt
    printf 'TODO b1\nTODO b2\n' > b.txt
    printf 'clean\n' > c.txt
    git add .
    git commit -qm init
}

teardown() {
    # A lock test that failed before releasing its held linter: let it go
    # and wait for the background runs before their files are removed.
    if [ -n "${hold:-}" ]; then
        touch "$hold.go"
        # Only the test's own jobs: a bare `wait` would also wait for the
        # watcher bats runs when BATS_TEST_TIMEOUT is set.
        wait "$first" 2>/dev/null || true
        if [ -n "${second:-}" ]; then wait "$second" 2>/dev/null || true; fi
    fi
    _common_teardown
}

@test "baseline: no file means every finding fails, as before" {
    run hk check --all
    assert_failure
    assert_output --partial "a.txt:2:1: error: TODO left in code"
    assert_file_not_exists hk-baseline.json
}

@test "baseline: update writes a sorted file and later checks pass" {
    run hk check --all --update-baseline
    assert_success
    assert_output --partial "3 findings recorded"
    run cat hk-baseline.json
    assert_output '{
  "version": 1,
  "findings": [
    {"step":"todo","path":"a.txt","rule":"todo","message":"TODO left in code"},
    {"step":"todo","path":"b.txt","rule":"todo","message":"TODO left in code","count":2}
  ]
}'
    # Writing it again changes nothing.
    cp hk-baseline.json before.json
    run hk check --all --update-baseline
    assert_success
    run cmp hk-baseline.json before.json
    assert_success

    run hk check --all
    assert_success
    assert_output --partial "3 findings matched the baseline in hk-baseline.json"
}

@test "baseline: a new finding fails and only it is reported" {
    hk check --all --update-baseline
    printf 'TODO c\n' >> c.txt

    # Without --no-fail-fast, the failing job could cancel one that has not
    # reported its baselined findings yet.
    run hk check --all --no-fail-fast
    assert_failure
    assert_output --partial "3 findings matched the baseline in hk-baseline.json"
    # The step's summary (the live progress still streams the tool's output).
    run cat .git/hk/output/todo.log
    assert_output --partial "c.txt:2:1: error: TODO left in code [todo]"
    assert_output --partial "3 findings in the baseline (hk-baseline.json) not shown"
    refute_output --partial "a.txt:2:1"
    refute_output --partial "b.txt:1:1"
}

@test "baseline: moved findings still match" {
    hk check --all --update-baseline
    printf 'new line\nanother\n' | cat - a.txt > moved && mv moved a.txt

    run hk check --all
    assert_success
}

@test "baseline: one more copy of a recorded finding is new" {
    hk check --all --update-baseline
    printf 'TODO b3\n' >> b.txt

    run hk check --all --no-fail-fast
    assert_failure
    assert_output --partial "b.txt:3:1: error: TODO left in code"
    assert_output --partial "3 findings in the baseline (hk-baseline.json) not shown"
}

@test "baseline: a step that fails without findings still fails" {
    hk check --all --update-baseline

    CRASH=1 run hk check --all
    assert_failure
    assert_output --partial "lint: config error"
}

@test "baseline: a crashed step keeps its entries in an update" {
    hk check --all --update-baseline
    cp hk-baseline.json before.json

    CRASH=1 run hk check --all --update-baseline
    assert_failure
    assert_output --partial "its baseline entries were kept"
    run cmp hk-baseline.json before.json
    assert_success
}

@test "baseline: steps without diagnostic_format are unaffected" {
    hk check --all --update-baseline
    printf 'FIXME\n' >> c.txt

    run hk check --all
    assert_failure
    assert_output --partial "plain"
}

@test "baseline: --no-baseline reports every finding" {
    hk check --all --update-baseline

    run hk check --all --no-baseline
    assert_failure
    assert_output --partial "a.txt:2:1: error: TODO left in code"
}

@test "baseline: a partial file selection does not treat the rest as fixed" {
    hk check --all --update-baseline
    cp hk-baseline.json before.json

    # Checking only a.txt says nothing about b.txt.
    run hk check a.txt
    assert_success
    refute_output --partial "no longer occur"
    run hk check a.txt --prune-baseline
    assert_success
    run cmp hk-baseline.json before.json
    assert_success
    run hk check a.txt --update-baseline
    assert_success
    run cmp hk-baseline.json before.json
    assert_success

    # A file it did check and found clean loses its entries.
    printf 'one\n' > a.txt
    run hk check a.txt --prune-baseline
    assert_success
    assert_output --partial "1 finding that no longer occurs removed, 2 left"
    run cat hk-baseline.json
    assert_output '{
  "version": 1,
  "findings": [
    {"step":"todo","path":"b.txt","rule":"todo","message":"TODO left in code","count":2}
  ]
}'
}

@test "baseline: fixed findings are reported as stale and pruned" {
    hk check --all --update-baseline
    printf 'TODO b1\n' > b.txt
    git rm -q a.txt

    run hk check --all
    assert_success
    assert_output --partial "2 findings in hk-baseline.json no longer occur"

    # A prune never adds a new finding. It fails on one, so without
    # --no-fail-fast the job checking b.txt may be cancelled first.
    printf 'TODO c\n' >> c.txt
    run hk check --all --prune-baseline --no-fail-fast
    assert_failure
    assert_output --partial "c.txt:2:1"
    run cat hk-baseline.json
    assert_output '{
  "version": 1,
  "findings": [
    {"step":"todo","path":"b.txt","rule":"todo","message":"TODO left in code"}
  ]
}'
}

@test "baseline: structured outputs leave out or mark baselined findings" {
    hk check --all --update-baseline
    printf 'TODO c\n' >> c.txt

    run bash -c "hk --format json check --all --no-fail-fast --sarif out.sarif --gitlab-code-quality gl.json 2>/dev/null"
    assert_failure
    run jq -r '.steps[] | select(.name == "todo") | [.status, (.diagnostics | length), (.baselined_diagnostics | length), .diagnostics[0].path] | @tsv' <<<"$output"
    assert_success
    assert_output $'failed\t1\t3\tc.txt'
    run jq -r '[.runs[0].results[] | .baselineState] | sort | join(",")' out.sarif
    assert_output "new,unchanged,unchanged,unchanged"
    run jq -r 'length' gl.json
    assert_output "1"
}

@test "baseline: a fix run is unaffected and refuses to update" {
    hk check --all --update-baseline

    run hk fix --all
    assert_failure
    run hk check --all --fix --update-baseline
    assert_failure
    assert_output --partial "need a run of check commands"
}

@test "baseline: the setting moves the file" {
    HK_BASELINE=.hk/base.json run hk check --all --update-baseline
    assert_success
    assert_file_exists .hk/base.json
    assert_file_not_exists hk-baseline.json
    HK_BASELINE=.hk/base.json run hk check --all
    assert_success
    run hk check --all
    assert_failure
}

@test "baseline: a corrupt file fails the run" {
    echo '{"version": 9, "findings": []}' > hk-baseline.json
    run hk check --all
    assert_failure
    assert_output --partial "unsupported baseline version 9"
}

@test "baseline: a batched SARIF step is matched job by job" {
    # Prints one SARIF log per invocation; with batch and HK_JOBS=2 the files
    # are split across jobs, so the step's output is several documents.
    cat <<'EOF' > sarif.sh
#!/bin/sh
if [ -n "$TRUNCATE" ]; then
    printf '{"runs":[{"results":['
    exit 1
fi
status=0
results=""
for f in "$@"; do
    for line in $(grep -n TODO "$f" | cut -d: -f1); do
        [ -n "$results" ] && results="$results,"
        results="$results{\"ruleId\":\"todo\",\"level\":\"error\",\"message\":{\"text\":\"TODO left\"},\"locations\":[{\"physicalLocation\":{\"artifactLocation\":{\"uri\":\"$f\"},\"region\":{\"startLine\":$line}}}]}"
        status=1
    done
done
if [ -n "$EMPTY_WHEN_CLEAN" ] && [ -z "$results" ]; then
    # Valid JSON, but not a report of what was analyzed.
    printf '{"runs":[{}]}\n'
    exit 0
fi
printf '{"version":"2.1.0","runs":[{"tool":{"driver":{"name":"sarif-todo"}},"results":[%s]}]}\n' "$results"
exit $status
EOF
    cat <<EOF > hk.pkl
amends "$PKL_PATH/Config.pkl"
hooks {
    ["check"] {
        steps {
            ["todo"] {
                glob = "*.txt"
                check = "sh sarif.sh {{files}}"
                diagnostic_format = "sarif"
                batch = true
                batch_min_files = 1
            }
        }
    }
}
EOF
    git add . && git commit -qm sarif

    run hk check --all --update-baseline
    assert_success
    run jq -r '.findings | map(.count // 1) | add' hk-baseline.json
    assert_output "3"
    run hk check --all
    assert_success

    printf 'TODO c\n' >> c.txt
    run hk check --all
    assert_failure
    run cat .git/hk/output/todo.log
    assert_output --partial "c.txt:2"
    refute_output --partial "a.txt:2"

    # A log cut short is not a list of findings, whatever the baseline holds.
    git checkout -q c.txt
    TRUNCATE=1 run hk check --all
    assert_failure

    # An update that passed a failed job on findings it then could not
    # record, as another job's report was incomplete, fails.
    rm hk-baseline.json
    for i in 1 2 3 4 5 6; do printf 'clean\n' > "clean$i.txt"; done
    HK_JOBS=4 EMPTY_WHEN_CLEAN=1 run hk check --all --update-baseline
    assert_failure
    assert_output --partial "a check failed on findings this update did not record"

    # A step allowed to fail only warns.
    awk '{ print } /batch_min_files = 1/ { print "                allow_failure = true" }' hk.pkl > hk.pkl.new
    mv hk.pkl.new hk.pkl
    HK_JOBS=4 EMPTY_WHEN_CLEAN=1 run hk check --all --update-baseline
    assert_success
    assert_output --partial "a check failed on findings this update did not record"
}

@test "baseline: a passing check whose output can't be read keeps its entries" {
    # An ESLint-style report, cut short when TRUNCATE is set, exiting 0 then.
    cat <<'EOF' > eslint.sh
#!/bin/sh
if [ -n "$TRUNCATE" ]; then
    printf '[{"filePath":"a.txt","messages":['
    exit 0
fi
if [ -n "$NO_MESSAGES" ]; then
    printf '[{"filePath":"a.txt","messages":null}]\n'
    exit 0
fi
printf '[{"filePath":"a.txt","messages":[{"ruleId":"todo","severity":2,"message":"TODO left","line":2,"column":1}]}]\n'
exit 1
EOF
    cat <<EOF > hk.pkl
amends "$PKL_PATH/Config.pkl"
hooks {
    ["check"] {
        steps {
            ["lint"] {
                glob = "a.txt"
                check = "sh eslint.sh"
                diagnostic_format = "eslint-json"
            }
        }
    }
}
EOF
    git add . && git commit -qm eslint
    hk check --all --update-baseline
    cp hk-baseline.json before.json

    TRUNCATE=1 run hk check --all --prune-baseline
    assert_success
    run cmp hk-baseline.json before.json
    assert_success

    # Valid JSON that is not a report of what was analyzed.
    NO_MESSAGES=1 run hk check --all --prune-baseline
    assert_success
    run cmp hk-baseline.json before.json
    assert_success
}

@test "baseline: the file is the root one from any directory" {
    hk check --all --update-baseline
    mkdir sub
    cd sub
    run hk check --glob a.txt --update-baseline
    assert_success
    assert_file_not_exists hk-baseline.json
    cd ..
    run jq -r '[.findings[].path] | unique | join(" ")' hk-baseline.json
    assert_output "a.txt b.txt"
}

@test "baseline: a baseline that can't be written fails the reported result" {
    # A path under a file can't be created.
    run bash -c "HK_BASELINE=hk.pkl/base.json hk --format json check --all --update-baseline 2>/dev/null"
    assert_failure
    run jq -r '.status' <<<"$output"
    assert_output "failed"
}

@test "baseline: a passing step's summary still shows new findings" {
    # Exits 0 whatever it finds, like a linter reporting warnings.
    cat <<EOF > hk.pkl
amends "$PKL_PATH/Config.pkl"
hooks {
    ["check"] {
        steps {
            ["todo"] {
                glob = "*.txt"
                check = "sh lint.sh {{files}} || true"
                diagnostic_format = "gcc"
                output_summary = "combined"
            }
        }
    }
}
EOF
    git add . && git commit -qm warn
    hk check --all --update-baseline
    printf 'TODO c\n' >> c.txt

    run hk check --all
    assert_success
    run cat .git/hk/output/todo.log
    assert_output --partial "c.txt:2:1: error: TODO left in code [todo]"
    assert_output --partial "3 findings in the baseline (hk-baseline.json) not shown"
    refute_output --partial "a.txt:2:1"
}

@test "baseline: cargo-json is matched on stdout, past Cargo's progress on stderr" {
    # Like `cargo clippy --message-format=json`: JSON on stdout, progress on
    # stderr, exit 101 when it finds something.
    cat <<'EOF' > cargo.sh
#!/bin/sh
echo "    Checking proj v0.1.0" >&2
status=0
for f in "$@"; do
    for line in $(grep -n TODO "$f" | cut -d: -f1); do
        printf '{"reason":"compiler-message","message":{"message":"TODO left","level":"warning","code":{"code":"todo"},"spans":[{"file_name":"%s","line_start":%s,"column_start":1,"is_primary":true}]}}\n' "$f" "$line"
        status=101
    done
done
echo "    Finished dev profile" >&2
exit $status
EOF
    cat <<EOF > hk.pkl
amends "$PKL_PATH/Config.pkl"
hooks {
    ["check"] {
        steps {
            ["clippy"] {
                glob = "*.txt"
                check = "sh cargo.sh {{files}}"
                diagnostic_format = "cargo-json"
            }
        }
    }
}
EOF
    git add . && git commit -qm cargo

    run hk check --all --update-baseline
    assert_success
    run jq -r '.findings | map(.count // 1) | add' hk-baseline.json
    assert_output "3"
    run hk check --all
    assert_success

    # A fixed finding is pruned, which needs the passing run's files counted.
    printf 'clean\n' > a.txt
    run hk check --all --prune-baseline
    assert_success
    run jq -r '.findings | map(.count // 1) | add' hk-baseline.json
    assert_output "2"
}

@test "baseline: a run narrowed by HK_EXCLUDE keeps findings that name no file" {
    # Reports each TODO with its file, plus one finding with no file when
    # PATHLESS is set.
    cat <<'EOF' > sarif.sh
#!/bin/sh
results=""
status=0
for f in "$@"; do
    for line in $(grep -n TODO "$f" | cut -d: -f1); do
        [ -n "$results" ] && results="$results,"
        results="$results{\"ruleId\":\"todo\",\"message\":{\"text\":\"TODO left\"},\"locations\":[{\"physicalLocation\":{\"artifactLocation\":{\"uri\":\"$f\"},\"region\":{\"startLine\":$line}}}]}"
        status=1
    done
done
if [ -n "$PATHLESS" ]; then
    [ -n "$results" ] && results="$results,"
    results="$results{\"ruleId\":\"config\",\"message\":{\"text\":\"config problem\"}}"
    status=1
fi
printf '{"version":"2.1.0","runs":[{"tool":{"driver":{"name":"t"}},"results":[%s]}]}\n' "$results"
exit $status
EOF
    cat <<EOF > hk.pkl
amends "$PKL_PATH/Config.pkl"
hooks {
    ["check"] {
        steps {
            ["todo"] {
                glob = "*.txt"
                check = "sh sarif.sh {{files}}"
                diagnostic_format = "sarif"
            }
        }
    }
}
EOF
    git add . && git commit -qm pathless
    PATHLESS=1 hk check --all --update-baseline
    run jq -r '[.findings[] | select(.path == null) | .message] | join(",")' hk-baseline.json
    assert_output "config problem"

    HK_EXCLUDE=b.txt run hk check --all --prune-baseline
    assert_success
    run jq -r '[.findings[] | select(.path == null) | .message] | join(",")' hk-baseline.json
    assert_output "config problem"

    run hk check --all --prune-baseline
    assert_success
    run jq -r '[.findings[] | select(.path == null)] | length' hk-baseline.json
    assert_output "0"
}

# Wait until the file $1 exists, for up to 30 seconds.
wait_for() {
    for _ in $(seq 300); do
        [ -e "$1" ] && return 0
        sleep 0.1
    done
    echo "timed out waiting for $1" >&2
    return 1
}

# Wait until the file $1 contains $2, for up to 30 seconds.
wait_for_text() {
    for _ in $(seq 300); do
        grep -q "$2" "$1" 2>/dev/null && return 0
        sleep 0.1
    done
    echo "timed out waiting for '$2' in $1" >&2
    return 1
}

@test "baseline: concurrent updates of different files keep each other's entries" {
    # The first update holds the lock while its check runs; without the lock
    # it would write back its own snapshot over the second one's entry.
    hold="$BATS_TEST_TMPDIR/hold"
    HOLD="$hold" hk check a.txt --update-baseline &
    first=$!
    wait_for "$hold.ready"
    hk check b.txt --update-baseline > "$BATS_TEST_TMPDIR/second.log" 2>&1 &
    second=$!
    wait_for_text "$BATS_TEST_TMPDIR/second.log" "waiting for another baseline update"
    touch "$hold.go"
    wait "$first"
    wait "$second"
    run jq -r '[.findings[].path] | unique | join(" ")' hk-baseline.json
    assert_output "a.txt b.txt"
}

@test "baseline: waiting for another update stops at the hook's timeout" {
    hold="$BATS_TEST_TMPDIR/hold"
    HOLD="$hold" hk check a.txt --update-baseline &
    first=$!
    # The first update has read its config and holds the lock now.
    wait_for "$hold.ready"
    awk '{ print } /\["check"\] \{/ { print "        timeout = \"1s\"" }' hk.pkl > hk.pkl.new
    mv hk.pkl.new hk.pkl
    run hk check b.txt --update-baseline
    assert_failure
    assert_output --partial "gave up waiting for another baseline update or prune to finish"
    touch "$hold.go"
    wait "$first"
}
