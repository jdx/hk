#!/usr/bin/env bats

setup() {
    load 'test_helper/common_setup'
    _common_setup
}

teardown() {
    _common_teardown
}

@test "a hidden step that passes prints nothing in text mode" {
    cat <<EOF > hk.pkl
amends "$PKL_PATH/Config.pkl"
hooks {
    ["pre-commit"] {
        steps {
            ["quiet"] {
                hide = true
                glob = "*.pkl"
                check = "echo checking {{files}}"
            }
        }
    }
}
EOF
    git add hk.pkl

    # `run` captures output through a pipe, so hk renders in text mode.
    run hk run pre-commit
    assert_success
    assert_output ""
}

@test "a hidden step does not hide visible steps in text mode" {
    cat <<EOF > hk.pkl
amends "$PKL_PATH/Config.pkl"
hooks {
    ["check"] {
        steps {
            ["quiet"] {
                hide = true
                glob = "*.pkl"
                check = "echo hidden-output {{files}}"
            }
            ["loud"] {
                glob = "*.pkl"
                check = "echo visible-output {{files}}"
            }
        }
    }
}
EOF
    git add hk.pkl

    run hk check --all
    assert_success
    assert_output --partial "files - Fetching all files in repo"
    assert_output --partial "loud – visible-output hk.pkl"
    refute_output --partial "quiet"
    refute_output --partial "hidden-output"
}

@test "a hidden step that fails still prints its diagnostics" {
    echo x > a.txt
    cat <<EOF > hk.pkl
amends "$PKL_PATH/Config.pkl"
hooks {
    ["pre-commit"] {
        steps {
            ["quiet"] {
                hide = true
                glob = "*.txt"
                check = "echo bad {{files}} >&2; exit 1"
                fix = "echo fixing"
            }
        }
    }
}
EOF
    git add hk.pkl a.txt

    run hk run pre-commit
    assert_failure
    refute_output --partial "files - Fetching"
    refute_output --partial "quiet – 1 file"
    assert_output --partial "quiet stderr:"
    assert_output --partial "bad a.txt"
    assert_output --partial "To fix, run:"
    assert_output --partial "output.log"
}
