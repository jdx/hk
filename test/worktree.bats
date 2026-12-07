#!/usr/bin/env bats

setup() {
    load 'test_helper/common_setup'
    _common_setup

    # _common_setup already created a git repo at $TEST_TEMP_DIR/src/proj
    # Create initial commit so we can add worktrees
    echo "init" > file.txt
    git add file.txt
    git commit -m "initial commit"

    # Create a worktree
    WORKTREE_DIR="$TEST_TEMP_DIR/worktree"
    git worktree add "$WORKTREE_DIR" -b test-branch
    WORKTREE_DIR="$(cd "$WORKTREE_DIR" && pwd -P)"
}

teardown() {
    _common_teardown
}

@test "hk install works in a git worktree" {
    cd "$WORKTREE_DIR"

    cat <<EOF > hk.pkl
amends "$PKL_PATH/Config.pkl"
import "$PKL_PATH/Builtins.pkl"
hooks { ["pre-commit"] { steps { ["prettier"] = Builtins.prettier } } }
EOF

    run hk install --legacy
    assert_success
    assert_output --partial "Installed hk hook: "
    assert_output --partial "pre-commit"
}

@test "hk uninstall works in a git worktree" {
    cd "$WORKTREE_DIR"

    cat <<EOF > hk.pkl
amends "$PKL_PATH/Config.pkl"
import "$PKL_PATH/Builtins.pkl"
hooks { ["pre-commit"] { steps { ["prettier"] = Builtins.prettier } } }
EOF

    hk install --legacy
    run hk uninstall
    assert_success
    assert_output --partial "removed hook: "
}

@test "hk check works in a git worktree" {
    cd "$WORKTREE_DIR"

    cat <<EOF > hk.pkl
amends "$PKL_PATH/Config.pkl"
hooks { ["check"] { steps { ["echo"] { check = "echo ok" } } } }
EOF

    run hk check --all
    assert_success
}

@test "hk fix works in a git worktree" {
    cd "$WORKTREE_DIR"

    cat <<EOF > hk.pkl
amends "$PKL_PATH/Config.pkl"
hooks { ["fix"] { steps { ["echo"] { check = "echo ok" } } } }
EOF

    run hk fix --all
    assert_success
}

@test "pre-commit hook fires in a git worktree" {
    cd "$WORKTREE_DIR"

    cat <<EOF > hk.pkl
amends "$PKL_PATH/Config.pkl"
hooks {
    ["pre-commit"] {
        steps {
            ["linter"] { check = "echo linter-ran" }
        }
    }
}
EOF
    git add hk.pkl
    git commit -m "add hk config"

    hk install

    echo "new content" > newfile.txt
    git add newfile.txt
    run git commit -m "test commit"
    assert_success
    assert_output --partial "linter-ran"
}

@test "scoped pre-commit step keeps the linked worktree root" {
    cd "$WORKTREE_DIR"
    mkdir -p src
    echo "original" > src/tracked.txt
    NORMAL_INDEX="$(git rev-parse --git-path index)"

    cat <<EOF > hk.pkl
amends "$PKL_PATH/Config.pkl"
hooks {
    ["pre-commit"] {
        steps {
            ["git-root"] {
                dir = "src"
                check = "test \"\$(git rev-parse --show-toplevel)\" = \"$WORKTREE_DIR\" && test \"\$GIT_WORK_TREE\" = \"$WORKTREE_DIR\" && test -n \"\$GIT_INDEX_FILE\" && test \"\$GIT_INDEX_FILE\" != \"$NORMAL_INDEX\" && ! git diff --cached --quiet -- tracked.txt"
            }
        }
    }
}
EOF
    git add hk.pkl src/tracked.txt
    git commit -m "add hk config"
    hk install

    echo "modified" > src/tracked.txt
    GIT_DIR=.git run git commit -am "test scoped git command"
    assert_success
}

@test "unscoped hook step does not get GIT_WORK_TREE, so git init elsewhere leaves core.worktree unset" {
    cd "$WORKTREE_DIR"
    mkdir -p "$TEST_TEMP_DIR/scratch"

    cat <<EOF > hk.pkl
amends "$PKL_PATH/Config.pkl"
hooks {
    ["pre-commit"] {
        steps {
            ["scratch-init"] {
                check = "test -z \"\$GIT_WORK_TREE\" && git -C \"$TEST_TEMP_DIR/scratch\" init -q"
            }
        }
    }
}
EOF
    git add hk.pkl
    git commit -m "add hk config"
    hk install

    echo "modified" > file.txt
    run git commit -am "trigger hook"
    assert_success
    run git -C "$TEST_TEMP_DIR/src/proj" config --get core.worktree
    assert_failure
}

@test "clean_git_env keeps git init and git config in a step out of the shared config" {
    cd "$WORKTREE_DIR"
    mkdir -p sub
    echo "tracked" > sub/tracked.txt

    # Builds a scratch repository the way a test fixture would.
    cat <<'EOF' > "$TEST_TEMP_DIR/scratch.sh"
set -e
test -z "$GIT_DIR$GIT_WORK_TREE$GIT_INDEX_FILE$GIT_CONFIG_COUNT$GIT_CONFIG_KEY_0"
test "$KEPT" = yes
mkdir -p "$1"
cd "$1"
git init -q
git config user.name fixture
EOF

    cat <<EOF > hk.pkl
amends "$PKL_PATH/Config.pkl"
hooks {
    ["pre-commit"] {
        steps {
            ["root"] {
                clean_git_env = true
                env { ["KEPT"] = "yes" }
                check = "sh '$TEST_TEMP_DIR/scratch.sh' '$TEST_TEMP_DIR/scratch-root'"
            }
            ["scoped"] {
                clean_git_env = true
                dir = "sub"
                env { ["KEPT"] = "yes" }
                check = "sh '$TEST_TEMP_DIR/scratch.sh' '$TEST_TEMP_DIR/scratch-scoped'"
            }
        }
    }
}
EOF
    git add hk.pkl sub
    git commit -m "add hk config"
    hk install

    echo "modified" > sub/tracked.txt
    GIT_CONFIG_COUNT=1 GIT_CONFIG_KEY_0=core.abbrev GIT_CONFIG_VALUE_0=12 \
        run git commit -am "trigger hook"
    assert_success

    assert_dir_exists "$TEST_TEMP_DIR/scratch-root/.git"
    assert_dir_exists "$TEST_TEMP_DIR/scratch-scoped/.git"
    run git -C "$TEST_TEMP_DIR/src/proj" config user.name
    refute_output "fixture"
    run git -C "$TEST_TEMP_DIR/src/proj" config --bool core.bare
    assert_output "false"
}

@test "hk test honors clean_git_env" {
    cat <<EOF > hk.pkl
amends "$PKL_PATH/Config.pkl"
hooks {
    ["check"] {
        steps {
            ["clean"] {
                clean_git_env = true
                check = "test -z \"\$GIT_DIR\""
                tests { ["no GIT_DIR"] { run = "check" } }
            }
        }
    }
}
EOF
    GIT_DIR="$PWD/.git" run hk test --step clean
    assert_success
}

@test "hk run pre-commit works in a git worktree" {
    cd "$WORKTREE_DIR"

    cat <<EOF > hk.pkl
amends "$PKL_PATH/Config.pkl"
hooks {
    ["pre-commit"] {
        steps {
            ["linter"] { check = "echo linter-ran" }
        }
    }
}
EOF
    echo "staged" > staged.txt
    git add hk.pkl staged.txt

    run hk run pre-commit
    assert_success
    assert_output --partial "linter-ran"
}
