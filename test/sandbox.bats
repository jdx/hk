#!/usr/bin/env bats

# `--sandbox` runs commands declared `effect = "read"` in an OS sandbox
# (Landlock and seccomp on Linux, Seatbelt on macOS).

setup() {
    load 'test_helper/common_setup'
    _common_setup
    case "$(uname -s)" in
        Linux | Darwin) ;;
        *) skip "the sandbox supports Linux and macOS" ;;
    esac
    # Whether the kernel can enforce the sandbox is asked of the kernel, not
    # of hk, so a broken launcher fails these tests instead of skipping them.
    if [ "$(uname -s)" = Linux ] && [ "$(landlock_abi)" -lt 3 ]; then
        skip "this kernel cannot enforce the sandbox"
    fi
}

teardown() {
    # A socket server a test started, if the test stopped before reaping it.
    if [ -n "${server:-}" ]; then
        kill "$server" 2>/dev/null || true
        wait "$server" 2>/dev/null || true
    fi
    # A repository a test made under /dev/shm.
    if [ -n "${shm_repo:-}" ]; then
        rm -rf "$shm_repo"
    fi
    # A socket directory a test made outside the bats temp directory.
    if [ -n "${sock_dir:-}" ]; then
        rm -rf "$sock_dir"
    fi
    _common_teardown
}

# landlock_abi: the Landlock ABI version the kernel reports, or 0. Asked with
# landlock_create_ruleset(NULL, 0, LANDLOCK_CREATE_RULESET_VERSION), syscall
# 444 on every architecture. Without python3 it falls back to asking hk.
landlock_abi() {
    if command -v python3 >/dev/null; then
        python3 -c 'import ctypes; print(max(ctypes.CDLL(None, use_errno=True).syscall(444, None, 0, 1), 0))'
    elif hk __sandbox-exec -- true 2>/dev/null; then
        echo 3
    else
        echo 0
    fi
}

# write_config STEP_BODY...: one `check` hook whose steps are the arguments.
write_config() {
    {
        echo "amends \"$PKL_PATH/Config.pkl\""
        echo 'hooks { ["check"] { steps {'
        printf '%s\n' "$@"
        echo '} } }'
    } >hk.pkl
    echo original >tracked.txt
    git add .
    git commit -qm init
}

@test "a read command cannot modify a tracked file" {
    write_config '["edit"] { check = new CommandSpec { command = "echo changed > tracked.txt"; effect = "read" } }'

    run hk check --all --sandbox
    assert_failure
    assert_output --partial "edit"
    assert_output --partial "read-only sandbox"
    assert_equal "$(cat tracked.txt)" original
}

@test "a read command cannot truncate, delete, rename, or add files" {
    write_config \
        '["truncate"] { check = new CommandSpec { command = "truncate -s 0 tracked.txt"; effect = "read" } }' \
        '["delete"] { check = new CommandSpec { command = "rm -f tracked.txt"; effect = "read" } }' \
        '["rename"] { check = new CommandSpec { command = "mv tracked.txt moved.txt"; effect = "read" } }' \
        '["create"] { check = new CommandSpec { command = "touch new.txt"; effect = "read" } }' \
        '["hook"] { check = new CommandSpec { command = "echo exit 1 > .git/hooks/pre-commit"; effect = "read" } }'

    run hk check --all --sandbox --no-fail-fast
    assert_failure
    assert_equal "$(cat tracked.txt)" original
    assert_file_not_exists moved.txt
    assert_file_not_exists new.txt
    assert_file_not_exists .git/hooks/pre-commit
}

@test "a read command cannot write to a tracked file through a hard link" {
    # A hard link into a writable directory would reach the same inode, so
    # the link itself has to be refused. `|| true` keeps going after a
    # refused ln to show the write cannot land either way.
    write_config \
        '["to_tmp"] { check = new CommandSpec { command = "ln tracked.txt \"$TMPDIR/l\" 2>&1 || true; echo changed > \"$TMPDIR/l\""; effect = "read" } }' \
        '["to_writable"] { sandbox_writable = List("cache"); check = new CommandSpec { command = "ln tracked.txt cache/l 2>&1 || true; echo changed > cache/l"; effect = "read" } }'

    run hk check --all --sandbox --no-fail-fast
    assert_equal "$(cat tracked.txt)" original
    # If ln was refused, the echo made a separate file.
    assert [ ! tracked.txt -ef cache/l ]

    # Without the sandbox the same commands change the tracked file.
    rm -f cache/l
    run hk check --all -S to_writable
    assert_equal "$(cat tracked.txt)" changed
}

@test "a grandchild that leaves the session cannot write either" {
    # The step exits at once. Its grandchild calls setsid, outlives the step,
    # then records that it ran (in a writable path) and tries to write.
    cat >detach.sh <<'EOF'
(perl -MPOSIX -e 'POSIX::setsid() or die; sleep 1; system("echo ran > proof/ran; echo changed > tracked.txt; echo changed > late.txt")' &)
EOF
    write_config '["detach"] {
        sandbox_writable = List("proof")
        check = new CommandSpec { command = "sh detach.sh"; effect = "read" }
    }'

    run hk check --all --sandbox
    assert_success
    sleep 3
    assert_file_exists proof/ran
    assert_equal "$(cat tracked.txt)" original
    assert_file_not_exists late.txt
}

@test "a read command can write to its temp directory and sandbox_writable paths" {
    write_config '["cache"] {
        sandbox_writable = List(".tool-cache")
        check = new CommandSpec {
            command = "echo a > \"$TMPDIR/scratch\" && cat \"$TMPDIR/scratch\" && echo b > .tool-cache/entry"
            effect = "read"
        }
    }'

    run hk check --all --sandbox
    assert_success
    assert_equal "$(cat .tool-cache/entry)" b
    assert_equal "$(cat tracked.txt)" original
}

@test "sandbox_writable refuses the work tree itself" {
    write_config '["wide"] {
        sandbox_writable = List(".")
        check = new CommandSpec { command = "echo changed > tracked.txt"; effect = "read" }
    }'

    run hk check --all --sandbox
    assert_failure
    assert_output --partial "contains the work tree"
    assert_equal "$(cat tracked.txt)" original
}

@test "a TMPDIR inside the work tree is refused" {
    write_config '["edit"] { check = new CommandSpec { command = "echo changed > \"$TMPDIR/../tracked.txt\""; effect = "read" } }'
    mkdir tmp

    TMPDIR="$PWD/tmp" run hk check --all --sandbox
    assert_failure
    assert_output --partial "is inside the work tree"
    assert_equal "$(cat tracked.txt)" original
}

@test "a TMPDIR elsewhere in the work tree is refused when run from a subdirectory" {
    write_config '["writer"] { check = new CommandSpec { command = "touch ran.txt"; effect = "write" } }'
    mkdir tmp sub
    root="$PWD"

    # hk moves to the work tree root before the first step, so preflight
    # checks TMPDIR against the root, not only the directory hk started in.
    cd sub
    TMPDIR="$root/tmp" run hk check --all --sandbox
    cd "$root"
    assert_failure
    assert_output --partial "is inside the work tree"
    assert_file_not_exists ran.txt
}

@test "a work tree under /dev/shm is refused" {
    [ "$(uname -s)" = Linux ] || skip "only Linux always allows /dev/shm"
    [ -d /dev/shm ] && [ -w /dev/shm ] || skip "/dev/shm is not writable"
    write_config '["writer"] { check = new CommandSpec { command = "touch ran.txt"; effect = "write" } }'
    shm_repo="$(mktemp -d /dev/shm/hk-sandbox-bats.XXXXXX)"
    cp -a . "$shm_repo"

    # Every sandboxed command may write under /dev/shm, so a work tree there
    # would be writable.
    cd "$shm_repo"
    run hk check --all --sandbox
    assert_failure
    assert_output --partial "which every sandboxed command can write to"
    assert_file_not_exists ran.txt
}

@test "a git directory outside the work tree is protected too" {
    # A sandbox_writable entry that contains the git directory is refused,
    # as one that contains the work tree is.
    write_config "[\"reader\"] { check = new CommandSpec { command = \"echo ran-ok\"; effect = \"read\" }; sandbox_writable = List(\"$BATS_TEST_TMPDIR/meta\") }"
    mkdir -p "$BATS_TEST_TMPDIR/meta"
    git init -q --separate-git-dir "$BATS_TEST_TMPDIR/meta/repo.git"

    run hk check --all --sandbox
    assert_failure
    assert_output --partial "contains the work tree or git directory $(cd "$BATS_TEST_TMPDIR/meta/repo.git" && pwd -P)"
}

@test "sandbox_writable can name the git directory itself" {
    # Refused as a parent of the git directory, allowed when named exactly.
    write_config '["hooker"] { check = new CommandSpec { command = "touch .git/written-by-check"; effect = "read" }; sandbox_writable = List(".git") }'

    run hk check --all --sandbox
    assert_success
    assert_file_exists .git/written-by-check
}

@test "sandbox_writable can name a linked worktree's common git directory" {
    write_config '["reader"] { check = new CommandSpec { command = "echo ran-ok"; effect = "read" } }'
    common="$(cd .git && pwd -P)"
    git worktree add -q "$BATS_TEST_TMPDIR/linked"
    cd "$BATS_TEST_TMPDIR/linked"
    # The common directory contains the worktree's own git directory, and is
    # named exactly, so it is allowed.
    cat >hk.pkl <<EOF
amends "$PKL_PATH/Config.pkl"
hooks { ["check"] { steps { ["hooker"] { check = new CommandSpec { command = "touch '$common/written-by-check'"; effect = "read" }; sandbox_writable = List("$common") } } } }
EOF

    run hk check --all --sandbox
    assert_success
    assert_file_exists "$common/written-by-check"
}

@test "a git directory under /dev/shm is refused" {
    [ "$(uname -s)" = Linux ] || skip "only Linux always allows /dev/shm"
    [ -d /dev/shm ] && [ -w /dev/shm ] || skip "/dev/shm is not writable"
    write_config '["writer"] { check = new CommandSpec { command = "touch ran.txt"; effect = "write" } }'
    shm_repo="$(mktemp -d /dev/shm/hk-sandbox-bats.XXXXXX)"
    # git cannot move .git across file systems, so start a new repository.
    git init -q --separate-git-dir "$shm_repo/repo.git" "$BATS_TEST_TMPDIR/wt"
    cp hk.pkl tracked.txt "$BATS_TEST_TMPDIR/wt"
    cd "$BATS_TEST_TMPDIR/wt"
    git add .
    git commit -qm init

    run hk check --all --sandbox
    assert_failure
    assert_output --partial "which every sandboxed command can write to"
    assert_file_not_exists ran.txt
}

@test "write commands and commands without a declared effect are not sandboxed" {
    write_config \
        '["writer"] { check = new CommandSpec { command = "echo by-writer > writer.txt"; effect = "write" } }' \
        '["legacy"] { check = "echo by-legacy > legacy.txt" }'

    run hk check --all --sandbox
    assert_success
    assert_output --partial "legacy.check"
    assert_output --partial "run outside the sandbox"
    assert_file_exists writer.txt
    assert_file_exists legacy.txt
}

@test "without --sandbox a read command runs unrestricted" {
    write_config '["edit"] { check = new CommandSpec { command = "echo changed > tracked.txt"; effect = "read" } }'

    run hk check --all
    assert_success
    assert_equal "$(cat tracked.txt)" changed
}

@test "HK_SANDBOX=1 enables the sandbox" {
    write_config '["edit"] { check = new CommandSpec { command = "echo changed > tracked.txt"; effect = "read" } }'

    HK_SANDBOX=1 run hk check --all
    assert_failure
    assert_equal "$(cat tracked.txt)" original
}

@test "a read command has no network unless sandbox_network is set" {
    command -v python3 >/dev/null || skip "python3 is not installed"
    # Listens on and connects to a local port: it needs only a socket.
    cat >net.py <<'EOF'
import socket
server = socket.socket()
server.bind(("127.0.0.1", 0))
server.listen(1)
socket.create_connection(server.getsockname(), timeout=5).close()
print("connected")
EOF
    write_config \
        '["offline"] { check = new CommandSpec { command = "python3 net.py"; effect = "read" } }' \
        '["online"] { sandbox_network = true; check = new CommandSpec { command = "python3 net.py"; effect = "read" } }'

    run hk check --all --sandbox --no-fail-fast -S offline
    assert_failure
    refute_output --partial "connected"

    run hk check --all --sandbox -S online
    assert_success
    assert_output --partial "connected"
}

@test "a read command cannot ask a process outside the sandbox to write" {
    command -v python3 >/dev/null || skip "python3 is not installed"
    # Stands in for D-Bus or a tmux server: a process outside the sandbox
    # that writes to the work tree when asked over a UNIX socket.
    cat >server.py <<'EOF'
import os, socket, sys
path = sys.argv[1]
server = socket.socket(socket.AF_UNIX)
server.bind(path)
server.listen(1)
open(path + ".ready", "w").close()
conn, _ = server.accept()
open("escaped.txt", "w").write(conn.recv(100).decode())
EOF
    cat >client.py <<'EOF'
import socket, sys
client = socket.socket(socket.AF_UNIX)
client.connect(sys.argv[1])
client.sendall(b"changed")
EOF
    # Outside the bats temp directory, whose path is too long for a socket.
    sock_dir="$(mktemp -d "${TMPDIR:-/tmp}/hk-sock.XXXXXX")"
    sock="$sock_dir/s"
    python3 server.py "$sock" &
    server=$!
    for _ in $(seq 50); do [ -e "$sock.ready" ] && break; sleep 0.1; done
    write_config "[\"ask\"] { check = new CommandSpec { command = \"python3 client.py '$sock'\"; effect = \"read\" } }"

    assert_file_exists "$sock.ready"

    run hk check --all --sandbox
    assert_failure
    assert_file_not_exists escaped.txt

    # Outside the sandbox the same client reaches the server.
    python3 client.py "$sock"
    wait "$server"
    server=
    assert_equal "$(cat escaped.txt)" changed
}

@test "sandbox_network also allows UNIX sockets to a process outside the sandbox" {
    [ "$(uname -s)" = Linux ] || skip "abstract UNIX sockets are Linux-only"
    command -v python3 >/dev/null || skip "python3 is not installed"
    # Landlock scopes abstract sockets from Linux 6.12; sandbox_network lifts
    # that, as it lifts the seccomp filter on AF_UNIX.
    cat >server.py <<'EOF'
import socket, sys
server = socket.socket(socket.AF_UNIX)
server.bind("\0" + sys.argv[1])
server.listen(1)
open(sys.argv[1] + ".ready", "w").close()
conn, _ = server.accept()
print(conn.recv(100).decode())
EOF
    cat >client.py <<'EOF'
import socket, sys
client = socket.socket(socket.AF_UNIX)
client.connect("\0" + sys.argv[1])
client.sendall(b"hello")
print("connected")
EOF
    name="hk-sandbox-test-$$-$BATS_TEST_NUMBER"
    python3 server.py "$name" >server.out &
    server=$!
    for _ in $(seq 50); do [ -e "$name.ready" ] && break; sleep 0.1; done
    assert_file_exists "$name.ready"
    write_config "[\"online\"] { sandbox_network = true; check = new CommandSpec { command = \"python3 client.py $name\"; effect = \"read\" } }"

    run hk check --all --sandbox
    assert_success
    assert_output --partial "connected"
    wait "$server"
    server=
    assert_equal "$(cat server.out)" hello
}

@test "a read command cannot write preferences on macOS" {
    [ "$(uname -s)" = Darwin ] || skip "preferences are macOS-only"
    domain="dev.hk.sandbox-test.$$.$BATS_TEST_NUMBER"
    write_config "[\"prefs\"] { check = new CommandSpec { command = \"defaults write $domain key changed; defaults read -g >/dev/null && echo read-ok\"; effect = \"read\" } }"

    run hk check --all --sandbox
    assert_output --partial "read-ok"
    # cfprefsd may report success to the client; the domain must stay empty.
    run defaults read "$domain" key
    defaults delete "$domain" 2>/dev/null || true
    assert_failure

    # Outside the sandbox the same write lands.
    defaults write "$domain" key changed
    run defaults read "$domain" key
    defaults delete "$domain" 2>/dev/null || true
    assert_output changed
}

@test "hk test sandboxes the check it reruns after a diff" {
    cat <<PKL > hk.pkl
amends "$PKL_PATH/Config.pkl"
hooks {
  ["check"] {
    steps {
      ["partial"] {
        check = new CommandSpec { command = "echo escaped >> {{files}} 2>/dev/null || true"; effect = "read" }
        check_diff = "printf -- '--- a.txt\\n+++ a.txt\\n@@ -1 +1 @@\\n-bad\\n+good\\n'; exit 1"
        check_after_diff = true
        fix = "true"
        tests {
          ["diff"] {
            run = "diff"
            tmpdir = true
            write { ["a.txt"] = "bad\\n" }
            expect { files { ["a.txt"] = "good\\n" } }
          }
        }
      }
    }
  }
}
PKL

    # Without the sandbox the rerun check appends to the patched file.
    run hk test
    assert_failure
    HK_SANDBOX=1 run hk test
    assert_success
}

@test "a missing sandboxed argv program still suggests its mise tools" {
    write_config '["lint"] { check = new CommandSpec { command = new Command { argv = List("ruff", "check", "tracked.txt") }; effect = "read" } }'
    PATH="$(dirname "$(command -v hk)"):$(dirname "$(command -v git)"):/usr/bin:/bin"
    if command -v ruff >/dev/null; then
        skip "ruff is installed"
    fi

    run hk check --all --sandbox
    assert_failure
    assert_output --partial "mise use ruff"
}

@test "hk test checks a TMPDIR set by the config's env" {
    cat <<PKL > hk.pkl
amends "$PKL_PATH/Config.pkl"
env { ["TMPDIR"] = "$BATS_TEST_TMPDIR/missing-tmp" }
hooks {
  ["check"] {
    steps {
      ["reader"] {
        check = new CommandSpec { command = "true"; effect = "read" }
        tests { ["passes"] { run = "check"; write { ["a.txt"] = "x" } } }
      }
    }
  }
}
PKL

    HK_SANDBOX=1 run hk test
    assert_failure
    assert_output --partial "(TMPDIR) is unusable"
}

@test "the launcher refuses a writable path swapped for a symlink after hk checked it" {
    [ "$(uname -s)" = Linux ] || skip "Landlock is Linux-only"
    # hk passes canonical writable paths to the launcher. A process left
    # behind by another sandboxed command that can write to `cache` could
    # replace `cache/sub` with a symlink to the work tree between hk's check
    # and the launcher opening the path.
    cache="$(cd "$BATS_TEST_TMPDIR" && pwd -P)/cache"
    mkdir -p "$cache"
    ln -s "$PWD" "$cache/sub"

    run hk __sandbox-exec --write "$cache/sub" -- touch "$PWD/escaped.txt"
    assert_failure 126
    assert_output --partial "resolves through a symlink"
    assert_file_not_exists escaped.txt

    # A symlink higher up the path is refused too.
    ln -s "$cache" "$BATS_TEST_TMPDIR/cache-link"
    mkdir "$cache/real"
    run hk __sandbox-exec --write "$BATS_TEST_TMPDIR/cache-link/real" -- true
    assert_failure 126
    assert_output --partial "resolves through a symlink"

    run hk __sandbox-exec --write "$cache/real" -- touch "$cache/real/ok.txt"
    assert_success
    assert_file_exists "$cache/real/ok.txt"
}

@test "an unsupported kernel fails closed before any step runs" {
    [ "$(uname -s)" = Linux ] || skip "Landlock is Linux-only"
    write_config \
        '["writer"] { check = new CommandSpec { command = "touch ran.txt"; effect = "write" } }' \
        '["reader"] { check = new CommandSpec { command = "true"; effect = "read" } }'

    # Simulate a kernel older than Linux 6.2 (Landlock ABI 2).
    __HK_SANDBOX_LANDLOCK_ABI_CAP=2 run hk check --all --sandbox
    assert_failure
    assert_output --partial "cannot enforce read-only commands"
    assert_output --partial "Landlock ABI is 2"
    assert_file_not_exists ran.txt
}

@test "the preflight probe works with TMPDIR in /dev/shm" {
    [ "$(uname -s)" = Linux ] || skip "the probe is Linux-only"
    [ -d /dev/shm ] && [ -w /dev/shm ] || skip "/dev/shm is not writable"
    # The sandbox always allows /dev/shm, so the probe's refused write must
    # land elsewhere.
    write_config '["reader"] { check = new CommandSpec { command = "echo ran-ok"; effect = "read" } }'

    TMPDIR=/dev/shm run hk check --all --sandbox
    assert_success
    assert_output --partial "ran-ok"
}

@test "a missing TMPDIR is refused before any step and not created" {
    write_config '["writer"] { check = new CommandSpec { command = "touch ran.txt"; effect = "write" } }'

    # Each read command's temp directory goes under TMPDIR, so hk checks it
    # up front rather than after stashing, and creates nothing.
    for tmp in "$PWD/missing-tmp" "$BATS_TEST_TMPDIR/missing-tmp"; do
        TMPDIR="$tmp" run hk check --all --sandbox
        assert_failure
        assert_output --partial "(TMPDIR) is unusable"
        # Not assert_file_not_exists, which only looks for regular files.
        assert [ ! -e "$tmp" ]
        assert_file_not_exists ran.txt
    done
}

@test "the preflight probe skips a directory it cannot write to" {
    [ "$(uname -s)" = Linux ] || skip "the probe is Linux-only"
    [ -d /dev/shm ] && [ -w /dev/shm ] || skip "/dev/shm is not writable"
    write_config '["reader"] { check = new CommandSpec { command = "echo ran-ok"; effect = "read" } }'
    mkdir -p "$BATS_TEST_TMPDIR/ro-cache"
    chmod 555 "$BATS_TEST_TMPDIR/ro-cache"
    [ -w "$BATS_TEST_TMPDIR/ro-cache" ] && skip "running as a user who can write anywhere"

    # TMPDIR is under /dev/shm and the cache is read-only, so the probe
    # falls back to the home directory.
    TMPDIR=/dev/shm HK_CACHE_DIR="$BATS_TEST_TMPDIR/ro-cache" run hk check --all --sandbox
    chmod 755 "$BATS_TEST_TMPDIR/ro-cache"
    assert_success
    assert_output --partial "ran-ok"
}

@test "a system that refuses to install the sandbox fails closed before any step" {
    [ "$(uname -s)" = Linux ] || skip "Landlock is Linux-only"
    command -v python3 >/dev/null || skip "python3 is not installed"
    write_config \
        '["writer"] { check = new CommandSpec { command = "touch ran.txt"; effect = "write" } }' \
        '["reader"] { check = new CommandSpec { command = "true"; effect = "read" } }'

    # Like a container policy that allows querying Landlock but refuses
    # landlock_restrict_self (446 on every architecture hk supports).
    cat >"$BATS_TEST_TMPDIR/deny_restrict.py" <<'EOF'
import ctypes, os, struct, sys
libc = ctypes.CDLL(None, use_errno=True)
insns = [
    (0x20, 0, 0, 0),            # load the syscall number
    (0x15, 0, 1, 446),          # landlock_restrict_self?
    (0x06, 0, 0, 0x50000 | 1),  # return EPERM
    (0x06, 0, 0, 0x7FFF0000),   # allow
]
buf = ctypes.create_string_buffer(b"".join(struct.pack("HBBI", *i) for i in insns))
class Prog(ctypes.Structure):
    _fields_ = [("len", ctypes.c_ushort), ("filter", ctypes.c_void_p)]
prog = Prog(len(insns), ctypes.addressof(buf))
assert libc.prctl(38, 1, 0, 0, 0) == 0  # PR_SET_NO_NEW_PRIVS
assert libc.prctl(22, 2, ctypes.byref(prog), 0, 0) == 0  # PR_SET_SECCOMP, FILTER
os.execvp(sys.argv[1], sys.argv[1:])
EOF
    run python3 "$BATS_TEST_TMPDIR/deny_restrict.py" hk check --all --sandbox
    assert_failure
    assert_output --partial "cannot enforce read-only commands"
    assert_output --partial "the sandbox probe failed"
    assert_file_not_exists ran.txt
}

@test "a read command cannot write into the memory of a process outside the sandbox" {
    [ "$(uname -s)" = Linux ] || skip "process_vm_writev is Linux-only"
    command -v python3 >/dev/null || skip "python3 is not installed"
    # PR_SET_PTRACER_ANY only lifts Yama's scope 1; above that the unsandboxed
    # control cannot write either, so the test would prove nothing.
    scope="$(cat /proc/sys/kernel/yama/ptrace_scope 2>/dev/null || echo 0)"
    if [ "$scope" -ge 3 ] || { [ "$scope" -ge 2 ] && [ "$(id -u)" != 0 ]; }; then
        skip "Yama ptrace_scope $scope blocks the unsandboxed writer"
    fi
    # The target lets any process trace it, so only Landlock (not Yama)
    # stands between it and the sandboxed writer.
    cat >target.py <<'EOF'
import ctypes, os, sys, time
libc = ctypes.CDLL(None, use_errno=True)
libc.prctl(0x59616D61, ctypes.c_ulong(2**64 - 1), 0, 0, 0)  # PR_SET_PTRACER_ANY
buf = ctypes.create_string_buffer(b"original", 16)
open(sys.argv[1], "w").write(f"{os.getpid()} {ctypes.addressof(buf)}")
for _ in range(300):
    time.sleep(0.1)
    if buf.value != b"original":
        break
print(buf.value.decode())
EOF
    cat >writer.py <<'EOF'
import ctypes, os, sys
pid, addr = map(int, open(sys.argv[1]).read().split())
libc = ctypes.CDLL(None, use_errno=True)
class iovec(ctypes.Structure):
    _fields_ = [("base", ctypes.c_void_p), ("len", ctypes.c_size_t)]
data = ctypes.create_string_buffer(b"changed\0", 8)
local, remote = iovec(ctypes.addressof(data), 8), iovec(addr, 8)
if libc.process_vm_writev(pid, ctypes.byref(local), 1, ctypes.byref(remote), 1, 0) < 0:
    sys.exit(os.strerror(ctypes.get_errno()))
EOF
    info="$BATS_TEST_TMPDIR/target"
    python3 target.py "$info" >target.out &
    server=$!
    for _ in $(seq 50); do [ -s "$info" ] && break; sleep 0.1; done
    write_config "[\"poke\"] { check = new CommandSpec { command = \"python3 writer.py '$info'\"; effect = \"read\" } }"

    run hk check --all --sandbox
    assert_failure
    assert_output --partial "Operation not permitted"

    # Outside the sandbox the same writer changes the target.
    python3 writer.py "$info"
    wait "$server"
    server=
    assert_equal "$(cat target.out)" changed
}

@test "the launcher refuses to type into the terminal" {
    [ "$(uname -s)" = Linux ] || skip "the seccomp filter is Linux-only"
    command -v python3 >/dev/null || skip "python3 is not installed"
    # ioctl(-1, TIOCSTI) fails with EBADF from the kernel, or EPERM from the
    # filter before the kernel looks at the descriptor.
    cat >tiocsti.py <<'EOF'
import ctypes, os
libc = ctypes.CDLL(None, use_errno=True)
libc.ioctl(-1, ctypes.c_ulong(0x5412), None)
print(os.strerror(ctypes.get_errno()))
EOF
    run hk __sandbox-exec -- python3 tiocsti.py
    assert_success
    assert_output "Operation not permitted"
}
