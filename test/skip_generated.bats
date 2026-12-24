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

@test "a step left with only generated files does not run" {
    cat <<PKL > hk.pkl
amends "$PKL_PATH/Config.pkl"
skip_generated = true
hooks { ["check"] { steps { ["any"] { check = "echo ran: {{files}}" } } } }
PKL
    run hk check skills/generated.md
    assert_success
    refute_output --partial 'ran:'
}

@test "hk test ignores the attributes of the repository it runs in" {
    cat <<PKL > hk.pkl
amends "$PKL_PATH/Config.pkl"
skip_generated = true
hooks {
    ["check"] {
        steps {
            ["format"] {
                glob = "**/*.md"
                check = "echo format: {{files}}"
                tests {
                    ["sees its fixture"] {
                        write { ["skills/generated.md"] = "a" }
                        expect { stdout = "format: skills/generated.md" }
                    }
                }
            }
        }
    }
}
PKL
    run hk test --step format
    assert_success
}

@test "the staged .gitattributes decides after stashing" {
    cat <<PKL > hk.pkl
amends "$PKL_PATH/Config.pkl"
skip_generated = true
hooks {
    ["pre-commit"] {
        stash = "git"
        steps {
            ["format"] {
                glob = "*.md"
                check = new CommandSpec { command = "echo format: {{files}}"; effect = "read" }
            }
        }
    }
}
PKL
    git add hk.pkl
    git commit -qm init
    echo c >> written.md
    echo c >> skills/generated.md
    git add written.md skills/generated.md
    : > .gitattributes
    run hk run pre-commit --safe
    assert_success
    assert_output --partial 'format: written.md'
    refute_output --partial 'format: skills/generated.md'
}

@test "the large file check still sees generated files" {
    cat <<PKL > hk.pkl
amends "$PKL_PATH/Config.pkl"
import "$PKL_PATH/Builtins.pkl"
skip_generated = true
hooks { ["check"] { steps { ["large"] = Builtins.check_added_large_files } } }
PKL
    dd if=/dev/zero of=skills/large.bin bs=1024 count=501 2>/dev/null
    git add -A
    run hk check --all
    assert_failure
    assert_output --partial 'skills/large.bin'
}

@test "--safe vets what runs after stashing, not only what would have before" {
    cat <<PKL > hk.pkl
amends "$PKL_PATH/Config.pkl"
skip_generated = true
hooks {
    ["pre-commit"] {
        stash = "git"
        steps { ["unsafe"] { glob = "skills/*.md"; check = "echo ran: {{files}}" } }
    }
}
PKL
    : > .gitattributes
    git add -A
    git commit -qm init
    echo c >> skills/generated.md
    git add skills/generated.md
    echo '/skills/** linguist-generated' > .gitattributes
    run hk run pre-commit --safe
    assert_failure
    assert_output --partial 'unsafe'
    refute_output --partial 'ran: skills'
    # The stash is restored.
    assert_equal "$(cat .gitattributes)" '/skills/** linguist-generated'
}

@test "a generated binary or symlink alone does not run an unfiltered step" {
    cat <<PKL > hk.pkl
amends "$PKL_PATH/Config.pkl"
skip_generated = true
hooks { ["check"] { steps { ["any"] { check = "echo ran: {{files}}" } } } }
PKL
    printf 'a\0b' > skills/binary.bin
    ln -s generated.md skills/link.md
    run hk check skills/binary.bin
    assert_success
    refute_output --partial 'ran:'
    run hk check skills/link.md
    assert_success
    refute_output --partial 'ran:'
}

@test "--sandbox warns about what runs after stashing" {
    load 'test_helper/landlock'
    if [ "$(uname -s)" = Linux ] && [ "$(landlock_abi)" -lt 3 ]; then
        skip "this kernel cannot enforce the sandbox"
    fi
    cat <<PKL > hk.pkl
amends "$PKL_PATH/Config.pkl"
skip_generated = true
hooks {
    ["pre-commit"] {
        stash = "git"
        steps { ["unknown"] { glob = "skills/*.md"; check = "echo ran: {{files}}" } }
    }
}
PKL
    : > .gitattributes
    git add -A
    git commit -qm init
    echo c >> skills/generated.md
    git add skills/generated.md
    echo '/skills/** linguist-generated' > .gitattributes
    run hk run pre-commit --sandbox
    assert_output --partial 'run outside the sandbox: unknown.check'
}

@test "--safe vets a step whose only files are generated" {
    cat <<PKL > hk.pkl
amends "$PKL_PATH/Config.pkl"
skip_generated = true
hooks { ["check"] { steps { ["unknown"] { glob = "skills/*.md"; check = "echo ran" } } } }
PKL
    run hk check --safe skills/generated.md
    assert_failure
    assert_output --partial 'unknown.check'
}

@test "--safe vets the check-first commands of steps sharing generated files" {
    cat <<PKL > hk.pkl
amends "$PKL_PATH/Config.pkl"
skip_generated = true
hooks {
    ["fix"] {
        fix = true
        steps {
            ["a"] {
            glob = "skills/*.md"
            check_first = true
            check = "echo ran-check"
            fix = new CommandSpec { command = "echo ran-fix"; effect = "write" }
        }
            ["b"] {
            glob = "skills/*.md"
            check_first = true
            check = "echo ran-check"
            fix = new CommandSpec { command = "echo ran-fix"; effect = "write" }
        }
        }
    }
}
PKL
    echo '/skills/** linguist-generated' > .gitattributes
    run hk fix --safe skills/generated.md
    assert_failure
    assert_output --partial 'a.check'
}
