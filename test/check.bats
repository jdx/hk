#!/usr/bin/env bats

setup() {
    load 'test_helper/common_setup'
    _common_setup
}
teardown() {
    _common_teardown
}

@test "check" {
    cat <<EOF > hk.pkl
amends "$PKL_PATH/Config.pkl"
hooks {
    ["check"] { steps { ["a"] { check = "echo checking {{files}}" } } }
}
EOF
    git init
    git add .
    git commit -m "initial commit"
    echo "" >> hk.pkl
    echo "test" > test.js
    run hk check
    assert_success
    assert_output --partial "checking hk.pkl test.js"
}

@test "check files" {
    cat <<EOF > hk.pkl
amends "$PKL_PATH/Config.pkl"
hooks {
    ["check"] { steps { ["a"] { check = "echo checking {{files}}" } } }
}
EOF
    echo "test" > test.js
    run hk check test.js
    assert_success
    assert_output --partial "checking test.js"
}

@test "check files dir" {
    cat <<EOF > hk.pkl
amends "$PKL_PATH/Config.pkl"
hooks {
    ["check"] { steps { ["a"] { check = "echo checking {{files}}" } } }
}
EOF
    mkdir -p a/b/c
    echo "test" > a/b/c/test.js
    run hk check a
    assert_success
    assert_output --partial "checking a/b/c/test.js"
}

@test "check files w/ exclude" {
    cat <<EOF > hk.pkl
amends "$PKL_PATH/Config.pkl"
hooks {
    ["check"] { steps { ["a"] { check = "echo checking {{files}}" } } }
}
EOF
    echo "test" > test.js
    run hk check hk.pkl test.js --exclude hk.pkl
    assert_success
    assert_output --partial "checking test.js"
}

@test "check files w/ exclude dir" {
    cat <<EOF > hk.pkl
amends "$PKL_PATH/Config.pkl"
hooks {
    ["check"] { steps { ["a"] { check = "echo checking {{files}}" } } }
}
EOF
    mkdir -p a/b/c a/d
    echo "test" > a/b/c/test.js
    echo "test" > a/d/test.js
    run hk check a --exclude a/b
    assert_success
    assert_output --partial "checking a/d/test.js"
}

@test "check glob" {
    cat <<EOF > hk.pkl
amends "$PKL_PATH/Config.pkl"
hooks {
    ["check"] { steps { ["a"] { check = "echo checking {{files}}" } } }
}
EOF
    echo "test" > test.js
    echo "test" > test.ts
    git init
    git add .
    git commit -m "initial commit"
    run hk check --glob "*.js"
    assert_success
    assert_output --partial "checking test.js"
}

@test "check glob dir" {
    cat <<EOF > hk.pkl
amends "$PKL_PATH/Config.pkl"
hooks {
    ["check"] { steps { ["a"] { check = "echo checking {{files}}" } } }
}
EOF
    git init
    git add .
    git commit -m "initial commit"
    mkdir -p a/b/c a/d d
    echo "test" > a/b/c/test.js
    echo "test" > a/d/test.js
    echo "test" > d/test.ts
    run hk check a --glob "*.js"
    assert_success
    assert_output --partial "checking a/b/c/test.js a/d/test.js"
}

@test "check glob exclude" {
    cat <<EOF > hk.pkl
amends "$PKL_PATH/Config.pkl"
hooks {
    ["check"] { steps { ["a"] { check = "echo checking {{files}}" } } }
}
EOF
    echo "test" > test.js
    echo "test" > test.ts
    git init
    git add .
    git commit -m "initial commit"
    run hk check --all --exclude "*.ts" --exclude "hk.pkl"
    assert_success
    assert_output --partial "checking test.js"
}

@test "check files resolves relative to the invocation directory" {
    cat <<EOF > hk.pkl
amends "$PKL_PATH/Config.pkl"
hooks {
    ["check"] { steps { ["a"] { check = "echo checking {{files}}" } } }
}
EOF
    git init
    mkdir sub
    echo "root" > a.js
    echo "sub" > sub/a.js
    git add .
    git commit -m "initial commit"
    cd sub
    run hk check a.js
    assert_success
    assert_output --partial "checking sub/a.js"
    refute_output --partial "checking a.js"
    run hk check ../a.js
    assert_success
    assert_output --partial "checking a.js"
    run hk check .
    assert_success
    assert_output --partial "checking sub/a.js"
}

@test "check files follows directory symlinks before .." {
    cat <<EOF > hk.pkl
amends "$PKL_PATH/Config.pkl"
hooks {
    ["check"] { steps { ["a"] { check = "echo checking {{files}}" } } }
}
EOF
    git init
    mkdir -p nested/child
    echo "root" > a.js
    echo "nested" > nested/a.js
    ln -s nested/child link
    git add .
    git commit -m "initial commit"
    run hk check link/../a.js
    assert_success
    assert_output --partial "checking nested/a.js"
}

@test "check files keeps unresolvable .. paths unchanged" {
    cat <<EOF > hk.pkl
amends "$PKL_PATH/Config.pkl"
hooks {
    ["check"] { steps { ["a"] { check = "echo checking {{files}}" } } }
}
EOF
    git init
    echo "root" > a.js
    git add .
    git commit -m "initial commit"
    run hk check missing/../a.js
    assert_success
    refute_output --partial "checking a.js"
}

@test "check files resolves directory arguments ending in .." {
    cat <<EOF > hk.pkl
amends "$PKL_PATH/Config.pkl"
hooks {
    ["check"] { steps { ["a"] { dir = "src"; check = "echo checking {{files}}" } } }
}
EOF
    git init
    mkdir -p src sub
    echo "x" > src/a.js
    echo "y" > sub/b.js
    git add .
    git commit -m "initial commit"
    run hk check sub/..
    assert_success
    assert_output --partial "checking a.js"
}

@test "check files keeps a final directory symlink name after .." {
    cat <<EOF > hk.pkl
amends "$PKL_PATH/Config.pkl"
hooks {
    ["check"] { steps { ["a"] { dir = "alias"; check = "echo checking {{files}}" } } }
}
EOF
    git init
    mkdir -p sub real
    echo "x" > real/a.js
    ln -s real alias
    git add .
    git commit -m "initial commit"
    HK_WALK_IGNORE=0 run hk check sub/../alias
    assert_success
    assert_output --partial "checking a.js"
}

@test "check files with a symlinked GIT_WORK_TREE stays repo-relative" {
    cat <<EOF > hk.pkl
amends "$PKL_PATH/Config.pkl"
hooks {
    ["check"] { steps { ["a"] { dir = "src"; check = "echo checking {{files}}" } } }
}
EOF
    git init
    mkdir -p src sub
    echo "x" > src/a.js
    git add .
    git commit -m "initial commit"
    ln -s "$PWD" ../tree-link
    export GIT_DIR="$PWD/.git" GIT_WORK_TREE="$PWD/../tree-link"
    cd sub
    run hk check ../src/a.js
    assert_success
    assert_output --partial "checking a.js"
}

@test "check reports hook and step outcomes to an inherited clx pipe" {
    cat <<EOF > hk.pkl
amends "$PKL_PATH/Config.pkl"
hooks {
    ["check"] { steps { ["validate"] { check = "python3 probe.py && cat marker >&2 && cat stdout-marker && test -f valid" } } }
}
EOF
    cat >probe.py <<'PROBE'
import os
from pathlib import Path
Path("child-env").write_text(os.getenv("CLX_PROGRESS_FD", "") + ":" + os.getenv("CLX_PARENT_ID", ""))
PROBE
    echo 'private-command-output' > marker
    echo 'private-stdout' > stdout-marker
    git add hk.pkl marker stdout-marker
    python3 - <<'PY'
import json, os, subprocess
from pathlib import Path

config = Path("hk.pkl")
original = config.read_text()
for case in ("safe", "failure", "success", "report-timeout", "hidden-success", "hidden-failure"):
    hidden = case.startswith("hidden-")
    step_failed = case.endswith("failure")
    passed = case.endswith("success")
    if step_failed:
        Path("valid").unlink(missing_ok=True)
    else:
        Path("valid").touch()
    if case == "report-timeout":
        # The step passes, but the hook fails during finalization.
        config.write_text(original.replace(
            '["check"] {', '["check"] { timeout = "2s"; report = "sleep 30";'
        ))
    elif hidden:
        config.write_text(original.replace('["validate"] {', '["validate"] { hide = true;'))
    args = ["hk", "check", "--all"]
    if case == "safe":
        args.append("--safe")
    output_file = Path.cwd() / f"{case}.log"
    reader, writer = os.pipe()
    with os.fdopen(writer, "wb"):
        result = subprocess.run(
            args, pass_fds=(writer,), capture_output=True,
            env=dict(os.environ, HK_OUTPUT_FILE=str(output_file), CLX_PROTOCOL_VERSION="1",
                     CLX_PROGRESS_FD=str(writer), CLX_PARENT_ID="lint"),
        )
    with os.fdopen(reader) as pipe:
        events = [json.loads(line) for line in pipe]
    assert (result.returncode == 0) == passed, result
    starts = {e["label"]: e for e in events if e["event"] == "start"}
    assert starts["hk check"]["parent"] == "lint", events
    finishes = {e["id"]: e["outcome"] for e in events if e["event"] == "finish"}
    assert finishes[starts["hk check"]["id"]] == ("success" if passed else "failure"), events
    if case == "safe":
        assert b"effect is unknown" in result.stderr, result
        assert "validate" not in starts, events
        continue
    if hidden:
        assert Path("child-env").read_text() == ":", events
    if hidden and passed:
        assert "validate" not in str(events), events
    else:
        assert starts["validate"]["parent"] == starts["hk check"]["id"], events
        assert finishes[starts["validate"]["id"]] == ("failure" if step_failed else "success"), events
    assert "test -f valid" not in str(events)
    assert "private-stdout" not in str(events)
    assert "private-command-output" not in str(events)
    if not step_failed:
        saved = output_file.read_text()
        assert "private-command-output" in saved and "private-stdout" not in saved, saved
    if hidden and passed:
        assert not result.stdout and not result.stderr, result
        continue
    if not step_failed:
        assert b"validate stderr:" in result.stderr, result.stderr
        assert b"private-stdout" not in result.stderr.split(b"validate stderr:", 1)[1]
    assert result.stderr.count(b"private-stdout") == 1, result.stderr
    assert result.stderr.count(b"private-command-output") == 1, result.stderr
PY
}

@test "parallel workers use their own step on the inherited clx pipe" {
    cat <<EOF > hk.pkl
amends "$PKL_PATH/Config.pkl"
hooks {
    ["check"] {
        steps {
            ["lint"] { check = "python3 worker.py lint build" }
            ["build"] { check = "python3 worker.py build lint"; clean_git_env = true }
        }
    }
}
EOF
    cat >worker.py <<'PY'
import json, os, sys, time
from pathlib import Path

step, peer = sys.argv[1:]
fd = int(os.environ["CLX_PROGRESS_FD"])
assert os.environ["CLX_PROTOCOL_VERSION"] == "1"
def emit(**record):
    line = json.dumps(dict(record, id=step + ".child")) + "\n"
    os.write(fd, line.encode())

emit(event="start", label=step + " worker", parent=os.environ["CLX_PARENT_ID"])
# Both workers must be alive at the same time, even on a fast machine.
Path(step + ".ready").touch()
deadline = time.monotonic() + 10
while not Path(peer + ".ready").exists():
    assert time.monotonic() < deadline, "steps did not run concurrently"
    time.sleep(0.01)
emit(event="finish", outcome="success")
PY
    git add hk.pkl worker.py
    python3 - <<'PY'
import json, os, subprocess

reader, writer = os.pipe()
with os.fdopen(writer, "wb"):
    result = subprocess.run(
        ["hk", "check", "--all"], pass_fds=(writer,), capture_output=True,
        env=dict(os.environ, HK_JOBS="2", CLX_PROTOCOL_VERSION="1",
                 CLX_PROGRESS_FD=str(writer), CLX_PARENT_ID="root"),
    )
assert result.returncode == 0, result
with os.fdopen(reader) as pipe:
    events = [json.loads(line) for line in pipe]
starts = {e["label"]: e for e in events if e["event"] == "start"}
finishes = {e["id"]: e["outcome"] for e in events if e["event"] == "finish"}
assert starts["lint"]["id"] != starts["build"]["id"], events
for step in ("lint", "build"):
    child = starts[step + " worker"]
    assert child["parent"] == starts[step]["id"], events
    assert finishes[child["id"]] == "success", events
PY
}

@test "clx records an actual dependency wait and resumption" {
    cat > gate.py <<'PYGATE'
from pathlib import Path
import time
deadline = time.monotonic() + 10
while not Path("release-compile").exists():
    if time.monotonic() >= deadline:
        raise SystemExit("verify did not report its dependency wait")
    time.sleep(0.01)
PYGATE
    cat <<EOF > hk.pkl
amends "$PKL_PATH/Config.pkl"
hooks {
    ["check"] {
        steps {
            ["compile"] { check = "python3 gate.py" }
            ["verify"] { depends = "compile"; check = "true" }
            ["hidden-verify"] { hide = true; depends = "compile"; check = "true" }
        }
    }
}
EOF
    git add hk.pkl
    python3 - <<'PY'
import json, os, subprocess
from pathlib import Path
reader, writer = os.pipe()
with os.fdopen(writer, "wb"):
    result = subprocess.Popen(
        ["hk", "check", "--all"], pass_fds=(writer,),
        env=dict(os.environ, HK_JOBS="3", CLX_PROTOCOL_VERSION="1",
                 CLX_PROGRESS_FD=str(writer), CLX_PARENT_ID="root"),
    )
events = []
with result, os.fdopen(reader) as pipe:
    verify = None
    for line in pipe:
        event = json.loads(line)
        events.append(event)
        if event["event"] == "start" and event["label"] == "verify":
            verify = event["id"]
        if event["event"] == "waiting" and event["id"] == verify:
            Path("release-compile").touch()
assert result.returncode == 0, events
ids = {e["label"]:e["id"] for e in events if e["event"] == "start"}
assert "hidden-verify" not in ids, events
step = [e for e in events if e["id"] == ids["verify"]]
assert [e["event"] for e in step if e["event"] in ("waiting","resume")] == ["waiting","resume"], events
assert next(e for e in step if e["event"] == "waiting")["on"] == ids["compile"]
order = [(e["id"], e["event"]) for e in events]
assert order.index((ids["verify"], "waiting")) < order.index((ids["compile"], "finish")) < order.index((ids["verify"], "resume")), events
PY
}
