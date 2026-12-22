#!/usr/bin/env bats

# hk runs repositories that use the SHA-256 object format with git instead of
# libgit2, which does not apply every conditional include git does.

setup() {
  load 'test_helper/common_setup'
  _common_setup
  rm -rf .git
  git init -q --object-format=sha256
  cat <<PKL > hk.pkl
amends "$PKL_PATH/Config.pkl"
hooks {
  ["check"] {
    steps {
      ["lint"] {
        glob = "*.txt"
        check = "! grep -q broken {{files}}"
      }
    }
  }
  ["pre-commit"] {
    fix = true
    stash = "git"
    steps {
      ["fix"] {
        glob = "*.txt"
        fix = "echo fixed > {{files}}"
      }
    }
  }
}
PKL
  git add hk.pkl
  git commit -qm "init hk"
}

teardown() {
  _common_teardown
}

@test "check runs in a SHA-256 repository" {
  run git rev-parse --show-object-format
  assert_output sha256
  printf 'ok\n' > a.txt
  run hk check --all
  assert_success
  printf 'broken\n' > a.txt
  run hk check --all
  assert_failure
}

@test "git commit stages fixes and keeps unstaged changes in a SHA-256 repository" {
  printf 'broken\n' > a.txt
  git add a.txt
  printf 'unstaged\n' > b.txt
  hk install

  run bash -c 'git -c commit.gpgsign=false commit -m "add a.txt"'
  assert_success
  run git show HEAD:a.txt
  assert_output 'fixed'
  run git status --porcelain -- b.txt
  assert_output '?? b.txt'
}

@test "hk keeps its state and reads settings from the config of a SHA-256 repository" {
  git config hk.exclude a.txt
  printf 'broken\n' > a.txt
  run hk check --all
  assert_success
  assert [ -f .git/hk/hk.log ]
}

@test "hk reads settings from conditional includes in a SHA-256 repository" {
  printf '[hk]\n\texclude = a.txt\n' > "$BATS_TEST_TMPDIR/hk.gitconfig"
  git config "includeIf.gitdir:$PWD/.git.path" "$BATS_TEST_TMPDIR/hk.gitconfig"
  printf 'broken\n' > a.txt
  run hk check --all
  assert_success
}

# git matches the path as written and with symlinks resolved, libgit2 only the
# resolved one. On macOS every temporary directory is behind a symlink.
@test "hk reads settings from a conditional include through a symlink in a SHA-256 repository" {
  ln -s "$PWD" "$BATS_TEST_TMPDIR/link"
  cd "$BATS_TEST_TMPDIR/link"
  printf '[hk]\n\texclude = a.txt\n' > "$BATS_TEST_TMPDIR/hk.gitconfig"
  git config "includeIf.gitdir:$PWD/.git.path" "$BATS_TEST_TMPDIR/hk.gitconfig"
  printf 'broken\n' > a.txt
  run hk check --all
  assert_success
}

@test "hk keeps its state out of a SHA-256 repository shared through a symlinked include" {
  ln -s "$PWD" "$BATS_TEST_TMPDIR/link"
  cd "$BATS_TEST_TMPDIR/link"
  printf '[core]\n\tsharedRepository = group\n' > "$BATS_TEST_TMPDIR/shared.gitconfig"
  git config "includeIf.gitdir:$PWD/.git.path" "$BATS_TEST_TMPDIR/shared.gitconfig"
  run hk check --all
  assert_success
  assert [ ! -e .git/hk ]
}

@test "hk ignores config.worktree when worktreeConfig is off in a SHA-256 repository" {
  printf '[hk]\n\texclude = a.txt\n' > .git/config.worktree
  printf 'broken\n' > a.txt
  run hk check --all
  assert_failure
  git config extensions.worktreeConfig true
  run hk check --all
  assert_success
}
