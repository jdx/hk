#!/usr/bin/env bats

# `hk:/git/<host>/<repository>@<ref>/<path>` modules, fetched with the system
# git. The "remote" is a local repository reached through a
# `url.<base>.insteadOf` rule, as an SSH or mirror setup would be, so these
# tests need no network.

setup() {
    bats_require_minimum_version 1.5.0
    load 'test_helper/common_setup'
    _common_setup
    # Evaluate the config on every run, so each run reads the git modules.
    _disable_test_cache
    export HK_CACHE_DIR="$TEST_TEMP_DIR/hk-cache"
    export HK_PKL_CACHE_DIR="$TEST_TEMP_DIR/pkl-cache"
    unset HK_PKL_OFFLINE HK_PKL_GIT_BRANCH_TTL

    REMOTE_ROOT="$TEST_TEMP_DIR/remotes"
    REMOTE="$REMOTE_ROOT/acme/hk-config"
    git config --global url."file://$REMOTE_ROOT/".insteadOf "https://git.example.com/"
    _make_remote
}
teardown() {
    _common_teardown
}

_make_remote() {
    mkdir -p "$REMOTE/lib"
    cat >"$REMOTE/hk.pkl" <<'PKL'
amends "hk:/Config.pkl"
import "lib/steps.pkl" as shared

hooks {
  ["check"] {
    steps {
      [shared.name] {
        check = "echo shared"
      }
    }
  }
}
PKL
    cat >"$REMOTE/lib/steps.pkl" <<'PKL'
import "../common.pkl"

name = "shared-\(common.version)"
PKL
    echo 'version = "v1"' >"$REMOTE/common.pkl"
    git -C "$REMOTE" init -q
    git -C "$REMOTE" add .
    git -C "$REMOTE" commit -qm v1
    git -C "$REMOTE" tag -a v1 -m v1
    echo 'version = "v2"' >"$REMOTE/common.pkl"
    git -C "$REMOTE" commit -qam v2
    git -C "$REMOTE" tag v2
}

_use_shared() {
    cat >hk.pkl <<PKL
amends "hk:/git/git.example.com/acme/hk-config@$1/hk.pkl"

hooks {
  ["check"] {
    steps {
      ["local"] { check = "echo local" }
    }
  }
}
PKL
}

@test "a config amends a module from a git tag, with relative imports inside the repository" {
    _use_shared v1

    run hk check --all --plan
    assert_success
    assert_output --partial "shared-v1"
    assert_output --partial "local"

    _use_shared v2
    run hk check --all --plan
    assert_success
    assert_output --partial "shared-v2"
}

@test "a commit SHA pins a git module" {
    sha="$(git -C "$REMOTE" rev-parse v1^{commit})"
    _use_shared "$sha"

    run hk check --all --plan
    assert_success
    assert_output --partial "shared-v1"
}

@test "a fetched ref is served from the cache without the remote or the network" {
    _use_shared v1
    run hk validate
    assert_success

    rm -rf "$REMOTE_ROOT"
    run hk check --all --plan
    assert_success
    assert_output --partial "shared-v1"

    HK_PKL_OFFLINE=1 run hk check --all --plan
    assert_success
    assert_output --partial "shared-v1"

    # Nothing but the extracted .pkl files and where they came from is kept.
    run find "$HK_CACHE_DIR/git" -mindepth 1 -maxdepth 2
    assert_output --partial "source.json"
    refute_output --partial "repo.git"
    refute_output --partial ".fetch-"
}

@test "a missing tag names the repository and ref" {
    _use_shared v9

    run hk validate
    assert_failure
    assert_output --partial "git.example.com/acme/hk-config@v9"
    assert_output --partial "no tag \`v9\`"
}

@test "a branch is refused" {
    _use_shared main

    run hk validate
    assert_failure
    assert_output --partial "no tag \`main\`"
    assert_output --partial "a branch written \`~main\`"
}

_branch_stable() {
    git -C "$REMOTE" branch -f stable HEAD
}

@test "a branch written ~name is fetched, and refetched once older than the TTL" {
    _branch_stable
    _use_shared '~stable'

    run hk check --all --plan
    assert_success
    assert_output --partial "shared-v2"

    echo 'version = "v3"' >"$REMOTE/common.pkl"
    git -C "$REMOTE" commit -qam v3
    _branch_stable

    # Within the default TTL the cached copy is used.
    run hk check --all --plan
    assert_success
    assert_output --partial "shared-v2"

    HK_PKL_GIT_BRANCH_TTL=0 run hk check --all --plan
    assert_success
    assert_output --partial "shared-v3"

    # The refreshed copy is the one the next run finds.
    run hk check --all --plan
    assert_success
    assert_output --partial "shared-v3"
}

@test "a branch that cannot be refreshed keeps its cached copy, with a warning" {
    _branch_stable
    _use_shared '~stable'
    run hk validate
    assert_success

    rm -rf "$REMOTE_ROOT"
    HK_PKL_GIT_BRANCH_TTL=0 run hk check --all --plan
    assert_success
    assert_output --partial "shared-v2"
    assert_output --partial "could not refresh"
}

@test "a branch is not refetched offline, however old the copy" {
    _branch_stable
    _use_shared '~stable'
    run hk validate
    assert_success

    HK_PKL_GIT_BRANCH_TTL=0 HK_PKL_OFFLINE=1 run hk check --all --plan
    assert_success
    assert_output --partial "shared-v2"
    refute_output --partial "could not refresh"

    git -C "$REMOTE" tag -d v1 v2 >/dev/null
    rm -rf "$HK_CACHE_DIR"
    HK_PKL_OFFLINE=1 run hk validate
    assert_failure
    assert_output --partial "git.example.com/acme/hk-config@~stable"
    assert_output --partial "HK_PKL_OFFLINE"
}

@test "the config cache notices a branch that moved" {
    _enable_test_cache
    _branch_stable
    _use_shared '~stable'

    HK_PKL_GIT_BRANCH_TTL=0 run hk check --all --plan
    assert_success
    assert_output --partial "shared-v2"
    # Evaluated and cached; an unchanged project is served from the cache.
    HK_PKL_GIT_BRANCH_TTL=0 run hk check --all --plan
    assert_output --partial "shared-v2"

    echo 'version = "v3"' >"$REMOTE/common.pkl"
    git -C "$REMOTE" commit -qam v3
    _branch_stable

    # Within the TTL the old commit still stands.
    run hk check --all --plan
    assert_output --partial "shared-v2"

    HK_PKL_GIT_BRANCH_TTL=0 run hk check --all --plan
    assert_success
    assert_output --partial "shared-v3"
}

@test "a refreshed branch leaves the earlier commit's copy in place" {
    _branch_stable
    _use_shared '~stable'
    run hk validate
    assert_success
    first="$(find "$HK_CACHE_DIR/git" -name tree -type d)"

    echo 'version = "v3"' >"$REMOTE/common.pkl"
    git -C "$REMOTE" commit -qam v3
    _branch_stable
    HK_PKL_GIT_BRANCH_TTL=0 run hk validate
    assert_success

    [ -d "$first" ]
    [ "$(find "$HK_CACHE_DIR/git" -name tree -type d | wc -l)" -eq 2 ]
}

@test "a missing branch names the repository and branch" {
    _use_shared '~nope'

    run hk validate
    assert_failure
    assert_output --partial "git.example.com/acme/hk-config@~nope"
    assert_output --partial "no branch \`nope\`"
}

@test "an unreachable repository names the repository and what to check" {
    cat >hk.pkl <<'PKL'
amends "hk:/git/git.example.com/acme/missing@v1/hk.pkl"
PKL

    run hk validate
    assert_failure
    assert_output --partial "failed to fetch git.example.com/acme/missing@v1"
    assert_output --partial "git ls-remote"
}

@test "a path the repository does not have names the repository and path" {
    cat >hk.pkl <<'PKL'
amends "hk:/git/git.example.com/acme/hk-config@v1/nope.pkl"
PKL

    run hk validate
    assert_failure
    assert_output --partial "hk:/git/git.example.com/acme/hk-config@v1/nope.pkl"
}

@test "a git module cannot reach files outside the fetched tree" {
    echo 'secret = "SECRET-VALUE"' >"$TEST_TEMP_DIR/outside.pkl"
    cat >"$REMOTE/escape.pkl" <<PKL
amends "hk:/Config.pkl"
import "../../../../../../../../../../../../$TEST_TEMP_DIR/outside.pkl"
min_hk_version = outside.secret
PKL
    ln -s "$TEST_TEMP_DIR/outside.pkl" "$REMOTE/link.pkl"
    cat >"$REMOTE/via-link.pkl" <<'PKL'
amends "hk:/Config.pkl"
import "link.pkl"
min_hk_version = link.secret
PKL
    git -C "$REMOTE" add .
    git -C "$REMOTE" commit -qm escapes
    git -C "$REMOTE" tag v3

    for module in escape.pkl via-link.pkl; do
        cat >hk.pkl <<PKL
amends "hk:/git/git.example.com/acme/hk-config@v3/$module"
PKL
        run hk validate
        assert_failure
        refute_output --partial "SECRET-VALUE"
        refute_output --partial "is valid"
    done

    # The symlink was not extracted, as a link or as the file it points to.
    run find "$HK_CACHE_DIR/git" -name 'link.pkl'
    assert_output ""

    cat >hk.pkl <<'PKL'
amends "hk:/git/git.example.com/acme/hk-config@v1/../../../hk.pkl"
PKL
    run hk validate
    assert_failure
}

@test "fetching inside a git hook does not touch the project's repository" {
    _use_shared v1
    git add hk.pkl
    git commit -qm init
    refs_before="$(git for-each-ref)"
    sha="$(git -C "$REMOTE" rev-parse v1^{commit})"

    GIT_DIR="$PWD/.git" GIT_WORK_TREE="$PWD" GIT_INDEX_FILE="$PWD/.git/index" \
        run hk check --all --plan
    assert_success
    assert_output --partial "shared-v1"

    assert_equal "$(git for-each-ref)" "$refs_before"
    run git cat-file -e "$sha"
    assert_failure
    run git status --porcelain
    assert_output ""
}

@test "--safe and HK_PKL_OFFLINE use a cached ref but do not fetch" {
    _use_shared v1

    run hk check --all --safe
    assert_failure
    assert_output --partial "git.example.com/acme/hk-config@v1 is not in hk's cache"
    assert_output --partial "--safe does not fetch"

    HK_PKL_OFFLINE=1 run hk validate
    assert_failure
    assert_output --partial "HK_PKL_OFFLINE is set"

    run hk validate
    assert_success
    # The cached config loads, and --safe goes on to judge its steps.
    run hk check --all --safe
    refute_output --partial "not in hk's cache"
    assert_output --partial "shared-v1.check: effect is unknown"
}

@test "concurrent cold runs share one fetched copy" {
    _use_shared v1
    for i in 1 2 3 4; do
        hk validate >"$TEST_TEMP_DIR/out.$i" 2>&1 &
        pids+=($!)
    done
    for pid in "${pids[@]}"; do
        wait "$pid"
    done
    for i in 1 2 3 4; do
        run cat "$TEST_TEMP_DIR/out.$i"
        assert_output --partial "is valid"
    done
    run find "$HK_CACHE_DIR/git" -mindepth 1 -maxdepth 1
    assert_equal "${#lines[@]}" 1
    refute_output --partial ".fetch-"
}

@test "pkl reads git modules through hk read" {
    if ! command -v pkl >/dev/null 2>&1; then
        skip "pkl is not installed"
    fi
    _use_shared v1

    run pkl eval --format json --external-module-reader "hk=$(command -v hk) read" hk.pkl
    assert_success
    assert_output --partial '"shared-v1"'
}

@test "a SHA-256 repository is fetched by tag and by full SHA" {
    sha256_remote="$REMOTE_ROOT/acme/sha256-config"
    git init -q --object-format=sha256 "$sha256_remote"
    cp "$REMOTE/hk.pkl" "$sha256_remote/hk.pkl"
    mkdir -p "$sha256_remote/lib"
    cp "$REMOTE/lib/steps.pkl" "$sha256_remote/lib/steps.pkl"
    echo 'version = "sha256"' >"$sha256_remote/common.pkl"
    git -C "$sha256_remote" add .
    git -C "$sha256_remote" commit -qm sha256
    git -C "$sha256_remote" tag v1
    sha="$(git -C "$sha256_remote" rev-parse HEAD)"
    assert_equal "${#sha}" 64

    for ref in v1 "$sha"; do
        echo "amends \"hk:/git/git.example.com/acme/sha256-config@$ref/hk.pkl\"" >hk.pkl
        run hk check --all --plan
        assert_success
        assert_output --partial "shared-sha256"
    done

    # Under protocol v0 git reports the other object format differently.
    git -C "$sha256_remote" tag v0-protocol
    git config --global protocol.version 0
    echo 'amends "hk:/git/git.example.com/acme/sha256-config@v0-protocol/hk.pkl"' >hk.pkl
    run hk check --all --plan
    assert_success
    assert_output --partial "shared-sha256"
}

@test "a module name too long for the filesystem is skipped, not fatal" {
    # Longer than the 255 bytes most filesystems allow; git stores it anyway.
    long="$(printf 'a%.0s' $(seq 1 260)).pkl"
    blob="$(echo 'x = 1' | git -C "$REMOTE" hash-object -w --stdin)"
    git -C "$REMOTE" update-index --add --cacheinfo "100644,$blob,lib/$long"
    git -C "$REMOTE" commit -qm "long name"
    git -C "$REMOTE" tag v-long
    _use_shared v-long

    run hk check --all --plan
    assert_success
    assert_output --partial "shared-v2"
}

@test "a repository directly under the host" {
    git clone -q "$REMOTE" "$REMOTE_ROOT/hk-config"
    echo 'amends "hk:/git/git.example.com/hk-config@v1/hk.pkl"' >hk.pkl

    run hk check --all --plan
    assert_success
    assert_output --partial "shared-v1"
}

@test "the fetch runs no hooks, even ones the user configured" {
    mkdir -p "$TEST_TEMP_DIR/user-hooks"
    for hook in reference-transaction post-checkout post-merge; do
        printf '#!/bin/sh\ntouch "%s/ran-%s"\n' "$TEST_TEMP_DIR" "$hook" >"$TEST_TEMP_DIR/user-hooks/$hook"
        chmod +x "$TEST_TEMP_DIR/user-hooks/$hook"
    done
    git config --global core.hooksPath "$TEST_TEMP_DIR/user-hooks"
    _use_shared v1

    run hk validate
    assert_success
    run find "$TEST_TEMP_DIR" -maxdepth 1 -name 'ran-*'
    assert_output ""
}

@test "a token in an insteadOf URL stays out of fetch errors" {
    # Port 9 (discard) on loopback refuses the connection, so no network.
    git config --global url."https://hk-user:SECRET-TOKEN@127.0.0.1:9/".insteadOf "https://secret.example.com/"
    echo 'amends "hk:/git/secret.example.com/acme/cfg@v1/hk.pkl"' >hk.pkl

    run hk validate
    assert_failure
    assert_output --partial "failed to fetch secret.example.com/acme/cfg@v1"
    refute_output --partial "SECRET-TOKEN"

    if command -v pkl >/dev/null 2>&1; then
        run pkl eval --external-module-reader "hk=$(command -v hk) read" hk.pkl
        assert_failure
        refute_output --partial "SECRET-TOKEN"
    fi
}

@test "an unattended SSH fetch runs in batch mode unless the user chose an SSH command" {
    # A stand-in for ssh that records its arguments and fails.
    mkdir -p "$TEST_TEMP_DIR/bin"
    printf '#!/bin/sh\necho "$*" >>"%s/ssh-args"\nexit 255\n' "$TEST_TEMP_DIR" >"$TEST_TEMP_DIR/bin/ssh"
    chmod +x "$TEST_TEMP_DIR/bin/ssh"
    export PATH="$TEST_TEMP_DIR/bin:$PATH"
    git config --global url."ssh://git@ssh.example.com/".insteadOf "https://ssh.example.com/"
    echo 'amends "hk:/git/ssh.example.com/acme/cfg@v1/hk.pkl"' >hk.pkl

    run hk validate
    assert_failure
    run cat "$TEST_TEMP_DIR/ssh-args"
    assert_output --partial "BatchMode=yes"

    rm "$TEST_TEMP_DIR/ssh-args"
    git config --global core.sshCommand "$TEST_TEMP_DIR/bin/ssh -o User=mine"
    run hk validate
    assert_failure
    run cat "$TEST_TEMP_DIR/ssh-args"
    assert_output --partial "User=mine"
    refute_output --partial "BatchMode"
}

@test "the cached copy is private to its owner" {
    _use_shared v1
    run hk validate
    assert_success
    for entry in "$HK_CACHE_DIR"/git/*/; do
        run ls -ld "$entry"
        assert_output --regexp '^drwx------'
    done
}

@test "a SHA-1 repository is fetched when the user's default is SHA-256" {
    git config --global init.defaultObjectFormat sha256
    _use_shared v1
    run hk validate
    assert_success

    rm -rf "$HK_CACHE_DIR/git"
    git config --global --unset init.defaultObjectFormat
    GIT_DEFAULT_HASH=sha256 run hk validate
    assert_success
}
