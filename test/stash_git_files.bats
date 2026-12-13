#!/usr/bin/env bats

# `stash = "git-files"` stashes only the unstaged changes of the hook's files,
# so other work in a shared checkout stays in place while the hook runs.

setup() {
    load 'test_helper/common_setup'
    _common_setup
}

teardown() {
    [ -z "${SLEEP_MARK:-}" ] || pkill -f "sleep $SLEEP_MARK\$" 2>/dev/null || true
    _common_teardown
}

# The step records what the worktree looks like while it runs.
write_config() {
    local fix="${1:-cat mine.txt other.txt untracked.txt > seen.log}"
    cat <<PKL > hk.pkl
amends "$PKL_PATH/Config.pkl"
hooks {
  ["pre-commit"] {
    fix = true
    stash = "git-files"
    steps {
      ["record"] {
        glob = "**/*.txt"
        stage = "**/*"
        fix = "$fix"
      }
    }
  }
}
PKL
}

# mine.txt is partially staged; other.txt, gone.txt and untracked.txt belong to
# someone else.
prepare_repo() {
    printf 'base\n' > mine.txt
    printf 'base\n' > other.txt
    printf 'base\n' > gone.txt
    printf 'seen.log\nstarted\n' > .gitignore
    git add .gitignore hk.pkl mine.txt other.txt gone.txt
    git commit -m "init"
    printf 'staged\n' > mine.txt
    git add mine.txt
    printf 'staged\nunstaged\n' > mine.txt
    printf 'other wip\n' > other.txt
    rm gone.txt
    printf 'new wip\n' > untracked.txt
    hk install
}

assert_worktree_restored() {
    assert_equal "$(cat mine.txt)" "$(printf 'staged\nunstaged')"
    assert_equal "$(cat other.txt)" "other wip"
    assert_equal "$(cat untracked.txt)" "new wip"
    assert_file_not_exists gone.txt
    assert_equal "$(git for-each-ref refs/hk/stash)" ""
}

@test "git-files stashes only the unstaged changes of the hook's files" {
    write_config
    prepare_repo

    run git commit -m "change mine"
    assert_success

    assert_equal "$(cat seen.log)" "$(printf 'staged\nother wip\nnew wip')"
    assert_equal "$(git show --name-status --format= HEAD)" "$(printf 'M\tmine.txt')"
    assert_worktree_restored
}

@test "git-files can be chosen with HK_STASH" {
    write_config
    sed -i.bak 's/stash = "git-files"/stash = "git"/' hk.pkl
    rm hk.pkl.bak
    prepare_repo

    HK_STASH=git-files run git commit -m "change mine"
    assert_success

    assert_equal "$(cat seen.log)" "$(printf 'staged\nother wip\nnew wip')"
    assert_worktree_restored
}

@test "git-files leaves another file's intent-to-add entry alone" {
    write_config "cat mine.txt intent.txt > seen.log"
    prepare_repo
    printf 'intent wip\n' > intent.txt
    git add -N intent.txt

    run git commit -m "change mine"
    assert_success

    assert_equal "$(cat seen.log)" "$(printf 'staged\nintent wip')"
    run git status --porcelain intent.txt
    assert_output " A intent.txt"
}

@test "git-files brings back a staged file deleted from the worktree" {
    write_config "cat added.txt > seen.log"
    prepare_repo
    printf 'added\n' > added.txt
    git add added.txt
    rm added.txt

    run git commit -m "add"
    assert_success

    assert_equal "$(git show HEAD:added.txt)" "added"
    assert_file_not_exists added.txt
    assert_worktree_restored
}

@test "git-files restores after a killed run while other changes remain" {
    SLEEP_MARK="30.$$$RANDOM$RANDOM"
    write_config "touch started; sleep $SLEEP_MARK"
    prepare_repo

    hk run pre-commit >hk.out 2>&1 3>&- &
    pid=$!
    for _ in $(seq 100); do
        [ -f started ] && break
        sleep 0.1
    done
    assert_file_exists started
    assert_equal "$(cat mine.txt)" "staged"
    kill -9 "$pid"
    wait "$pid" || true
    pkill -f "sleep $SLEEP_MARK\$" || true
    rm hk.out

    sed -i.bak "s/touch started; sleep $SLEEP_MARK/true/" hk.pkl
    rm hk.pkl.bak
    git add hk.pkl
    run hk run pre-commit
    assert_success
    assert_output --partial "restored the stashed changes"
    assert_worktree_restored
}

@test "git-files does not stash when only other files have changes" {
    write_config
    prepare_repo
    printf 'staged\n' > mine.txt

    run git commit -m "change mine"
    assert_success
    refute_output --partial "git stash"

    assert_equal "$(git show --name-status --format= HEAD)" "$(printf 'M\tmine.txt')"
    assert_equal "$(cat other.txt)" "other wip"
    assert_equal "$(cat untracked.txt)" "new wip"
    assert_file_not_exists gone.txt
}

@test "git-files does not stage a deleted file that is recreated during the hook" {
    write_config "echo recreated > gone.txt"
    prepare_repo

    run git commit -m "change mine"
    assert_success

    assert_equal "$(git show --name-status --format= HEAD)" "$(printf 'M\tmine.txt')"
}

@test "git-files sets aside unstaged changes of a committed non-UTF-8 file" {
    [ "$(uname)" = Linux ] || skip "needs a filesystem that accepts non-UTF-8 names"
    write_config 'cat bad* > seen.log'
    prepare_repo
    name="$(printf 'bad\377.txt')"
    printf 'staged\n' >"$name"
    git add "$name"
    printf 'staged\nunstaged\n' >"$name"

    run git commit -m "add"
    assert_success

    assert_equal "$(cat seen.log)" "staged"
    assert_equal "$(cat "$name")" "$(printf 'staged\nunstaged')"
    assert_equal "$(cat other.txt)" "other wip"
}

@test "git-files can be chosen with git config hk.stash" {
    write_config
    sed -i.bak 's/stash = "git-files"/stash = "git"/' hk.pkl
    rm hk.pkl.bak
    prepare_repo
    git config hk.stash git-files

    run git commit -m "change mine"
    assert_success

    assert_equal "$(cat seen.log)" "$(printf 'staged\nother wip\nnew wip')"
    assert_worktree_restored
}

@test "HK_STASH takes precedence over git config hk.stash" {
    write_config "ls > seen.log"
    prepare_repo
    git config hk.stash git-files

    HK_STASH=git run git commit -m "change mine"
    assert_success

    run cat seen.log
    refute_output --partial "untracked.txt"
}

@test "an unknown git config hk.stash value is an error" {
    write_config
    prepare_repo
    git config hk.stash bogus

    run hk run pre-commit
    assert_failure
    assert_output --partial 'invalid hk.stash value "bogus"'
}

@test "git-files restores a non-UTF-8 file after a killed run while other changes remain" {
    [ "$(uname)" = Linux ] || skip "needs a filesystem that accepts non-UTF-8 names"
    SLEEP_MARK="30.$$$RANDOM$RANDOM"
    write_config "touch started; sleep $SLEEP_MARK"
    prepare_repo
    name="$(printf 'bad\377.txt')"
    printf 'staged\n' >"$name"
    git add "$name"
    printf 'staged\nunstaged\n' >"$name"

    hk run pre-commit >hk.out 2>&1 3>&- &
    pid=$!
    for _ in $(seq 100); do
        [ -f started ] && break
        sleep 0.1
    done
    assert_file_exists started
    assert_equal "$(cat "$name")" "staged"
    kill -9 "$pid"
    wait "$pid" || true
    pkill -f "sleep $SLEEP_MARK\$" || true
    rm hk.out

    sed -i.bak "s/touch started; sleep $SLEEP_MARK/true/" hk.pkl
    rm hk.pkl.bak
    git add hk.pkl
    run hk run pre-commit
    assert_success
    assert_output --partial "restored the stashed changes"
    assert_equal "$(cat "$name")" "$(printf 'staged\nunstaged')"
    assert_worktree_restored
}

@test "git-files leaves a non-UTF-8 intent-to-add replacement alone" {
    [ "$(uname)" = Linux ] || skip "needs a filesystem that accepts non-UTF-8 names"
    write_config
    prepare_repo
    name="$(printf 'bad\377.dat')"
    printf 'committed\n' >"$name"
    git add "$name"
    git commit -qm "add" --no-verify -- "$name"
    git rm -q --cached "$name"
    printf 'replacement\n' >"$name"
    git add -N "$name"

    run git commit -m "change mine"
    assert_success

    assert_equal "$(cat "$name")" "replacement"
    assert_equal "$(git for-each-ref refs/hk/stash)" ""
}

@test "git-files reads the status after another run restores its stash" {
    command -v flock >/dev/null || skip "needs flock to stand in for another hk"
    write_config
    prepare_repo
    # Another run holds the stash lock and has mine.txt reduced to its staged
    # contents
    printf 'staged\n' > mine.txt
    lock="$(git rev-parse --absolute-git-dir)/hk-stash.lock"
    exec 9>>"$lock"
    flock 9

    hk run pre-commit >hk.out 2>&1 3>&- 9>&- &
    pid=$!
    for _ in $(seq 100); do
        grep -q "waiting for another hk" hk.out && break
        sleep 0.1
    done
    run cat hk.out
    assert_output --partial "waiting for another hk"

    printf 'staged\nunstaged\n' > mine.txt
    exec 9>&-
    wait "$pid"
    rm hk.out

    assert_equal "$(cat seen.log)" "$(printf 'staged\nother wip\nnew wip')"
    assert_worktree_restored
}

@test "git-files run nested in a step does not wait for its parent's stash lock" {
    cat <<PKL > hk.pkl
amends "$PKL_PATH/Config.pkl"
hooks {
  ["pre-commit"] {
    stash = "git-files"
    steps {
      ["nested"] {
        glob = "mine.txt"
        check = "hk check --stash git-files mine.txt"
      }
    }
  }
  ["check"] {
    steps {
      ["inner"] {
        glob = "mine.txt"
        check = "cat mine.txt > seen.log"
      }
    }
  }
}
PKL
    prepare_repo

    HK_STASH_LOCK_TIMEOUT=3 run git commit -m "change mine"
    assert_success

    assert_equal "$(cat seen.log)" "staged"
    assert_worktree_restored
}

@test "git-files fix run nested in a step does not stage others' changes" {
    cat <<PKL > hk.pkl
amends "$PKL_PATH/Config.pkl"
hooks {
  ["pre-commit"] {
    stash = "git-files"
    steps {
      ["nested"] {
        glob = "mine.txt"
        check = "hk fix --stash git-files --stage other.txt other.txt"
      }
    }
  }
  ["fix"] {
    fix = true
    steps {
      ["inner"] {
        glob = "other.txt"
        fix = "echo fixed >> other.txt"
      }
    }
  }
}
PKL
    prepare_repo

    run git commit -m "change mine"
    assert_success

    assert_equal "$(git show --name-status --format= HEAD)" "$(printf 'M\tmine.txt')"
    assert_equal "$(git diff --cached --name-only)" ""
}

@test "a stale parent marker does not skip another run's stash lock" {
    command -v flock >/dev/null || skip "needs flock to stand in for another hk"
    write_config
    prepare_repo
    lock="$(git rev-parse --absolute-git-dir)/hk-stash.lock"
    exec 9>>"$lock"
    flock 9

    # Left over in a process that outlived the run that set it
    : >"$lock.holder-1-2"
    HK_STASH_LOCK_HELD="$lock.holder-1-2" HK_STASH_LOCK_TIMEOUT=1 run hk run pre-commit 9>&-
    exec 9>&-

    assert_failure
    assert_output --partial "waiting for another hk process"
}

@test "a git-mode run nested in a git-files step does not wait either" {
    cat <<PKL > hk.pkl
amends "$PKL_PATH/Config.pkl"
hooks {
  ["pre-commit"] {
    stash = "git-files"
    steps {
      ["nested"] {
        glob = "mine.txt"
        check = "hk check --stash git mine.txt"
      }
    }
  }
  ["check"] {
    steps {
      ["inner"] {
        glob = "mine.txt"
        check = "cat mine.txt other.txt > seen.log"
      }
    }
  }
}
PKL
    prepare_repo

    HK_STASH_LOCK_TIMEOUT=3 run git commit -m "change mine"
    assert_success

    assert_equal "$(cat seen.log)" "$(printf 'staged\nother wip')"
    assert_worktree_restored
    run bash -c "ls $(git rev-parse --git-dir)/hk-stash.lock.holder-* 2>/dev/null"
    assert_output ""
}
