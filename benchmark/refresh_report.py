#!/usr/bin/env python3
"""Writes the description of a benchmark refresh pull request.

Whoever merges a refresh needs to know what moved since the numbers the site
shows now, and whether a move is hk or something every tool shares: the
runner, the fixture, or a new release of a linter. One run's table answers
neither.

This compares the published results.json with the refreshed one. It lists the
rows that need a look first, then hk's rows before and after with a word for
each, then every tool's numbers, folded away.

A row is only called faster or slower when its median moved by more than
`NOISE_PERCENT`, no timed run of one refresh landed in the other's range, and
hk moved the same way, by more than that again, against the other tools.

Usage: refresh_report.py --refreshed PATH [--published PATH] --run-url URL
"""

import argparse
import json
import math
import statistics
import sys
from fractions import Fraction
from pathlib import Path

SITE = "https://hk.jdx.dev/benchmarks"

# The tool the page is about. Every other subject is a control for it: they
# run the same fixture and linters on the same runner in the same job.
HK = "hk"

# A change in a median of this much or less is not reported as one. Across the
# refreshes for hk 2.3.1, 2.5.0 and 2.6.0, a competitor whose version had not
# changed moved 7% or less in 27 of 28 rows, and 12% in the other.
NOISE_PERCENT = 10

# Version keys that are not a measured tool, the harness, or the fixture's
# linters, which are reported apart from each other.
RUNTIMES = ("node", "python", "git")
HARNESS = ("tak",)

# No name holds a comma: the line above the table joins the counts with them.
VERDICTS = (
    "not compared",
    "slower",
    "faster",
    "slower (no other tool)",
    "faster (no other tool)",
    "slowed less than the others",
    "sped up less than the others",
    "follows the others",
    "within noise",
    "new",
)


# What reading a malformed results file raises.
UNREADABLE = (AttributeError, KeyError, TypeError, ValueError, ArithmeticError)


def load(path):
    """A results file, or None when there is none at `path`."""
    if path is None:
        return None
    try:
        return json.loads(Path(path).read_text(encoding="utf-8"))
    except FileNotFoundError:
        return None


def load_published(path):
    """The published results, and whether a file was there but unreadable.

    The refresh re-measures when main's results.json does not parse, so its
    pull request is how a broken file gets replaced. Failing here would leave
    it broken; the report says nothing was compared instead.
    """
    try:
        published = load(path)
    except ValueError:
        return None, True
    if published is None:
        # No file, or a file that holds JSON null: only the first is missing.
        return None, path is not None and Path(path).is_file()
    if not isinstance(published, dict):
        return None, True
    return published, False


def seconds(value):
    return f"{value:.2f} s"


def percent(value):
    return "0%" if round(value * 100) == 0 else f"{value:+.0%}"


def ratio(before, now):
    """A median over an earlier one, exactly.

    As floats, 11 s over 10 s is a hair more than 1.1, and a change of exactly
    the threshold would read as past it.
    """
    return Fraction(str(now["median"])) / Fraction(str(before["median"]))


def change(before, now):
    return float(ratio(before, now) - 1)


def number(value):
    """A finite number: JSON's 1e400 parses as infinity."""
    return isinstance(value, (int, float)) and not isinstance(value, bool) and math.isfinite(value)


def readable(results):
    """Whether one published scenario's results can be compared with.

    Numbers, not text that looks like them: "3.0" orders against "3.1" here
    and then fails against a refreshed float.
    """
    try:
        return all(
            all(number(result[key]) for key in ("median", "min", "max"))
            and result["median"] > 0
            and result["min"] <= result["max"]
            for result in results.values()
        )
    except UNREADABLE:
        return False


def beyond_noise(moved):
    """Whether a ratio is further from 1 than the noise threshold."""
    return abs(moved - 1) * 100 > NOISE_PERCENT


def disjoint(first, second):
    """Whether no timed run of one landed inside the other's range."""
    return first["max"] < second["min"] or second["max"] < first["min"]


def ahead(tool, other):
    """Whether every timed run of `tool` beat every timed run of `other`."""
    return tool["max"] < other["min"]


def others(before, now):
    """How each other tool's median moved between the two refreshes."""
    return {
        name: change(before[name], result)
        for name, result in now.items()
        if name != HK and name in before
    }


def read(before, now):
    """What hk's movement in one scenario amounts to, and hk against the field."""
    if before is None or HK not in before:
        return "new", None
    moved = ratio(before[HK], now[HK])
    field = [ratio(before[name], result) for name, result in now.items() if name != HK and name in before]
    against = moved / statistics.median(field) if field else None
    relative = float(against - 1) if against is not None else None
    if not beyond_noise(moved) or not disjoint(before[HK], now[HK]):
        return "within noise", relative
    verdict = "slower" if moved > 1 else "faster"
    if against is None:
        # Nothing else was measured in both refreshes, so the third condition
        # for slower or faster could not be checked.
        return f"{verdict} (no other tool)", relative
    if not beyond_noise(against):
        return "follows the others", relative
    if (against > 1) != (moved > 1):
        # hk moved, and the other tools moved further the same way: hk slowed
        # while gaining on them, or sped up while losing ground.
        return ("slowed" if moved > 1 else "sped up") + " less than the others", relative
    return verdict, relative


def span(field):
    if not field:
        return "-"
    low, high = min(field.values()), max(field.values())
    return percent(low) if percent(low) == percent(high) else f"{percent(low)} to {percent(high)}"


def union(first, second):
    """The keys of both, the first one's order kept."""
    return [*first, *(name for name in second if name not in first)]


def moved_entries(old, new, names):
    """What happened to each of `names` between two mappings, where anything did."""
    notes = []
    for name in names:
        if name in old and name in new:
            if old[name] != new[name]:
                notes.append(f"{name} {old[name]} to {new[name]}")
        elif name in new:
            notes.append(f"{name} {new[name]} added")
        elif name in old:
            notes.append(f"{name} {old[name]} removed")
    return notes


def moved_lists(old, new, names):
    """Entries added to or removed from each list-valued one of `names`."""
    notes = []
    for name in names:
        was, now = old.get(name) or [], new.get(name) or []
        added = [entry for entry in now if entry not in was]
        removed = [entry for entry in was if entry not in now]
        parts = []
        if added:
            parts.append(f"added {', '.join(map(str, added))}")
        if removed:
            parts.append(f"removed {', '.join(map(str, removed))}")
        if parts:
            notes.append(f"{name} {' and '.join(parts)}")
    return notes


def context(published, refreshed):
    """What differs between the two refreshes besides hk."""
    old_versions, new_versions = published.get("versions") or {}, refreshed.get("versions") or {}
    subjects = [
        name
        for name in union(refreshed.get("subjects") or {}, published.get("subjects") or {})
        if name != HK
    ]
    linters = [
        name
        for name in union(new_versions, old_versions)
        if name != HK and name not in subjects and name not in RUNTIMES + HARNESS
    ]
    notes = []
    for label, names in (
        ("Other tools", subjects),
        ("Linters", linters),
        ("Runtimes", RUNTIMES),
        ("Harness", HARNESS),
    ):
        changes = moved_entries(old_versions, new_versions, names)
        if changes:
            notes.append(f"- {label}: {', '.join(changes)}.")
    for label, key in (("Workload", "workload"), ("Runner", "machine")):
        old, new = published.get(key) or {}, refreshed.get(key) or {}
        names = union(new, old)
        lists = [name for name in names if isinstance(new.get(name, old.get(name)), list)]
        scalars = [
            name
            for name in names
            if not isinstance(new.get(name, old.get(name)), (list, dict))
        ]
        changes = moved_entries(old, new, scalars) + moved_lists(old, new, lists)
        if changes:
            notes.append(f"- {label}: {', '.join(changes)}.")
    if not notes:
        return ["Nothing else differs: same tool, linter and runtime versions, workload and runner."]
    return ["Also different from the published run:", "", *notes]


def compare(published, refreshed, unreadable=False):
    """hk's table, every tool's table, the findings that go above both, the
    count of each verdict, and each row's verdict.

    `unreadable` is a published file that was there and could not be read:
    its rows are not new, and the report says once why none is compared.
    """
    before_scenarios, malformed = {}, 0
    entries = published["scenarios"] if published is not None else []
    if not isinstance(entries, list):
        # Text or a mapping would iterate, one character or key at a time.
        # That is not a list with bad entries; the whole file is unreadable.
        raise TypeError("the published scenarios are not a list")
    for entry in entries:
        # One malformed entry costs its own row, not the others.
        try:
            before_scenarios[entry["key"]] = entry["results"]
        except UNREADABLE:
            malformed += 1
    rows, detail, findings, reads = [], [], [], []
    if malformed:
        findings.append(
            f"{malformed} published scenario {'entry' if malformed == 1 else 'entries'} could "
            "not be read, so a row that was among them reads as new."
        )

    for scenario in refreshed["scenarios"]:
        now = scenario["results"]
        before = before_scenarios.get(scenario["key"])
        title = scenario["title"]
        # One published row that cannot be read costs that row its
        # comparison, not every other row its findings. A published scenario
        # whose results are null was published, so it is unreadable, not new.
        broken = scenario["key"] in before_scenarios and not readable(before)
        lost = broken or unreadable
        if lost:
            before = None
        verdict, relative = read(before, now)
        if lost:
            verdict = "not compared"
        if broken:
            findings.append(
                f"**{title}**: the published row could not be read, so this row was not compared."
            )
        reads.append(verdict)
        hk_before = before.get(HK) if before else None
        field = others(before, now) if before else {}

        rows.append(
            f"| {title} | {seconds(hk_before['median']) if hk_before else '-'} "
            f"| {seconds(now[HK]['median'])} "
            f"| {percent(change(hk_before, now[HK])) if hk_before else '-'} "
            f"| {span(field)} | {percent(relative) if relative is not None else '-'} | {verdict} |"
        )

        if verdict in ("slower", "slower (no other tool)"):
            finding = (
                f"**{title}**: hk took {seconds(now[HK]['median'])}, up from "
                f"{seconds(hk_before['median'])} ({percent(change(hk_before, now[HK]))}), "
                "and no timed run of one refresh reached the other's range."
            )
            if field:
                finding += f" The other tools moved {span(field)}."
            else:
                finding += (
                    " No other tool was measured in both refreshes, so this cannot be told "
                    "apart from a slower runner."
                )
            findings.append(finding)
        for name, result in now.items():
            if name == HK or not ahead(result, now[HK]):
                continue
            if before and name in before and hk_before:
                if ahead(before[name], hk_before):
                    continue  # Already behind this tool on the site.
                since = "On the site now it is not."
            elif lost:
                since = "The published row could not be read, so this may not be new."
            else:
                since = "The site has no earlier number for this pair."
            findings.append(
                f"**{title}**: {name} beat hk in every timed run "
                f"({seconds(result['median'])} against {seconds(now[HK]['median'])}). {since}"
            )

        for name, result in now.items():
            was = before.get(name) if before else None
            total = result["correct"]["total"]
            wrong = total - result["correct"]["passed"]
            runs = f"{seconds(result['min'])} to {seconds(result['max'])}"
            if wrong:
                runs += f" (wrong {wrong}/{total})"
            detail.append(
                f"| {title} | {name} | {seconds(was['median']) if was else '-'} "
                f"| {seconds(result['median'])} | {percent(change(was, result)) if was else '-'} "
                f"| {runs} |"
            )

    counts = ", ".join(f"{reads.count(verdict)} {verdict}" for verdict in VERDICTS if verdict in reads)
    return rows, detail, findings, counts, reads


def body(published, refreshed, run_url, unreadable=False):
    release = refreshed["versions"][HK]
    # The refreshed file is this run's own output, so a fault in it is fatal.
    # It has to be caught here: below, an error while comparing is taken to
    # be the published file's.
    for scenario in refreshed["scenarios"]:
        if not readable(scenario["results"]):
            raise ValueError(f"the refreshed results for {scenario['key']} cannot be read")
    # A results file from another benchmark configuration measured something
    # else; the docs page refuses to render it for the same reason.
    stale = published is not None and published.get("schema") != refreshed.get("schema")
    baseline = None if stale else published
    if baseline is not None:
        try:
            compared = compare(baseline, refreshed)
            note = context(baseline, refreshed)
            was = (baseline.get("versions") or {}).get(HK)
        except UNREADABLE:
            # It parsed, but is not a results file at all: a row that cannot
            # be read is handled in `compare`, and costs only that row.
            baseline, unreadable = None, True
    if baseline is None:
        compared = compare(None, refreshed, unreadable)
    rows, detail, findings, counts, reads = compared

    if unreadable:
        heading = f"### hk {release}, nothing to compare with"
        note = ["The published results could not be read, so no row is compared."]
    elif published is None:
        heading = f"### hk {release}, first measurement"
        note = ["Nothing is published yet, so nothing is compared and every row is new."]
    elif stale:
        heading = f"### hk {release}, first measurement of this benchmark"
        note = [
            f"The published results are from an earlier version of the benchmark (schema "
            f"{published.get('schema')}, now {refreshed.get('schema')}), so nothing is compared "
            "and every row is new."
        ]
    elif was is None:
        heading = f"### hk {release}, published version not recorded"
    elif was == release:
        heading = f"### hk {release}, measured again"
    else:
        heading = f"### hk {was} to {release}"

    names = [name for name in refreshed.get("subjects", {}) if name != HK]
    against = ", ".join(names[:-1]) + f" and {names[-1]}" if len(names) > 1 else "".join(names)
    lines = [
        f"hk v{release} measured against {against} on the "
        f"{refreshed['machine']['runner']} runner, compared with the numbers {SITE} shows now. "
        "Merging publishes the refreshed numbers.",
        "",
        "### Needs a look",
        "",
    ]
    # An all-clear would claim a comparison that was not made.
    uncompared = None
    if baseline is None:
        uncompared = note[0]
    elif all(verdict == "new" for verdict in reads):
        uncompared = (
            "No row was compared: the published results have none of this run's scenarios, "
            "so every row is new."
        )
    elif all(verdict == "not compared" for verdict in reads):
        # The rows were there. Calling them new would contradict the table.
        uncompared = (
            "No row was compared: the published rows for this run's scenarios could not be read."
        )
    elif all(verdict in ("new", "not compared") for verdict in reads):
        uncompared = (
            "No row was compared: each of this run's scenarios is either new or has "
            "published numbers that could not be read."
        )
    if uncompared:
        lines.append(uncompared)
        if findings:
            lines.append("")
    if findings:
        lines += [f"- {finding}" for finding in findings]
    elif not uncompared:
        lines.append(
            "Nothing stands out: no hk row met the conditions for slower under "
            '"How to read the table", and no tool newly beat hk in every timed run.'
        )

    lines += [
        "",
        heading,
        "",
        f"{counts}.",
        "",
        "| Scenario | Published | Refreshed | Change | Other tools | hk against them | Read |",
        "| :--- | ---: | ---: | ---: | :--- | ---: | :--- |",
        *rows,
        "",
        *note,
        "",
        "### How to read the table",
        "",
        "- **Published** is hk's median on the site now and **Refreshed** is this run's.",
        "- **Other tools** is how far the other tools' medians moved between the same two runs. "
        "They share the runner, the fixture and the linters with hk, so a move they all made "
        "is not hk's. **hk against them** is hk's change measured against the middle one.",
        f"- **Read** says faster or slower only when all three hold: hk's median moved by more "
        f"than {NOISE_PERCENT}%, no timed run of one refresh landed in the other's range, and "
        f"hk moved the same way by more than {NOISE_PERCENT}% against the other tools. "
        f"A move within {NOISE_PERCENT}% of theirs follows the others, and one they made further "
        "than hk reads as slowed, or sped up, less than the others. A row with no other tool "
        "measured in both refreshes says so: nothing separates its move from the runner's. "
        "Between earlier refreshes, a tool whose "
        "version had not changed moved 7% or less in 27 of 28 rows.",
        "",
        "<details>",
        "<summary>Every tool in every scenario</summary>",
        "",
        "| Scenario | Tool | Published | Refreshed | Change | Fastest to slowest run |",
        "| :--- | :--- | ---: | ---: | ---: | :--- |",
        *detail,
        "",
        "</details>",
        "",
        "Every tool produced the right files in every timed sample; otherwise this pull request "
        "would not exist.",
        "",
        # benchmark-refresh.yml finds earlier refreshes' pull requests by this
        # line, so it has to start one.
        f"Workflow run: {run_url}",
    ]
    return "\n".join(lines) + "\n"


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--published", help="results.json as the site shows it now, if there is one")
    parser.add_argument("--refreshed", required=True, help="results.json from this run")
    parser.add_argument("--run-url", required=True, help="the workflow run that measured it")
    args = parser.parse_args()
    refreshed = load(args.refreshed)
    if refreshed is None:
        sys.exit(f"no refreshed results at {args.refreshed}")
    published, unreadable = load_published(args.published)
    if unreadable:
        print(f"::warning::the published results at {args.published} could not be read; nothing is compared", file=sys.stderr)
    sys.stdout.write(body(published, refreshed, args.run_url, unreadable))


if __name__ == "__main__":
    main()
