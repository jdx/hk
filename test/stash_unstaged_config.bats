#!/usr/bin/env mise run test:bats

setup() {
    load 'test_helper/common_setup'
    _common_setup
}

teardown() {
    _common_teardown
}

# A config whose step glob comes from an imported module, committed as
# `List("*.txt")`.
_commit_config() {
    cat <<PKL >hk.pkl
amends "$PKL_PATH/Config.pkl"
import "checks.pkl" as checks

hooks {
    ["pre-commit"] {
        stash = "git"
        steps {
            ["probe"] {
                glob = checks.patterns
                check = "echo PROBE"
            }
        }
    }
}
PKL
    echo 'patterns = List("*.txt")' >checks.pkl
    git add hk.pkl checks.pkl
    git commit -m init
}

@test "stash warns when an imported config module has unstaged changes" {
    _commit_config
    echo 'patterns = List("*.md")' >checks.pkl
    echo hello >probe.md
    git add checks.pkl probe.md
    echo 'patterns = List("*.txt")' >checks.pkl

    run hk run pre-commit
    assert_success
    assert_output --partial "unstaged changes in"
    assert_output --partial "checks.pkl affect this run"
    # The working-tree config is restored
    run cat checks.pkl
    assert_output 'patterns = List("*.txt")'
}

@test "stash warns when hk.pkl has unstaged changes" {
    _commit_config
    echo hello >probe.txt
    git add probe.txt
    echo '// local edit' >>hk.pkl

    run hk run pre-commit
    assert_success
    assert_output --partial "hk.pkl affect this run"
}

@test "stash does not warn when only other files have unstaged changes" {
    _commit_config
    echo hello >probe.txt
    git add probe.txt
    echo more >>probe.txt

    run hk run pre-commit
    assert_success
    refute_output --partial "affect this run"
}

@test "unstaged config warning can be hidden" {
    _commit_config
    echo hello >probe.txt
    git add probe.txt
    echo '// local edit' >>hk.pkl

    HK_HIDE_WARNINGS=unstaged-config run hk run pre-commit
    assert_success
    refute_output --partial "affect this run"
}
