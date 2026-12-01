#!/usr/bin/env bats

setup() {
    load 'test_helper/common_setup'
    _common_setup
}

teardown() {
    _common_teardown
}

@test "install --quiet suppresses output" {
    cat <<EOF > hk.pkl
amends "$PKL_PATH/Config.pkl"
hooks { ["pre-commit"] { steps { ["a"] { check = "echo hi" } } } }
EOF
    run hk install --quiet
    assert_success
    refute_output --partial "Installed"
}

@test "install --silent suppresses output" {
    cat <<EOF > hk.pkl
amends "$PKL_PATH/Config.pkl"
hooks { ["pre-commit"] { steps { ["a"] { check = "echo hi" } } } }
EOF
    run hk install --silent
    assert_success
    refute_output --partial "Installed"
}

@test "check --quiet suppresses progress and info output" {
    cat <<EOF > hk.pkl
amends "$PKL_PATH/Config.pkl"
hooks {
    ["check"] { steps { ["a"] { check = "echo checking {{files}}" } } }
}
EOF
    git add hk.pkl
    run hk check --quiet
    assert_success
    refute_output --partial "checking"
    refute_output --partial "files"
}

@test "check --silent suppresses all output" {
    cat <<EOF > hk.pkl
amends "$PKL_PATH/Config.pkl"
hooks {
    ["check"] { steps { ["a"] { check = "echo checking {{files}}" } } }
}
EOF
    git add hk.pkl
    run hk check --silent
    assert_success
    refute_output --partial "checking"
    refute_output --partial "files"
}

@test "check --quiet shows failed step output summary" {
    cat <<EOF > hk.pkl
amends "$PKL_PATH/Config.pkl"
hooks {
    ["check"] { steps { ["a"] { check = "echo some diagnostic && exit 1" } } }
}
EOF
    git add hk.pkl
    run hk check --quiet
    assert_failure
    assert_output --partial "some diagnostic"
}

@test "check --stats --quiet suppresses statistics" {
    cat <<EOF > hk.pkl
amends "$PKL_PATH/Config.pkl"
hooks {
    ["check"] { steps { ["a"] { check = "echo checking {{files}}" } } }
}
EOF
    git add hk.pkl
    run hk check --stats --quiet
    assert_success
    refute_output --partial "Statistics"
}

@test "check --stats --silent suppresses statistics" {
    cat <<EOF > hk.pkl
amends "$PKL_PATH/Config.pkl"
hooks {
    ["check"] { steps { ["a"] { check = "echo checking {{files}}" } } }
}
EOF
    git add hk.pkl
    run hk check --stats --silent
    assert_success
    assert_output ""
}

@test "check --silent suppresses failed step output summary" {
    cat <<EOF > hk.pkl
amends "$PKL_PATH/Config.pkl"
hooks {
    ["check"] { steps { ["a"] { check = "echo some diagnostic && exit 1" } } }
}
EOF
    git add hk.pkl
    run hk check --silent
    assert_failure
    refute_output --partial "some diagnostic"
    refute_output --partial "output:"
}

@test "init --quiet suppresses info messages" {
    run hk init --force --quiet
    assert_success
    refute_output --partial "Created"
    refute_output --partial "Detected"
}

@test "HK_QUIET=1 keeps a successful check quiet" {
    cat <<EOF > hk.pkl
amends "$PKL_PATH/Config.pkl"
hooks {
    ["check"] { steps { ["a"] { check = "echo checking {{files}}" } } }
}
EOF
    git add hk.pkl
    HK_QUIET=1 run hk check
    assert_success
    assert_output ""
}

@test "HK_QUIET=1 still shows failed step diagnostics" {
    cat <<EOF > hk.pkl
amends "$PKL_PATH/Config.pkl"
hooks {
    ["check"] { steps { ["a"] { check = "echo some diagnostic && exit 1" } } }
}
EOF
    git add hk.pkl
    HK_QUIET=1 run hk check
    assert_failure
    assert_output --partial "some diagnostic"
    assert_output --partial "output.log"
}

@test "HK_QUIET=0 leaves output unchanged" {
    cat <<EOF > hk.pkl
amends "$PKL_PATH/Config.pkl"
hooks {
    ["check"] { steps { ["a"] { check = "echo checking {{files}}" } } }
}
EOF
    git add hk.pkl
    HK_QUIET=0 run hk check
    assert_success
    assert_output --partial "checking"
}

@test "--verbose overrides HK_QUIET" {
    cat <<EOF > hk.pkl
amends "$PKL_PATH/Config.pkl"
hooks {
    ["check"] { steps { ["a"] { check = "echo checking {{files}}" } } }
}
EOF
    git add hk.pkl
    HK_QUIET=1 run hk check --verbose
    assert_success
    assert_output --partial "checking"
}

@test "git config hk.quiet quiets a pre-commit hook" {
    cat <<EOF > hk.pkl
amends "$PKL_PATH/Config.pkl"
hooks {
    ["pre-commit"] { steps { ["a"] { check = "echo checking {{files}}" } } }
}
EOF
    hk install
    git config hk.quiet true
    git add hk.pkl
    run git commit -m "quiet commit"
    assert_success
    refute_output --partial "checking"
    refute_output --partial "Fetching staged files"
}

@test "HK_QUIET survives hk.pkl exporting HK_QUIET=0 when hook settings reload" {
    cat <<EOF > hk.pkl
amends "$PKL_PATH/Config.pkl"
env { ["HK_QUIET"] = "0" }
hooks {
    ["check"] {
        jobs = 2
        steps { ["a"] { check = "echo checking >&2" } }
    }
}
EOF
    git add hk.pkl
    HK_QUIET=1 run hk check
    assert_success
    assert_output ""
}
