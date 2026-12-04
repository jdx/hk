#!/usr/bin/env bats

setup() {
    load 'test_helper/common_setup'
    _common_setup

    # Stand-ins: real xcodebuild needs macOS, Xcode and a project.
    mkdir -p "$TEST_TEMP_DIR/xcbin"
    cat <<'SH' >"$TEST_TEMP_DIR/xcbin/xcodebuild"
#!/bin/sh
printf 'arg: %s\n' "$@"
exit "${FAKE_XCODEBUILD_CODE:-0}"
SH
    cat <<'SH' >"$TEST_TEMP_DIR/xcbin/xcbeautify"
#!/bin/sh
sed 's/^/beautified /'
SH
    chmod +x "$TEST_TEMP_DIR/xcbin/xcodebuild" "$TEST_TEMP_DIR/xcbin/xcbeautify"
    export PATH="$TEST_TEMP_DIR/xcbin:$PATH"
    touch App.swift
}

teardown() {
    _common_teardown
}

_write_config() {
    cat <<PKL >hk.pkl
amends "$PKL_PATH/Config.pkl"
import "$PKL_PATH/Builtins.pkl" as Builtins
hooks {
  ["check"] {
    steps {
      ["xcodebuild"] = $1
    }
  }
}
PKL
    git add hk.pkl App.swift
}

@test "xcodebuild builtin passes its options to xcodebuild" {
    _write_config '(Builtins.xcodebuild) {
        scheme = "Bob'\''s App"
        action = "test"
        destination = "platform=iOS Simulator,name=iPhone 16"
        extra_args = List("-workspace", "My App.xcworkspace")
      }'

    run hk check --all -v
    assert_success
    assert_output --partial "beautified arg: Bob's App"
    assert_output --partial "beautified arg: platform=iOS Simulator,name=iPhone 16"
    assert_output --partial "beautified arg: My App.xcworkspace"
    assert_output --partial "beautified arg: test"
}

@test "xcodebuild builtin fails when xcodebuild fails" {
    _write_config '(Builtins.xcodebuild) { scheme = "MyApp" }'

    FAKE_XCODEBUILD_CODE=65 run hk check --all
    assert_failure 65
}

@test "xcodebuild builtin requires a scheme" {
    _write_config 'Builtins.xcodebuild'

    run hk check --all
    assert_failure
    assert_output --partial "set scheme on Builtins.xcodebuild"
    refute_output --partial "beautified arg:"
}
