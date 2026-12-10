#!/usr/bin/env mise run test:bats

setup() {
    load 'test_helper/common_setup'
    _common_setup
    unset HK_STASH_UNTRACKED
}

teardown() {
    _common_teardown
}

_probe_config() {
    cat <<PKL > hk.pkl
amends "$PKL_PATH/Config.pkl"
$1
hooks {
    ["pre-commit"] {
        stash = "git"
        steps { ["probe"] { check = "test -f untracked.txt" } }
    }
}
PKL
    git add hk.pkl
    git commit -m init
    echo "// edit" >> hk.pkl
    touch untracked.txt
}

@test "git config hk.stashUntracked=false leaves untracked files in place" {
    _probe_config ""
    git config hk.stashUntracked false
    for libgit2 in 0 1; do
        HK_LIBGIT2=$libgit2 run hk run pre-commit
        assert_success
    done
}

@test "untracked files are stashed by default" {
    _probe_config ""
    run hk run pre-commit
    assert_failure
    assert_file_exists untracked.txt
}

@test "HK_STASH_UNTRACKED overrides git config" {
    _probe_config ""
    git config hk.stashUntracked false
    HK_STASH_UNTRACKED=1 run hk run pre-commit
    assert_failure
}

@test "hk.pkl env block can set HK_STASH_UNTRACKED" {
    _probe_config 'env { ["HK_STASH_UNTRACKED"] = "0" }'
    run hk run pre-commit
    assert_success
}
