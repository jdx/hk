#!/usr/bin/env bats

setup() {
    load 'test_helper/common_setup'
    _common_setup
    export PATH="$PROJECT_ROOT/test/builtin_tool_stubs:$PATH"
    cat > hk.pkl <<PKL
amends "$PKL_PATH/Config.pkl"
import "$PKL_PATH/Builtins.pkl"
hooks {
    ["pre-commit"] {
        fix = true
        steps {
            ["ryl"] = Builtins.ryl
            ["ryl_markdown"] = Builtins.ryl_markdown
        }
    }
}
PKL
    cat > .ryl.toml <<TOML
[lint.rules]
braces = "enable"
line-length = { max = 80 }
TOML
    long=$(printf 'x%.0s' $(seq 1 100))
}

teardown() {
    _common_teardown
}

@test "ryl builtins fail on problems ryl cannot fix" {
    printf 'key: %s\n' "$long" > a.yaml
    printf '# Doc\n\n```yaml\nkey: %s\n```\n' "$long" > a.md
    git add hk.pkl .ryl.toml a.yaml a.md

    for step in ryl ryl_markdown; do
        run hk run pre-commit --step "$step"
        assert_failure
        assert_output --partial "line-length"
    done
}

@test "ryl builtins fix what they can and report the rest" {
    printf 'foo: { bar: 0 }\nkey: %s\n' "$long" > a.yaml
    printf '# Doc\n\n```yaml\nfoo: { bar: 0 }\nkey: %s\n```\n' "$long" > a.md
    git add hk.pkl .ryl.toml a.yaml a.md

    for step in ryl ryl_markdown; do
        run hk run pre-commit --step "$step"
        assert_failure
        assert_output --partial "line-length"
    done
    run cat a.yaml a.md
    assert_output --partial "foo: {bar: 0}"
    refute_output --partial "{ bar: 0 }"
}

@test "ryl builtins pass after fixing everything" {
    printf 'foo: { bar: 0 }\n' > a.yaml
    printf '# Doc\n\n```yaml\nfoo: { bar: 0 }\n```\n' > a.md
    git add hk.pkl .ryl.toml a.yaml a.md

    run hk run pre-commit
    assert_success
    run git show :a.yaml :a.md
    refute_output --partial "{ bar: 0 }"
}
