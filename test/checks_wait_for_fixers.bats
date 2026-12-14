setup() {
    load 'test_helper/common_setup'
    _common_setup
}

teardown() {
    _common_teardown
}

# In a fix run, a step that only checks starts once no fixer is left on its
# files, so it checks what the run leaves behind.

# Commit the configuration and stage a.txt and b.txt.
_stage_files() {
    git add hk.pkl
    git commit -qm "initial commit"
    echo a > a.txt
    echo b > b.txt
    git add a.txt b.txt
}

# `lint` records b.txt as it finds it. `slow` holds a.txt for a second, which
# keeps `all`, a fixer of both files, from starting; b.txt is free meanwhile.
_slow_fixer_config() {
    cat <<EOF > hk.pkl
amends "$PKL_PATH/Config.pkl"
local linters = new Mapping<String, Step> {
    ["lint"] {
        glob = "b.txt"
        check = "cat {{files}} > '$BATS_TEST_TMPDIR/seen'"
    }
    ["slow"] {
        glob = "a.txt"
        fix = "sleep 1"
    }
    ["all"] {
        glob = "*.txt"
        fix = "for f in {{files}}; do echo fixed >> \"\$f\"; done"
    }
}
hooks {
    ["check"] { steps = linters }
    ["fix"] { fix = true; steps = linters }
    ["pre-commit"] { fix = true; steps = linters }
}
EOF
    _stage_files
}

@test "a check waits for a fixer of its files that cannot start yet" {
    _slow_fixer_config

    hk fix
    assert_equal "$(cat "$BATS_TEST_TMPDIR/seen")" "$(printf 'b\nfixed')"
}

@test "a read-only check waits for a fixer of its files that cannot start yet" {
    cat <<EOF > hk.pkl
amends "$PKL_PATH/Config.pkl"
local linters = new Mapping<String, Step> {
    ["lint"] {
        glob = "b.txt"
        check = new CommandSpec { command = "cat {{files}} > '$BATS_TEST_TMPDIR/seen'"; effect = "read" }
    }
    ["slow"] {
        glob = "a.txt"
        fix = "sleep 1"
    }
    ["all"] {
        glob = "*.txt"
        fix = "for f in {{files}}; do echo fixed >> \"\$f\"; done"
    }
}
hooks { ["fix"] { fix = true; steps = linters } }
EOF
    _stage_files

    hk fix
    assert_equal "$(cat "$BATS_TEST_TMPDIR/seen")" "$(printf 'b\nfixed')"
}

@test "the pre-commit hook checks files after their fixers" {
    _slow_fixer_config
    hk install

    git commit -qm "add files"
    assert_equal "$(cat "$BATS_TEST_TMPDIR/seen")" "$(printf 'b\nfixed')"
}

@test "a step that lists failing files waits for fixers when it checks first" {
    # A hook that stages fixes runs `check_list_files` first for a step whose
    # files have unstaged changes, even when the step has nothing to fix with.
    cat <<EOF > hk.pkl
amends "$PKL_PATH/Config.pkl"
local linters = new Mapping<String, Step> {
    ["lint"] {
        glob = "b.txt"
        check_list_files = "cat {{files}} > '$BATS_TEST_TMPDIR/seen'"
    }
    ["slow"] {
        glob = "a.txt"
        fix = "sleep 1"
    }
    ["all"] {
        glob = "*.txt"
        fix = "for f in {{files}}; do echo fixed >> \"\$f\"; done"
    }
}
hooks { ["pre-commit"] { fix = true; stash = "none"; steps = linters } }
EOF
    _stage_files
    echo unstaged >> b.txt

    hk run pre-commit
    assert_equal "$(cat "$BATS_TEST_TMPDIR/seen")" "$(printf 'b\nunstaged\nfixed')"
}

@test "hk check does not wait for fixers" {
    _slow_fixer_config

    hk check
    assert_equal "$(cat "$BATS_TEST_TMPDIR/seen")" "b"
    assert_equal "$(cat b.txt)" "b"
}

@test "a check runs alongside a fixer of other files" {
    # The fixer succeeds only if the check has run by the time it gives up.
    cat <<EOF > hk.pkl
amends "$PKL_PATH/Config.pkl"
local linters = new Mapping<String, Step> {
    ["lint"] {
        glob = "b.txt"
        check = "touch '$BATS_TEST_TMPDIR/linted'"
    }
    ["fmt"] {
        glob = "a.txt"
        fix = "for i in 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18 19 20; do test -f '$BATS_TEST_TMPDIR/linted' && exit 0; sleep 0.5; done; exit 1"
    }
}
hooks { ["fix"] { fix = true; steps = linters } }
EOF
    _stage_files

    hk fix
}

@test "a fixer that depends on a check runs after it, and other fixers before it" {
    cat <<EOF > hk.pkl
amends "$PKL_PATH/Config.pkl"
local linters = new Mapping<String, Step> {
    ["lint"] {
        glob = "*.txt"
        check = "cat {{files}} > '$BATS_TEST_TMPDIR/seen'"
    }
    ["after"] {
        glob = "*.txt"
        depends = "lint"
        fix = "for f in {{files}}; do echo after >> \"\$f\"; done"
    }
    ["before"] {
        glob = "*.txt"
        fix = "sleep 1; for f in {{files}}; do echo before >> \"\$f\"; done"
    }
}
hooks { ["fix"] { fix = true; steps = linters } }
EOF
    _stage_files

    hk fix
    assert_equal "$(cat "$BATS_TEST_TMPDIR/seen")" "$(printf 'a\nbefore\nb\nbefore')"
    assert_equal "$(cat a.txt)" "$(printf 'a\nbefore\nafter')"
}

@test "a fixer that depends on a fixer behind a check does not hold the check up" {
    cat <<EOF > hk.pkl
amends "$PKL_PATH/Config.pkl"
local linters = new Mapping<String, Step> {
    ["lint"] {
        glob = "*.txt"
        check = "cat {{files}} > '$BATS_TEST_TMPDIR/seen'"
    }
    ["after"] {
        glob = "*.txt"
        depends = "lint"
        fix = "for f in {{files}}; do echo after >> \"\$f\"; done"
    }
    ["last"] {
        glob = "*.txt"
        depends = "after"
        fix = "for f in {{files}}; do echo last >> \"\$f\"; done"
    }
}
hooks { ["fix"] { fix = true; steps = linters } }
EOF
    _stage_files

    hk fix
    assert_equal "$(cat "$BATS_TEST_TMPDIR/seen")" "$(printf 'a\nb')"
    assert_equal "$(cat a.txt)" "$(printf 'a\nafter\nlast')"
}

@test "a check waits for a fixer that depends on another check" {
    # `after` cannot start until the slow `lint` is done. `other` waits for
    # it all the same, and `lint` does not.
    cat <<EOF > hk.pkl
amends "$PKL_PATH/Config.pkl"
local linters = new Mapping<String, Step> {
    ["lint"] {
        glob = "*.txt"
        check = "sleep 1; cat {{files}} > '$BATS_TEST_TMPDIR/seen-lint'"
    }
    ["after"] {
        glob = "*.txt"
        depends = "lint"
        fix = "for f in {{files}}; do echo after >> \"\$f\"; done"
    }
    ["other"] {
        glob = "*.txt"
        check = "cat {{files}} > '$BATS_TEST_TMPDIR/seen-other'"
    }
}
hooks { ["fix"] { fix = true; steps = linters } }
EOF
    _stage_files

    hk fix
    assert_equal "$(cat "$BATS_TEST_TMPDIR/seen-lint")" "$(printf 'a\nb')"
    assert_equal "$(cat "$BATS_TEST_TMPDIR/seen-other")" "$(printf 'a\nafter\nb\nafter')"
}

@test "checks whose fixers depend on each other's check all finish" {
    # `first` waits for `after-second`, which waits for `second`. `second`
    # does not wait for `after-first` in turn, or nothing could start.
    cat <<EOF > hk.pkl
amends "$PKL_PATH/Config.pkl"
local linters = new Mapping<String, Step> {
    ["first"] {
        glob = "*.txt"
        check = "cat {{files}} > '$BATS_TEST_TMPDIR/seen-first'"
    }
    ["second"] {
        glob = "*.txt"
        check = "cat {{files}} > '$BATS_TEST_TMPDIR/seen-second'"
    }
    ["after-second"] {
        glob = "*.txt"
        depends = "second"
        fix = "for f in {{files}}; do echo after-second >> \"\$f\"; done"
    }
    ["after-first"] {
        glob = "*.txt"
        depends = "first"
        fix = "for f in {{files}}; do echo after-first >> \"\$f\"; done"
    }
}
hooks { ["fix"] { fix = true; steps = linters } }
EOF
    _stage_files

    hk fix
    assert_equal "$(cat "$BATS_TEST_TMPDIR/seen-second")" "$(printf 'a\nb')"
    assert_equal "$(cat "$BATS_TEST_TMPDIR/seen-first")" "$(printf 'a\nafter-second\nb\nafter-second')"
    assert_equal "$(cat a.txt)" "$(printf 'a\nafter-second\nafter-first')"
}

@test "a check that shares no file with a fixer does not cost another check its fixer" {
    # `first` and `after-second` have no file in common, so nothing keeps
    # `second` from waiting for `after-first`, the fixer of its file, which
    # cannot start until the slow `first` is done.
    cat <<EOF > hk.pkl
amends "$PKL_PATH/Config.pkl"
local linters = new Mapping<String, Step> {
    ["first"] {
        glob = "a.txt"
        check = "sleep 1"
    }
    ["second"] {
        glob = "b.txt"
        check = "cat {{files}} > '$BATS_TEST_TMPDIR/seen-second'"
    }
    ["after-second"] {
        glob = "c.txt"
        depends = "second"
        fix = "for f in {{files}}; do echo after-second >> \"\$f\"; done"
    }
    ["after-first"] {
        glob = "b.txt"
        depends = "first"
        fix = "for f in {{files}}; do echo after-first >> \"\$f\"; done"
    }
}
hooks { ["fix"] { fix = true; steps = linters } }
EOF
    _stage_files
    echo c > c.txt
    git add c.txt

    hk fix
    assert_equal "$(cat "$BATS_TEST_TMPDIR/seen-second")" "$(printf 'b\nafter-first')"
    assert_equal "$(cat c.txt)" "$(printf 'c\nafter-second')"
}

@test "a check runs after a fixer of its files fails" {
    cat <<EOF > hk.pkl
amends "$PKL_PATH/Config.pkl"
fail_fast = false
local linters = new Mapping<String, Step> {
    ["lint"] {
        glob = "*.txt"
        check = "touch '$BATS_TEST_TMPDIR/linted'"
    }
    ["fmt"] {
        glob = "*.txt"
        fix = "sleep 1; exit 1"
    }
}
hooks { ["fix"] { fix = true; steps = linters } }
EOF
    _stage_files

    run hk fix
    assert_failure
    assert_file_exists "$BATS_TEST_TMPDIR/linted"
}

@test "a check does not wait for a fixer that is skipped" {
    cat <<EOF > hk.pkl
amends "$PKL_PATH/Config.pkl"
local linters = new Mapping<String, Step> {
    ["lint"] {
        glob = "*.txt"
        check = "touch '$BATS_TEST_TMPDIR/linted'"
    }
    ["fmt"] {
        glob = "*.txt"
        condition = "false"
        fix = "exit 1"
    }
    ["slow"] {
        glob = "*.txt"
        profiles = List("slow")
        fix = "exit 1"
    }
}
hooks { ["fix"] { fix = true; steps = linters } }
EOF
    _stage_files

    hk fix
    assert_file_exists "$BATS_TEST_TMPDIR/linted"
}

@test "a stomp check does not wait for fixers" {
    # The fixer succeeds only if the check has run by the time it gives up.
    cat <<EOF > hk.pkl
amends "$PKL_PATH/Config.pkl"
local linters = new Mapping<String, Step> {
    ["lint"] {
        glob = "*.txt"
        stomp = true
        check = "touch '$BATS_TEST_TMPDIR/linted'"
    }
    ["fmt"] {
        glob = "*.txt"
        fix = "for i in 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18 19 20; do test -f '$BATS_TEST_TMPDIR/linted' && exit 0; sleep 0.5; done; exit 1"
    }
}
hooks { ["fix"] { fix = true; steps = linters } }
EOF
    _stage_files

    hk fix
}

@test "a stomp check does not cost another check its fixer" {
    # `first` waits for no fixer, so nothing keeps `second` from waiting for
    # `after-first`, which cannot start until the slow `first` is done.
    cat <<EOF > hk.pkl
amends "$PKL_PATH/Config.pkl"
local linters = new Mapping<String, Step> {
    ["first"] {
        glob = "*.txt"
        stomp = true
        check = "sleep 1"
    }
    ["second"] {
        glob = "*.txt"
        check = "cat {{files}} > '$BATS_TEST_TMPDIR/seen-second'"
    }
    ["after-second"] {
        glob = "*.txt"
        depends = "second"
        fix = "for f in {{files}}; do echo after-second >> \"\$f\"; done"
    }
    ["after-first"] {
        glob = "*.txt"
        depends = "first"
        fix = "for f in {{files}}; do echo after-first >> \"\$f\"; done"
    }
}
hooks { ["fix"] { fix = true; steps = linters } }
EOF
    _stage_files

    hk fix
    assert_equal "$(cat "$BATS_TEST_TMPDIR/seen-second")" "$(printf 'a\nafter-first\nb\nafter-first')"
    assert_equal "$(cat a.txt)" "$(printf 'a\nafter-first\nafter-second')"
}

@test "each batch of a check waits only for the fixer batch of its files" {
    # Two batches of four files. The fixer's batch with a1.txt succeeds only
    # once the other batch's b1.txt has been checked, so that check must not
    # wait for the whole fixer step.
    export HK_JOBS=8
    cat <<EOF > hk.pkl
amends "$PKL_PATH/Config.pkl"
local linters = new Mapping<String, Step> {
    ["lint"] {
        glob = "*.txt"
        batch = true
        check = "for f in {{files}}; do cat \"\$f\" > '$BATS_TEST_TMPDIR/seen-'\"\$f\"; done"
    }
    ["fmt"] {
        glob = "*.txt"
        batch = true
        fix = "./fmt.sh {{files}}"
    }
}
hooks { ["fix"] { fix = true; steps = linters } }
EOF
    cat <<SCRIPT > fmt.sh
#!/bin/bash
case " \$* " in
*" a1.txt "*)
    for _ in \$(seq 20); do
        test -f '$BATS_TEST_TMPDIR/seen-b1.txt' && break
        sleep 0.5
    done
    test -f '$BATS_TEST_TMPDIR/seen-b1.txt' || exit 1
    ;;
esac
for f; do echo fixed >> "\$f"; done
SCRIPT
    chmod +x fmt.sh
    git add fmt.sh
    _stage_files
    git rm -q --cached a.txt b.txt
    rm a.txt b.txt
    for f in a1 a2 a3 a4 b1 b2 b3 b4; do echo "$f" > "$f.txt"; done
    git add ./*.txt

    hk fix
    assert_equal "$(cat "$BATS_TEST_TMPDIR/seen-a1.txt")" "$(printf 'a1\nfixed')"
    assert_equal "$(cat "$BATS_TEST_TMPDIR/seen-b1.txt")" "$(printf 'b1\nfixed')"
}
