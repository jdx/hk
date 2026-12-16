#!/usr/bin/env bats

setup() {
    load 'test_helper/common_setup'
    _common_setup
    PATH="$PROJECT_ROOT/test/builtin_tool_stubs:$PATH"
    git init --quiet -b main repo
    cd repo || return 1
    git config user.email t@example.com
    git config user.name t
    git config commit.gpgsign false
    git commit --quiet --allow-empty -m base
    echo 'awsToken = AKIALALEMEL33243OLIA' >secret.txt # gitleaks:allow (public test fixture)
    git add secret.txt
    git commit --quiet -m add
    git rm --quiet secret.txt
    git commit --quiet -m remove
    cat <<PKL >hk.pkl
amends "$PKL_PATH/Config.pkl"
import "$PKL_PATH/Builtins.pkl" as Builtins
hooks {
  ["check"] {
    steps {
      ["gitleaks"] = (Builtins.gitleaks) { scan = "commits" }
    }
  }
}
PKL
}

teardown() {
    _common_teardown
}

@test "gitleaks commits scan covers all history when from_ref names no commit" {
    run hk check --from-ref no-such-ref
    assert_failure
    assert_output --partial "no-such-ref' names no commit, scanning all history"
    assert_output --partial "leaks found: 1"

    run hk check --from-ref HEAD~1
    assert_success
}

# bats test_tags=git-backend-independent
@test "gitleaks commits scan fails when git cannot read the commits" {
    blob=$(git rev-parse HEAD~1:secret.txt)
    rm -f ".git/objects/${blob:0:2}/${blob:2}"

    run hk util gitleaks-commits --from-ref HEAD~2 --to-ref HEAD -- gitleaks git --no-banner
    assert_failure
    assert_output --partial "gitleaks could not read the commits"
}
