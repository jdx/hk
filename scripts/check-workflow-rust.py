#!/usr/bin/env python3
"""Check that workflow jobs do not compile hk with a runner image's old Rust.

Runner images ship their own stable Rust and can lag behind `rust-version` in
Cargo.toml. Some jobs, such as the release ones, never run on a pull request, so
raising `rust-version` can break them unnoticed.

A job that sets up mise, mbx or a Cargo cache, or that runs cargo, must first run
`rustup update stable --no-self-update && rustup default stable` in a step without
conditions, written as `- run: ...`, or say why it does not have to in a `# rust-update: not needed, <reason>` comment. Jobs in a
container are skipped: the perf-runner image pins the Rust they measure with.

This reads the workflows as text, so that it needs no dependencies. It is there to
catch a forgotten update, not every way in which a shell script can start cargo.
"""

import re
import sys
from pathlib import Path

UPDATE = "rustup update stable --no-self-update && rustup default stable"
# `&&` keeps a failed update a failed step, which `||`, `;` and `|` can hide.
UPDATES = re.compile(rf"run: {re.escape(UPDATE)}( && [^;&|#]+)*(\s+#.*)?")
EXEMPT = re.compile(r"# rust-update: not needed, \S")
USES_RUST = re.compile(
    r"uses: (jdx/mise-action|jdx/mr-boxington-action|Swatinem/rust-cache|"
    r"taiki-e/upload-rust-binary-action)@"
    r"|(^|[\s;&|(\"'])(mise run|rustup component|(cargo|mbx|cross) "
    r"((--config|--color|-C|-Z) \S+ |[+-]\S+ )*"
    r"(bench|build|check|clippy|doc|install|package|publish|run|rustc|rustdoc|test|[bcdrt])\b)"
)


def jobs(lines):
    """Yield (name, line number, lines) for each job of a workflow."""
    start = next((i for i, line in enumerate(lines) if line.startswith("jobs:")), None)
    if start is None:
        raise ValueError("it has no `jobs:` line that this check can read")
    name, first, body = None, 0, []
    for number, line in enumerate(lines[start + 1 :], start + 2):
        if re.match(r"\S", line) and not line.startswith("#"):
            break
        header = re.match(r"  ([\w-]+):\s*(#.*)?$", line)
        if header:
            if name:
                yield name, first, body
            name, first, body = header[1], number, []
        elif re.match(r" {2}[^\s#]", line) or (name is None and re.match(r"\s*[^\s#]", line)):
            raise ValueError(f"line {number} is not laid out as this check expects")
        else:
            body.append(line)
    if name is None:
        raise ValueError("it has no jobs that this check can read")
    yield name, first, body


def steps(body):
    """Split the lines of a job into its steps, without comments and names."""
    found = []
    for line in body:
        if re.match(r"      - ", line):
            found.append([])
        code = line.strip().removeprefix("- ")
        if found and not re.match(r"#|name:", code):
            found[-1].append(code)
    return found


def always_updates(step):
    """Whether `step` updates Rust in every run of its job."""
    return any(UPDATES.fullmatch(code) for code in step) and not any(
        re.match(r"(if|continue-on-error):", code) for code in step
    )


def check(path):
    """Return one error per job in `path` that may compile with an old Rust."""
    errors = []
    for name, number, body in jobs(path.read_text(encoding="utf-8").splitlines()):
        if any(EXEMPT.search(line) or re.match(r"    container:", line) for line in body):
            continue
        for step in steps(body):
            if always_updates(step):
                break
            if any(USES_RUST.search(code) for code in step):
                errors.append(
                    f"{path}:{number}: job `{name}` uses the Rust its runner image ships. "
                    f"Add the step `- run: {UPDATE}`, without an `if:`, right after the "
                    "checkout, or a `# rust-update: not needed, <reason>` comment to the job."
                )
                break
    return errors


def main():
    workflows = Path(__file__).resolve().parent.parent / ".github" / "workflows"
    errors = []
    for path in sorted(workflows.glob("*.y*ml")):
        try:
            errors += check(path)
        except ValueError as error:
            errors.append(f"{path}: {error}")
    print("\n".join(errors), file=sys.stderr, end="\n" if errors else "")
    return 1 if errors else 0


if __name__ == "__main__":
    sys.exit(main())
