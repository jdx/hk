#!/usr/bin/env bats

setup() {
    load 'test_helper/common_setup'
    _common_setup
    unset HK_STASH
}
teardown() {
    _common_teardown
}

prepare_repo() {
    cat <<PKL > hk.pkl
amends "$PKL_PATH/Config.pkl"
hooks {
  ["pre-commit"] {
    stash = "git"
    steps {
      ["show"] {
        glob = "file.txt"
        check = "cat {{files}} > seen.log"
      }
    }
  }
}
PKL
    echo base >file.txt
    echo seen.log >.gitignore
    git add .
    git commit -m init
    echo staged >file.txt
    git add file.txt
    echo unstaged >>file.txt
}

@test "git config hk.stash overrides the hook's stash method" {
    prepare_repo
    git config hk.stash none

    run hk run pre-commit
    assert_success
    assert_equal "$(cat seen.log)" "$(printf 'staged\nunstaged')"
}

@test "HK_STASH and --stash override git config hk.stash" {
    prepare_repo
    git config hk.stash none

    HK_STASH=git run hk run pre-commit
    assert_success
    assert_equal "$(cat seen.log)" "staged"

    run hk run pre-commit --stash git
    assert_success
    assert_equal "$(cat seen.log)" "staged"
}

@test "an invalid git config hk.stash is an error" {
    prepare_repo
    git config hk.stash bogus

    run hk run pre-commit
    assert_failure
    assert_output --partial 'invalid hk.stash value "bogus"'
}

@test "git -c hk.stash overrides the repository's value" {
    prepare_repo
    git config hk.stash git

    GIT_CONFIG_COUNT=1 GIT_CONFIG_KEY_0=hk.stash GIT_CONFIG_VALUE_0=none run hk run pre-commit
    assert_success
    assert_equal "$(cat seen.log)" "$(printf 'staged\nunstaged')"

    hk install
    run git -c hk.stash=none commit -m "change file"
    assert_success
    assert_equal "$(cat seen.log)" "$(printf 'staged\nunstaged')"
}

@test "git config hk.stash accepts git's boolean forms" {
    prepare_repo

    git config hk.stash ""
    run hk run pre-commit
    assert_success
    assert_equal "$(cat seen.log)" "$(printf 'staged\nunstaged')"

    git config --unset hk.stash
    printf '[hk]\n\tstash\n' >>.git/config
    run hk run pre-commit
    assert_success
    assert_equal "$(cat seen.log)" "staged"
}
