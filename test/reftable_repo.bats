#!/usr/bin/env bats

# libgit2 cannot open a repository that uses the reftable ref format, so hk
# runs with git instead.

setup() {
  load 'test_helper/common_setup'
  _common_setup
  rm -rf .git
  git init -q --ref-format=reftable 2>/dev/null || skip "git has no reftable support"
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

check_passes_and_fails() {
  run git rev-parse --show-ref-format
  assert_output reftable
  printf 'ok\n' > a.txt
  run hk check --all
  assert_success
  printf 'broken\n' > a.txt
  run hk check --all
  assert_failure
  assert_output --partial "grep -q broken"
}

@test "check runs in a reftable repository" {
  check_passes_and_fails
}

@test "check runs in a linked worktree of a reftable repository" {
  git worktree add -q "$BATS_TEST_TMPDIR/linked"
  cp hk.pkl "$BATS_TEST_TMPDIR/linked/"
  cd "$BATS_TEST_TMPDIR/linked"
  check_passes_and_fails
}

@test "git commit stages fixes and keeps unstaged changes in a reftable repository" {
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
  assert_equal "$(cat b.txt)" unstaged
  assert_equal "$(hk_stash_list)" ""
}

@test "hk keeps its state and reads settings from the config of a reftable repository" {
  git config hk.exclude a.txt
  printf 'broken\n' > a.txt
  run hk check --all
  assert_success
  assert [ -f .git/hk/hk.log ]
}
