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
`NOISE`, no timed run of one refresh landed in the other's range, and hk moved
against the other tools rather than with them.

Usage: refresh_report.py --refreshed PATH [--published PATH] --run-url URL
"""

import argparse
import json
import statistics
import sys
from pathlib import Path

SITE = "https://hk.jdx.dev/benchmarks"

# The tool the page is about. Every other subject is a control for it: they
# run the same fixture and linters on the same runner in the same job.
HK = "hk"

# Below this a change in a median is not reported as one. Across the refreshes
# for hk 2.3.1, 2.5.0 and 2.6.0, a competitor whose version had not changed
# moved 7% or less in 27 of 28 rows, and 12% in the other.
NOISE = 0.10

# Version keys that are not a measured tool, the harness, or the fixture's
# linters, which are reported apart from each other.
RUNTIMES = ("node", "python", "git")
HARNESS = ("tak",)


def load(path):
    """A results file, or None when nothing has been published yet."""
    if path is None:
        return None
    try:
        return json.loads(Path(path).read_text(encoding="utf-8"))
    except FileNotFoundError:
        return None


def seconds(value):
    return f"{value:.2f} s"


def percent(value):
    return "0%" if round(value * 100) == 0 else f"{value:+.0%}"


def change(before, now):
    return now["median"] / before["median"] - 1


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
    delta = change(before[HK], now[HK])
    field = others(before, now)
    relative = None
    if field:
        relative = (1 + delta) / (1 + statistics.median(field.values())) - 1
    if abs(delta) < NOISE or not disjoint(before[HK], now[HK]):
        return "within noise", relative
    if relative is not None and abs(relative) < NOISE:
        return "follows the others", relative
    return ("slower" if delta > 0 else "faster"), relative


def span(field):
    if not field:
        return "-"
    low, high = min(field.values()), max(field.values())
    return percent(low) if percent(low) == percent(high) else f"{percent(low)} to {percent(high)}"


def moved(published, refreshed, key, names):
    """`name old to new` for each of `names` whose entry under `key` differs."""
    old, new = published.get(key) or {}, refreshed.get(key) or {}
    return [
        f"{name} {old[name]} to {new[name]}"
        for name in names
        if name in old and name in new and old[name] != new[name]
    ]


def context(published, refreshed):
    """What differs between the two refreshes besides hk."""
    subjects = [name for name in refreshed.get("subjects", {}) if name != HK]
    linters = [
        name
        for name in refreshed.get("versions", {})
        if name != HK and name not in subjects and name not in RUNTIMES + HARNESS
    ]
    notes = []
    for label, names in (
        ("Other tools", subjects),
        ("Linters", linters),
        ("Runtimes", RUNTIMES),
        ("Harness", HARNESS),
    ):
        changes = moved(published, refreshed, "versions", names)
        if changes:
            notes.append(f"- {label}: {', '.join(changes)}.")
    for label, key in (("Workload", "workload"), ("Runner", "machine")):
        names = [
            name
            for name, value in (refreshed.get(key) or {}).items()
            if not isinstance(value, (list, dict))
        ]
        changes = moved(published, refreshed, key, names)
        if changes:
            notes.append(f"- {label}: {', '.join(changes)}.")
    if not notes:
        return ["Nothing else differs: same tool, linter and runtime versions, workload and runner."]
    return ["Also different from the published run:", "", *notes]


def compare(published, refreshed):
    """hk's table, every tool's table, and the findings that go above both."""
    before_scenarios = {}
    if published is not None:
        before_scenarios = {scenario["key"]: scenario["results"] for scenario in published["scenarios"]}
    rows, detail, findings, reads = [], [], [], []

    for scenario in refreshed["scenarios"]:
        now = scenario["results"]
        before = before_scenarios.get(scenario["key"])
        title = scenario["title"]
        verdict, relative = read(before, now)
        reads.append(verdict)
        hk_before = before.get(HK) if before else None
        field = others(before, now) if before else {}

        rows.append(
            f"| {title} | {seconds(hk_before['median']) if hk_before else '-'} "
            f"| {seconds(now[HK]['median'])} "
            f"| {percent(change(hk_before, now[HK])) if hk_before else '-'} "
            f"| {span(field)} | {percent(relative) if relative is not None else '-'} | {verdict} |"
        )

        if verdict == "slower":
            finding = (
                f"**{title}**: hk took {seconds(now[HK]['median'])}, up from "
                f"{seconds(hk_before['median'])} ({percent(change(hk_before, now[HK]))}), "
                "and no timed run of one refresh reached the other's range."
            )
            if field:
                finding += f" The other tools moved {span(field)}."
            findings.append(finding)
        for name, result in now.items():
            if name == HK or not ahead(result, now[HK]):
                continue
            if before and name in before and hk_before:
                if ahead(before[name], hk_before):
                    continue  # Already behind this tool on the site.
                since = "On the site now it is not."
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

    counts = ", ".join(
        f"{reads.count(verdict)} {verdict}"
        for verdict in ("slower", "faster", "follows the others", "within noise", "new")
        if verdict in reads
    )
    return rows, detail, findings, counts


def body(published, refreshed, run_url):
    release = refreshed["versions"][HK]
    # A results file from another benchmark configuration measured something
    # else; the docs page refuses to render it for the same reason.
    stale = published is not None and published.get("schema") != refreshed.get("schema")
    baseline = None if stale else published
    rows, detail, findings, counts = compare(baseline, refreshed)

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
    if findings:
        lines += [f"- {finding}" for finding in findings]
    else:
        lines.append(
            f"Nothing stands out: in no scenario did hk slow by more than {NOISE:.0%} against "
            "the other tools with its timed runs clear of the published ones, and no tool newly "
            "beat hk in every timed run."
        )

    if published is None:
        heading, note = f"### hk {release}, first measurement", ["Nothing is published yet, so every row is new."]
    elif stale:
        heading = f"### hk {release}, first measurement of this benchmark"
        note = [
            f"The published results are from an earlier version of the benchmark (schema "
            f"{published.get('schema')}, now {refreshed.get('schema')}), so nothing is compared."
        ]
    elif published["versions"][HK] == release:
        heading, note = f"### hk {release}, measured again", context(published, refreshed)
    else:
        heading = f"### hk {published['versions'][HK]} to {release}"
        note = context(published, refreshed)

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
        f"- **Read** says faster or slower only when hk's median moved by more than {NOISE:.0%}, "
        "no timed run of one refresh landed in the other's range, and hk moved by more than "
        f"{NOISE:.0%} against the other tools. A move it shares with them follows the others. "
        "Between earlier refreshes, a tool whose version had not changed moved 7% or less in "
        "27 of 28 rows.",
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
    sys.stdout.write(body(load(args.published), refreshed, args.run_url))


if __name__ == "__main__":
    main()
