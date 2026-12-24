#!/usr/bin/env bats

# Git can refuse to write .git/config: Git 2.98+ does when the file is
# read-only, and every version does while config.lock exists. The lock is used
# here because it behaves the same on every Git version and for root.

setup() {
    load 'test_helper/common_setup'
    _common_setup
    cat <<EOF > hk.pkl
amends "$PKL_PATH/Config.pkl"
hooks {
    ["pre-commit"] { steps { ["a"] { check = "true" } } }
    ["pre-push"] { steps { ["a"] { check = "true" } } }
}
EOF
}

teardown() {
    _common_teardown
}

_require_config_hooks() {
    if ! git version | awk '{split($3,v,"."); exit !(v[1]>2 || (v[1]==2 && v[2]>=54))}'; then
        skip "git 2.54+ required for config-based hooks"
    fi
}

@test "install keeps the hook scripts when git cannot write its config" {
    _require_config_hooks
    hk install --legacy
    touch .git/config.lock

    run hk install
    assert_failure
    assert_output --partial "could not lock config file"
    assert_file_exists .git/hooks/pre-commit
    assert_file_exists .git/hooks/pre-push

    # Once git can write again, the scripts are replaced as usual.
    rm .git/config.lock
    hk install
    assert_file_not_exists .git/hooks/pre-commit
    assert_file_not_exists .git/hooks/pre-push
    run git config --local --get hook.hk-pre-push.event
    assert_success
    assert_output pre-push
}

@test "uninstall changes nothing when git cannot write its config" {
    _require_config_hooks
    hk install
    # A script next to the config hooks, as an older hk or Git can leave.
    printf '#!/bin/sh\ntest "${HK:-1}" = "0" || exec hk run pre-commit --from-hook "$@"\n' > .git/hooks/pre-commit
    before="$(cat .git/config)"
    touch .git/config.lock

    run hk uninstall
    assert_failure
    assert_file_exists .git/hooks/pre-commit
    assert_equal "$(cat .git/config)" "$before"

    rm .git/config.lock
    hk uninstall
    assert_file_not_exists .git/hooks/pre-commit
    run git config --local --get-regexp '^hook\.hk-'
    assert_failure
}

# A git where another process locks the config right after the first event's
# hook is written, and keeps it locked.
_fake_git_locking_after_pre_commit() {
    real_git="$(command -v git)"
    mkdir "$TEST_TEMP_DIR/bin"
    cat > "$TEST_TEMP_DIR/bin/git" <<EOF
#!/bin/sh
case "\$*" in
    "config --local hook.hk-pre-push.command "*) touch .git/config.lock ;;
esac
exec "$real_git" "\$@"
EOF
    chmod +x "$TEST_TEMP_DIR/bin/git"
}

# Each event must keep exactly one hook: a config hook next to a script that is
# still there would run hk twice.
_assert_one_hook_per_event() {
    for event in pre-commit pre-push; do
        hooks=0
        [ ! -x ".git/hooks/$event" ] || hooks=$((hooks + 1))
        [ -z "$(git config --local --get "hook.hk-$event.event")" ] || hooks=$((hooks + 1))
        assert_equal "$event $hooks" "$event 1"
    done
}

@test "install leaves one hook per event when the config gets locked partway" {
    _require_config_hooks
    hk install --legacy
    _fake_git_locking_after_pre_commit

    PATH="$TEST_TEMP_DIR/bin:$PATH" run hk install
    assert_failure
    assert_output --partial "could not lock config file"
    _assert_one_hook_per_event
    assert_file_not_exists .git/hooks/pre-commit
    assert_file_exists .git/hooks/pre-push

    # Running it again finishes the switch.
    rm .git/config.lock
    hk install
    _assert_one_hook_per_event
    assert_file_not_exists .git/hooks/pre-push
}

@test "install leaves no config hook beside a script it cannot delete" {
    _require_config_hooks
    hk install --legacy
    chmod a-w .git/hooks
    if touch .git/hooks/probe 2>/dev/null; then
        skip "this user can write to a read-only directory"
    fi

    run hk install
    chmod u+w .git/hooks
    assert_failure
    _assert_one_hook_per_event
    assert_file_exists .git/hooks/pre-commit
}

@test "install keeps the config hook when git does not run the script it cannot delete" {
    _require_config_hooks
    hk install --legacy
    git config core.hooksPath "$TEST_TEMP_DIR/other-hooks"
    chmod a-w .git/hooks
    if touch .git/hooks/probe 2>/dev/null; then
        skip "this user can write to a read-only directory"
    fi

    run hk install
    chmod u+w .git/hooks
    assert_failure
    run git config --local --get hook.hk-pre-commit.event
    assert_success
    assert_output pre-commit
}

@test "legacy install and uninstall keep config hooks when the hooks directory is unusable" {
    _require_config_hooks
    hk install
    before="$(cat .git/config)"
    if [ "$(id -u)" = 0 ]; then skip "root ignores directory permissions"; fi

    # Not listable: hk cannot tell which scripts are its own.
    chmod a-r .git/hooks
    run hk install --legacy
    assert_failure
    assert_equal "$(cat .git/config)" "$before"
    run hk uninstall
    assert_failure
    assert_equal "$(cat .git/config)" "$before"
    chmod u+r .git/hooks

    # Not writable: the new scripts cannot be created.
    chmod a-w .git/hooks
    run hk install --legacy
    assert_failure
    assert_equal "$(cat .git/config)" "$before"
    chmod u+w .git/hooks

    hk install --legacy
    _assert_one_hook_per_event
    assert_file_exists .git/hooks/pre-commit
    run find .git/hooks -name '.*hk-install*'
    assert_output ""
}
