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
    local step_body=$1
    cat <<EOF > hk.pkl
amends "$PKL_PATH/Config.pkl"
hooks {
  ["pre-commit"] {
    fix = true
    steps {
      ["generate"] {
        $step_body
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

# "format" waits for "remove", which deletes the only file it would fix.
# Its fix never runs, so the edit to other.txt is the user's own.
fix_skipped_after_deletion() {
    local step_body=$1
    cat <<EOF > hk.pkl
amends "$PKL_PATH/Config.pkl"
hooks {
  ["fix"] {
    fix = true
    stage = true
    steps {
      ["remove"] {
        glob = "a.txt"
        fix = "rm a.txt"
        stage = List("none")
      }
      ["format"] {
        glob = "a.txt"
        depends = "remove"
        $step_body
        stage = List("other.txt")
      }
    }
  }
}
EOF
    echo a > a.txt
    echo original > other.txt
    git add .
    git commit -m "init"
    echo changed > a.txt
    echo edited > other.txt

    run hk run fix -v
    assert_success
    assert_output --partial "all files deleted before execution"

    run git status --porcelain
    assert_success
    assert_output " D a.txt
 M other.txt"
}

@test "a fix skipped because its files were deleted stages nothing" {
    fix_skipped_after_deletion 'fix = "echo ran >> {{files}}"'
}

@test "a check that is also the fix, skipped because its files were deleted, stages nothing" {
    fix_skipped_after_deletion 'check = "echo ran >> {{files}}"
        fix = "echo ran >> {{files}}"'
}

# The passing diff runs in place of the check, so nothing was fixed and the edit
# to generated.txt is the user's own.
@test "a passing check_diff stages nothing when the commit only deletes files" {
    delete_input 'check = "echo ran > generated.txt"
        fix = "echo ran > generated.txt"
        check_diff = "true"
        stage = List("generated.txt")'
    echo edited > generated.txt

    run hk run pre-commit --stash none
    assert_success

    run git status --porcelain
    assert_success
    assert_output " M generated.txt
D  input/b"
}

@test "a check that is also the fix stages its files when the commit only deletes files" {
    delete_input 'check = "ls input > generated.txt"
        fix = "ls input > generated.txt"
        check_first = true
        stage = List("generated.txt")'

    run hk run pre-commit
    assert_success

    run git status --porcelain
    assert_success
    assert_output "M  generated.txt
D  input/b"
}
