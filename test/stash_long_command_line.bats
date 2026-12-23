#!/usr/bin/env bats

# Windows limits a command line to 32,767 characters. A merge or a push can
# select hundreds of files, and `stash = "git"` put a pathspec for each of them
# on the command line of a single git command, so the hook failed with "The
# filename or extension is too long" (os error 206) before running a step.
#
# Other platforms allow far longer command lines, so a `git` wrapper on PATH
# rejects the ones Windows would.

setup() {
    load 'test_helper/common_setup'
    _common_setup
    cat <<EOF > hk.pkl
amends "$PKL_PATH/Config.pkl"
hooks {
  ["pre-commit"] {
    stash = "git"
    steps { ["ok"] { check = "echo step ran" } }
  }
}
EOF
    # Long enough that the pathspecs of all files are well over the limit
    DIR=packages/example/src/components/some-feature
    mkdir -p "$DIR"
    echo a > notes.txt
    git add hk.pkl notes.txt
    git commit -qm init

    mkdir "$TEST_TEMP_DIR/bin"
    cat <<EOF > "$TEST_TEMP_DIR/bin/git"
#!/usr/bin/env bash
line="git \$*"
if [ "\${#line}" -gt 32767 ]; then
    echo "command line too long: \${#line} characters" >&2
    exit 206
fi
exec "$(command -v git)" "\$@"
EOF
    chmod +x "$TEST_TEMP_DIR/bin/git"
}

teardown() {
    _common_teardown
}

# Writes $1 to each of the 800 files.
write_files() {
    for i in $(seq 1 800); do
        echo "$1" > "$DIR/file-$i.ts"
    done
}

# Runs hk with git held to the Windows command-line limit.
run_hk() {
    PATH="$TEST_TEMP_DIR/bin:$PATH" run hk run "$@"
}

# Every one of the 800 files holds $2 in the index ($1 = --cached) or in the
# worktree ($1 = --untracked, which searches untracked files too).
assert_all_files() {
    run bash -c "git grep $1 -l -e '^$2$' -- '$DIR' | wc -l"
    assert_output --regexp '^ *800$'
}

assert_no_stash() {
    run git for-each-ref refs/hk/stash
    assert_output ''
}

@test "stash = git takes more staged files than fit on one command line" {
    write_files staged
    git add packages
    echo unstaged >> notes.txt

    run_hk pre-commit
    assert_success
    assert_output --partial 'step ran'

    assert_all_files --cached staged
    run cat notes.txt
    assert_output $'a\nunstaged'
    assert_no_stash
}

@test "stash = git stashes more unstaged files than fit on one command line" {
    write_files base
    git add packages
    git commit -qm files
    write_files staged
    git add packages
    write_files unstaged

    run_hk pre-commit
    assert_success
    assert_output --partial 'step ran'

    assert_all_files --cached staged
    assert_all_files --untracked unstaged
    assert_no_stash
}

@test "stash = git stashes more reverted files than fit on one command line" {
    write_files base
    git add packages
    git commit -qm files
    write_files staged
    git add packages
    # The worktree matches HEAD again, so there is no HEAD-to-worktree diff
    write_files base
    # A staged edit that the worktree did not revert is left out of the stash
    git rm -q notes.txt

    run_hk pre-commit
    assert_success
    assert_output --partial 'step ran'

    assert_all_files --cached staged
    assert_all_files --untracked base
    run git diff --cached --name-status -- notes.txt
    assert_output $'D\tnotes.txt'
    assert_file_not_exists notes.txt
    assert_no_stash
}

@test "stash = git restores more files than fit on one command line without staging" {
    write_files staged
    git add packages
    write_files unstaged

    run_hk pre-commit --no-stage
    assert_success
    assert_output --partial 'step ran'

    assert_all_files --cached staged
    assert_all_files --untracked unstaged
    assert_no_stash
}

@test "stash = git reads one state of the index when files take several commands" {
    echo '*.ts text eol=lf' > .gitattributes
    git add .gitattributes
    git commit -qm attributes
    write_files staged
    git add packages
    # Line endings that only the bytes hk reads before stashing can bring back
    for i in $(seq 1 800); do
        printf 'one\r\ntwo\n' > "$DIR/file-$i.ts"
    done

    # Another git client takes the files out of the index after the first
    # listing of it, and puts them back before hk's next command
    mv "$TEST_TEMP_DIR/bin/git" "$TEST_TEMP_DIR/bin/git-limited"
    cat <<EOF > "$TEST_TEMP_DIR/bin/git"
#!/usr/bin/env bash
saved="$TEST_TEMP_DIR/saved-index"
if [[ "\$*" == "ls-files -s -z "* ]]; then
    "$TEST_TEMP_DIR/bin/git-limited" "\$@" || exit
    if [ ! -e "$TEST_TEMP_DIR/removed" ]; then
        touch "$TEST_TEMP_DIR/removed"
        cp .git/index "\$saved"
        env -u GIT_INDEX_FILE "$(command -v git)" rm -r -q -f --cached packages
    fi
    exit 0
fi
[ -e "\$saved" ] && mv "\$saved" .git/index
exec "$TEST_TEMP_DIR/bin/git-limited" "\$@"
EOF
    chmod +x "$TEST_TEMP_DIR/bin/git"

    run_hk pre-commit
    assert_success
    assert_file_exists "$TEST_TEMP_DIR/removed"

    for i in $(seq 1 800); do
        printf 'one\r\ntwo\n' | cmp - "$DIR/file-$i.ts"
    done
    assert_all_files --cached staged
    assert_no_stash
}
