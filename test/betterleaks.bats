#!/usr/bin/env bats

setup() {
    load 'test_helper/common_setup'
    _common_setup
    bats_require_minimum_version 1.5.0
    PATH="$PROJECT_ROOT/test/builtin_tool_stubs:$PATH"
    # The token is split so secret-scanning push protection does not match the literal.
    token="ghp_""qOomCIZBWchHR4v5FPp9UiQRS9CyigrCkXXuIJQPfe63f12a"
}

teardown() {
    _common_teardown
}

# write_config <step properties>
write_config() {
    cat <<PKL >hk.pkl
amends "$PKL_PATH/Config.pkl"
import "$PKL_PATH/Builtins.pkl" as Builtins
hooks {
  ["check"] {
    steps {
      ["betterleaks"] = (Builtins.betterleaks) { $1 }
    }
  }
}
PKL
}

commit_all() {
    git add -A
    git -c commit.gpgsign=false commit --quiet -m "$1"
}

# A config that keeps the default rules and adds one, which only it can report.
write_rules() {
    cat <<'TOML' >rules.toml
[extend]
useDefault = true

[[rules]]
id = "hk-test-rule"
description = "hk test rule"
regex = '''HKTEST-[0-9]{8}'''
TOML
}

# assert_config_read <betterleaks version>
assert_config_read() {
    write_rules
    commit_all base
    echo "HKTEST-12345678" >custom.txt
    git add custom.txt

    for scan in files staged commits; do
        write_config "version = \"$1\"; scan = \"$scan\"; config = \"rules.toml\""
        if [ "$scan" = commits ]; then
            commit_all custom
            run hk check --from-ref HEAD~1
        else
            run hk check --all
        fi
        assert_failure
        assert_output --partial "hk-test-rule"
    done
}

@test "betterleaks reads the config option in every scan mode" {
    assert_config_read 2
}

@test "betterleaks 1 reads the config option in every scan mode" {
    PATH="$PROJECT_ROOT/test/builtin_tool_stubs_v1:$PATH"
    assert_config_read 1
}

# bats test_tags=git-backend-independent
@test "betterleaks passes extra_args to the scan" {
    echo "token = \"$token\"" >secret.txt
    git add secret.txt
    write_config ""
    run hk check --all
    assert_failure

    write_config 'extra_args = List("--disable-rule=github-pat,generic-api-key")'
    run hk check --all
    assert_success
}

# bats test_tags=git-backend-independent
@test "betterleaks 1 builtin tests run with betterleaks 1" {
    cat <<PKL >hk.pkl
amends "$PKL_PATH/Config.pkl"
import "$PKL_PATH/Builtins.pkl" as Builtins
hooks {
  ["check"] {
    steps {
      ["files"] = (Builtins.betterleaks) { version = "1" }
      ["staged"] = (Builtins.betterleaks) { version = "1"; scan = "staged" }
      ["commits"] = (Builtins.betterleaks) { version = "1"; scan = "commits" }
    }
  }
}
PKL

    PATH="$PROJECT_ROOT/test/builtin_tool_stubs_v1:$PATH"
    run hk test
    assert_success
    assert_output --partial "ok - files :: check file named like a flag"
    assert_output --partial "ok - staged :: check bad staged file"
    assert_output --partial "ok - commits :: commits: secret added then removed in range"
}

# bats test_tags=git-backend-independent
@test "betterleaks staged wrapper fails when git diff fails" {
    rm -rf .git

    run hk util betterleaks-staged -- sh -c 'cat >/dev/null'
    assert_failure
    assert_output --partial "git diff failed"
}

# bats test_tags=git-backend-independent
@test "betterleaks staged wrapper keeps the exit code of its command" {
    git commit --quiet --allow-empty -m base

    run hk util betterleaks-staged -- sh -c 'exit 3'
    assert_failure 3

    run -127 hk util betterleaks-staged -- hk-no-such-tool-xyz
}
