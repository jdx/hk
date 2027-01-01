#!/usr/bin/env bats

# scripts/publish-crate with stand-ins for cargo, curl and gh: nothing here compiles,
# uses the network or can publish. It only runs on Linux in release.yml.

setup() {
    [[ "$(uname)" == Linux ]] || skip "release.yml runs this on Linux"
    load 'test_helper/common_setup'
    _common_setup

    SCRIPT="$PROJECT_ROOT/scripts/publish-crate"
    export STATE="$TEST_TEMP_DIR/state"
    mkdir -p "$STATE" bin pkl
    printf '[package]\nname = "hk"\nversion = "1.2.3"\n' >Cargo.toml
    echo generated | tee pkl/Builtins.pkl >pkl/builtins_meta.json

    cat >bin/cargo <<'SH'
#!/usr/bin/env bash
[[ $1 == --version ]] && { echo "cargo 1.100.0 (abcdef 2026-01-01)"; exit; }
command=$1
while (($#)); do [[ $1 == --target-dir ]] && target=$2; shift; done
crate=$target/package/hk-1.2.3.crate
case $command in
package) mkdir -p "$target/package"; cat Cargo.toml pkl/* >"$crate" ;;
publish)
  echo "publish token=$CARGO_REGISTRY_TOKEN" >>"$STATE/calls"
  [[ -z ${UPLOAD_FAILS:-} ]] || exit 101
  sha256sum "$crate" | cut -d' ' -f1 >"$STATE/published"
  ;;
esac
SH
    cat >bin/curl <<'SH'
#!/usr/bin/env bash
while (($#)); do [[ $1 == -o ]] && out=$2; shift; done
if [[ -n ${CRATES_IO_DOWN:-} ]]; then echo down >"$out"; printf 500
elif [[ -s $STATE/published ]]; then
  printf '{"version":{"checksum":"%s"}}' "$(<"$STATE/published")" >"$out"; printf 200
else echo '{}' >"$out"; printf 404; fi
SH
    cat >bin/gh <<'SH'
#!/usr/bin/env bash
case "$*" in
*matching-refs*) cat "$STATE/marker" 2>/dev/null || true ;;
*"-f ref="*)
  echo marker >>"$STATE/calls"
  echo refs/communique/publishing/1.2.3 >"$STATE/marker"
  ;;
*) exit 1 ;;
esac
SH
    cat >bin/rustup <<'SH'
#!/usr/bin/env bash
echo "rustup $*" >>"$STATE/calls"
SH
    chmod +x bin/*
    export PATH="$PWD/bin:$PATH"
    git init -q . 2>/dev/null
    git -c core.hooksPath=/dev/null -c user.name=t -c user.email=t@example.invalid commit -q --allow-empty -m init
    export CARGO_REGISTRY_TOKEN=made-up GH_TOKEN=made-up GITHUB_REPOSITORY=example/widget
    export GITHUB_ENV="$STATE/env"
    CRATES=$("$SCRIPT" pack)
    export CRATES
}

teardown() {
    [[ "$(uname)" == Linux ]] || return 0
    _common_teardown
}

@test "publish-crate packs the crate only with its generated files" {
    [[ "$CRATES" == "# cargo 1.100.0"*"  hk-1.2.3.crate" ]]
    rm pkl/builtins_meta.json
    run "$SCRIPT" pack
    assert_failure
    assert_output --partial "pkl/builtins_meta.json is missing"
}

@test "publish-crate uploads once and then accepts what is published" {
    run "$SCRIPT" publish
    assert_success
    assert_equal "$(<"$STATE/calls")" $'marker\npublish token=made-up'
    run "$SCRIPT" publish
    assert_success
    assert_output "crates.io has hk 1.2.3 as it was tested"
    assert_equal "$(grep -c publish "$STATE/calls")" 1
}

@test "publish-crate can be repeated after a failed upload" {
    UPLOAD_FAILS=1 run "$SCRIPT" publish
    assert_failure
    run "$SCRIPT" publish
    assert_success
    assert_equal "$(grep -c marker "$STATE/calls")" 1
}

@test "publish-crate uploads nothing that differs from the tested crate" {
    echo changed >pkl/Builtins.pkl
    run "$SCRIPT" publish
    assert_failure
    assert [ ! -e "$STATE/calls" ]
}

@test "publish-crate fails if crates.io has another crate" {
    echo deadbeef >"$STATE/published"
    run "$SCRIPT" publish
    assert_failure
    assert_output --partial "'deadbeef'"
    assert [ ! -e "$STATE/calls" ]
}

@test "publish-crate uploads nothing if crates.io fails or the checksum is missing" {
    CRATES_IO_DOWN=1 run "$SCRIPT" publish
    assert_failure
    assert_output --partial "crates.io answered 500"
    CRATES="" run "$SCRIPT" publish
    assert_failure
    assert [ ! -e "$STATE/calls" ]
}

@test "publish-crate installs the Rust that packed the crate, if it is another" {
    run "$SCRIPT" toolchain
    assert_success
    assert [ ! -e "$STATE/calls" ]
    CRATES="${CRATES/1.100.0/1.99.0}" run "$SCRIPT" toolchain
    assert_success
    assert_equal "$(<"$STATE/env")" "RUSTUP_TOOLCHAIN=1.99.0"
}
