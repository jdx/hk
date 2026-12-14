#!/usr/bin/env bats

# The shfmt builtin sets `cache = true`, keyed on the shfmt executable and the
# `.editorconfig` files above each script. These run it with a real shfmt
# binary: the tool stub is a script, which hk never caches.

setup_file() {
    local stub="$BATS_TEST_DIRNAME/builtin_tool_stubs/shfmt"
    local version
    version=$(sed -n 's/^version = "\(.*\)"$/\1/p' "$stub")
    "$stub" --version >/dev/null 2>&1 || true
    SHFMT_BIN="$(mise where "aqua:mvdan/sh@$version" 2>/dev/null)/shfmt"
    export SHFMT_BIN
}

setup() {
    load 'test_helper/common_setup'
    _common_setup
    if [ ! -x "$SHFMT_BIN" ]; then
        skip "shfmt is not installed"
    fi
    export HK_CACHE=1
    export HK_CACHE_DIR="$TEST_TEMP_DIR/hk-cache"
    mkdir -p "$TEST_TEMP_DIR/bin"
    cp "$SHFMT_BIN" "$TEST_TEMP_DIR/bin/shfmt"
    export PATH="$TEST_TEMP_DIR/bin:$PATH"
    cat <<EOF >hk.pkl
amends "$PKL_PATH/Config.pkl"
import "$PKL_PATH/Builtins.pkl"
hooks {
    ["check"] {
        steps {
            ["shfmt"] = Builtins.shfmt
        }
    }
}
EOF
    mkdir -p scripts
    printf 'foo() {\n\techo hi\n}\n' >scripts/a.sh
    git add hk.pkl scripts/a.sh
}

teardown() {
    _common_teardown
}

# Runs `hk check --all` and prints `skipped` if shfmt was skipped from the
# cache, `ran` if it ran, and `failed` if it ran and failed.
check() {
    local out
    if ! out=$(HK_LOG=debug hk check --all 2>&1); then
        echo failed
    elif grep -q "shfmt: skipping, this check already passed" <<<"$out"; then
        echo skipped
    else
        echo ran
    fi
}

@test "shfmt builtin: unchanged inputs are skipped" {
    assert_equal "$(check)" ran
    assert_equal "$(check)" skipped
    assert_equal "$(check)" skipped
}

@test "shfmt builtin: a changed file runs again" {
    assert_equal "$(check)" ran
    printf 'foo() {\n\techo bye\n}\n' >scripts/a.sh
    assert_equal "$(check)" ran
    assert_equal "$(check)" skipped
}

@test "shfmt builtin: a changed .editorconfig runs again, even above the repository" {
    assert_equal "$(check)" ran
    # Indenting with spaces turns the tab-indented script into a finding.
    printf '[*.sh]\nindent_style = space\nindent_size = 2\n' >.editorconfig
    assert_equal "$(check)" failed
    rm .editorconfig
    assert_equal "$(check)" skipped
    # The project's parent directory is outside the repository; shfmt
    # still reads it.
    printf '[*.sh]\nindent_style = space\nindent_size = 2\n' >../.editorconfig
    assert_equal "$(check)" failed
    rm ../.editorconfig
    printf '[*.sh]\nshell_variant = posix\n' >scripts/.editorconfig
    assert_equal "$(check)" ran
}

@test "shfmt builtin: a changed shfmt executable runs again" {
    assert_equal "$(check)" ran
    assert_equal "$(check)" skipped
    # Reinstalled in place.
    touch -d '2001-01-01' "$TEST_TEMP_DIR/bin/shfmt"
    assert_equal "$(check)" ran
    assert_equal "$(check)" skipped
    # Another installation earlier on PATH.
    mkdir -p "$TEST_TEMP_DIR/bin2"
    cp "$SHFMT_BIN" "$TEST_TEMP_DIR/bin2/shfmt"
    PATH="$TEST_TEMP_DIR/bin2:$PATH" run check
    assert_output ran
}

@test "shfmt builtin: HK_CACHE=0 runs every time" {
    assert_equal "$(check)" ran
    HK_CACHE=0 run check
    assert_output ran
}

@test "shfmt builtin: the result_cache setting turns the skip off" {
    assert_equal "$(check)" ran
    HK_RESULT_CACHE=0 run check
    assert_output ran
    git config hk.resultCache false
    assert_equal "$(check)" ran
    git config hk.resultCache true
    assert_equal "$(check)" skipped
}

@test "shfmt builtin: cache = false on the step runs every time" {
    perl -pi -e 's/\["shfmt"\] = Builtins.shfmt/["shfmt"] = (Builtins.shfmt) { cache = false }/' hk.pkl
    assert_equal "$(check)" ran
    assert_equal "$(check)" ran
}

@test "shfmt builtin: a script in place of shfmt is not cached" {
    printf '#!/bin/sh\nexec "%s" "$@"\n' "$SHFMT_BIN" >"$TEST_TEMP_DIR/bin/shfmt"
    chmod +x "$TEST_TEMP_DIR/bin/shfmt"
    assert_equal "$(check)" ran
    assert_equal "$(check)" ran
}
