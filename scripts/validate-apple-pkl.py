#!/usr/bin/env python3
"""Validate shipped and Bats-authored v2 configurations with Apple Pkl."""

from __future__ import annotations

import re
import subprocess
import tempfile
from dataclasses import dataclass
from pathlib import Path


ROOT = Path(__file__).resolve().parent.parent
PKL_DIR = (ROOT / "pkl").resolve()
PACKAGE_ROOT = re.compile(
    r"package://github\.com/jdx/hk/releases/download/v[^/]+/hk@[^#]+#/"
)
REWRITTEN_PACKAGE_ROOT = re.compile(r"package://example\.com/v[^/]+/hk@[^#]+#/")
# `hk:/Config.pkl` names the modules hk serves through `hk read`, which are
# these sources.
HK_SCHEME_ROOT = re.compile(r'(?<=")hk:/')
HEREDOC = re.compile(r"<<-?\s*(['\"]?)([A-Za-z0-9_]+)\1")
REDIRECT = re.compile(r"(>>|>)\s*(['\"]?)([^\s'\"]*\.pkl)\2")
TEST = re.compile(r'^\s*@test\s+["\']([^"\']+)["\']\s*\{')
FUNCTION = re.compile(r"^\s*([A-Za-z_][A-Za-z0-9_]*)\(\)\s*\{")
SHELL_EXPANSIONS = {
    "$check_after_diff": "true",
    "$first_effect": "read",
    "$check_diff_effect": "read",
    "$check_effect": "read",
    "$second_effect": "write",
    "$oversized": "x",
    "$step_exclude": 'exclude = List("vendor")',
    "$step_body": 'fix = "true"',
    "$stash_method": "git",
    "$method": "git",
    "$(pwd)": "/tmp/hk-apple-pkl",
    "${version}": "1.58.1",
    "$HK_REPORT_JSON": r"\$HK_REPORT_JSON",
    "$NORMAL_INDEX": "/tmp/hk-apple-pkl/index",
    "$WORKTREE_DIR": "/tmp/hk-apple-pkl/worktree",
}

# These fixtures deliberately exercise Pkl evaluation errors. The migration
# fixtures import removed v1 shims; the others verify malformed-config errors.
# The diagnostic an expected failure must show, where any error would not do.
EXPECTED_DIAGNOSTICS = {
    (
        "cache_behavior.bats",
        "config is not cached when it reads from a package holding a link",
    ): "GET https://example.com/plain@1.0.0",
}

EXPECTED_FAILURES = {
    ("commit_msg.bats", "conventional commit builtin rejects comma-containing scope entries"),
    ("config_error_handling.bats", "hk check fails on invalid config"),
    ("config_error_handling.bats", "hk fix fails on invalid config"),
    ("config_error_handling.bats", "hk run fails on invalid config"),
    ("config_error_handling.bats", "hk config commands fail on invalid config"),
    ("config_error_handling.bats", "hk util ignores invalid project and user config"),
    ("config_error_handling.bats", "config error shows helpful details"),
    ("pkl_config_errors.bats", "missing amends declaration shows helpful error"),
    ("pkl_config_errors.bats", "invalid module URI shows helpful error"),
    ("pkl_config_errors.bats", "pkl file with syntax errors shows original error"),
    ("pkl_config_errors.bats", "syntax error in hk.pkl reports file, line and column once"),
    ("pkl_config_errors.bats", "syntax error in an imported file is blamed on that file"),
    ("pkl_hk_scheme.bats", "an hk: module hk does not have is an error naming it"),
    ("hook_timeout.bats", "hook timeout rejects values without a unit"),
    ("top_level_exclude.bats", "top-level exclude - invalid regex fails validation"),
    ("validate.bats", "validate warns about a misspelled property"),
    ("validate.bats", "validate names the step for an invalid exclude regex"),
    ("regex_patterns.bats", "Config.Regex fails with v2 migration guidance"),
    ("regex_patterns.bats", "Types.Regex fails with v2 migration guidance"),
    (
        "v2_migration_errors.bats",
        "removed byte-order-marker aliases have migration guidance",
    ),
    (
        "v2_migration_errors.bats",
        "removed fix byte-order-marker alias has migration guidance",
    ),
    # Reads a package planted in pklr's cache, which Apple Pkl does not see.
    (
        "cache_behavior.bats",
        "config is not cached when it reads from a package holding a link",
    ),
}


# Fixtures in these files only resolve through hk itself, so evaluating them
# with a bare Apple Pkl proves nothing. pkl_git_modules.bats serves its modules
# from a git remote through `hk read`, and its "pkl reads git modules through
# hk read" test runs Apple Pkl that way.
SKIPPED_FILES = {"pkl_git_modules.bats"}


@dataclass(frozen=True)
class Heredoc:
    line: int
    scope: str
    target: str
    append: bool
    source: str


@dataclass(frozen=True)
class Fixture:
    name: str
    target: str
    source: str
    expected_failure: bool
    support: tuple[tuple[str, str], ...]
    diagnostic: str | None = None


def render(source: str) -> str:
    source = source.replace("$PKL_PATH", PKL_DIR.as_posix())
    for expression, value in SHELL_EXPANSIONS.items():
        source = re.sub(rf"(?<!\\){re.escape(expression)}", lambda _: value, source)
    source = source.replace(r"\$", "$")
    source = PACKAGE_ROOT.sub(f"{PKL_DIR.as_posix()}/", source)
    source = REWRITTEN_PACKAGE_ROOT.sub(f"{PKL_DIR.as_posix()}/", source)
    return HK_SCHEME_ROOT.sub(f"{PKL_DIR.as_posix()}/", source)


def heredocs(path: Path) -> list[Heredoc]:
    lines = path.read_text().splitlines()
    blocks: list[Heredoc] = []
    scope = "file"
    index = 0
    while index < len(lines):
        line = lines[index]
        test_match = TEST.match(line)
        function_match = FUNCTION.match(line)
        if test_match:
            scope = test_match.group(1)
        elif function_match:
            scope = function_match.group(1)

        marker_match = HEREDOC.search(line)
        redirect_match = REDIRECT.search(line)
        if "cat" not in line or marker_match is None or redirect_match is None:
            index += 1
            continue

        marker = marker_match.group(2)
        body: list[str] = []
        start_line = index + 1
        index += 1
        while index < len(lines) and lines[index].strip() != marker:
            body.append(lines[index])
            index += 1
        if index == len(lines):
            raise RuntimeError(f"unterminated heredoc in {path}:{start_line}")
        blocks.append(
            Heredoc(
                line=start_line,
                scope=scope,
                target=redirect_match.group(3),
                append=redirect_match.group(1) == ">>",
                source="\n".join(body) + "\n",
            )
        )
        index += 1
    return blocks


def bats_fixtures() -> list[Fixture]:
    fixtures: list[Fixture] = []
    found_expected_failures: set[tuple[str, str]] = set()
    for path in sorted((ROOT / "test").glob("*.bats")):
        if path.name in SKIPPED_FILES:
            continue
        blocks = heredocs(path)
        support_by_scope: dict[str, list[tuple[str, str]]] = {}
        for block in blocks:
            if Path(block.target).name != "hk.pkl":
                support_by_scope.setdefault(block.scope, []).append(
                    (block.target, block.source)
                )
        latest: dict[str, str] = {}
        for block in blocks:
            if Path(block.target).name != "hk.pkl":
                continue
            source = block.source
            if block.append:
                try:
                    source = latest[block.target] + source
                except KeyError as error:
                    raise RuntimeError(
                        f"append without a preceding {block.target} fixture "
                        f"in {path}:{block.line}"
                    ) from error
            else:
                latest[block.target] = source

            failure_key = (path.name, block.scope)
            expected_failure = failure_key in EXPECTED_FAILURES
            if expected_failure:
                found_expected_failures.add(failure_key)
            fixtures.append(
                Fixture(
                    name=f"{path.stem}-{block.line}.pkl",
                    target=block.target,
                    source=source,
                    expected_failure=expected_failure,
                    support=tuple(support_by_scope.get(block.scope, [])),
                    diagnostic=EXPECTED_DIAGNOSTICS.get(failure_key),
                )
            )

    missing = EXPECTED_FAILURES - found_expected_failures
    if missing:
        raise RuntimeError(f"expected failing fixtures were not found: {sorted(missing)}")
    return fixtures


def sandbox_path(root: Path, target: str) -> Path:
    relative = re.sub(r"^\$([A-Za-z_][A-Za-z0-9_]*)/", r"\1/", target)
    path = Path(relative)
    if path.is_absolute() or ".." in path.parts:
        raise RuntimeError(f"unsafe fixture target: {target}")
    return root / path


def evaluate(
    path: Path,
    *,
    expected_failure: bool = False,
    diagnostic: str | None = None,
    label: str | Path | None = None,
) -> None:
    result = subprocess.run(
        ["pkl", "eval", "--format", "json", str(path)],
        cwd=ROOT,
        check=False,
        stdout=subprocess.DEVNULL,
        stderr=subprocess.PIPE,
        text=True,
    )
    label = label or (path.relative_to(ROOT) if path.is_relative_to(ROOT) else path.name)
    if expected_failure:
        if result.returncode == 0:
            raise RuntimeError(f"{label} unexpectedly evaluated successfully")
        if diagnostic and diagnostic not in result.stderr:
            raise RuntimeError(f"{label} failed for another reason:\n{result.stderr}")
        print(f"{label} (expected failure)")
    elif result.returncode != 0:
        raise RuntimeError(f"{label} failed Apple Pkl evaluation:\n{result.stderr}")
    else:
        print(label)


def main() -> None:
    evaluate(ROOT / "hk.pkl")
    with tempfile.TemporaryDirectory(prefix="hk-apple-pkl-") as temp:
        temp_dir = Path(temp)
        for source in sorted((ROOT / "docs/public").glob("*.pkl")):
            rendered = temp_dir / f"docs-{source.name}"
            rendered.write_text(render(source.read_text()))
            evaluate(rendered)
        for fixture in bats_fixtures():
            fixture_dir = temp_dir / fixture.name.removesuffix(".pkl")
            fixture_dir.mkdir()
            for target, source in fixture.support:
                support = sandbox_path(fixture_dir, target)
                support.parent.mkdir(parents=True, exist_ok=True)
                support.write_text(render(source))
            rendered = sandbox_path(fixture_dir, fixture.target)
            rendered.parent.mkdir(parents=True, exist_ok=True)
            rendered.write_text(render(fixture.source))
            evaluate(
                rendered,
                expected_failure=fixture.expected_failure,
                diagnostic=fixture.diagnostic,
                label=fixture.name,
            )


if __name__ == "__main__":
    main()
