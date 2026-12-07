#!/usr/bin/env bats

setup() {
    load 'test_helper/common_setup'
    _common_setup

    # Set up a custom HK_STATE_DIR for isolated testing
    export HK_STATE_DIR="$BATS_TEST_TMPDIR/hk_state"
    mkdir -p "$HK_STATE_DIR/patches"
}

teardown() {
    _common_teardown
}

@test "patch backup created when stashing" {
    cat <<PKL > hk.pkl
amends "$PKL_PATH/Config.pkl"
import "$PKL_PATH/Builtins.pkl"
hooks {
    ["pre-commit"] {
        fix = true
        stash = "git"
        steps {
            ["trailing-whitespace"] = Builtins.trailing_whitespace
        }
    }
}
PKL
    git add hk.pkl
    git commit -m "init"

    # Create a file with staged and unstaged changes
    echo "staged content  " > file.txt
    git add file.txt
    echo "unstaged content  " > file.txt

    # Run pre-commit hook which should stash and create patch backup
    run hk run pre-commit
    assert_success

    # Verify patch file was created
    run bash -c "ls -1 $HK_STATE_DIR/patches/*.patch | wc -l | xargs"
    assert_success
    assert_output "1"

    # Verify patch file contains the unstaged changes
    run bash -c "cat $HK_STATE_DIR/patches/*.patch"
    assert_success
    assert_output --partial "unstaged content"

    # Verify patch filename format: {repo}-{timestamp}-{haiku}.patch
    # Haiku format is {word}-{2digits}, e.g., "forest-42"
    run bash -c "ls $HK_STATE_DIR/patches/*.patch"
    assert_success
    assert_output --regexp ".*-[0-9]{8}-[0-9]{6}-[a-z]+-[0-9]{2}\.patch"
}


@test "patch backup rotation respects configured limit" {
    # Override default (20) with test value (10) via environment variable
    export HK_STASH_BACKUP_COUNT=10

    cat <<PKL > hk.pkl
amends "$PKL_PATH/Config.pkl"
hooks {
    ["pre-commit"] {
        fix = true
        stash = "git"
        steps {
            ["test-step"] {
                check = "echo 'checking'"
            }
        }
    }
}
PKL
    git add hk.pkl
    git commit -m "init"

    # Create and commit initial file
    echo "initial" > file.txt
    git add file.txt
    git commit -m "add file"

    # Create 12 stashes to test rotation
    for i in {1..12}; do
        echo "content-$i" > file.txt
        git add file.txt
        echo "unstaged-$i" > file.txt
        hk run pre-commit > /dev/null 2>&1
        sleep 0.2  # Ensure different timestamps
    done

    # Verify exactly 10 patches remain (as configured)
    run bash -c "ls -1 $HK_STATE_DIR/patches/*.patch | wc -l | xargs"
    assert_success
    assert_output "10"

    # Get list of patch files sorted by time (newest first)
    run bash -c "ls -t $HK_STATE_DIR/patches/*.patch"
    assert_success

    # Verify we have patches (count non-empty lines)
    run bash -c "ls -t $HK_STATE_DIR/patches/*.patch | wc -l | xargs"
    assert_output "10"

    # Verify the most recent patch exists and contains recent content
    run bash -c "cat \$(ls -t $HK_STATE_DIR/patches/*.patch | head -1)"
    assert_success
    assert_output --partial "unstaged-12"
}

@test "patch backup is per-repository" {
    cat <<PKL > hk.pkl
amends "$PKL_PATH/Config.pkl"
hooks {
    ["pre-commit"] {
        fix = true
        stash = "git"
        steps {
            ["test-step"] {
                check = "echo 'checking'"
            }
        }
    }
}
PKL
    git add hk.pkl
    git commit -m "init"

    # Create a stash in this repo
    echo "staged" > file.txt
    git add file.txt
    echo "unstaged" > file.txt
    run hk run pre-commit
    assert_success

    # Get the current repo name from patch filename
    run bash -c "ls $HK_STATE_DIR/patches/*.patch | head -1 | xargs basename"
    assert_success
    local patch_name="$output"

    # Verify patch filename starts with repo directory name
    # The repo is in a temp dir created by bats, extract the basename
    local repo_name=$(basename "$PWD")
    assert_output --partial "$repo_name"
}

@test "patch backup works with libgit2" {
    export HK_LIBGIT2=1

    cat <<PKL > hk.pkl
amends "$PKL_PATH/Config.pkl"
import "$PKL_PATH/Builtins.pkl"
hooks {
    ["pre-commit"] {
        fix = true
        stash = "git"
        steps {
            ["trailing-whitespace"] = Builtins.trailing_whitespace
        }
    }
}
PKL
    git add hk.pkl
    git commit -m "init"

    # Create a file with staged and unstaged changes
    echo "staged content  " > file.txt
    git add file.txt
    echo "unstaged content  " > file.txt

    # Run pre-commit hook with libgit2
    run hk run pre-commit
    assert_success

    # Verify patch file was created
    run bash -c "ls -1 $HK_STATE_DIR/patches/*.patch 2>/dev/null | wc -l | xargs"
    assert_success
    assert_output "1"

    # Verify patch content
    run bash -c "cat $HK_STATE_DIR/patches/*.patch"
    assert_success
    assert_output --partial "unstaged content"
}

@test "patch backup with count=0 disables backup creation" {
    # Setting backup count to 0 should disable patch backup entirely
    export HK_STASH_BACKUP_COUNT=0

    cat <<PKL > hk.pkl
amends "$PKL_PATH/Config.pkl"
hooks {
    ["pre-commit"] {
        fix = true
        stash = "git"
        steps {
            ["test-step"] {
                check = "echo 'checking'"
            }
        }
    }
}
PKL
    git add hk.pkl
    git commit -m "init"

    # Create and commit initial file
    echo "initial" > file.txt
    git add file.txt
    git commit -m "add file"

    # Create 3 stashes
    for i in {1..3}; do
        echo "content-$i" > file.txt
        git add file.txt
        echo "unstaged-$i" > file.txt
        hk run pre-commit > /dev/null 2>&1
        sleep 0.2  # Ensure different timestamps
    done

    # Verify no patches were created when count=0
    run bash -c "ls -1 $HK_STATE_DIR/patches/*.patch 2>/dev/null | wc -l | xargs"
    assert_success
    assert_output "0"
}

@test "patch backup contains recoverable changes" {
    cat <<PKL > hk.pkl
amends "$PKL_PATH/Config.pkl"
hooks {
    ["pre-commit"] {
        fix = true
        stash = "git"
        steps {
            ["test-step"] {
                check = "echo 'checking'"
            }
        }
    }
}
PKL
    git add hk.pkl
    git commit -m "init"

    # Create and commit initial file
    echo "original content" > file.txt
    git add file.txt
    git commit -m "add file"

    # Stage a change
    echo "staged change" > file.txt
    git add file.txt

    # Make unstaged change (this will be in the patch)
    echo "my important unstaged changes" > file.txt

    # Run pre-commit hook
    run hk run pre-commit
    assert_success

    # Verify patch was created
    run bash -c "ls -1 $HK_STATE_DIR/patches/*.patch | wc -l | xargs"
    assert_output "1"

    # Verify patch contains the unstaged changes
    run bash -c "cat $HK_STATE_DIR/patches/*.patch"
    assert_success
    assert_output --partial "my important unstaged changes"

    # Verify patch is a valid unified diff format
    run bash -c "head -1 $HK_STATE_DIR/patches/*.patch"
    assert_output --partial "diff --git"
}

@test "patch rotation keeps another repository's patches in a shared state dir" {
    mkdir -p "$HK_STATE_DIR/patches"
    other="$HK_STATE_DIR/patches/$(basename "$PWD")-web-20200101-000000-old-01.patch"
    touch "$other"
    cat <<PKL > hk.pkl
amends "$PKL_PATH/Config.pkl"
import "$PKL_PATH/Builtins.pkl"
hooks {
    ["pre-commit"] {
        fix = true
        stash = "git"
        steps {
            ["trailing-whitespace"] = Builtins.trailing_whitespace
        }
    }
}
PKL
    git add hk.pkl
    git commit -m "init"
    export HK_STASH_BACKUP_COUNT=1
    for i in 1 2; do
        echo "staged$i  " > file.txt
        git add file.txt
        echo "unstaged$i  " > file.txt
        run hk run pre-commit
        assert_success
        git reset -q --hard
    done
    assert_file_exist "$other"
}

@test "patches default to the git common dir, shared by worktrees" {
    unset HK_STATE_DIR
    cat <<PKL > hk.pkl
amends "$PKL_PATH/Config.pkl"
import "$PKL_PATH/Builtins.pkl"
hooks {
    ["pre-commit"] {
        fix = true
        stash = "git"
        steps {
            ["trailing-whitespace"] = Builtins.trailing_whitespace
        }
    }
}
PKL
    git add hk.pkl
    git commit -m "init"
    git worktree add -q "$BATS_TEST_TMPDIR/wt" -b wt
    for dir in "$PWD" "$BATS_TEST_TMPDIR/wt"; do
        (
            cd "$dir"
            echo "staged  " > file.txt
            git add file.txt
            echo "unstaged  " > file.txt
            hk run pre-commit
            git reset -q --hard
        )
    done
    run bash -c "ls -1 .git/hk/patches/*.patch | wc -l | xargs"
    assert_output "2"
}

@test "patch backup keeps a text file that is not valid UTF-8" {
    cat <<PKL > hk.pkl
amends "$PKL_PATH/Config.pkl"
hooks {
    ["pre-commit"] {
        fix = true
        stash = "git"
        steps {
            ["noop"] { check = "true" }
        }
    }
}
PKL
    echo one > a.txt
    git add hk.pkl a.txt
    git commit -m "init"

    # No NUL byte, so git diffs it as text, but its second line is not valid
    # UTF-8, and it is larger than a pipe buffer
    { printf '%%PDF-1.4\n%%\323\353\351\341\n'; yes 'some line of text' | head -n 6000; } > print.pdf
    echo two > a.txt
    git add a.txt

    run hk run pre-commit
    assert_success

    run bash -c "ls -1 $HK_STATE_DIR/patches/*.patch | wc -l | xargs"
    assert_output "1"
    patch=$(ls $HK_STATE_DIR/patches/*.patch)
    # The whole file made it into the patch, invalid bytes included. The
    # patch is not valid UTF-8, which BSD grep rejects unless the locale is C.
    run env LC_ALL=C grep -c '^+some line of text$' "$patch"
    assert_output "6000"
    run bash -c "LC_ALL=C grep -c \$'\\323\\353\\351\\341' '$patch'"
    assert_output "1"

    # The patch recreates the file exactly
    cp print.pdf "$BATS_TEST_TMPDIR/print.pdf"
    rm print.pdf
    git apply --include=print.pdf "$patch"
    cmp print.pdf "$BATS_TEST_TMPDIR/print.pdf"
}
