#!/usr/bin/env bats

setup() {
    load 'test_helper/common_setup'
    _common_setup
}

teardown() {
    _common_teardown
}

# Commit two inputs and the file generated from them, using a "generate" step
# with the given body, then stage the deletion of one input.
delete_input() {
    cat <<EOF > hk.pkl
amends "$PKL_PATH/Config.pkl"
hooks {
  ["pre-commit"] {
    fix = true
    steps {
      ["generate"] {
        $1
      }
    }
  }
}
EOF
    mkdir input
    touch input/a input/b
    ls input > generated.txt
    echo original > other.txt
    git add .
    git commit -m "init"
    git rm -q input/b
}

@test "stage patterns apply when the commit only deletes files" {
    delete_input 'fix = "ls input > generated.txt; echo changed > other.txt"
        stage = List("generated.txt")'

    run hk run pre-commit
    assert_success

    run git status --porcelain
    assert_success
    assert_output "M  generated.txt
D  input/b
 M other.txt"
}

@test "stage globs add new files when the commit only deletes files" {
    delete_input 'fix = "mkdir -p out && ls input > out/list.txt"
        stage = List("out/**")'

    run hk run pre-commit
    assert_success

    run git status --porcelain
    assert_success
    assert_output "D  input/b
A  out/list.txt"
}

@test "the committed file is up to date when the commit only deletes files" {
    delete_input 'fix = "ls input > generated.txt"
        stage = List("generated.txt")'
    hk install

    run git commit -m "delete input"
    assert_success

    run git show HEAD:generated.txt
    assert_success
    assert_output "a"
    run git status --porcelain
    assert_output ""
}

@test "the default stage adds nothing when the commit only deletes files" {
    delete_input 'fix = "ls input > generated.txt"'

    run hk run pre-commit
    assert_success

    run git status --porcelain
    assert_success
    assert_output " M generated.txt
D  input/b"
}

@test "a step skipped by its condition stages nothing when the commit only deletes files" {
    delete_input 'fix = "ls input > generated.txt"
        stage = List("generated.txt")
        condition = "false"'
    echo edited > generated.txt

    run hk run pre-commit
    assert_success

    run git status --porcelain
    assert_success
    assert_output " M generated.txt
D  input/b"
}

@test "--no-stage leaves stage files unstaged when the commit only deletes files" {
    delete_input 'fix = "ls input > generated.txt"
        stage = List("generated.txt")'

    run hk run pre-commit --no-stage
    assert_success

    run git status --porcelain
    assert_success
    assert_output " M generated.txt
D  input/b"
}
