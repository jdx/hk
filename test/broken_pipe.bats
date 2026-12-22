#!/usr/bin/env bats

setup() {
    load 'test_helper/common_setup'
    _common_setup
}

teardown() {
    _common_teardown
}

# Run hk with the given stream (1 or 2) piped to a reader that has already
# closed it, so hk's first write to that stream fails with EPIPE. hk starts only
# after the reader signals through the FIFO, so the order is deterministic.
# Prints hk's exit status; hk's other output stream goes to other.txt.
run_with_closed_reader() {
    local stream=$1
    shift
    mkfifo reader_closed
    local redirect='2>other.txt'
    [[ $stream == 2 ]] && redirect='2>&1 >other.txt'
    set +o pipefail
    {
        read -r _ <reader_closed
        eval 'exec hk "$@"' "$redirect"
    } | {
        exec 0<&-
        echo >reader_closed
    }
    echo "${PIPESTATUS[0]}"
}

@test "generated CLI output ignores a closed stdout reader" {
    for args in "--version" "--help" \
        "__complete_word__ --shell bash --line hk\ c --bash-word c"; do
        rm -f reader_closed
        # shellcheck disable=SC2086
        run run_with_closed_reader 1 $args
        assert_output "0"
        run cat other.txt
        refute_output --partial "panicked"
    done
}

@test "hk output exits like SIGPIPE when stdout's reader has gone" {
    for args in "usage" "completion bash"; do
        rm -f reader_closed
        # shellcheck disable=SC2086
        run run_with_closed_reader 1 $args
        assert_output "141"
        run cat other.txt
        refute_output --partial "panicked"
    done
}

@test "generated CLI errors keep their status when stderr's reader has gone" {
    run run_with_closed_reader 2 --no-such-flag
    assert_output "2"
}

# `ssh` sets O_NONBLOCK on the stderr pipe it shares with a `pre-push` hook, so
# a write to a full pipe fails with EAGAIN unless hk clears the flag.
@test "a non-blocking stderr pipe with a slow reader does not abort hk" {
    cat <<EOF >hk.pkl
amends "$PKL_PATH/Config.pkl"
hooks {
    ["check"] {
        steps {
            ["noisy"] { check = "seq -f 'line-%g-of-a-long-step-report-that-fills-the-pipe' 4000; exit 1" }
        }
    }
}
EOF
    cat <<'EOF' >nonblocking.py
import os, subprocess, threading, time

r, w = os.pipe()
os.set_blocking(w, False)
chunks = []

def slow_reader():
    while chunk := os.read(r, 4096):
        chunks.append(chunk)
        time.sleep(0.002)

t = threading.Thread(target=slow_reader)
t.start()
p = subprocess.run(
    ["hk", "check", "--all"], stdin=subprocess.DEVNULL, stdout=subprocess.DEVNULL, stderr=w
)
os.close(w)
t.join()
print("status", p.returncode)
print("last line printed", b"line-4000-of" in b"".join(chunks))
EOF
    git add hk.pkl
    run python3 nonblocking.py
    assert_success
    assert_line "status 1"
    assert_line "last line printed True"
}

# Each stream gets its own pipe, since clearing the flag through one fd of a
# shared pipe would clear it for the other too.
@test "hk clears O_NONBLOCK on stdout and on stderr" {
    cat <<'EOF' >flags.py
import os, subprocess

for stream in ("stdout", "stderr"):
    r, w = os.pipe()
    os.set_blocking(w, False)
    streams = {"stdout": subprocess.DEVNULL, "stderr": subprocess.DEVNULL, stream: w}
    subprocess.run(["hk", "version"], check=True, **streams)
    print(stream, "blocking", os.get_blocking(w))
EOF
    run python3 flags.py
    assert_success
    assert_line "stdout blocking True"
    assert_line "stderr blocking True"
}
