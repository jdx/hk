#!/usr/bin/env bats

setup() {
    load 'test_helper/common_setup'
    _common_setup
    PATH="$PROJECT_ROOT/test/builtin_tool_stubs:$PATH"
    # The token is split so secret-scanning push protection does not match the literal.
    secret="token = \"xoxb-229090314224-691247287811-FAKE5lrl""R3O9eYVKf4eKpras\""
}

teardown() {
    _common_teardown
}

new_repo() {
    git init --quiet -b main "$@" repo || skip "this git cannot create a repository with $*"
    cd repo || return 1
    git config user.email t@example.com
    git config user.name t
    git config commit.gpgsign false
    git commit --quiet --allow-empty -m base
    printf '%s\n' "$secret" >secret.txt
    git add secret.txt
    git commit --quiet -m add
    git rm --quiet secret.txt
    git commit --quiet -m remove
}

write_config() {
    cat <<PKL >hk.pkl
amends "$PKL_PATH/Config.pkl"
import "$PKL_PATH/Builtins.pkl" as Builtins
hooks {
  ["check"] {
    steps {
      ["kingfisher"] = (Builtins.kingfisher) { scan = "commits" }
    }
  }
}
PKL
}

@test "kingfisher commits scan finds a secret in a reftable repository" {
    new_repo --ref-format=reftable
    write_config

    run hk check --from-ref HEAD~2
    assert_failure
    assert_output --partial "xoxb-229090314224"

    run hk check --from-ref HEAD~1
    assert_success
}

# bats test_tags=git-backend-independent
@test "kingfisher commits scan fails when kingfisher cannot read the repository" {
    # kingfisher 2.18.1 cannot read SHA-256 repositories, and exits 0.
    new_repo --object-format=sha256

    run hk util kingfisher-commits --from-ref HEAD~2 --to-ref HEAD -- \
        kingfisher scan . --no-update-check --no-validate --quiet
    assert_failure
    assert_output --partial "Error enumerating input"
    assert_output --partial "kingfisher could not read the commits"
}
