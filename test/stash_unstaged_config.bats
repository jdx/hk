#!/usr/bin/env mise run test:bats

setup() {
    load 'test_helper/common_setup'
    _common_setup
}

teardown() {
    _common_teardown
}

# A config whose step glob comes from an imported module, committed as
# `List("*.txt")`.
_commit_config() {
    cat <<PKL >hk.pkl
amends "$PKL_PATH/Config.pkl"
import "checks.pkl" as checks

hooks {
    ["pre-commit"] {
        stash = "git"
        steps {
            ["probe"] {
                glob = checks.patterns
                check = "echo PROBE"
            }
        }
    }
}
PKL
    cat <<PKL >checks.pkl
patterns = List("*.txt")
PKL
    git add hk.pkl checks.pkl
    git commit -m init
}

@test "stash warns when an imported config module has unstaged changes" {
    _commit_config
    echo 'patterns = List("*.md")' >checks.pkl
    echo hello >probe.md
    git add checks.pkl probe.md
    echo 'patterns = List("*.txt")' >checks.pkl

    run hk run pre-commit
    assert_success
    assert_output --partial "unstaged changes in"
    assert_output --partial "checks.pkl affect this run"
    # The working-tree config is restored
    run cat checks.pkl
    assert_output 'patterns = List("*.txt")'
}

@test "stash warns when hk.pkl has unstaged changes" {
    _commit_config
    echo hello >probe.txt
    git add probe.txt
    echo '// local edit' >>hk.pkl

    run hk run pre-commit
    assert_success
    assert_output --partial "hk.pkl affect this run"
}

@test "stash does not warn when only other files have unstaged changes" {
    _commit_config
    echo hello >probe.txt
    git add probe.txt
    echo more >>probe.txt

    run hk run pre-commit
    assert_success
    refute_output --partial "affect this run"
}

@test "unstaged config warning can be hidden" {
    _commit_config
    echo hello >probe.txt
    git add probe.txt
    echo '// local edit' >>hk.pkl

    HK_HIDE_WARNINGS=unstaged-config run hk run pre-commit
    assert_success
    refute_output --partial "affect this run"
}

@test "stash warns when an intent-to-add config module is imported" {
    cat <<PKL >hk.pkl
amends "$PKL_PATH/Config.pkl"
import "checks.pkl" as checks

hooks {
    ["pre-commit"] {
        stash = "git"
        steps {
            ["probe"] {
                glob = checks.patterns
                check = "echo PROBE"
            }
        }
    }
}
PKL
    git add hk.pkl
    git commit -m init
    cat <<PKL >checks.pkl
patterns = List("*.txt")
PKL
    git add -N checks.pkl
    echo hello >probe.txt
    git add probe.txt

    run hk run pre-commit
    assert_success
    assert_output --partial "checks.pkl affect this run"
    assert_file_exists checks.pkl
}

@test "stash warns when a config module matched by import* is deleted unstaged" {
    cat <<PKL >hk.pkl
amends "$PKL_PATH/Config.pkl"
import* "extra*.pkl" as extras

hooks {
    ["pre-commit"] {
        stash = "git"
        steps {
            ["probe"] {
                glob = "*.txt"
                check = if (extras.isEmpty) "echo NONE" else "echo SOME"
            }
        }
    }
}
PKL
    cat <<PKL >extra.pkl
name = "extra"
PKL
    git add hk.pkl extra.pkl
    git commit -m init
    rm extra.pkl
    echo hello >probe.txt
    git add probe.txt

    run hk run pre-commit
    assert_success
    assert_output --partial "NONE"
    assert_output --partial "extra.pkl affect this run"
    assert_file_not_exists extra.pkl
}

@test "stash does not warn when an unrelated symlink's unstaged target is a config module" {
    _commit_config
    echo other >other.txt
    ln -s checks.pkl link
    git add other.txt link
    git commit -m link
    ln -sfn other.txt link
    echo hello >probe.txt
    git add probe.txt

    run hk run pre-commit
    assert_success
    refute_output --partial "affect this run"
}

@test "stash warns when a config module symlink is retargeted unstaged" {
    _commit_config
    mv checks.pkl staged.pkl
    cp staged.pkl local.pkl
    echo '// local' >>local.pkl
    ln -s staged.pkl checks.pkl
    git add checks.pkl staged.pkl local.pkl
    git commit -m link
    ln -sfn local.pkl checks.pkl
    echo hello >probe.txt
    git add probe.txt

    run hk run pre-commit
    assert_success
    assert_output --partial "checks.pkl affect this run"
}

@test "stash warns when a second symlink to a config module is retargeted unstaged" {
    cat <<PKL >hk.pkl
amends "$PKL_PATH/Config.pkl"
import "a.pkl" as a
import "b.pkl" as b

hooks {
    ["pre-commit"] {
        stash = "git"
        steps {
            ["probe"] {
                glob = a.patterns + b.patterns
                check = "echo PROBE"
            }
        }
    }
}
PKL
    # Written under these names so the Apple Pkl check finds the imports.
    cat <<PKL >a.pkl
patterns = List("*.txt")
PKL
    cat <<PKL >b.pkl
patterns = List("*.md")
PKL
    mv a.pkl shared.pkl
    mv b.pkl other.pkl
    ln -s shared.pkl a.pkl
    ln -s other.pkl b.pkl
    git add .
    git commit -m init
    ln -sfn shared.pkl b.pkl
    echo hello >probe.txt
    git add probe.txt

    run hk run pre-commit
    assert_success
    assert_output --partial "b.pkl affect this run"
}

@test "stash warns when a link in the middle of a config symlink chain is retargeted unstaged" {
    _commit_config
    mv checks.pkl staged.pkl
    cp staged.pkl local.pkl
    echo '// local' >>local.pkl
    ln -s staged.pkl middle.pkl
    ln -s middle.pkl checks.pkl
    git add .
    git commit -m link
    ln -sfn local.pkl middle.pkl
    echo hello >probe.txt
    git add probe.txt

    run hk run pre-commit
    assert_success
    assert_output --partial "middle.pkl affect this run"
}

@test "stash warns when a local config override is deleted unstaged" {
    _commit_config
    cp hk.pkl hk.local.pkl
    git add hk.local.pkl
    git commit -m local
    rm hk.local.pkl
    echo hello >probe.txt
    git add probe.txt

    run hk run pre-commit
    assert_success
    assert_output --partial "hk.local.pkl affect this run"
    assert_file_not_exists hk.local.pkl
}

# A config that runs a probe, committed at the given path.
_commit_probe_config() {
    mkdir -p "$(dirname "$1")"
    cat <<PKL >"$1"
amends "$PKL_PATH/Config.pkl"

hooks {
    ["pre-commit"] {
        stash = "git"
        steps {
            ["probe"] {
                glob = "**/*.txt"
                check = "echo PROBE"
            }
        }
    }
}
PKL
    git add "$1"
}

@test "stash warns when a root override of a .config config is deleted unstaged" {
    _commit_probe_config .config/hk.pkl
    _commit_probe_config hk.local.pkl
    git commit -m init
    rm hk.local.pkl
    echo hello >probe.txt
    git add probe.txt

    run hk run pre-commit
    assert_success
    assert_output --partial "hk.local.pkl affect this run"
}

@test "stash warns when a subdirectory's config is deleted unstaged" {
    _commit_probe_config hk.pkl
    _commit_probe_config sub/hk.pkl
    git commit -m init
    rm sub/hk.pkl
    echo hello >sub/probe.txt
    git add sub/probe.txt

    cd sub
    run hk run pre-commit
    assert_success
    assert_output --partial "sub/hk.pkl affect this run"
}

@test "stash warns when a subproject's config override is deleted unstaged" {
    cat <<PKL >hk.pkl
amends "$PKL_PATH/Config.pkl"
subprojects = List("sub")

hooks {
    ["pre-commit"] {
        stash = "git"
    }
}
PKL
    git add hk.pkl
    _commit_probe_config sub/hk.pkl
    _commit_probe_config sub/hk.local.pkl
    git commit -m init
    rm sub/hk.local.pkl
    echo hello >sub/probe.txt
    git add sub/probe.txt

    run hk run pre-commit
    assert_success
    assert_output --partial "sub/hk.local.pkl affect this run"
}
