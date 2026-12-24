#!/usr/bin/env bash

# hk keeps the stash entries it makes under refs/hk/stash/<commit>, which
# `git stash` does not see, so other worktrees' stash commands cannot take
# them. These read that list; `hk_stash_sha [n]` is the n-th newest entry.
hk_stash_list() {
    git for-each-ref --sort=-creatordate refs/hk/stash
}

hk_stash_sha() {
    git for-each-ref --sort=-creatordate --format='%(objectname)' refs/hk/stash | sed -n "$((${1:-0} + 1))p"
}

hk_stash_drop() {
    git update-ref -d "refs/hk/stash/$(hk_stash_sha "${1:-0}")"
}

_common_setup() {
    export PROJECT_ROOT="$(dirname "${BASH_SOURCE[0]}")/../.."
    load "$PROJECT_ROOT/test/test_helper/bats-support/load"
    load "$PROJECT_ROOT/test/test_helper/bats-assert/load"
    load "$PROJECT_ROOT/test/test_helper/bats-file/load"
    load "$PROJECT_ROOT/test/test_helper/cache_setup"

    export PKL_PATH="$PROJECT_ROOT/pkl"

    # Create a temporary directory for each test
    TEST_TEMP_DIR="$(temp_make)"
    mkdir -p "$TEST_TEMP_DIR/src/proj"
    cd "$TEST_TEMP_DIR/src/proj"

    # Initialize a git repository
    export GIT_CONFIG_NOSYSTEM=1
    export HK_JOBS=2
    # hk annotates findings by itself in GitHub Actions. Tests must behave the
    # same there as on a laptop, and must not write to the job's summary.
    unset GITHUB_ACTIONS GITHUB_STEP_SUMMARY HK_GITHUB_ANNOTATIONS
    export MISE_INSTALLS_DIR="${MISE_INSTALLS_DIR:-$HOME/.local/share/mise/installs}"
    # mise installs every .NET SDK into one shared dotnet-root under its data
    # directory and only counts an SDK as installed when its link points there.
    # XDG_DATA_HOME moves below while the installs directory stays, so pin the
    # root that mise-tasks/test/bats/setup installed the SDKs into.
    export MISE_DOTNET_ROOT="${MISE_DOTNET_ROOT:-${DOTNET_ROOT:-${MISE_DATA_DIR:-${XDG_DATA_HOME:-$HOME/.local/share}/mise}/dotnet-root}}"
    export XDG_CACHE_HOME="${XDG_CACHE_HOME:-$MISE_INSTALLS_DIR/.cache}"
    export XDG_DATA_HOME="${XDG_DATA_HOME:-$MISE_INSTALLS_DIR/.local/share}"
    export RUSTUP_HOME="${RUSTUP_HOME:-$HOME/.rustup}"
    export HOME="$TEST_TEMP_DIR"

    # Install tool user configs into the temp HOME so tools behave correctly in tests.
    export XDG_CONFIG_HOME="$HOME/.config"
    mkdir -p "$XDG_CONFIG_HOME"
    cp -r "$PROJECT_ROOT/test/test_helper/xdg_config/." "$XDG_CONFIG_HOME/"

    git config --global init.defaultBranch main

    # Only set user config if not already set (to avoid overriding existing config)
    if ! git config --global user.email >/dev/null 2>&1; then
        git config --global user.email "test@example.com"
    fi
    if ! git config --global user.name >/dev/null 2>&1; then
        git config --global user.name "Test User"
    fi

    # Keep git from spawning detached background maintenance (auto gc,
    # commit-graph, bitmaps). It can still be writing under .git/objects when
    # teardown runs `rm -rf`, which then fails with "No such file or directory"
    # on maintenance.lock or bitmap-ref-tips_* and fails an otherwise passing
    # test. HOME is the temp dir, so this only affects the test's repos.
    git config --global maintenance.auto false
    git config --global gc.auto 0

    git init .

    # Add hk to PATH (assuming it's installed)
    # Use CARGO_TARGET_DIR if set (e.g., by mise), otherwise use local target
    if [ -n "$CARGO_TARGET_DIR" ]; then
        PATH="$CARGO_TARGET_DIR/debug:$PATH"
    else
        PATH="$(dirname $BATS_TEST_DIRNAME)/target/debug:$PATH"
    fi

    # Enable test cache by default for better performance
    # Individual tests can override this by calling _disable_test_cache
    _enable_test_cache
}

# Record `hk test` per-case durations from $output to a file under target/.
#
# `hk test` prints "ok - <step> :: <case> (<n>ms)", but callers wrap it in
# `run ... ; assert_success`, so bats only dumps those lines when the test
# FAILS. That left the suite's timing data invisible on green runs. CI uploads
# this directory so slow cases can be tracked without waiting for a failure.
#
# The durations are wall-clock per case and include any tool install the case
# triggers, so concurrent cases sharing one install each report its full cost.
_record_test_timings() {
    local name=$1
    local dir="$PROJECT_ROOT/target/test-timings"
    mkdir -p "$dir" || return 0
    # awk, not sed: BSD sed (macOS) writes a literal "t" for \t in a
    # replacement, which would collapse both columns on the platform these
    # timings matter most for.
    printf '%s\n' "$output" \
        | awk '/^ok - .* \([0-9]+ms\)$/ {
                 name = $0
                 sub(/^ok - /, "", name)
                 ms = name
                 sub(/^.*\(/, "", ms)
                 sub(/ms\)$/, "", ms)
                 sub(/ \([0-9]+ms\)$/, "", name)
                 printf "%s\t%s\n", ms, name
               }' \
        | sort -rn > "$dir/$name.tsv" || true
}

_common_teardown() {
    chmod -R u+w "$TEST_TEMP_DIR"
    temp_del "$TEST_TEMP_DIR"
}
