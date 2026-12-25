#!/usr/bin/env bats

setup() {
    load 'test_helper/common_setup'
    _common_setup
}
teardown() {
    _common_teardown
}

@test "util check-vcs-permalinks - passes permalinks, tags and links without a line" {
    cat > links.md <<'MD'
https://github.com/jdx/hk/blob/94ef132/src/main.rs#L1
https://github.com/jdx/hk/blob/v1.0.0/src/main.rs#L1
https://github.com/jdx/hk/blob/main/src/main.rs
MD
    run hk util check-vcs-permalinks links.md
    assert_success
    refute_output
}

@test "util check-vcs-permalinks - detects a link to a line on a branch" {
    printf 'intro\nsee https://github.com/jdx/hk/blob/main/src/main.rs#L10-L20 here\n' > links.md
    run hk util check-vcs-permalinks links.md
    assert_failure
    assert_line 'links.md:2:5: link to a line on a branch, not a permalink: https://github.com/jdx/hk/blob/main/src/main.rs#L10-L20'
    assert_output --partial 'Press y on the GitHub page to get a permalink'
}

@test "util check-vcs-permalinks - checks additional domains" {
    echo 'https://git.example.com/a/b/blob/main/c.rs#L1' > links.md
    run hk util check-vcs-permalinks links.md
    assert_success

    run hk util check-vcs-permalinks --additional-github-domain git.example.com links.md
    assert_failure
    assert_output --partial 'links.md:1:1: link to a line on a branch'
}

@test "util check-vcs-permalinks - builtin integration" {
    cat > hk.pkl <<HK
amends "$PKL_PATH/Config.pkl"
import "$PKL_PATH/Builtins.pkl"

hooks {
    ["check"] {
        steps {
            ["permalinks"] = Builtins.check_vcs_permalinks
        }
    }
}
HK

    echo 'https://github.com/jdx/hk/blob/main/src/main.rs#L1' > bad.md
    echo 'https://github.com/jdx/hk/blob/94ef132/src/main.rs#L1' > good.md
    git add -A

    run hk check --all
    assert_failure
    assert_output --partial 'bad.md:1:1: link to a line on a branch'
    refute_output --partial 'good.md:'
}

@test "check_vcs_permalinks builtin checks a file named like an option" {
    cat <<EOF > hk.pkl
amends "$PKL_PATH/Config.pkl"
import "$PKL_PATH/Builtins.pkl"
hooks {
    ["check"] { steps { ["permalinks"] = Builtins.check_vcs_permalinks } }
}
EOF
    echo "https://github.com/jdx/hk/blob/main/README.md#L1" > ./--help
    git add -A
    run hk check --all
    assert_failure
    assert_output --partial "link to a line on a branch"
}
