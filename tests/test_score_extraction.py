"""The scorer of recorded drafts. A right draft gets full marks, and each planted fault costs what it should."""
import contextlib
import dataclasses
import io
import json
import shutil
import sys
import tempfile
import unittest
from pathlib import Path
from unittest import mock

ROOT = Path(__file__).resolve().parent.parent
sys.path[:0] = [str(ROOT / "scripts"), str(ROOT / "tests")]
import extraction_cases as cases
import score_extraction as scorer
from drafts import SOURCE, element, fresh, quote, step

TUNING = cases.digest_of([case for case in cases.load_cases() if case.set == "tuning"])
TARGETS = {"runs": 1, "share_found": 0.9, "share_correct": 0.9, "quotes_exact": 1.0, "changes_kept": 1.0}


def marked(kept=None):
    """The small text of the tests, with every element of its draft marked."""
    marks = [cases.Mark(e["id"], (e["type"],), (e["quotes"][0]["text"],), (e["name"].split()[0].lower(),),
                        (e["performer"],) if e.get("performer") else ()) for e in fresh()["elements"]]
    optional = (cases.Mark("O1", ("activity",), ("The hut was painted in May",), ("paint",), ()),)
    return cases.Case("boat", "tuning", "p", {"boat.md": SOURCE}, tuple(marks), optional,
                      (("A1", "D1"), ("A3", "A5")),
                      dict.fromkeys(cases.GRADERS[:5 if kept else 4], "It holds"), "moved" if kept else None, kept)


def in_folder(draft):
    """The draft as a live run gives it, with its texts in the folder `sources`."""
    for row in scorer.drafts.rows((draft or {}).get("sources")):
        row["path"] = f"sources/{row.get('path')}"
    return draft


class OneDraft(unittest.TestCase):
    def counts(self, draft, kept=None):
        return scorer.score(marked(kept), in_folder(draft))

    def test_two_sources_with_one_path_are_a_problem(self):
        draft = in_folder(fresh())
        draft["sources"].append({"id": "S2", "path": "./sources/boat.md", "kind": "document"})
        self.assertEqual(scorer.score(marked(), draft).accepted, 0)

    def test_a_source_that_the_check_refuses_is_a_problem(self):
        for change in ({"path": "/nowhere/boat.md"}, {"kind": "policy"}, {"path": "boat.md"}, {"path": "sources/other.md"},
                       {"more": 1}):
            draft = in_folder(fresh())
            draft["sources"][0] |= change
            self.assertEqual(scorer.score(marked(), draft).accepted, 0, change)

    def test_a_right_draft_has_everything(self):
        s = self.counts(fresh())
        self.assertEqual((s.found, s.marked, s.correct, s.extracted, s.exact, s.quotes), (13, 13, 13, 13, 14, 14))
        self.assertEqual((s.in_order, s.pairs, s.accepted), (2, 2, 1))

    def test_what_comes_before_what(self):
        for first, then, expected in (("E1", "A5", True), ("A3", "A5", True), ("A4", "A5", True), ("A5", "A3", False),
                                      ("A3", "A4", False), ("A2", "A5", False), ("A5", "A5", False)):
            self.assertEqual(scorer.comes_before(fresh(), first, then), expected, (first, then))

    def test_an_optional_step_in_a_branch_is_not_before_what_follows_the_join(self):
        draft = fresh()
        element(draft, "A3")["next"] = "D9"
        at = [quote("8", "the clerk writes the contract")]
        draft["elements"] += [
            step("D9", "choice", "Copy?", at, outcomes=[{"label": "Yes", "next": "A9"}, {"label": "No", "next": "M1"}]),
            step("A9", "activity", "Copy it", at, next="M1"), step("M1", "merge", "Copied or not", at, next="J1")]
        self.assertFalse(scorer.comes_before(draft, "A9", "A5"))
        self.assertTrue(scorer.comes_before(draft, "A3", "A5"))
        element(draft, "D9")["outcomes"][1]["next"] = "J1"  # now the join waits for ever
        self.assertFalse(scorer.comes_before(draft, "A9", "A5"))
        self.assertEqual(self.counts(fresh()).extracted, 13)

    def test_a_quote_of_everything_or_of_one_word_shows_nothing(self):
        for text, lines in ((SOURCE.strip(), "1-13"), ("writes", "8")):
            draft = fresh()
            element(draft, "A3")["quotes"] = [quote(lines, text)]
            s = self.counts(draft)
            self.assertEqual((s.found, s.exact), (12, 14))

    def test_an_order_that_could_not_be_followed_to_the_end_is_not_right(self):
        with mock.patch.object(scorer.drafts, "MOST_STATES", 1):
            self.assertFalse(scorer.comes_before(fresh(), "A1", "D1"))
        real = scorer.drafts.play

        def cut(elements, keep, blocked):
            return real(elements, keep, blocked)[0], [] if blocked else [scorer.drafts.TOO_MUCH]
        with mock.patch.object(scorer.drafts, "play", cut):  # cut off only after `then` was reached
            self.assertTrue(scorer.comes_before(fresh(), "A1", "D1"))

    def test_a_false_quote_of_a_merge_counts(self):
        draft = fresh()
        draft["elements"].append(step("M1", "merge", "x", [quote("5", "NOT THERE")], next="A1"))
        s = self.counts(draft)
        self.assertEqual((s.exact, s.quotes), (14, 15))

    def test_a_merge_counts_neither_way(self):
        draft = fresh()
        draft["elements"].append(step("M1", "merge", "x", [quote("5", "A guest asks")], next="A1"))
        self.assertEqual(self.counts(draft).extracted, 13)

    def test_a_loop_does_not_hide_the_order(self):
        draft = fresh()
        element(draft, "D1")["outcomes"].append({"label": "Again", "condition": "It is wet", "next": "A1"})
        self.assertTrue(scorer.comes_before(draft, "A1", "D1"))
        self.assertFalse(scorer.comes_before(draft, "D1", "A1"))

    def test_each_fault_costs_one_found_and_one_correct(self):
        for name, change in (("A3", {"performer": "guest"}), ("A3", {"performer": "second clerk"}), ("A3", {"name": "Hoist the flag"}), ("A3", {"type": "rule"}),
                             ("A3", {"quotes": [quote("13", "The hut was painted in May.")]}),
                             ("A3", {"quotes": [quote("8", "the clerk writes the c0ntract")]})):
            draft = fresh()
            element(draft, name).update(change)
            s = self.counts(draft)
            self.assertEqual((s.found, s.correct, s.extracted), (12, 12, 13), change)

    def test_an_invented_element_and_a_second_copy_are_wrong(self):
        for extra in (step("Z1", "activity", "Pay the deposit", [quote("9", "The boat is lent.")], performer="guest"),
                      {**element(fresh(), "A3"), "id": "Z1"}):
            draft = fresh()
            draft["elements"].append(extra)
            s = self.counts(draft)
            self.assertEqual((s.found, s.correct, s.extracted), (13, 13, 14))

    def test_an_optional_element_counts_neither_way(self):
        draft = fresh()
        draft["elements"].append(step("Z1", "activity", "Paint the hut", [quote("13", "The hut was painted in May.")]))
        s = self.counts(draft)
        self.assertEqual((s.found, s.correct, s.extracted, s.optional), (13, 13, 13, 1))

    def test_two_marks_in_one_sentence_need_two_elements(self):
        whole = [quote("8-9", "the clerk writes the contract,\nand the pump empties the boat")]
        draft = fresh()
        for name in ("A3", "A4"):
            element(draft, name)["quotes"] = whole
        self.assertEqual(self.counts(draft).found, 13)
        draft["elements"].remove(element(draft, "A4"))
        self.assertEqual(self.counts(draft).found, 12)

    def test_no_draft_has_found_nothing_and_kept_nothing(self):
        s = self.counts(None, cases.Kept(("A1",), (), (("A1", "D1"),)))
        self.assertEqual((s.marked, s.found, s.changes, s.kept, s.drafts, s.accepted), (13, 0, 1, 0, 1, 0))

    def test_a_draft_of_wrong_values_is_scored_and_does_not_stop_the_scorer(self):
        for draft in ({}, {"process": 3, "sources": "x", "elements": [1, {"id": [], "type": {}, "quotes": 5}]},
                      {"sources": [{"id": []}], "elements": [{"quotes": [{"source": []}], "outcomes": 1, "type": "choice"}]}):
            s = self.counts(draft)
            self.assertEqual((s.found, s.accepted), (0, 0))

    def test_a_change_is_kept_only_if_all_of_it_shows(self):
        good = cases.Kept(("A1", "A5"), ("photo",), (("A1", "D1"),))
        self.assertEqual(self.counts(fresh(), good).kept, 1)
        for kept in (cases.Kept(("A1",), ("contract",), ()), cases.Kept(("A1",), (), (("D1", "A1"),)),
                     cases.Kept(("A1",), (), (("A3", "A4"),))):
            self.assertEqual(self.counts(fresh(), kept).kept, 0, kept)
        draft = fresh()
        draft["elements"].remove(element(draft, "A5"))
        self.assertEqual(self.counts(draft, good).kept, 0)


class Grades(unittest.TestCase):
    def grades(self, draft, kept=None):
        rows = scorer.grade(marked(kept), in_folder(draft), TARGETS)
        self.assertTrue(all(row.keys() == {"text", "passed", "evidence"} for row in rows))
        return [row["passed"] for row in rows], "\n".join(row["evidence"] for row in rows)

    def test_a_right_draft_and_none(self):
        self.assertEqual(self.grades(fresh())[0], [True] * 4)
        self.assertEqual(self.grades(None)[0], [False] * 4)

    def test_each_statement_fails_for_its_own_fault(self):
        kept = cases.Kept(("A1",), (), (("A1", "D1"),))
        self.assertEqual(self.grades(fresh(), kept)[0], [True] * 5)
        draft = fresh()
        element(draft, "A3")["quotes"][0]["text"] = "the clerk writes the c0ntract"
        self.assertEqual(self.grades(draft, kept)[0], [False, False, True, True, True])
        draft = fresh()
        draft["elements"] += [{**element(fresh(), "A3"), "id": f"Z{n}"} for n in range(2)]
        passed, evidence = self.grades(draft, kept)
        self.assertEqual(passed[2:], [True, False, True])
        self.assertIn("- not marked: activity", evidence)
        passed, evidence = self.grades(fresh(), cases.Kept(("A1",), (), (("D1", "A1"),)))
        self.assertEqual(passed, [True, True, True, True, False])
        self.assertIn("CHANGE NOT KEPT: D1 does not come before A1", evidence)


class TheProcessItself(unittest.TestCase):
    """Whether a quote names the process, and whether its purpose is that of the text or is left open."""

    NAME, WHY = ("The harbor master owns this procedure",), ("A guest asks for a boat at the hut",)

    def counted(self, purpose, given, *quotes):
        draft = fresh()
        draft["process"].update(purpose=given, quotes=[quote(*q) for q in quotes])
        s = scorer.score(dataclasses.replace(marked(), whole=self.NAME, purpose=purpose), draft)
        return (s.named, s.purposes_right), "\n".join(s.notes)

    def test_each_way_to_be_right_or_wrong(self):
        name, why = ("3", self.NAME[0]), ("5", self.WHY[0])
        for purpose, given, quotes, expected, words in (
                (None, None, [name], (1, 1), ""),
                (None, "Guests can row", [name], (1, 0), "no text gives a purpose, but the draft does: 'Guests can row'"),
                (self.WHY, "Guests can row", [name, why], (1, 1), ""),
                (self.WHY, "Guests can row", [name], (1, 0), "the purpose is not given with the passage that states it"),
                (self.WHY, None, [name, why], (1, 0), "the purpose is not given"),
                (None, None, [why], (0, 1), "no quote of the process names it")):
            with self.subTest(purpose=purpose, given=given, quotes=quotes):
                counted, notes = self.counted(purpose, given, *quotes)
                self.assertEqual(counted, expected)
                self.assertIn(words, notes)

    def test_a_set_without_these_marks_does_not_count_them(self):
        s = scorer.score(marked(), fresh())
        self.assertEqual((s.wholes, s.named, s.purposes, s.purposes_right), (0, 0, 0, 0))
        case = dataclasses.replace(marked(), whole=self.NAME)
        nothing = scorer.score(case, {})
        self.assertEqual((nothing.wholes, nothing.named, nothing.purposes_right), (1, 0, 0))
        self.assertIn("boat: the draft does not say whether there is a purpose", nothing.notes)
        for odd in ("", 3):
            draft = fresh()
            draft["process"]["purpose"] = odd
            self.assertEqual(scorer.score(dataclasses.replace(case, purpose=None), draft).purposes_right, 0)
        told = scorer.grade(dataclasses.replace(case, purpose=None), fresh(), TARGETS)
        self.assertIn("no text gives a purpose, but the draft does", told[2]["evidence"])

    def test_an_exception_with_a_handler_leaves_the_order_as_it_is(self):
        """The correction after a choice is an activity in the flow, and the exception about it names it too."""
        draft = fresh()
        draft["elements"].append(step("X2", "exception", "No licence", [quote("6", "If there is no licence")], exception_kind="exception",
                                      at="A1", handled_by="A2", handling="The clerk says no"))
        self.assertTrue(scorer.comes_before(fresh(), "D1", "A2"))
        self.assertTrue(scorer.comes_before(draft, "D1", "A2"))
        draft["elements"].append(step("X3", "exception", "Boat ready", [quote("6", "If there is no licence")], exception_kind="workaround",
                                      at="E1", handled_by="A3", handling="The clerk writes at once"))
        self.assertTrue(scorer.comes_before(fresh(), "A1", "A3"))
        self.assertFalse(scorer.comes_before(draft, "A1", "A3"), "a shortcut to a step that no choice leads to is a second way")

    def test_the_page_shows_them_only_where_they_are_marked(self):
        def page(case):
            one = scorer.score(case, fresh())
            about = {"made_by": "a test", "date": "2026-12-30", "set": "tuning", "runs": 1, "skill_digest": "y"}
            return scorer.report([scorer.Recorded("x", about, ((one, scorer.Score()),))], TARGETS, "y")
        self.assertNotIn("Purpose right", page(marked()))
        table = [line for line in page(dataclasses.replace(marked(), whole=self.NAME)).splitlines() if line.startswith("|")]
        self.assertTrue(table[2].endswith("| 1 of 1 | 0 of 1 |"), table[2])
        self.assertEqual({line.count("|") for line in table}, {11})


class RecordedRuns(unittest.TestCase):
    def setUp(self):
        self.folder = Path(tempfile.mkdtemp())
        self.addCleanup(shutil.rmtree, self.folder)
        self.about = {"made_by": "a test", "date": "2026-12-29", "set": "tuning",
                      "runs": 1, "skill_digest": "y", "cases_digest": TUNING}
        (self.folder / "test" / "1").mkdir(parents=True)

    def run_main(self, *args):
        (self.folder / "test" / "run.json").write_text(json.dumps(self.about))
        out, err = io.StringIO(), io.StringIO()
        full = ["score", "--runs", str(self.folder), "--results", str(self.folder / "RESULTS.md"), *args]
        with mock.patch.object(sys, "argv", full), mock.patch.object(scorer, "digest_of", return_value="y"), \
                contextlib.redirect_stdout(out), contextlib.redirect_stderr(err):
            return scorer.main(), out.getvalue(), err.getvalue()

    def test_missing_drafts_count_as_nothing_found(self):
        status, out, _ = self.run_main("--details")
        self.assertEqual(status, 0)
        self.assertIn("**With the skill.**", out)
        self.assertRegex(out, r"\| Run 1 \| 0 of \d+, 0\.0% \| 0 of 0, 0\.0% \|")
        self.assertIn("bicycle-repair: there is no draft that can be read", out)

    def test_only_the_reported_set_with_this_skill_can_reach_the_target(self):
        good = scorer.Score(10, 9, 10, 9, 5, 5, changes=1, kept=1)
        changed = "No proof of the target: the skill has changed since these runs"
        for name, digest, targets, words in (
                (cases.PROOFS[-1], "y", TARGETS, "Target reached"),
                (cases.PROOFS[-1], "y", {**TARGETS, "runs": 2}, "Target missed"),
                ("reported", "y", TARGETS, "No proof of the target: these texts are used up"),
                ("reported", "x", TARGETS, f"Target reached by an earlier version of the skill. {changed}"),
                ("reported", "x", {**TARGETS, "runs": 2}, f"Target missed by an earlier version of the skill. {changed}"),
                ("reported", None, TARGETS, "Without the skill, for comparison"), ("tuning", "y", TARGETS, "With the skill"),
                ("tuning", "x", TARGETS, changed)):
            recorded = scorer.Recorded("x", {**self.about, "set": name, "skill_digest": digest}, ((good, good),))
            self.assertEqual(scorer.verdict(recorded, targets, "y"), words)

    def test_marks_that_changed_after_the_runs_prove_nothing(self):
        chosen = [case for case in cases.load_cases() if case.set == "tuning"]
        self.assertIn("**With the skill.**", self.run_main()[1])
        for other in (cases.digest_of(chosen[:-1]), None):
            self.about["cases_digest"] = other
            self.assertIn("**No proof of the target: the texts or their marks have changed since these runs.**", self.run_main()[1])

    def test_the_page_has_to_be_what_the_runs_give(self):
        self.assertEqual(self.run_main("--write")[0], 0)
        self.assertEqual(self.run_main("--check")[0], 0)
        (self.folder / "test" / "1" / "bicycle-repair.json").write_text("{}")
        page = self.folder / "RESULTS.md"
        page.write_text(page.read_text().replace("0.0%", "90.0%"))
        status, _, err = self.run_main("--check")
        self.assertEqual(status, 1)
        self.assertIn("is not what the recorded runs give", err)

    def test_a_draft_of_no_case_and_a_missing_run_stop_the_scorer(self):
        self.about["runs"] = 2
        self.assertEqual(self.run_main()[0], 2)
        self.about["runs"] = 0
        self.assertIn("has no runs", self.run_main()[2])
        self.about["runs"] = 1
        (self.folder / "test" / "1" / "other.json").write_text("{}")
        self.assertIn("does not fit the cases other", self.run_main()[2])
        shutil.rmtree(self.folder / "test")
        (self.folder / "test").mkdir()
        self.about["runs"] = "one"
        self.assertEqual(self.run_main()[0], 2)

    def test_a_recording_that_is_no_object(self):
        self.about = []
        self.assertIn("The runs could not be scored", self.run_main()[2])

    def test_the_comparison_without_the_skill_has_no_verdict(self):
        self.about["skill_digest"] = None
        out = self.run_main()[1]
        self.assertIn("**Without the skill, for comparison.**", out)
        self.assertNotIn("Target missed", out)

    def test_no_recorded_runs_is_no_pass(self):
        with mock.patch.object(sys, "argv", ["score", "--runs", str(self.folder / "none")]), \
                contextlib.redirect_stderr(io.StringIO()) as err:
            self.assertEqual(scorer.main(), 2)
        self.assertIn("holds no recorded runs", err.getvalue())

    def test_the_page_names_the_weakest_single_text(self):
        page = self.run_main()[1]
        self.assertIn("The weakest single text in one run: 0.0% found (`", page)

    def test_the_worst_run_decides(self):
        good = scorer.Score(10, 9, 10, 9, 5, 5, changes=1, kept=1)
        bad = scorer.Score(10, 8, 10, 10, 5, 5, changes=1, kept=1)
        lost = scorer.Score(10, 9, 10, 9, 5, 5, changes=2, kept=1)
        inexact = scorer.Score(10, 9, 10, 9, 5, 4, changes=1, kept=1)
        for runs, expected in ((((good, good),) * 3, True), (((good, good), (good, bad)), False), (((good, lost),), False),
                               (((inexact, good),), False), ((), False)):
            self.assertEqual(scorer.meets(scorer.Recorded("x", self.about, runs), TARGETS), expected)
        self.assertFalse(scorer.meets(scorer.Recorded("x", self.about, ((good, good),)), {**TARGETS, "runs": 3}))

    def test_a_share_is_never_rounded_up_to_the_target(self):
        self.assertEqual(scorer.percent(0.8999), "89.9%")


if __name__ == "__main__":
    unittest.main()
