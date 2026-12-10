import json
import tempfile
import unittest
from pathlib import Path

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

    def test_a_move_of_exactly_the_threshold_is_noise(self):
        before = scenario((10.0, 10.0, 10.0))

        self.assertEqual(refresh_report.read(before, scenario((11.0, 11.0, 11.0)))[0], "within noise")
        self.assertEqual(refresh_report.read(before, scenario((9.0, 9.0, 9.0)))[0], "within noise")

    def test_a_move_just_past_the_threshold_is_named(self):
        before = scenario((10.0, 10.0, 10.0))

        self.assertEqual(refresh_report.read(before, scenario((11.0001, 11.0001, 11.0001)))[0], "slower")
        self.assertEqual(refresh_report.read(before, scenario((8.9999, 8.9999, 8.9999)))[0], "faster")

    def test_a_slowdown_the_others_made_further_is_not_called_slower(self):
        before = scenario((10.0, 10.0, 10.1))
        now = scenario((12.0, 12.0, 12.1), lefthook=(30.0, 30.1, 30.2), prek=(22.5, 22.6, 22.7))

        verdict, relative = refresh_report.read(before, now)

        self.assertEqual(verdict, "slowed less than the others")
        self.assertLess(relative, -0.1)

    def test_a_speedup_the_others_made_further_is_not_called_faster(self):
        before = scenario((12.0, 12.0, 12.1), lefthook=(30.0, 30.1, 30.2), prek=(22.5, 22.6, 22.7))
        now = scenario((10.0, 10.0, 10.1))

        verdict, relative = refresh_report.read(before, now)

        self.assertEqual(verdict, "sped up less than the others")
        self.assertGreater(relative, 0.1)

    def test_a_scenario_with_nothing_published_is_new(self):
        self.assertEqual(refresh_report.read(None, scenario((1.0,))), ("new", None))


class CompareTest(unittest.TestCase):
    def test_reports_a_slowdown_with_how_far_the_others_moved(self):
        published = results(scenario((10.0, 10.0, 10.1)))
        refreshed = results(scenario((12.0, 12.0, 12.1), lefthook=(20.4, 20.5, 20.6)))

        rows, _, findings, counts, _ = refresh_report.compare(published, refreshed)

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

        _, _, findings, _, _ = refresh_report.compare(published, refreshed)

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

        _, detail, _, _, _ = refresh_report.compare(results(scenario((10.0, 10.2, 10.4))), refreshed)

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

    def test_names_entries_added_and_removed(self):
        published = results(scenario((10.0,)))
        published["versions"]["black"] = "26.5.1"
        published["subjects"]["pre-commit"] = {}
        published["versions"]["pre-commit"] = "4.6.2"
        published["workload"].update(fixers=["ruff", "black"], checkers=["mypy"])
        refreshed = results(scenario((10.0,)))
        refreshed["versions"]["eslint"] = "10.16.0"
        refreshed["workload"]["checkers"] = ["mypy", "tsc"]

        self.assertEqual(
            refresh_report.context(published, refreshed),
            [
                "Also different from the published run:",
                "",
                "- Other tools: pre-commit 4.6.2 removed.",
                "- Linters: eslint 10.16.0 added, black 26.5.1 removed.",
                "- Workload: fixers removed black, checkers added tsc.",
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
        self.assertIn("no hk row met the conditions for slower under", body)
        self.assertIn("- **Read** says faster or slower only when all three hold", body)

    def test_lists_a_slowdown_the_others_made_further_without_flagging_it(self):
        published = results(scenario((10.0, 10.0, 10.1)))
        refreshed = results(
            scenario((12.0, 12.0, 12.1), lefthook=(30.0, 30.1, 30.2), prek=(22.5, 22.6, 22.7))
        )

        body = refresh_report.body(published, refreshed, "https://example.test/runs/1")

        self.assertIn("| +20% | +50% | -20% | slowed less than the others |", body)
        self.assertIn("\n1 slowed less than the others.\n", body)
        self.assertIn("Nothing stands out", body)

    def test_a_move_with_no_other_tool_in_both_refreshes_says_so(self):
        alone = {"hk": timing(10.0, 10.0, 10.1)}
        published = results(alone)
        refreshed = results(scenario((12.0, 12.0, 12.1)))

        self.assertEqual(
            refresh_report.read(alone, scenario((8.0, 8.0, 8.1)))[0], "faster (no other tool)"
        )
        body = refresh_report.body(published, refreshed, "https://example.test/runs/1")

        self.assertIn("| +20% | - | - | slower (no other tool) |", body)
        self.assertIn(
            "No other tool was measured in both refreshes, so this cannot be told apart "
            "from a slower runner.",
            body,
        )
        self.assertNotIn("Nothing stands out", body)

    def test_gives_no_all_clear_when_no_scenario_matched(self):
        published = results(scenario((10.0, 10.0, 10.1)))
        published["scenarios"] = []
        refreshed = results(scenario((10.0, 10.0, 10.1)))

        body = refresh_report.body(published, refreshed, "https://example.test/runs/1")

        self.assertIn("No row was compared: the published results have none of this run's scenarios", body)
        self.assertIn("| Fix every file | - | 10.00 s | - | - | - | new |", body)
        self.assertNotIn("Nothing stands out", body)

    def test_one_unreadable_published_row_costs_only_that_row(self):
        broken = scenario((3.0, 3.0, 3.1))
        del broken["prek"]["median"]
        published = results(scenario((10.0, 10.0, 10.1)), hk="1.9.0")
        published["scenarios"].append({"key": "check-all", "title": "Check every file", "results": broken})
        refreshed = results(scenario((13.0, 13.0, 13.1)))
        refreshed["scenarios"].append(
            {"key": "check-all", "title": "Check every file", "results": scenario((3.0, 3.0, 3.1))}
        )

        body = refresh_report.body(published, refreshed, "https://example.test/runs/1")

        self.assertIn("### hk 1.9.0 to 2.0.0", body)
        self.assertIn("\n1 not compared, 1 slower.\n", body)
        self.assertIn("- **Fix every file**: hk took 13.00 s, up from 10.00 s (+30%)", body)
        self.assertIn(
            "- **Check every file**: the published row could not be read, so this row was not compared.",
            body,
        )
        self.assertIn("| Check every file | - | 3.00 s | - | - | - | not compared |", body)

    def test_published_bounds_that_are_text_make_the_row_unreadable(self):
        texted = scenario((3.0, 3.0, 3.1))
        texted["hk"].update(min="3.0", max="3.1")
        published = results(scenario((10.0, 10.0, 10.1)), hk="1.9.0")
        published["scenarios"].append({"key": "check-all", "title": "Check every file", "results": texted})
        refreshed = results(scenario((13.0, 13.0, 13.1)))
        refreshed["scenarios"].append(
            {"key": "check-all", "title": "Check every file", "results": scenario((4.0, 4.0, 4.1))}
        )

        body = refresh_report.body(published, refreshed, "https://example.test/runs/1")

        self.assertIn("| Check every file | - | 4.00 s | - | - | - | not compared |", body)
        self.assertIn("- **Fix every file**: hk took 13.00 s, up from 10.00 s (+30%)", body)

    def test_infinite_or_null_published_results_make_the_row_unreadable(self):
        infinite = scenario((3.0, 3.0, 3.1))
        infinite["prek"].update(median=float("inf"), min=float("inf"), max=float("inf"))
        for broken in (infinite, None):
            published = results(scenario((10.0, 10.0, 10.1)), hk="1.9.0")
            published["scenarios"].append({"key": "check-all", "title": "Check every file", "results": broken})
            refreshed = results(scenario((13.0, 13.0, 13.1)))
            refreshed["scenarios"].append(
                {"key": "check-all", "title": "Check every file", "results": scenario((4.0, 4.0, 4.1))}
            )

            body = refresh_report.body(published, refreshed, "https://example.test/runs/1")

            self.assertIn("| Check every file | - | 4.00 s | - | - | - | not compared |", body)
            self.assertIn("- **Fix every file**: hk took 13.00 s, up from 10.00 s (+30%)", body)

    def test_a_lone_null_published_result_is_not_called_new(self):
        published = results(None)
        refreshed = results(scenario((10.0, 10.0, 10.1)))

        body = refresh_report.body(published, refreshed, "https://example.test/runs/1")

        self.assertIn("No row was compared: the published rows for this run's scenarios could not be read.", body)
        self.assertNotIn("every row is new", body)

    def test_unreadable_rows_are_not_called_new(self):
        broken = scenario((10.0, 10.0, 10.1))
        del broken["lefthook"]["median"]
        published = results(broken)
        refreshed = results(scenario((10.0, 10.2, 10.4), prek=(9.0, 9.1, 9.2)))

        body = refresh_report.body(published, refreshed, "https://example.test/runs/1")
        look = body[body.index("### Needs a look") : body.index("### hk 2.0.0")]

        self.assertIn(
            "No row was compared: the published rows for this run's scenarios could not be read.",
            look,
        )
        self.assertNotIn("every row is new", look)
        self.assertNotIn("Nothing stands out", look)
        # prek's published numbers were there, so this is not called a first.
        self.assertIn(
            "prek beat hk in every timed run (9.10 s against 10.20 s). "
            "The published row could not be read, so this may not be new.",
            look,
        )
        self.assertNotIn("The site has no earlier number", look)

    def test_a_mix_of_new_and_unreadable_rows_is_described_as_both(self):
        broken = scenario((10.0, 10.0, 10.1))
        del broken["lefthook"]["median"]
        refreshed = results(scenario((10.0, 10.0, 10.1)))
        refreshed["scenarios"].append(
            {"key": "check-all", "title": "Check every file", "results": scenario((3.0, 3.0, 3.1))}
        )

        body = refresh_report.body(results(broken), refreshed, "https://example.test/runs/1")

        self.assertIn(
            "No row was compared: each of this run's scenarios is either new or has "
            "published numbers that could not be read.",
            body,
        )
        self.assertIn("\n1 not compared, 1 new.\n", body)
        self.assertNotIn("Nothing stands out", body)

    def test_an_unreadable_file_does_not_claim_no_earlier_number(self):
        refreshed = results(scenario((10.0, 10.2, 10.4), prek=(9.0, 9.1, 9.2)))

        unread = refresh_report.body(None, refreshed, "https://example.test/runs/1", True)
        first = refresh_report.body(None, refreshed, "https://example.test/runs/1")

        self.assertIn(
            "prek beat hk in every timed run (9.10 s against 10.20 s). "
            "The published row could not be read, so this may not be new.",
            unread,
        )
        self.assertNotIn("this row was not compared", unread)
        # With nothing published at all, there is no earlier number.
        self.assertIn("The site has no earlier number for this pair.", first)

    def test_a_malformed_published_entry_costs_only_itself(self):
        published = results(scenario((10.0, 10.0, 10.1)), hk="1.9.0")
        published["scenarios"].insert(0, None)
        refreshed = results(scenario((13.0, 13.0, 13.1)))

        body = refresh_report.body(published, refreshed, "https://example.test/runs/1")

        self.assertIn("### hk 1.9.0 to 2.0.0", body)
        self.assertIn(
            "- 1 published scenario entry could not be read, so a row that was among them reads as new.",
            body,
        )
        self.assertIn("- **Fix every file**: hk took 13.00 s, up from 10.00 s (+30%)", body)

    def test_a_published_file_without_its_hk_version_is_still_compared(self):
        published = results(scenario((10.0, 10.0, 10.1)))
        del published["versions"]["hk"]
        refreshed = results(scenario((13.0, 13.0, 13.1)))

        body = refresh_report.body(published, refreshed, "https://example.test/runs/1")

        self.assertIn("### hk 2.0.0, published version not recorded", body)
        self.assertIn("- **Fix every file**: hk took 13.00 s, up from 10.00 s (+30%)", body)

    def test_no_verdict_name_holds_the_comma_that_separates_the_counts(self):
        for verdict in refresh_report.VERDICTS:
            self.assertNotIn(",", verdict)

    def test_compares_nothing_across_a_benchmark_change_or_a_first_run(self):
        refreshed = results(scenario((10.0, 10.0, 10.1)))
        older = results(scenario((5.0, 5.0, 5.1)), schema=3)

        changed = refresh_report.body(older, refreshed, "https://example.test/runs/1")
        first = refresh_report.body(None, refreshed, "https://example.test/runs/1")

        self.assertIn("(schema 3, now 4), so nothing is compared", changed)
        self.assertIn("| Fix every file | - | 10.00 s | - | - | - | new |", changed)
        self.assertIn("Nothing is published yet, so nothing is compared and every row is new.", first)
        # No comparison was made, so there is no all-clear to give.
        self.assertNotIn("Nothing stands out", changed)
        self.assertNotIn("Nothing stands out", first)
        look = first[first.index("### Needs a look") : first.index("### hk 2.0.0, first measurement")]
        self.assertIn("Nothing is published yet", look)

    def test_a_first_run_still_names_a_tool_that_beats_hk(self):
        refreshed = results(scenario((10.0, 10.2, 10.4), prek=(9.0, 9.1, 9.2)))

        body = refresh_report.body(None, refreshed, "https://example.test/runs/1")

        self.assertIn(
            "- **Fix every file**: prek beat hk in every timed run (9.10 s against 10.20 s). "
            "The site has no earlier number for this pair.",
            body,
        )

    def test_reports_without_a_comparison_when_the_published_file_is_unreadable(self):
        refreshed = results(scenario((10.0, 10.0, 10.1)))
        with tempfile.TemporaryDirectory() as directory:
            malformed = Path(directory) / "results.json"
            malformed.write_text("{not json", encoding="utf-8")
            published, unreadable = refresh_report.load_published(malformed)
            absent = refresh_report.load_published(Path(directory) / "missing.json")
            malformed.write_text("null", encoding="utf-8")
            null = refresh_report.load_published(malformed)
        self.assertEqual((published, unreadable), (None, True))
        self.assertEqual(absent, (None, False))
        self.assertEqual(null, (None, True))
        self.assertEqual(refresh_report.load_published(None), (None, False))

        body = refresh_report.body(published, refreshed, "https://example.test/runs/1", unreadable)
        # Valid JSON that is not a results file is no more comparable.
        wrong_shape = refresh_report.body(
            {"schema": 4, "versions": {}}, refreshed, "https://example.test/runs/1"
        )

        not_a_list = refresh_report.body(
            {"schema": 4, "versions": {"hk": "1.9.0"}, "scenarios": "broken"},
            refreshed,
            "https://example.test/runs/1",
        )

        for text in (body, wrong_shape, not_a_list):
            self.assertIn("The published results could not be read, so no row is compared.", text)
            # A row of a file that was there is not new.
            self.assertIn("| Fix every file | - | 10.00 s | - | - | - | not compared |", text)
            self.assertIn("\n1 not compared.\n", text)
            self.assertNotIn("Nothing stands out", text)

    def test_a_refreshed_timing_that_is_not_a_usable_number_is_fatal(self):
        published = results(scenario((10.0, 10.0, 10.1)))
        for value in (float("inf"), float("nan"), 0, "10.0", None):
            broken = scenario((10.0, 10.0, 10.1))
            broken["hk"]["median"] = value

            # Not blamed on the published file, with or without one to compare.
            for old in (published, None):
                with self.assertRaisesRegex(ValueError, "the refreshed results for fix-all cannot be read"):
                    refresh_report.body(old, results(broken), "https://example.test/runs/1")

    def test_a_malformed_refreshed_file_is_still_fatal(self):
        with tempfile.TemporaryDirectory() as directory:
            malformed = Path(directory) / "results.json"
            malformed.write_text("{not json", encoding="utf-8")
            with self.assertRaises(json.JSONDecodeError):
                refresh_report.load(malformed)


if __name__ == "__main__":
    unittest.main()
