#!/usr/bin/env mise run test:bats

setup() {
    load 'test_helper/common_setup'
    _common_setup
    unset HK_STASH_UNTRACKED
}

teardown() {
    _common_teardown
}

_write_config() {
    cat <<PKL > hk.pkl
amends "$PKL_PATH/Config.pkl"
hooks {
    ["pre-commit"] {
        stash = "git"
        steps { ["probe"] { check = "test -f untracked.txt" } }
    }
}
PKL
}

_commit_with_untracked() {
    git add hk.pkl
    git commit -m init
    echo "// edit" >> hk.pkl
    touch untracked.txt
}

@test "git config hk.stashUntracked=false leaves untracked files in place" {
    _write_config
    _commit_with_untracked
    git config hk.stashUntracked false
    for libgit2 in 0 1; do
        HK_LIBGIT2=$libgit2 run hk run pre-commit
        assert_success
    done
}

@test "untracked files are stashed by default" {
    _write_config
    _commit_with_untracked
    run hk run pre-commit
    assert_failure
    assert_file_exists untracked.txt
}

@test "HK_STASH_UNTRACKED overrides git config" {
    _write_config
    _commit_with_untracked
    git config hk.stashUntracked false
    HK_STASH_UNTRACKED=1 run hk run pre-commit
    assert_failure
}

@test "hk.pkl env block can set HK_STASH_UNTRACKED" {
    _write_config
    echo 'env { ["HK_STASH_UNTRACKED"] = "0" }' >> hk.pkl
    _commit_with_untracked
    run hk run pre-commit
    assert_success
}

@test "HK_STASH_UNTRACKED=off agrees with hk config get" {
    _write_config
    _commit_with_untracked
    HK_STASH_UNTRACKED=off run hk config get stash_untracked
    assert_output "false"
    HK_STASH_UNTRACKED=off run hk run pre-commit
    assert_success
}

@test "stash refuses to delete files in a directory that replaced a tracked file" {
    _write_config
    echo a > tracked
    git add tracked
    _commit_with_untracked
    git config hk.stashUntracked false
    rm tracked
    mkdir tracked
    echo precious > tracked/file
    for libgit2 in 0 1; do
        HK_LIBGIT2=$libgit2 run hk run pre-commit
        assert_failure
        assert_output --partial "would delete tracked/file"
        assert_file_contains tracked/file precious
    done
}

@test "stash refuses to delete a file that replaced a tracked directory" {
    _write_config
    mkdir dir
    echo a > dir/tracked
    git add dir
    _commit_with_untracked
    git config hk.stashUntracked false
    rm -r dir
    echo precious > dir
    run hk run pre-commit
    assert_failure
    assert_output --partial "would delete dir"
    assert_file_contains dir precious
}

@test "stash refuses to delete files in a directory that replaced a newly staged file" {
    _write_config
    _commit_with_untracked
    git config hk.stashUntracked false
    # Only `added` may differ from HEAD, which takes the other stash path
    git checkout -q hk.pkl
    echo a > added
    git add added
    rm added
    mkdir added
    echo precious > added/file
    run hk run pre-commit
    assert_failure
    assert_output --partial "would delete added/file"
    assert_file_contains added/file precious
}

@test "stash does not treat a dirty submodule as in the way" {
    git init -q "$BATS_TEST_TMPDIR/sub"
    git -C "$BATS_TEST_TMPDIR/sub" commit -q --allow-empty -m sub
    git -c protocol.file.allow=always submodule add -q "$BATS_TEST_TMPDIR/sub" sub
    _write_config
    echo a > tracked
    git add tracked
    _commit_with_untracked
    git config hk.stashUntracked false
    echo b > tracked
    git add tracked
    echo c > tracked
    git -C sub commit -q --allow-empty -m moved
    echo dirty > sub/file
    for libgit2 in 0 1; do
        HK_LIBGIT2=$libgit2 run hk run pre-commit
        assert_success
        assert_file_contains sub/file dirty
        assert_file_contains tracked c
    done
}
