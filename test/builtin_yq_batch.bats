#!/usr/bin/env bats

setup() {
    load 'test_helper/common_setup'
    _common_setup
}

teardown() {
    _common_teardown
}

# Starting yq costs more than formatting a file, so the builtin formats a
# batch in one run that writes every file's output to a temporary directory.
# When that run fails, each file gets its own yq, and nothing but the time it
# takes shows it: yq 4.54.3 began refusing to write outside the working
# directory, and every batch took the slow path.
@test "yq builtin formats a batch of files in one yq run" {
    cat <<PKL > hk.pkl
amends "$PKL_PATH/Config.pkl"
import "$PKL_PATH/Builtins.pkl"
hooks {
  ["check"] {
    steps {
      ["yq"] = Builtins.yq
    }
  }
}
PKL
    for i in 1 2 3 4 5 6; do
        printf 'key: %s\n' "$i" > "file$i.yaml"
    done

    # Count the yq runs, then hand over to the pinned yq.
    export YQ_RUNS="$TEST_TEMP_DIR/yq-runs"
    export REAL_YQ="$PROJECT_ROOT/test/builtin_tool_stubs/yq"
    mkdir "$TEST_TEMP_DIR/bin"
    cat <<'SCRIPT' > "$TEST_TEMP_DIR/bin/yq"
#!/bin/sh
echo run >> "$YQ_RUNS"
exec "$REAL_YQ" "$@"
SCRIPT
    chmod +x "$TEST_TEMP_DIR/bin/yq"
    PATH="$TEST_TEMP_DIR/bin:$PATH"

    run hk check --jobs 1 file1.yaml file2.yaml file3.yaml file4.yaml file5.yaml file6.yaml
    assert_success
    # One run with a yq that knows `--security-allow-write-any-path`. An older
    # yq rejects the flag first, so two. The slow path takes one per file.
    runs=$(wc -l < "$YQ_RUNS")
    [ "$runs" -le 2 ] || fail "yq ran $runs times for 6 formatted files"
}
