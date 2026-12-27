#!/usr/bin/env bats

setup() {
    load 'test_helper/common_setup'
    _common_setup
}

teardown() {
    _common_teardown
}

@test "a file named --help does not turn off a builtin check" {
    cat <<EOF > hk.pkl
amends "$PKL_PATH/Config.pkl"
import "$PKL_PATH/Builtins.pkl"
hooks {
    ["check"] {
        steps {
            ["trailing-whitespace"] = Builtins.trailing_whitespace
        }
    }
}
EOF
    echo a > ./--help
    echo b > ./-x
    git add .

    run hk check --all
    assert_success
    refute_output --partial "Usage:"

    echo 'trailing ' > bad.txt
    git add .
    run hk check --all
    assert_failure
    assert_output --partial "bad.txt"
}

@test "shell and argv commands get dash file names as paths" {
    cat <<'EOF' > capture
#!/bin/sh
out=$1; shift
printf '%s\n' "$@" > "$out"
EOF
    chmod +x capture
    cat <<EOF > hk.pkl
amends "$PKL_PATH/Config.pkl"
hooks {
    ["check"] {
        steps {
            ["shell"] {
                glob = "**/*.txt"
                check = "./capture shell.log {{files}}"
            }
            ["argv"] {
                glob = "**/*.txt"
                check = new Command { argv = List("./capture", "argv.log", "{{files}}") }
            }
            ["dir"] {
                dir = "sub"
                glob = "*.txt"
                check = "../capture ../dir.log {{files}}"
            }
        }
    }
}
EOF
    mkdir sub
    touch ./-x.txt a-b.txt sub/-y.txt
    git add .

    run hk check --all
    assert_success
    for log in shell.log argv.log; do
        run sort "$log"
        assert_output "$(printf '%s\n' ./-x.txt a-b.txt sub/-y.txt | sort)"
    done
    run cat dir.log
    assert_output "./-y.txt"
}

@test "check_diff and check_list_files still match dash file names" {
    cat <<'EOF' > differ
#!/bin/sh
printf -- '--- %s\n+++ %s\n@@ -1 +1 @@\n-bad\n+good\n' "$1" "$1"
exit 1
EOF
    cat <<'EOF' > fixer
#!/bin/sh
for f in "$@"; do echo good > "$f"; done
EOF
    chmod +x differ fixer
    cat <<EOF > hk.pkl
amends "$PKL_PATH/Config.pkl"
hooks {
    ["fix"] {
        fix = true
        steps {
            ["diff"] {
                glob = "*.diff"
                check_diff = "./differ {{files}}"
                fix = "exit 1"
            }
            ["list"] {
                glob = "*.list"
                check_list_files = "printf '%s\\\\n' {{files}}; exit 1"
                fix = "./fixer {{files}}"
            }
        }
    }
}
EOF
    echo bad > ./-a.diff
    echo bad > ./-b.list
    git add .

    run hk fix --all
    assert_success
    refute_output --partial "not in"
    run cat ./-a.diff ./-b.list
    assert_output "good
good"
}

@test "check-case-conflict compares ./-x with the name git lists" {
    echo a > ./-x
    git add .
    run hk util check-case-conflict -- ./-X
    assert_failure
    assert_output --partial "Case conflict"
    run hk util check-case-conflict -- ./-x
    assert_success
}
