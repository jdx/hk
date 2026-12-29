#!/usr/bin/env bats

# Regression test for https://github.com/jdx/hk/issues/2164
# Lines that both a step and the unstaged changes added must be in the worktree
# once after the stash is restored.

setup() {
    load 'test_helper/common_setup'
    _common_setup
}

teardown() {
    _common_teardown
}

# Commits $2, stages $3 as the generator's input, leaves $4 unstaged in the
# generated file, and runs the hook with stash method $1.
run_generator() {
    local method="$1"
    cat <<PKL > hk.pkl
amends "$PKL_PATH/Config.pkl"
hooks {
  ["pre-commit"] {
    fix = true
    stash = "$method"
    steps {
      ["generate"] {
        glob = "input.txt"
        fix = "cp input.txt generated.txt"
        stage = List("generated.txt")
      }
    }
  }
}
PKL
    printf "$2" | tee input.txt > generated.txt
    git add .
    git commit -m "init"
    printf "$3" > input.txt
    git add input.txt
    printf "$4" > generated.txt
    hk run pre-commit
}

assert_restored() {
    printf "$1" > expected_index
    printf "$2" > expected_worktree
    git show :generated.txt > actual_index
    run diff expected_index actual_index
    assert_success
    run diff expected_worktree generated.txt
    assert_success
}

@test "stash=git: a line appended by both the step and unstaged changes is not repeated" {
    run_generator git 'a\nb\n' 'a\nb\nc\n' 'a\nb\nc\nd\n'
    assert_restored 'a\nb\nc\n' 'a\nb\nc\nd\n'
}

@test "stash=patch-file: a line appended by both the step and unstaged changes is not repeated" {
    run_generator patch-file 'a\nb\n' 'a\nb\nc\n' 'a\nb\nc\nd\n'
    assert_restored 'a\nb\nc\n' 'a\nb\nc\nd\n'
}

@test "stash=git: a line inserted mid-file by both is not repeated" {
    run_generator git 'a\nb\n' 'a\nc\nb\n' 'a\nc\nd\nb\n'
    assert_restored 'a\nc\nb\n' 'a\nc\nd\nb\n'
}

@test "stash=git: a final newline added by both is not repeated" {
    run_generator git 'a\nb' 'a\nb\n' 'a\nb\nc\n'
    assert_restored 'a\nb\n' 'a\nb\nc\n'
}

@test "stash=git: different lines appended by the step and unstaged changes are both kept" {
    run_generator git 'a\nb\n' 'a\nb\nc\n' 'a\nb\nd\n'
    assert_restored 'a\nb\nc\n' 'a\nb\nc\nd\n'
}

@test "stash=git: a shared line is not repeated when the step also changes the line before it" {
    run_generator git 'a\nb\n' 'a\nB\nc\n' 'a\nb\nc\nd\n'
    assert_restored 'a\nB\nc\n' 'a\nB\nc\nd\n'
}

@test "stash=git: a step's last line without a newline is not joined with an appended line" {
    run_generator git 'a\n' 'a\nc' 'a\nd\n'
    assert_restored 'a\nc' 'a\nc\nd\n'
}

@test "stash=git: only a final newline added by both is not repeated" {
    run_generator git 'a' 'a\n' 'a\n'
    assert_restored 'a\n' 'a\n'
}

@test "stash=git: a bracket from a line the step split stays when unstaged changes add one too" {
    run_generator git 'f() {}\n' 'f() {\n}\n' 'f() {}\ng() {\n}\n'
    assert_restored 'f() {\n}\n' 'f() {\n}\ng() {\n}\n'
}

@test "stash=git: lines the step inserts before an unstaged edit are kept" {
    run_generator git 'a\nb\n' 'a\nc\nd\nb\n' 'a\nc\nb!\n'
    assert_restored 'a\nc\nd\nb\n' 'a\nc\nd\nb!\n'
}
