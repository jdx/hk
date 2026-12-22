#!/usr/bin/env bats

# hk's libgit2 code assumes SHA-1 object ids, so in a repository that uses the
# SHA-256 object format it runs with git instead.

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
  HK_LIBGIT2=1 HK_LOG=debug run hk check --all
  assert_success
  assert_output --partial 'SHA-256 repository, falling back to shell git'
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

@test "hk ignores config.worktree when worktreeConfig is off in a SHA-256 repository" {
  printf '[hk]\n\texclude = a.txt\n' > .git/config.worktree
  printf 'broken\n' > a.txt
  run hk check --all
  assert_failure
  git config extensions.worktreeConfig true
  run hk check --all
  assert_success
}
