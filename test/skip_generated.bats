#!/usr/bin/env bats

setup() {
    load 'test_helper/common_setup'
    _common_setup
    cat <<PKL > hk.pkl
amends "$PKL_PATH/Config.pkl"
hooks {
    ["check"] {
        steps {
            ["format"] { glob = "*.md"; check = "echo format: {{files}}" }
            ["secrets"] { glob = "*.md"; allow_generated = true; check = "echo secrets: {{files}}" }
        }
    }
}
PKL
    echo '/skills/** linguist-generated' > .gitattributes
    mkdir skills
    echo a > skills/generated.md
    echo b > written.md
    git add -A
}
teardown() {
    _common_teardown
}

@test "generated files are checked by default" {
    run hk check --all
    assert_success
    assert_output --partial 'format: skills/generated.md written.md'
}

@test "skip_generated skips them unless the step allows them" {
    echo 'skip_generated = true' >> hk.pkl
    run hk check --all
    assert_success
    assert_output --partial 'format: written.md'
    assert_output --partial 'secrets: skills/generated.md written.md'
}

@test "HK_SKIP_GENERATED and git config turn it on" {
    HK_SKIP_GENERATED=1 run hk check --all
    assert_success
    assert_output --partial 'format: written.md'

    git config hk.skipGenerated true
    run hk check --all
    assert_success
    assert_output --partial 'format: written.md'
}

@test "linguist-generated=false and -linguist-generated are not generated" {
    echo 'skills/generated.md linguist-generated=false' >> .gitattributes
    echo 'skip_generated = true' >> hk.pkl
    run hk check --all
    assert_output --partial 'format: skills/generated.md written.md'

    echo 'skills/generated.md -linguist-generated' >> .gitattributes
    run hk check --all
    assert_output --partial 'format: skills/generated.md written.md'
}

@test "allow_generated = false skips them without the setting" {
    sed -i.bak 's/check = "echo format/allow_generated = false; check = "echo format/' hk.pkl
    run hk check --all
    assert_success
    assert_output --partial 'format: written.md'
}
