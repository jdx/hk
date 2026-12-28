#!/usr/bin/env bats

setup() {
    load 'test_helper/common_setup'
    _common_setup
    export HK_CACHE=1
    export HK_CACHE_DIR="$TEST_TEMP_DIR/hk-cache"
}
teardown() {
    _common_teardown
}

# A `check` step that appends a line to runs.log each time it actually runs.
write_config() {
    cat <<EOF > hk.pkl
amends "$PKL_PATH/Config.pkl"

hooks {
    ["check"] {
        steps {
            ["lint"] {
                glob = "*.txt"
                check = "echo run >> runs.log; ! grep -q bad {{files}}"
                // EXTRA
            }
        }
    }
}
EOF
    # Substitute the step's extra settings (kept out of the heredoc so it stays valid Pkl).
    EXTRA="$1" perl -0pi -e 's{// EXTRA}{$ENV{EXTRA}}' hk.pkl
}

runs() { wc -l < runs.log | tr -d ' '; }

@test "cache = true skips a check that already passed on the same contents" {
    write_config "cache = true"
    echo ok > a.txt
    git add hk.pkl a.txt
    hk check --all
    assert_equal "$(runs)" 1
    run hk check --all
    assert_success
    assert_equal "$(runs)" 1
}

@test "changed contents run the check again, a touched file does not" {
    write_config "cache = true"
    echo ok > a.txt
    git add hk.pkl a.txt
    hk check --all
    touch a.txt
    hk check --all
    assert_equal "$(runs)" 1
    echo changed > a.txt
    hk check --all
    assert_equal "$(runs)" 2
}

@test "a failed check is not cached" {
    write_config "cache = true"
    echo bad > a.txt
    git add hk.pkl a.txt
    run hk check --all
    assert_failure
    run hk check --all
    assert_failure
    assert_equal "$(runs)" 2
}

@test "a step without cache = true always runs" {
    write_config ""
    echo ok > a.txt
    git add hk.pkl a.txt
    hk check --all
    hk check --all
    assert_equal "$(runs)" 2
}

@test "HK_CACHE=0 turns the result cache off" {
    write_config "cache = true"
    echo ok > a.txt
    git add hk.pkl a.txt
    HK_CACHE=0 hk check --all
    HK_CACHE=0 hk check --all
    assert_equal "$(runs)" 2
}

@test "pre-commit skips a check that hk check passed on the same files" {
    cat <<EOF > hk.pkl
amends "$PKL_PATH/Config.pkl"

local lint = new Step {
    glob = "*.txt"
    check = "echo run >> runs.log"
    cache = true
}

hooks {
    ["check"] { steps { ["lint"] = lint } }
    ["pre-commit"] { steps { ["lint"] = lint } }
}
EOF
    echo ok > a.txt
    git add hk.pkl a.txt
    hk check --all
    assert_equal "$(runs)" 1
    hk run pre-commit --all
    assert_equal "$(runs)" 1
}

@test "cache_inputs keys on the declared files, whatever the hook selected" {
    # The command does not take {{files}}, so it is the same whatever was selected.
    write_config 'cache = true
                cache_inputs = List("*.txt")'
    perl -pi -e 's/ \{\{files\}\}/ *.txt/' hk.pkl
    echo ok > a.txt
    echo ok > b.txt
    git add hk.pkl a.txt b.txt
    hk check a.txt
    assert_equal "$(runs)" 1
    hk check b.txt
    assert_equal "$(runs)" 1
    echo changed > b.txt
    hk check a.txt
    assert_equal "$(runs)" 2
}

@test "fix always runs even when cache = true" {
    cat <<EOF > hk.pkl
amends "$PKL_PATH/Config.pkl"

hooks {
    ["fix"] {
        steps {
            ["fmt"] {
                glob = "*.txt"
                fix = "echo fix >> fix.log"
                cache = true
            }
        }
    }
}
EOF
    echo ok > a.txt
    git add hk.pkl a.txt
    hk fix --all
    hk fix --all
    assert_equal "$(wc -l < fix.log | tr -d ' ')" 2
}

@test "cache_inputs that match no files never cache" {
    write_config 'cache = true
                cache_inputs = List("*.nomatch")'
    echo ok > a.txt
    git add hk.pkl a.txt
    hk check --all
    hk check --all
    assert_equal "$(runs)" 2
}

@test "a step env that blanks the ref range shares a pass with a run without one" {
    write_config 'cache = true
                cache_inputs = List("*.txt")
                env {
                    ["HK_FROM_REF"] = ""
                    ["HK_TO_REF"] = ""
                }'
    echo ok > a.txt
    git add hk.pkl a.txt
    git commit -m base
    echo changed > a.txt
    git commit -am change
    hk check --all
    assert_equal "$(runs)" 1
    run hk check --from-ref HEAD~1
    assert_success
    assert_equal "$(runs)" 1
}

# Two commits, so that `--from-ref HEAD~1` selects a.txt like `--all` does.
commit_change() {
    echo ok > a.txt
    git add hk.pkl a.txt
    git commit -m base
    echo changed > a.txt
    git commit -am change
}

@test "a ref range the step does not override stays in the key" {
    write_config 'cache = true
                cache_inputs = List("*.txt")'
    commit_change
    hk check --all
    hk check --from-ref HEAD~1
    assert_equal "$(runs)" 2
}

@test "stdin that uses the ref range is keyed on it despite a blanked env" {
    write_config 'cache = true
                cache_inputs = List("*.txt")
                stdin = "{{from_ref}}"
                env {
                    ["HK_FROM_REF"] = ""
                    ["HK_TO_REF"] = ""
                }'
    commit_change
    hk check --all
    hk check --from-ref HEAD~1
    assert_equal "$(runs)" 2
}

@test "a command that uses the ref range is keyed on it despite a blanked env" {
    write_config 'cache = true
                cache_inputs = List("*.txt")
                env {
                    ["HK_FROM_REF"] = ""
                    ["HK_TO_REF"] = ""
                }'
    sed -i.bak 's/{{files}}"/{{files}} # {{from_ref}}"/' hk.pkl
    grep -q '# {{from_ref}}' hk.pkl
    commit_change
    hk check --all
    hk check --from-ref HEAD~1
    assert_equal "$(runs)" 2
}

# Commits hk.pkl and a.txt, then adds a linked worktree at $WORKTREE. The step
# logs where it ran, outside both worktrees so the log is never an input.
setup_worktree() {
    export RUNS="$TEST_TEMP_DIR/runs.log"
    WORKTREE="$TEST_TEMP_DIR/linked"
    mkdir -p pkg
    cat <<PKL > hk.pkl
amends "$PKL_PATH/Config.pkl"

hooks {
    ["check"] {
        steps {
            ["lint"] {
                glob = "**/*.txt"
                dir = "pkg"
                check = "pwd -P >> \$RUNS"
                cache = true
                // EXTRA
            }
        }
    }
}
PKL
    EXTRA="$1" perl -0pi -e 's{// EXTRA}{$ENV{EXTRA}}' hk.pkl
    echo ok > pkg/a.txt
    git add hk.pkl pkg
    git commit -m init
    git worktree add "$WORKTREE" -b linked
}

@test "cache_scope = repository shares a pass between linked worktrees" {
    setup_worktree 'cache_scope = "repository"'
    hk check --all
    cd "$WORKTREE"
    hk check --all
    assert_equal "$(wc -l < "$RUNS" | tr -d ' ')" 1

    # Different contents run the check, in the worktree itself.
    echo changed > pkg/a.txt
    hk check --all
    assert_equal "$(wc -l < "$RUNS" | tr -d ' ')" 2
    assert_equal "$(tail -1 "$RUNS")" "$(cd pkg && pwd -P)"
}

@test "cache_scope = repository shares a pass keyed on cache_inputs" {
    setup_worktree 'cache_scope = "repository"
                cache_inputs = List("pkg/*.txt")'
    cd "$WORKTREE"
    hk check --all
    cd -
    hk check --all
    assert_equal "$(wc -l < "$RUNS" | tr -d ' ')" 1
}

# hk finds the directories of a SHA-256 repository with the git CLI, whatever
# HK_LIBGIT2 says.
@test "cache_scope = repository shares a pass in a SHA-256 repository" {
    git init -q --object-format=sha256 "$TEST_TEMP_DIR/sha256"
    cd "$TEST_TEMP_DIR/sha256"
    setup_worktree 'cache_scope = "repository"'
    hk check --all
    cd "$WORKTREE"
    hk check --all
    assert_equal "$(wc -l < "$RUNS" | tr -d ' ')" 1
}

@test "linked worktrees do not share a pass by default" {
    setup_worktree ""
    hk check --all
    cd "$WORKTREE"
    hk check --all
    assert_equal "$(wc -l < "$RUNS" | tr -d ' ')" 2
}

@test "cache_scope = repository does not share a pass with a separate clone" {
    setup_worktree 'cache_scope = "repository"'
    hk check --all
    git clone . "$TEST_TEMP_DIR/clone"
    cd "$TEST_TEMP_DIR/clone"
    hk check --all
    assert_equal "$(wc -l < "$RUNS" | tr -d ' ')" 2
}

@test "a check that runs with no files selected is not cached" {
    write_config "cache = true"
    perl -pi -e 's/^\s*glob = .*\n//; s/; ! grep -q bad \{\{files\}\}//' hk.pkl
    echo runs.log > .gitignore
    git add hk.pkl .gitignore
    git commit -m init
    hk check
    hk check
    assert_equal "$(runs)" 2
}
