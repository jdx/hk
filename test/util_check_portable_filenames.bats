#!/usr/bin/env bats

setup() {
    load 'test_helper/common_setup'
    _common_setup
}
teardown() {
    _common_teardown
}

@test "util check-portable-filenames - passes portable names" {
    run hk util check-portable-filenames README.md src/main.rs console.log com10.txt
    assert_success
    refute_output
}

@test "util check-portable-filenames - detects reserved device names" {
    run hk util check-portable-filenames aux.txt docs/CON.md LPT1
    assert_failure
    assert_output --partial 'aux.txt: "aux" is a reserved device name on Windows'
    assert_output --partial 'docs/CON.md: "CON" is a reserved device name on Windows'
    assert_output --partial 'LPT1: "LPT1" is a reserved device name on Windows'
}

@test "util check-portable-filenames - detects characters Windows does not allow" {
    run hk util check-portable-filenames 'notes:draft.md' 'what?.txt' 'a|b'
    assert_failure
    assert_output --partial "notes:draft.md: contains ':', which Windows does not allow"
    assert_output --partial "what?.txt: contains '?', which Windows does not allow"
    assert_output --partial "a|b: contains '|', which Windows does not allow"
}

@test "util check-portable-filenames - escapes control characters" {
    run hk util check-portable-filenames "$(printf 'tab\there')"
    assert_failure
    assert_output --partial 'tab\there: contains control character \t, which Windows does not allow'
}

@test "util check-portable-filenames - detects trailing space or period" {
    run hk util check-portable-filenames 'file ' 'file.'
    assert_failure
    assert_output --partial 'file : ends with a space, which Windows does not allow'
    assert_output --partial 'file.: ends with a period, which Windows does not allow'
}

@test "util check-portable-filenames - reports a bad directory once" {
    run hk util check-portable-filenames aux/a.txt aux/b.txt
    assert_failure
    assert_line 'aux: "aux" is a reserved device name on Windows'
    refute_output --partial 'aux/'
}

@test "util check-portable-filenames - builtin integration" {
    cat > hk.pkl <<HK
amends "$PKL_PATH/Config.pkl"
import "$PKL_PATH/Builtins.pkl"

hooks {
    ["check"] {
        steps {
            ["portable-filenames"] = Builtins.check_portable_filenames
        }
    }
}
HK

    mkdir -p src/aux
    echo "content" > src/aux/mod.rs
    echo "content" > 'notes:draft.md'
    echo "content" > README.md
    git add -A

    run hk check --all
    assert_failure
    assert_output --partial 'src/aux: "aux" is a reserved device name on Windows'
    assert_output --partial "notes:draft.md: contains ':', which Windows does not allow"
    refute_output --partial 'README.md:'
}

@test "util check-portable-filenames - builtin checks binary files and symlinks" {
    cat > hk.pkl <<HK
amends "$PKL_PATH/Config.pkl"
import "$PKL_PATH/Builtins.pkl"

hooks {
    ["check"] {
        steps {
            ["portable-filenames"] = Builtins.check_portable_filenames
        }
    }
}
HK

    printf '\x00\x01\x02' > 'image?.bin'
    ln -s README.md 'link.'
    git add -A

    run hk check --all
    assert_failure
    assert_output --partial "image?.bin: contains '?', which Windows does not allow"
    assert_output --partial 'link.: ends with a period, which Windows does not allow'
}
