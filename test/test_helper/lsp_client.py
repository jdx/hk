#!/usr/bin/env python3
"""Drive a real `hk lsp` over stdio as a scripted LSP client.

usage: lsp_client.py SCENARIO   (run from the project directory; `hk` is on PATH)

Each scenario sends LSP messages and asserts on what the server publishes or
answers, printing one line per checked result. A failed assertion exits
non-zero with the messages received so far.
"""
import json
import os
import pathlib
import queue
import signal
import subprocess
import sys
import threading

TIMEOUT = float(os.environ.get("LSP_CLIENT_TIMEOUT", "60"))

server = subprocess.Popen(
    ["hk", "lsp", "--stdio"],
    stdin=subprocess.PIPE,
    stdout=subprocess.PIPE,
    stderr=subprocess.DEVNULL,
    start_new_session=(os.name == "posix"),
)
messages = queue.Queue()
received = []


def pump():
    stream = server.stdout
    while True:
        headers = {}
        while True:
            line = stream.readline()
            if not line:
                messages.put(None)
                return
            line = line.decode().strip()
            if not line:
                break
            key, _, value = line.partition(":")
            headers[key.strip().lower()] = value.strip()
        body = stream.read(int(headers["content-length"]))
        messages.put(json.loads(body))


threading.Thread(target=pump, daemon=True).start()
next_id = 0


def send(message):
    message["jsonrpc"] = "2.0"
    body = json.dumps(message).encode()
    server.stdin.write(b"Content-Length: %d\r\n\r\n" % len(body) + body)
    server.stdin.flush()


def notify(method, params):
    send({"method": method, "params": params})


def request(method, params):
    global next_id
    next_id += 1
    send({"id": next_id, "method": method, "params": params})
    return next_id


def wait_for(predicate, what):
    """The first message from the server that `predicate` accepts."""
    while True:
        try:
            message = messages.get(timeout=TIMEOUT)
        except queue.Empty:
            fail(f"timed out waiting for {what}")
        if message is None:
            fail(f"hk lsp closed stdout while waiting for {what}")
        received.append(message)
        if predicate(message):
            return message


def descendants(pid):
    """The pids of every process below `pid`."""
    table = subprocess.run(["ps", "-A", "-o", "pid=,ppid="], capture_output=True, text=True).stdout
    children = {}
    for line in table.splitlines():
        child, parent = (int(field) for field in line.split())
        children.setdefault(parent, []).append(child)
    found, pending = [], [pid]
    while pending:
        for child in children.get(pending.pop(), []):
            found.append(child)
            pending.append(child)
    return found


def stop_server():
    """Ask the server to shut down, which stops its checks; failing that, kill
    it and every process it started, whose checks run in their own groups."""
    if server.poll() is not None:
        return
    try:
        send({"id": -1, "method": "shutdown", "params": None})
        send({"method": "exit", "params": None})
        server.wait(timeout=15)
        return
    except (OSError, subprocess.TimeoutExpired):
        pass
    for pid in descendants(server.pid):
        for kill in (lambda: os.killpg(pid, signal.SIGKILL), lambda: os.kill(pid, signal.SIGKILL)):
            try:
                kill()
            except OSError:
                pass
    server.kill()
    server.wait()


def fail(reason):
    print(f"FAIL: {reason}", file=sys.stderr)
    for message in received:
        print(json.dumps(message), file=sys.stderr)
    stop_server()
    sys.exit(1)


def check(condition, reason):
    if not condition:
        fail(reason)


def response(id_):
    return wait_for(lambda m: m.get("id") == id_ and "method" not in m, f"response {id_}")


def diagnostics(uri, predicate=lambda d: True, what="diagnostics"):
    """The diagnostics of the next publish for `uri` that `predicate` accepts."""
    message = wait_for(
        lambda m: m.get("method") == "textDocument/publishDiagnostics"
        and m["params"]["uri"] == uri
        and predicate(m["params"]["diagnostics"]),
        f"{what} for {uri}",
    )
    return message["params"]["diagnostics"]


def uri_of(name):
    return pathlib.Path(name).absolute().as_uri()


version = 0


def open_file(name):
    global version
    version += 1
    uri = uri_of(name)
    text = pathlib.Path(name).read_text()
    notify(
        "textDocument/didOpen",
        {"textDocument": {"uri": uri, "languageId": "plaintext", "version": version, "text": text}},
    )
    return uri


def change(uri, text):
    global version
    version += 1
    notify(
        "textDocument/didChange",
        {"textDocument": {"uri": uri, "version": version}, "contentChanges": [{"text": text}]},
    )


def save(name, text):
    """Write `text` to `name`, as the editor would, and tell the server."""
    uri = uri_of(name)
    change(uri, text)
    pathlib.Path(name).write_text(text)
    notify("textDocument/didSave", {"textDocument": {"uri": uri}})


def initialize():
    id_ = request(
        "initialize",
        {
            "processId": os.getpid(),
            "rootUri": pathlib.Path.cwd().as_uri(),
            "capabilities": {"general": {"positionEncodings": ["utf-16"]}},
        },
    )
    result = response(id_)["result"]
    capabilities = result["capabilities"]
    check(capabilities["documentFormattingProvider"] is True, "formatting not offered")
    check(capabilities["textDocumentSync"]["save"] is not None, "save not synced")
    print(f"initialized {result['serverInfo']['name']}")
    notify("initialized", {})


def shutdown():
    id_ = request("shutdown", None)
    response(id_)
    notify("exit", None)
    code = server.wait(timeout=TIMEOUT)
    check(code == 0, f"hk lsp exited {code}")
    print("exited 0")


def format_request(uri):
    id_ = request(
        "textDocument/formatting",
        {"textDocument": {"uri": uri}, "options": {"tabSize": 4, "insertSpaces": True}},
    )
    return response(id_)


def scenario_lifecycle():
    """Open a file with a finding, fix and save it, then format it."""
    initialize()
    uri = open_file("a.txt")
    found = diagnostics(uri, lambda d: len(d) > 0, "the TODO finding")
    check(len(found) == 1, f"expected one diagnostic, got {found}")
    finding = found[0]
    check(finding["range"]["start"] == {"line": 1, "character": 0}, f"wrong range {finding}")
    check(finding["severity"] == 2, f"wrong severity {finding}")
    check(finding["code"] == "todo", f"wrong code {finding}")
    check(finding["message"] == "found a TODO", f"wrong message {finding}")
    print(f"diagnostic line={finding['range']['start']['line']} message={finding['message']}")

    save("a.txt", "one\ntwo\n")
    diagnostics(uri, lambda d: d == [], "the finding to clear")
    print("cleared after save")

    # The formatter's check fails without a diagnostic_format: one
    # diagnostic on the first line carries its output.
    save("a.txt", "one\ntwo\nhello\n")
    found = diagnostics(uri, lambda d: len(d) > 0, "the formatter's failed check")
    check([d["code"] for d in found] == ["upper"], f"expected the upper step, got {found}")
    print(f"failed formatter check: {found[0]['message'].splitlines()[0]}")

    reply = format_request(uri)
    check("result" in reply, f"formatting failed: {reply}")
    edits = reply["result"]
    expected = [
        {
            "range": {"start": {"line": 2, "character": 0}, "end": {"line": 3, "character": 0}},
            "newText": "HELLO\n",
        }
    ]
    check(edits == expected, f"unexpected edits {edits}")
    check(pathlib.Path("a.txt").read_text() == "one\ntwo\nhello\n", "formatting wrote the file")
    print("formatting edit replaces line 3 with HELLO")

    id_ = request(
        "textDocument/codeAction",
        {
            "textDocument": {"uri": uri},
            "range": {"start": {"line": 0, "character": 0}, "end": {"line": 0, "character": 0}},
            "context": {"diagnostics": [], "only": ["source.fixAll"]},
        },
    )
    actions = response(id_)["result"]
    check(len(actions) == 1, f"expected one code action, got {actions}")
    check(actions[0]["kind"] == "source.fixAll.hk", f"wrong kind {actions}")
    check(actions[0]["edit"]["changes"][uri] == expected, f"wrong code action edit {actions}")
    print(f"code action: {actions[0]['title']}")

    change(uri, "one\ntwo\nhello\nunsaved\n")
    reply = format_request(uri)
    check("error" in reply, f"formatting a dirty buffer was not refused: {reply}")
    print(f"dirty buffer refused: {reply['error']['message']}")

    notify("textDocument/didClose", {"textDocument": {"uri": uri}})
    diagnostics(uri, lambda d: d == [], "diagnostics cleared on close")
    print("cleared on close")
    shutdown()


def scenario_unselected():
    """Files no step selects, failing steps without a format, and files outside the project."""
    initialize()
    uri = open_file("notes.md")
    found = diagnostics(uri, lambda d: len(d) > 0, "the failed step")
    check(len(found) == 1, f"expected one diagnostic, got {found}")
    check(found[0]["code"] == "nofmt", f"wrong step {found}")
    check(found[0]["range"]["start"] == {"line": 0, "character": 0}, f"not on line 1: {found}")
    check("nope" in found[0]["message"], f"output missing: {found}")
    print(f"failed step without diagnostic_format: {found[0]['message'].splitlines()[0]}")

    uri = open_file("plain.rs")
    found = diagnostics(uri, what="a publish for an unselected file")
    check(found == [], f"unselected file has diagnostics {found}")
    reply = format_request(uri)
    check(reply.get("result") == [], f"unselected file formatted: {reply}")
    print("unselected file: no diagnostics, no edits")

    uri = open_file(os.environ["OUTSIDE_FILE"])
    found = diagnostics(uri, what="a publish for a file outside the project")
    check(found == [], f"outside file has diagnostics {found}")
    reply = format_request(uri)
    check("result" in reply and reply["result"] is None, f"outside file formatted: {reply}")
    print("outside file: no diagnostics, no edits")
    shutdown()


def scenario_reload():
    """A changed hk.pkl takes effect for open files."""
    initialize()
    uri = open_file("a.txt")
    diagnostics(uri, lambda d: len(d) == 1, "the TODO finding")
    config = pathlib.Path("hk.pkl")
    config.write_text(config.read_text().replace('glob = "*.txt"; check = "./lint.sh', 'glob = "*.none"; check = "./lint.sh'))
    notify(
        "workspace/didChangeWatchedFiles",
        {"changes": [{"uri": uri_of("hk.pkl"), "type": 2}]},
    )
    diagnostics(uri, lambda d: d == [], "the finding to clear after the config change")
    print("reloaded config: finding cleared")

    # A configuration that does not load is shown as an error, not as a
    # file with no findings.
    config.write_text('amends "missing.pkl"\n')
    notify(
        "workspace/didChangeWatchedFiles",
        {"changes": [{"uri": uri_of("hk.pkl"), "type": 2}]},
    )
    shown = wait_for(
        lambda m: m.get("method") == "window/showMessage",
        "the configuration error",
    )
    check(shown["params"]["type"] == 1, f"not an error: {shown}")
    check("Failed to load configuration" in shown["params"]["message"], f"wrong message: {shown}")
    print("broken config shown as an error")
    shutdown()


def scenario_supersede():
    """Saving again stops a check still running and publishes only the new one."""
    import time

    initialize()
    pathlib.Path("job.slow").write_text("wait\n")
    uri = open_file("job.slow")
    # The first check is stuck in a step that waits until it is stopped.
    deadline = time.monotonic() + TIMEOUT
    while not pathlib.Path("sleep.pid").exists():
        check(time.monotonic() < deadline, "the slow step never started")
        time.sleep(0.1)
    sleeper = int(pathlib.Path("sleep.pid").read_text())
    started = time.monotonic()
    save("job.slow", "go\n")
    found = diagnostics(uri, lambda d: len(d) > 0, "the second check's result")
    check("done go" in found[0]["message"], f"not the second check's result: {found}")
    check(time.monotonic() - started < 25, "the first check was waited for")
    print("second save superseded the running check")
    deadline = time.monotonic() + TIMEOUT
    while True:
        try:
            os.kill(sleeper, 0)
        except ProcessLookupError:
            break
        check(time.monotonic() < deadline, "the superseded check's step still runs")
        time.sleep(0.1)
    print("superseded step stopped")
    shutdown()


def scenario_subdir():
    """Format a file whose step runs in `sub`, next to a root file of the same name."""
    initialize()
    uri = open_file("sub/main.up")
    reply = format_request(uri)
    check("result" in reply, f"formatting failed: {reply}")
    expected = [
        {
            "range": {"start": {"line": 0, "character": 0}, "end": {"line": 1, "character": 0}},
            "newText": "HELLO\n",
        }
    ]
    check(reply["result"] == expected, f"unexpected edits {reply['result']}")
    print("formatting in a step dir edits sub/main.up")

    # A formatter that fails without a patch is an error, not a clean file.
    reply = format_request(open_file("broken.bad"))
    check("error" in reply, f"a failed formatter returned edits: {reply}")
    print(f"failed formatter: {reply['error']['message']}")

    # One formatter failing does not drop another's patch for the file.
    reply = format_request(open_file("both.mix"))
    check(reply.get("result") == expected, f"unexpected reply {reply}")
    print("another formatter failing does not drop this one's edit")
    shutdown()


SCENARIOS = {
    "subdir": scenario_subdir,
    "supersede": scenario_supersede,
    "lifecycle": scenario_lifecycle,
    "unselected": scenario_unselected,
    "reload": scenario_reload,
}

try:
    SCENARIOS[sys.argv[1]]()
finally:
    stop_server()
