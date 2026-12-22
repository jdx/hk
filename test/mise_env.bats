#!/usr/bin/env bats

setup() {
    load 'test_helper/common_setup'
    _common_setup
    if ! command -v mise >/dev/null 2>&1; then
        skip "mise is not installed"
    fi
    # trust mise configs created inside the test repo
    export MISE_TRUSTED_CONFIG_PATHS="$TEST_TEMP_DIR"
}
teardown() {
    _common_teardown
}

@test "HK_MISE resolves mise env for the step dir" {
    export HK_MISE=1
    cat <<EOF > hk.pkl
amends "$PKL_PATH/Config.pkl"
hooks {
    ["check"] {
        steps {
            ["toolvar"] {
                dir = "sub"
                glob = "*.txt"
                check = "echo TOOLVAR=\$TOOLVAR; exit 1"
            }
        }
    }
}
EOF
    mkdir -p sub
    cat <<EOF > sub/mise.toml
[env]
TOOLVAR = "from-sub-mise"
EOF
    echo "content" > sub/file.txt
    git add .
    git commit -m "initial commit"

    run hk check --all
    assert_failure
    assert_output --partial "TOOLVAR=from-sub-mise"
}

@test "mise env is not resolved without HK_MISE" {
    unset HK_MISE
    cat <<EOF > hk.pkl
amends "$PKL_PATH/Config.pkl"
hooks {
    ["check"] {
        steps {
            ["toolvar"] {
                dir = "sub"
                glob = "*.txt"
                check = "echo TOOLVAR=\${TOOLVAR:-unset}; exit 1"
            }
        }
    }
}
EOF
    mkdir -p sub
    cat <<EOF > sub/mise.toml
[env]
TOOLVAR = "from-sub-mise"
EOF
    echo "content" > sub/file.txt
    git add .
    git commit -m "initial commit"

    run hk check --all
    assert_failure
    assert_output --partial "TOOLVAR=unset"
}

@test "step env wins over mise env" {
    export HK_MISE=1
    cat <<EOF > hk.pkl
amends "$PKL_PATH/Config.pkl"
hooks {
    ["check"] {
        steps {
            ["toolvar"] {
                dir = "sub"
                glob = "*.txt"
                env {
                    ["TOOLVAR"] = "from-step-env"
                }
                check = "echo TOOLVAR=\$TOOLVAR; exit 1"
            }
        }
    }
}
EOF
    mkdir -p sub
    cat <<EOF > sub/mise.toml
[env]
TOOLVAR = "from-sub-mise"
EOF
    echo "content" > sub/file.txt
    git add .
    git commit -m "initial commit"

    run hk check --all
    assert_failure
    assert_output --partial "TOOLVAR=from-step-env"
}

@test "HK_MISE resolves mise env for the job's workspace" {
    export HK_MISE=1
    cat <<EOF > hk.pkl
amends "$PKL_PATH/Config.pkl"
hooks {
    ["check"] {
        steps {
            ["toolvar"] {
                glob = "**/*.txt"
                workspace_indicator = "marker"
                check = "echo {{workspace}} TOOLVAR=\$TOOLVAR cwd=\$(basename \$PWD); exit 1"
            }
        }
    }
}
EOF
    for crate in a b; do
        mkdir -p crates/$crate
        printf '[env]\nTOOLVAR = "from-%s"\n' "$crate" > crates/$crate/mise.toml
        touch crates/$crate/marker
        echo "content" > crates/$crate/file.txt
    done
    git add .
    git commit -m "initial commit"

    run hk check --all --no-fail-fast
    assert_failure
    assert_output --partial "crates/a TOOLVAR=from-a"
    assert_output --partial "crates/b TOOLVAR=from-b"
    # the command still runs from the repo root
    refute_output --partial "cwd=a"
    refute_output --partial "cwd=b"
}

@test "HK_MISE prefers a workspace nested under the step dir" {
    export HK_MISE=1
    cat <<EOF > hk.pkl
amends "$PKL_PATH/Config.pkl"
hooks {
    ["check"] {
        steps {
            ["toolvar"] {
                dir = "sub"
                glob = "**/*.txt"
                workspace_indicator = "marker"
                check = "echo TOOLVAR=\$TOOLVAR; exit 1"
            }
        }
    }
}
EOF
    mkdir -p sub/nested
    printf '[env]\nTOOLVAR = "from-sub"\n' > sub/mise.toml
    printf '[env]\nTOOLVAR = "from-nested"\n' > sub/nested/mise.toml
    touch sub/nested/marker
    echo "content" > sub/nested/file.txt
    git add .
    git commit -m "initial commit"

    run hk check --all
    assert_failure
    assert_output --partial "TOOLVAR=from-nested"
}

@test "HK_MISE keeps the dir's env when a nested workspace's lookup fails" {
    export HK_MISE=1
    cat <<EOF > hk.pkl
amends "$PKL_PATH/Config.pkl"
hooks {
    ["check"] {
        steps {
            ["toolvar"] {
                dir = "sub"
                glob = "**/*.txt"
                workspace_indicator = "marker"
                check = "echo TOOLVAR=\$TOOLVAR; exit 1"
            }
        }
    }
}
EOF
    mkdir -p sub/nested
    printf '[env]\nTOOLVAR = "from-sub"\n' > sub/mise.toml
    echo 'not valid toml [' > sub/nested/mise.toml
    touch sub/nested/marker
    echo "content" > sub/nested/file.txt
    git add .
    git commit -m "initial commit"

    run hk check --all
    assert_failure
    assert_output --partial "TOOLVAR=from-sub"
}

@test "HK_MISE does not share a cached pass between workspaces" {
    export HK_MISE=1
    cat <<EOF > hk.pkl
amends "$PKL_PATH/Config.pkl"
hooks {
    ["check"] {
        steps {
            ["toolvar"] {
                glob = "**/*.txt"
                workspace_indicator = "marker"
                cache = true
                cache_inputs = List("shared.cfg")
                check = "echo \$TOOLVAR >> ran.log"
            }
        }
    }
}
EOF
    echo "shared" > shared.cfg
    for crate in a b; do
        mkdir -p crates/$crate
        printf '[env]\nTOOLVAR = "from-%s"\n' "$crate" > crates/$crate/mise.toml
        touch crates/$crate/marker
        echo "content" > crates/$crate/file.txt
    done
    git add .
    git commit -m "initial commit"

    run hk check --all --jobs 1
    assert_success
    run cat ran.log
    assert_output --partial "from-a"
    assert_output --partial "from-b"
}

@test "HK_MISE does not undo clean_git_env" {
    export HK_MISE=1
    cat <<EOF > hk.pkl
amends "$PKL_PATH/Config.pkl"
hooks {
    ["check"] {
        steps {
            ["gitvar"] {
                glob = "**/*.txt"
                workspace_indicator = "marker"
                clean_git_env = true
                check = "echo TOOLVAR=\${TOOLVAR:-unset} GIT_DIR=\${GIT_DIR:-unset}; exit 1"
            }
        }
    }
}
EOF
    mkdir -p sub
    printf '[env]\nGIT_DIR = "/elsewhere"\nTOOLVAR = "from-sub"\n' > sub/mise.toml
    touch sub/marker
    echo "content" > sub/file.txt
    git add .
    git commit -m "initial commit"

    unset TOOLVAR
    run hk check --all
    assert_failure
    assert_output --partial "TOOLVAR=from-sub"
    assert_output --partial "GIT_DIR=unset"
}

@test "HK_MISE reruns a cached check once the workspace lookup recovers" {
    export HK_MISE=1
    cat <<EOF > hk.pkl
amends "$PKL_PATH/Config.pkl"
hooks {
    ["check"] {
        steps {
            ["toolvar"] {
                dir = "sub"
                glob = "**/*.txt"
                workspace_indicator = "marker"
                cache = true
                cache_inputs = List("shared.cfg")
                check = "echo \$TOOLVAR >> ../ran.log"
            }
        }
    }
}
EOF
    mkdir -p sub/nested
    echo "shared" > sub/shared.cfg
    echo "shared" > shared.cfg
    printf '[env]\nTOOLVAR = "from-sub"\n' > sub/mise.toml
    echo 'not valid toml [' > sub/nested/mise.toml
    touch sub/nested/marker
    echo "content" > sub/nested/file.txt
    git add .
    git commit -m "initial commit"

    run hk check --all
    assert_success
    printf '[env]\nTOOLVAR = "from-nested"\n' > sub/nested/mise.toml
    run hk check --all
    assert_success
    run cat ran.log
    assert_output --partial "from-sub"
    assert_output --partial "from-nested"
}
