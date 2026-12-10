#!/usr/bin/env python3
"""Fails if two prek or lefthook fix jobs that run at the same time match a file.

Neither tool stops two concurrent fixers from writing one file, and whether
such a race corrupts a run depends on timing, so the tree check after each
sample cannot rule it out. This does, for the fixture's files: hooks that share
a prek `priority` and members of a lefthook `parallel: true` group must match
disjoint sets of them.

Usage: check-disjoint.py PREK_CONFIG.json LEFTHOOK_CONFIG.json < file-list
"""

import itertools
import json
import re
import sys

# The stage and hooks whose jobs write files. The check hooks write nothing.
PREK_STAGE = "pre-commit"
LEFTHOOK_HOOKS = ("fix", "pre-commit")


def prek_matcher(hook):
    unsupported = set(hook) & {"exclude", "types_or", "exclude_types"}
    if unsupported or hook.get("types", ["python"]) != ["python"]:
        sys.exit(f"error: check-disjoint.py cannot read how prek hook {hook['id']} selects files")
    tests = []
    if "files" in hook:
        tests.append(re.compile(hook["files"]).search)
    if "types" in hook:
        tests.append(lambda path: path.endswith(".py"))
    return lambda path: all(test(path) for test in tests)


def prek_groups(config, files):
    """Yields (group name, [(hook, its files)]) for hooks that share a priority."""
    groups = {}
    for repo in config["repos"]:
        for hook in repo["hooks"]:
            if PREK_STAGE in hook.get("stages", [PREK_STAGE]):
                # Without one, prek uses the hook's position in the file, which
                # can equal a priority another hook sets.
                if "priority" not in hook:
                    sys.exit(f"error: prek hook {hook['id']} needs a `priority` for check-disjoint.py to group it")
                matches = prek_matcher(hook)
                groups.setdefault(hook["priority"], []).append((hook["id"], {f for f in files if matches(f)}))
    for priority, members in sorted(groups.items()):
        yield f"prek priority {priority}", members


def lefthook_glob(glob):
    """lefthook's default matcher, in which `*` also matches `/`."""
    if not re.fullmatch(r"[\w.*,{}/-]+", glob):
        sys.exit(f"error: check-disjoint.py cannot read the lefthook glob {glob}")
    pattern = re.escape(glob).replace(r"\*", ".*").replace(r"\{", "(").replace(r"\}", ")").replace(",", "|")
    return re.compile(pattern).fullmatch


def lefthook_files(job, files):
    if "group" in job:
        return set().union(*(lefthook_files(j, files) for j in job["group"]["jobs"]))
    if "glob" not in job:
        return set(files)
    matches = lefthook_glob(job["glob"])
    return {f for f in files if matches(f)}


def lefthook_groups(name, jobs, parallel, files):
    """Yields (group name, [(job, its files)]) for every parallel group."""
    if parallel:
        yield f"lefthook {name}", [(job["name"], lefthook_files(job, files)) for job in jobs]
    for job in jobs:
        if "group" in job:
            group = job["group"]
            yield from lefthook_groups(f"{name} > {job['name']}", group["jobs"], group.get("parallel", False), files)


def main():
    prek, lefthook = (json.load(open(path)) for path in sys.argv[1:3])
    # Each clone also holds its tool's own configuration.
    files = sorted({line.rstrip("\n") for line in sys.stdin} | {".pre-commit-config.yaml", "lefthook.yml"})
    groups = list(prek_groups(prek, files))
    for hook in LEFTHOOK_HOOKS:
        groups += lefthook_groups(hook, lefthook[hook]["jobs"], lefthook[hook].get("parallel", False), files)
    overlaps = [
        f"{group}: {a} and {b} both match {min(a_files & b_files)}"
        for group, members in groups
        for (a, a_files), (b, b_files) in itertools.combinations(members, 2)
        if a_files & b_files
    ]
    for overlap in overlaps:
        print(f"error: fixers that run at the same time share a file. {overlap}", file=sys.stderr)
    sys.exit(1 if overlaps else 0)


if __name__ == "__main__":
    main()
