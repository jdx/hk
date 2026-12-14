#!/usr/bin/env bats

setup() {
    load 'test_helper/common_setup'
    _common_setup

    # A linter that reports each TODO line as a gcc-style warning.
    cat <<'EOF' > lint.sh
#!/bin/sh
status=0
for f in "$@"; do
    grep -n TODO "$f" | while IFS=: read -r line rest; do
        echo "$f:$line:1: warning: found a TODO [todo]"
    done
    grep -q TODO "$f" && status=1
done
exit $status
EOF
    # A formatter whose check_diff prints a patch that uppercases "hello".
    cat <<'EOF' > fmt.sh
#!/bin/sh
for f in "$@"; do
    if grep -q hello "$f"; then
        # A temporary file of its own: a check and a formatting request can
        # run this on the same file at once.
        formatted="$(mktemp)"
        sed 's/hello/HELLO/g' "$f" > "$formatted"
        diff -u --label "a/$f" --label "b/$f" "$f" "$formatted"
        rm -f "$formatted"
        exit 1
    fi
done
EOF
    chmod +x lint.sh fmt.sh
    cat <<EOF > hk.pkl
amends "$PKL_PATH/Config.pkl"
hooks {
    ["check"] {
        steps {
            ["todo"] { glob = "*.txt"; check = "./lint.sh {{files}}"; diagnostic_format = "gcc" }
            ["upper"] { glob = "*.txt"; check = "! grep -q hello {{files}}"; check_diff = "./fmt.sh {{files}}" }
            ["subfmt"] { dir = "sub"; glob = "*.up"; check = "! grep -q hello {{files}}"; check_diff = "../fmt.sh {{files}}" }
            ["badfmt"] { glob = List("*.bad", "*.mix"); check_diff = "echo cannot parse; exit 2" }
            ["mixfmt"] { glob = "*.mix"; check_diff = "./fmt.sh {{files}}" }
            ["nofmt"] { glob = "*.md"; check = "echo nope; exit 1" }
            ["sleepy"] {
                glob = "*.slow"
                check = "if grep -q wait {{files}}; then sleep 120 & echo \$! > sleep.pid; wait; fi; echo done \$(cat {{files}}); exit 1"
            }
        }
    }
}
EOF
    printf 'one\nTODO two\n' > a.txt
    printf '# notes\n' > notes.md
    printf 'fn main() {}\n' > plain.rs
    # A root file named like the one the `sub` step formats.
    mkdir sub
    printf 'hello\n' > sub/main.up
    printf 'hello\n' > main.up
    printf 'x\n' > broken.bad
    printf 'hello\n' > both.mix
    git add -A
    git commit -qm init
}

teardown() {
    _common_teardown
}

@test "lsp publishes diagnostics, clears them, and formats from check_diff" {
    run python3 "$PROJECT_ROOT/test/test_helper/lsp_client.py" lifecycle
    assert_success
    assert_output "initialized hk
diagnostic line=1 message=found a TODO
cleared after save
failed formatter check: hk: step \`upper\` failed
formatting edit replaces line 3 with HELLO
code action: Apply hk check_diff fixes
dirty buffer refused: hk formats the saved file: save it, then format again
cleared on close
exited 0"
    # Checking and formatting never changed the file the editor did not save.
    run cat a.txt
    assert_output "one
two
hello"
}

@test "lsp handles failing steps without a format, unselected files, and files outside a project" {
    outside="$(temp_make)"
    printf 'TODO\n' > "$outside/elsewhere.txt"
    OUTSIDE_FILE="$outside/elsewhere.txt" run python3 "$PROJECT_ROOT/test/test_helper/lsp_client.py" unselected
    assert_success
    assert_output "initialized hk
failed step without diagnostic_format: hk: step \`nofmt\` failed:
unselected file: no diagnostics, no edits
outside file: no diagnostics, no edits
exited 0"
}

@test "lsp re-checks open files when hk.pkl changes" {
    run python3 "$PROJECT_ROOT/test/test_helper/lsp_client.py" reload
    assert_success
    assert_output "initialized hk
reloaded config: finding cleared
broken config shown as an error
exited 0"
}

@test "lsp stops a running check when the file is saved again" {
    run python3 "$PROJECT_ROOT/test/test_helper/lsp_client.py" supersede
    assert_success
    assert_output "initialized hk
second save superseded the running check
superseded step stopped
exited 0"
}

@test "lsp formats with the patch of a step that runs in a dir" {
    run python3 "$PROJECT_ROOT/test/test_helper/lsp_client.py" subdir
    assert_success
    assert_output "initialized hk
formatting in a step dir edits sub/main.up
failed formatter: hk: step \`badfmt\` failed without a patch: cannot parse
another formatter failing does not drop this one's edit
exited 0"
}
