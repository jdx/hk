#!/usr/bin/env bats

setup() {
    load 'test_helper/common_setup'
    _common_setup
    git init --quiet -b main repo
    cd repo || return 1
    git config user.email t@example.com
    git config user.name t
    git config commit.gpgsign false
    cat <<PKL >hk.pkl
amends "$PKL_PATH/Config.pkl"
import "$PKL_PATH/Builtins.pkl" as Builtins
hooks {
  ["check"] {
    steps {
      ["no-fixup-commits"] = (Builtins.no_fixup_commits) {
        step_condition = "from_ref != ''"
      }
    }
  }
}
PKL
    git add hk.pkl
    git commit --quiet -m base
    git checkout --quiet -b feature
}

teardown() {
    _common_teardown
}

@test "no_fixup_commits fails on a branch with a fixup commit" {
    # Empty commits: the step runs even when the range changes no files.
    git commit --quiet --allow-empty -m "feat: a"
    git commit --quiet --allow-empty --fixup HEAD
    git commit --quiet --allow-empty -m "feat: b"

    run hk check --from-ref main
    assert_failure
    assert_output --partial "$(git rev-parse --short=12 HEAD~1) fixup! feat: a"
    assert_output --partial "1 fixup commit(s) in the range"

    run hk check --from-ref HEAD~1
    assert_success
}

@test "no_fixup_commits is skipped without a range by the documented step_condition" {
    git commit --quiet --allow-empty -m "fixup! base"
    run hk check --all
    assert_success
}

# bats test_tags=git-backend-independent
@test "no-fixup-commits fails in a shallow clone that lacks commits of the range" {
    git commit --quiet --allow-empty -m "fixup! base"
    git commit --quiet --allow-empty -m "feat: a"
    git clone --quiet --depth 1 --no-single-branch "file://$PWD" ../shallow
    cd ../shallow

    run hk util no-fixup-commits --from-ref origin/main
    assert_failure
    assert_output --partial "this shallow clone lacks some of the commits"

    run hk util no-fixup-commits --from-ref no-such-ref
    assert_failure
    assert_output --partial "this shallow clone lacks some of the commits"

    # Enough history to reach the base is enough, though the clone is shallow.
    git fetch --quiet --depth 2 origin feature
    run hk util no-fixup-commits --from-ref HEAD~1
    assert_success

    git fetch --quiet --unshallow
    run hk util no-fixup-commits --from-ref origin/main
    assert_failure
    assert_output --partial "fixup! base"
}

# bats test_tags=git-backend-independent
@test "no-fixup-commits passes in a shallow clone that has every commit of the range" {
    git commit --quiet --allow-empty -m "feat: a"
    git commit --quiet --allow-empty -m "feat: b"
    # Both parents of the merge are at the shallow boundary, but nothing is missing.
    git reset --quiet --hard "$(git commit-tree "HEAD^{tree}" -p HEAD -p HEAD~1 -m merge)"
    git clone --quiet --depth 2 --no-single-branch "file://$PWD" ../shallow
    cd ../shallow
    [ "$(git rev-parse --is-shallow-repository)" = true ]

    run hk util no-fixup-commits --from-ref origin/main
    assert_success
}

# bats test_tags=git-backend-independent
@test "no-fixup-commits ignores commits already in the start of a range at a shallow boundary" {
    # `main` and `side` both contain the fixup commit; `feature` merges them.
    git checkout --quiet main
    git commit --quiet --allow-empty -m "fixup! base"
    git checkout --quiet -b side
    git commit --quiet --allow-empty -m "feat: side"
    git checkout --quiet main
    git commit --quiet --allow-empty -m "feat: main"
    git checkout --quiet -B feature
    git merge --quiet --no-ff -m merge side
    git clone --quiet --depth 2 "file://$PWD" ../shallow
    cd ../shallow
    git fetch --quiet --depth 3 origin side

    run hk util no-fixup-commits --from-ref HEAD^1
    assert_success
}

# bats test_tags=git-backend-independent
@test "no-fixup-commits says when a shallow start of the range may contain the listed commits" {
    git checkout --quiet main
    git commit --quiet --allow-empty -m "fixup! base"
    git branch --quiet -f feature
    git commit --quiet --allow-empty -m "feat: a"
    git commit --quiet --allow-empty -m "feat: b"
    git clone --quiet --depth 1 "file://$PWD" ../shallow
    cd ../shallow
    git fetch --quiet --depth 10 origin feature:feature

    run hk util no-fixup-commits --from-ref origin/main --to-ref feature
    assert_failure
    assert_output --partial "lacks some of the history of 'origin/main'"
    assert_output --partial "fixup! base"
    refute_output --partial "autosquash"

    git fetch --quiet --unshallow
    run hk util no-fixup-commits --from-ref origin/main --to-ref feature
    assert_success
}

# bats test_tags=git-backend-independent
@test "no-fixup-commits passes on a deleted branch and fails on an unknown to_ref" {
    run hk util no-fixup-commits --from-ref main --to-ref 0000000000000000000000000000000000000000
    assert_success

    run hk util no-fixup-commits --from-ref main --to-ref no-such-ref
    assert_failure
    assert_output --partial "names no commit"
}
