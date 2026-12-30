#!/usr/bin/env bats

setup() {
    load 'test_helper/common_setup'
    _common_setup
}

teardown() {
    _common_teardown
}

@test "dependent step proceeds when dependency has no command for run type" {
    cat <<EOF > hk.pkl
amends "$PKL_PATH/Config.pkl"
display_skip_reasons = List("no-command-for-run-type")
hooks {
    ["check"] {
        steps {
            ["only_fix"] {
                // Has only a fix command, so for `hk check` there is no run command
                fix = "echo 'WILL_NOT_RUN'"
            }
            ["needs_dep"] {
                depends = List("only_fix")
                check = "echo 'RUN'"
            }
        }
    }
}
EOF
    run hk check
    assert_success
    assert_output --partial "only_fix – skipped: no command for run type"
    assert_output --partial "RUN"
    refute_output --partial "WILL_NOT_RUN"
}

@test "a step with no command at all warns when its hook runs" {
    cat <<EOF > hk.pkl
amends "$PKL_PATH/Config.pkl"
local linters: Mapping<String, Step> = new {
    default { check = "echo 'FROM_DEFAULT'" }
    // \`new Step\` does not take the mapping's default, so this has no command
    ["empty"] = new Step { glob = "*" }
    ["body"] { glob = "*" }
    ["only_fix"] = new Step { fix = "true" }
}
hooks {
    ["check"] { steps = linters }
}
EOF
    git add hk.pkl
    run hk check --all
    assert_success
    assert_output --partial "Step 'empty' has no check, fix, check_list_files or check_diff command, so it does nothing."
    refute_output --partial "Step 'body' has no"
    refute_output --partial "Step 'only_fix' has no"
    assert_output --partial "FROM_DEFAULT"

    # Only for the steps that were selected
    run hk check --all --step body
    assert_success
    refute_output --partial "has no check, fix"

    # Also when no other step runs
    run hk check --all --step empty
    assert_success
    assert_output --partial "Step 'empty' has no check, fix"
}

@test "a step with no command at all warns when there are no files to run on" {
    cat <<EOF > hk.pkl
amends "$PKL_PATH/Config.pkl"
hooks {
    ["pre-commit"] {
        steps {
            ["empty"] = new Step {}
            ["other"] { check = "echo 'WILL_NOT_RUN'"; glob = "*.none" }
        }
    }
}
EOF
    git add hk.pkl
    git commit -m "init"

    run hk run pre-commit
    assert_success
    assert_output --partial "no files to run"
    assert_equal "$(grep -c "Step 'empty' has no check, fix" <<<"$output")" 1
    refute_output --partial "Step 'other' has no"

    run hk run pre-commit --skip-step empty
    assert_success
    refute_output --partial "has no check, fix"
}
