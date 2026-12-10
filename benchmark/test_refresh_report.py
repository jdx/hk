import unittest

import refresh_report


def timing(*runs):
    """One tool's result in one scenario, from its timed runs."""
    ordered = sorted(runs)
    return {
        "median": ordered[len(ordered) // 2],
        "min": ordered[0],
        "max": ordered[-1],
        "correct": {"passed": len(runs), "total": len(runs)},
    }


def results(scenario, hk="2.0.0", **extra):
    tools = {"hk": hk, "lefthook": "2.2.4", "prek": "0.5.12"}
    return {
        "schema": 4,
        "machine": {"runner": "jdx-perf-v1 (8 CPUs)", "kernel": "6.8.0"},
        "versions": {**tools, "ruff": "0.17.6", "node": "26.14.0", "tak": "0.0.18"},
        "workload": {"files": 6159, "fixers": ["ruff"]},
        "subjects": {name: {} for name in tools},
        "scenarios": [{"key": "fix-all", "title": "Fix every file", "results": scenario}],
        **extra,
    }


def scenario(hk, lefthook=(20.0, 20.1, 20.2), prek=(15.0, 15.1, 15.2)):
    return {"hk": timing(*hk), "lefthook": timing(*lefthook), "prek": timing(*prek)}


class ReadTest(unittest.TestCase):
    def test_a_small_move_is_noise_however_tight_the_runs(self):
        before, now = scenario((10.0, 10.0, 10.0)), scenario((10.8, 10.8, 10.8))

        self.assertEqual(refresh_report.read(before, now)[0], "within noise")

    def test_a_large_move_is_noise_while_the_runs_overlap(self):
        before, now = scenario((9.0, 10.0, 13.0)), scenario((12.5, 13.0, 14.0))

        self.assertEqual(refresh_report.read(before, now)[0], "within noise")

    def test_a_move_hk_made_alone_is_named(self):
        fast, slow = scenario((10.0, 10.0, 10.1)), scenario((12.0, 12.0, 12.1))

        self.assertEqual(refresh_report.read(fast, slow)[0], "slower")
        self.assertEqual(refresh_report.read(slow, fast)[0], "faster")

    def test_a_move_every_tool_made_follows_the_others(self):
        before = scenario((10.0, 10.0, 10.1))
        now = scenario((12.4, 12.4, 12.5), lefthook=(24.0, 24.1, 24.2), prek=(18.6, 18.7, 18.8))

        verdict, relative = refresh_report.read(before, now)

        self.assertEqual(verdict, "follows the others")
        # hk rose 24% and the other two about 20% and 24%.
        self.assertLess(abs(relative), 0.05)

    def test_hk_holding_while_the_others_improve_is_not_called_slower(self):
        before = scenario((10.0, 10.0, 10.1))
        now = scenario((10.2, 10.2, 10.3), lefthook=(15.0, 15.1, 15.2), prek=(11.0, 11.1, 11.2))

        self.assertEqual(refresh_report.read(before, now)[0], "within noise")

    def test_a_scenario_with_nothing_published_is_new(self):
        self.assertEqual(refresh_report.read(None, scenario((1.0,))), ("new", None))


class CompareTest(unittest.TestCase):
    def test_reports_a_slowdown_with_how_far_the_others_moved(self):
        published = results(scenario((10.0, 10.0, 10.1)))
        refreshed = results(scenario((12.0, 12.0, 12.1), lefthook=(20.4, 20.5, 20.6)))

        rows, _, findings, counts = refresh_report.compare(published, refreshed)

        self.assertEqual(
            rows, ["| Fix every file | 10.00 s | 12.00 s | +20% | 0% to +2% | +19% | slower |"]
        )
        self.assertEqual(counts, "1 slower")
        self.assertEqual(
            findings,
            [
                "**Fix every file**: hk took 12.00 s, up from 10.00 s (+20%), and no timed run "
                "of one refresh reached the other's range. The other tools moved 0% to +2%."
            ],
        )

    def test_reports_a_tool_that_newly_beats_hk_in_every_run(self):
        published = results(scenario((10.0, 10.2, 10.4), prek=(10.3, 10.5, 10.6)))
        refreshed = results(scenario((10.0, 10.2, 10.4), prek=(9.0, 9.1, 9.2)))

        _, _, findings, _ = refresh_report.compare(published, refreshed)

        self.assertEqual(
            findings,
            [
                "**Fix every file**: prek beat hk in every timed run (9.10 s against 10.20 s). "
                "On the site now it is not."
            ],
        )

    def test_says_nothing_of_a_tool_that_already_led_or_only_ties(self):
        led = results(scenario((10.0, 10.2, 10.4), prek=(9.0, 9.1, 9.2)))
        tie = results(scenario((10.0, 10.2, 10.4), prek=(9.9, 10.1, 10.3)))

        self.assertEqual(refresh_report.compare(led, led)[2], [])
        self.assertEqual(refresh_report.compare(tie, tie)[2], [])

    def test_lists_every_tool_and_marks_a_wrong_result(self):
        refreshed = results(scenario((10.0, 10.2, 10.4)))
        refreshed["scenarios"][0]["results"]["prek"]["correct"]["passed"] = 2

        _, detail, _, _ = refresh_report.compare(results(scenario((10.0, 10.2, 10.4))), refreshed)

        self.assertEqual(
            detail,
            [
                "| Fix every file | hk | 10.20 s | 10.20 s | 0% | 10.00 s to 10.40 s |",
                "| Fix every file | lefthook | 20.10 s | 20.10 s | 0% | 20.00 s to 20.20 s |",
                "| Fix every file | prek | 15.10 s | 15.10 s | 0% | 15.00 s to 15.20 s (wrong 1/3) |",
            ],
        )


class ContextTest(unittest.TestCase):
    def test_names_what_else_changed_by_kind(self):
        published = results(scenario((10.0,)))
        published["versions"].update(prek="0.5.4", ruff="0.16.9", node="26.10.0", tak="0.0.13")
        published["machine"]["kernel"] = "6.7.0"
        published["workload"]["files"] = 6000

        self.assertEqual(
            refresh_report.context(published, results(scenario((10.0,)))),
            [
                "Also different from the published run:",
                "",
                "- Other tools: prek 0.5.4 to 0.5.12.",
                "- Linters: ruff 0.16.9 to 0.17.6.",
                "- Runtimes: node 26.10.0 to 26.14.0.",
                "- Harness: tak 0.0.13 to 0.0.18.",
                "- Workload: files 6000 to 6159.",
                "- Runner: kernel 6.7.0 to 6.8.0.",
            ],
        )

    def test_says_so_when_only_hk_changed(self):
        same = results(scenario((10.0,)))

        self.assertEqual(
            refresh_report.context(same, same),
            ["Nothing else differs: same tool, linter and runtime versions, workload and runner."],
        )


class BodyTest(unittest.TestCase):
    def test_leads_with_the_findings_and_ends_with_the_run(self):
        published = results(scenario((10.0, 10.0, 10.1)), hk="1.9.0")
        refreshed = results(scenario((12.0, 12.0, 12.1)))

        body = refresh_report.body(published, refreshed, "https://example.test/runs/1")

        self.assertLess(body.index("### Needs a look"), body.index("### hk 1.9.0 to 2.0.0"))
        self.assertLess(body.index("### hk 1.9.0 to 2.0.0"), body.index("<details>"))
        self.assertIn("- **Fix every file**: hk took 12.00 s, up from 10.00 s (+20%)", body)
        # The workflow finds earlier refreshes by a line that starts like this.
        self.assertEqual(body.splitlines()[-1], "Workflow run: https://example.test/runs/1")

    def test_says_so_when_nothing_stands_out(self):
        same = results(scenario((10.0, 10.0, 10.1)))

        body = refresh_report.body(same, same, "https://example.test/runs/1")

        self.assertIn("Nothing stands out", body)
        self.assertIn("### hk 2.0.0, measured again", body)

    def test_the_clear_report_does_not_deny_a_slowdown_inside_the_overlap(self):
        published = results(scenario((9.0, 10.0, 13.0)))
        refreshed = results(scenario((12.5, 13.0, 14.0)))

        body = refresh_report.body(published, refreshed, "https://example.test/runs/1")

        self.assertIn("| Fix every file | 10.00 s | 13.00 s | +30% | 0% | +30% | within noise |", body)
        self.assertIn(
            "in no scenario did hk slow by more than 10% against the other tools "
            "with its timed runs clear of the published ones",
            body,
        )

    def test_compares_nothing_across_a_benchmark_change_or_a_first_run(self):
        refreshed = results(scenario((10.0, 10.0, 10.1)))
        older = results(scenario((5.0, 5.0, 5.1)), schema=3)

        changed = refresh_report.body(older, refreshed, "https://example.test/runs/1")
        first = refresh_report.body(None, refreshed, "https://example.test/runs/1")

        self.assertIn("(schema 3, now 4), so nothing is compared", changed)
        self.assertIn("| Fix every file | - | 10.00 s | - | - | - | new |", changed)
        self.assertIn("Nothing is published yet, so every row is new.", first)


if __name__ == "__main__":
    unittest.main()
