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

# Expects a hk.pkl with a step for each scan mode, named after it, that reads rules.toml.
assert_config_read() {
    write_rules
    commit_all base
    echo "HKTEST-12345678" >custom.txt
    git add custom.txt

    for step in files staged; do
        run hk check --all --step "$step"
        assert_failure
        assert_output --partial "hk-test-rule"
    done

    commit_all custom
    run hk check --step commits --from-ref HEAD~1
    assert_failure
    assert_output --partial "hk-test-rule"
}

@test "betterleaks reads the config option in every scan mode" {
    cat <<PKL >hk.pkl
amends "$PKL_PATH/Config.pkl"
import "$PKL_PATH/Builtins.pkl" as Builtins
hooks {
  ["check"] {
    steps {
      ["files"] = (Builtins.betterleaks) { config = "rules.toml" }
      ["staged"] = (Builtins.betterleaks) { scan = "staged"; config = "rules.toml" }
      ["commits"] = (Builtins.betterleaks) { scan = "commits"; config = "rules.toml" }
    }
  }
}
PKL

    assert_config_read
}

@test "betterleaks 1 reads the config option in every scan mode" {
    cat <<PKL >hk.pkl
amends "$PKL_PATH/Config.pkl"
import "$PKL_PATH/Builtins.pkl" as Builtins
hooks {
  ["check"] {
    steps {
      ["files"] = (Builtins.betterleaks) { version = "1"; config = "rules.toml" }
      ["staged"] = (Builtins.betterleaks) { version = "1"; scan = "staged"; config = "rules.toml" }
      ["commits"] = (Builtins.betterleaks) { version = "1"; scan = "commits"; config = "rules.toml" }
    }
  }
}
PKL

    PATH="$PROJECT_ROOT/test/builtin_tool_stubs_v1:$PATH"
    assert_config_read
}

# bats test_tags=git-backend-independent
@test "betterleaks passes extra_args to the scan" {
    echo "token = \"$token\"" >secret.txt
    git add secret.txt
    cat <<PKL >hk.pkl
amends "$PKL_PATH/Config.pkl"
import "$PKL_PATH/Builtins.pkl" as Builtins
hooks {
  ["check"] {
    steps {
      ["betterleaks"] = Builtins.betterleaks
    }
  }
}
PKL
    run hk check --all
    assert_failure

    cat <<PKL >hk.pkl
amends "$PKL_PATH/Config.pkl"
import "$PKL_PATH/Builtins.pkl" as Builtins
hooks {
  ["check"] {
    steps {
      ["betterleaks"] = (Builtins.betterleaks) { extra_args = List("--disable-rule=github-pat,generic-api-key") }
    }
  }
}
PKL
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
