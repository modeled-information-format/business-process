"""The script of the extraction skill: quotes, gaps, repeated drafts and records. Each check is given a planted fault."""
import contextlib
import io
import shutil
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path
from unittest import mock

import yaml

ROOT = Path(__file__).resolve().parent.parent
SCRIPT = ROOT / "skills" / "extract-process" / "scripts" / "process_draft.py"
sys.path[:0] = [str(ROOT / "scripts"), str(ROOT / "tests"), str(SCRIPT.parent)]
import check_process_records as records_check
import process_draft
from drafts import element, fresh, quote, save, step


def said(lines, text, who="Clerk"):
    """A quote from an interview."""
    return {**quote(lines, text), "said_by": who}


def with_rework(at: str) -> dict:
    """The draft, with work in one branch that is done again. `at` is the step that the exception departs from."""
    draft = fresh()
    element(draft, "A3")["next"] = "D2"
    here = [quote("8", "the clerk writes the contract")]
    draft["elements"] += [
        step("D2", "choice", "Is it signed?", here, question="Is it signed?",
             outcomes=[{"label": "No", "condition": "It is not", "next": "A7"}, {"label": "Yes", "condition": None, "next": "M1"}]),
        step("A7", "activity", "Ask again", here, performer="clerk", done_by="person", next="A3"),
        step("M1", "merge", "Signed", [quote("9", "When both are done")], next="J1"),
        step("X2", "exception", "Not signed", here, exception_kind="rework", at=at, handled_by="A7", handling="The clerk asks again")]
    return draft


class Command(unittest.TestCase):
    def setUp(self):
        self.folder = Path(tempfile.mkdtemp())
        self.addCleanup(shutil.rmtree, self.folder)

    def run_it(self, *args):
        out, err = io.StringIO(), io.StringIO()
        with mock.patch.object(sys, "argv", ["process_draft.py", *map(str, args)]), \
                contextlib.redirect_stdout(out), contextlib.redirect_stderr(err):
            status = process_draft.main()
        return status, out.getvalue(), err.getvalue()

    def check(self, draft):
        return self.run_it("check", save(self.folder, draft))

    def finds(self, draft, words):
        status, out, _ = self.check(draft)
        self.assertIn(words, out)
        self.assertEqual(status, 1)


class Check(Command):
    def test_a_right_draft_has_no_problems(self):
        self.assertEqual(self.check(fresh()), (0, "13 elements checked, 0 problems\n", ""))

    def test_it_runs_as_a_program_without_any_package(self):
        done = subprocess.run([sys.executable, "-I", "-S", SCRIPT, "check", save(self.folder, fresh())],
                              capture_output=True, text=True, check=False)
        self.assertEqual((done.returncode, done.stderr), (0, ""))

    def test_one_changed_character_in_a_quote(self):
        draft = fresh()
        element(draft, "A3")["quotes"][0]["text"] = "the clerk writes the Contract"
        self.finds(draft, "A3: the quote is not in the source: 'the clerk writes the Contract'")

    def test_a_quote_at_another_place(self):
        draft = fresh()
        element(draft, "A3")["quotes"][0]["lines"] = "9"
        self.finds(draft, "A3: the quote is not at line 9, but at line 8")

    def test_a_quote_with_a_space_in_place_of_a_line_break(self):
        draft = fresh()
        element(draft, "A1")["quotes"][0]["text"] = "The clerk checks the guest's licence."
        self.finds(draft, "A1: the quote differs from the source in its spaces or line breaks")

    def test_places_that_do_not_exist(self):
        for lines, words in (("40", "the source has no lines 40-40"), ("9-8", "the source has no lines 9-8"),
                             ("section 2", "'section 2' is no place"), (None, "None is no place")):
            draft = fresh()
            element(draft, "A3")["quotes"][0]["lines"] = lines
            self.finds(draft, words)

    def test_an_element_without_a_quote_and_an_empty_quote(self):
        draft = fresh()
        element(draft, "A3")["quotes"] = []
        element(draft, "A4")["quotes"][0]["text"] = " - "
        element(draft, "A5")["quotes"][0]["source"] = "S9"
        self.finds(draft, "A3: has no quote")
        self.finds(draft, "A4: the quote is empty")
        self.finds(draft, "A5: a quote names no source of the draft")

    def test_wrong_fields(self):
        faults = [("A1", {"perfomer": "x"}, "A1: perfomer is no field of activity"),
                  ("A1", {"done_by": "robot"}, "A1: done_by is 'robot', which is not one of person, system, None"),
                  ("A1", {"name": ""}, "A1: has no name"), ("A1", {"next": 4}, "A1: next has no text"),
                  ("D1", {"outcomes": [{"label": "No", "next": "A2"}]}, "D1: needs two outcomes or more"),
                  ("D1", {"outcomes": [*element(fresh(), "D1")["outcomes"], "x"]}, "D1: an outcome is no object"),
                  ("D1", {"outcomes": [{"label": "No", "condition": 80, "next": "A2"},
                                       {"label": "no ", "next": "S1"}]}, "D1: the condition of an outcome has to be"),
                  ("D1", {"outcomes": [{"label": "No", "condition": 80, "next": "A2"},
                                       {"label": "no ", "next": "S1"}]}, "D1: two outcomes have the label no"),
                  ("A1", {"performer": "Clerk\u200b"}, "A1: performer has a line break or a character that cannot"),
                  ("A1", {"performer": "Pump"}, "A1: done_by has to be the same as in A4, where pump is a system"),
                  ("A3", {"performer": "Pump "}, "A3: done_by has to be the same as in A4"),
                  ("A1", {"performer": "the clerk"}, "A1: performer has to be a name without an article: the clerk"),
                  ("A1", {"performer": "An operator"}, "A1: performer has to be a name without an article"),
                  ("A1", {"name": "Up to 80\u00a0kg", "next": 1}, "A1: next has no text"),
                  ("A1", {"name": "Check\nit"}, "A1: name has a line break or a character that cannot be seen"),
                  ("S1", {"outcomes": [{"label": "a", "next": "A3"}, {"label": "b", "next": "A3"}]},
                   "S1: two outcomes lead to the same step"),
                  ("S1", {"outcomes": [{"label": "a", "next": "A3", "condition": "x"}, {"label": "b"}]},
                   "S1: condition is no field of an outcome of a split"),
                  ("S1", {"outcomes": [{"label": "a", "next": "A3"}, {"label": "b"}]}, "S1: an outcome needs a label"),
                  ("R1", {"statement": "Guests must not row"}, "R1: the statement of a rule needs the word shall"),
                  ("R1", {"applies_to": "A1"}, "R1: applies_to is no list of ids"),
                  ("A2", {"id": "a1"}, "a1: two elements have this id"),
                  ("A2", {"type": "task"}, "element 4: needs an id of letters, digits, - and _, and a type out of start, activity"),
                  ("A2", {"type": ["end"]}, "element 4: needs an id"), ("A2", {"id": "1.2"}, "element 4: needs an id of letters")]
        for name, change, words in faults:
            draft = fresh()
            element(draft, name).update(change)
            self.finds(draft, words)
        draft = fresh()
        del element(draft, "A1")["performer"]
        self.finds(draft, "A1: has no performer")

    def test_a_wrong_order(self):
        faults = [("A1", {"next": "A9"}, "A1: leads to A9, which is no step"),
                  ("A5", {"next": "E1"}, "A5: leads to the start E1"),
                  ("E1", {"next": "D1"}, "A1: no way leads to it from a start"),
                  ("A3", {"next": "A5"}, "A5: can run twice at the same time"),
                  ("A5", {"next": "A5"}, "A5: no way leads from it to an end"),
                  ("R1", {"applies_to": ["A9"]}, "R1: names A9, which is no step"),
                  ("X1", {"at": "R1"}, "X1: names R1, which is no step"),
                  ("X1", {"handled_by": "E2"}, "X1: is handled by E2, which is no activity")]
        for name, change, words in faults:
            draft = fresh()
            element(draft, name).update(change)
            self.finds(draft, words)

    def add(self, draft, name, kind, **fields):
        """Another step, with a quote that is right."""
        if kind == "activity":
            fields |= {"performer": "clerk", "done_by": "person"}
        if kind == "choice":
            fields["question"] = "Which way?"
        draft["elements"].append(step(name, kind, f"Step {name}", [quote("8", "the clerk writes the contract")], **fields))

    def branch(self, *ways):
        """The draft with a choice at the end of one branch of its split. Each way is (condition, next)."""
        draft = fresh()
        element(draft, "A3")["next"] = "D9"
        self.add(draft, "D9", "choice", outcomes=[{"label": c or "Else", "condition": c, "next": to} for c, to in ways])
        return draft

    def test_an_optional_step_before_a_join_needs_a_merge(self):
        draft = self.branch(("Asked", "A9"), (None, "J1"))
        self.add(draft, "A9", "activity", next="J1")
        self.finds(draft, "J1: can wait for ever for A9")
        self.finds(draft, "Ways of one choice need a merge before a join")
        element(draft, "D9")["outcomes"][1]["next"] = element(draft, "A9")["next"] = "M1"
        self.add(draft, "M1", "merge", next="J1")
        self.assertEqual(self.check(draft)[0], 0)

    def test_a_branch_that_can_end_the_process_leaves_the_join_waiting(self):
        self.finds(self.branch(("Refused", "E2"), (None, "J1")), "J1: can wait for ever for D9")

    def test_branches_with_splits_of_their_own_have_to_meet_at_a_join(self):
        draft = fresh()
        for n in "12":
            element(draft, "S1")["outcomes"][int(n) - 1]["next"] = f"T{n}"
            self.add(draft, f"T{n}", "split", outcomes=[{"label": x, "next": f"B{n}{x}"} for x in "ab"])
            for x in "ab":
                self.add(draft, f"B{n}{x}", "activity", next=f"K{n}")
            self.add(draft, f"K{n}", "join", next="J1")
        draft["elements"] = [e for e in draft["elements"] if e["id"] not in ("A3", "A4")]
        self.assertEqual(self.check(draft)[1], "19 elements checked, 0 problems\n")
        for n in "12":
            element(draft, f"K{n}")["next"] = "A5"
        draft["elements"].remove(element(draft, "J1"))
        self.finds(draft, "A5: can run twice at the same time")

    def test_many_long_branches_are_checked_and_too_many_choices_are_never_passed(self):
        draft = fresh()
        element(draft, "S1")["outcomes"] = [{"label": str(n), "next": f"L{n}-0"} for n in range(12)]
        draft["elements"] = [e for e in draft["elements"] if e["id"] not in ("A3", "A4")]
        for n in range(12):
            for k in range(5):
                self.add(draft, f"L{n}-{k}", "activity", next=f"L{n}-{k + 1}" if k < 4 else "J1")
        self.assertEqual(self.check(draft)[0], 0)
        for n in range(12):
            element(draft, f"L{n}-4")["next"] = f"C{n}"
            self.add(draft, f"C{n}", "choice", outcomes=[{"label": "a", "condition": "a", "next": f"L{n}-0"},
                                                          {"label": "b", "condition": "b", "next": f"M{n}"}])
            self.add(draft, f"M{n}", "wait", next="J1")
        with mock.patch.object(process_draft, "MOST_STATES", 50):
            self.finds(draft, "too much parallel work to check")

    def test_a_loop_and_an_activity_that_only_an_exception_leads_to_are_right(self):
        draft = fresh()
        element(draft, "D1")["outcomes"].append({"label": "Unclear", "condition": "It cannot be read", "next": "A1"})
        element(draft, "X1")["handled_by"] = "A6"
        draft["elements"].append(step("A6", "activity", "Skip the licence", [quote("13", "skips the licence")],
                                      performer="clerk", done_by="person", next="S1"))
        self.assertEqual(self.check(draft)[0], 0)

    def test_a_draft_without_a_start_or_an_end(self):
        draft = fresh()
        draft["elements"] = [e for e in draft["elements"] if e["type"] not in ("start", "end")]
        self.finds(draft, "the draft has no start")
        self.finds(draft, "the draft has no end")

    def test_a_wrong_process(self):
        draft = fresh()
        draft["sorces"] = draft["process"]["ownr"] = 1
        self.finds(draft, "sorces is no field of a draft")
        self.finds(draft, "process: ownr is no field of a process")
        del draft["process"]["owner"]
        self.finds(draft, "process: has no owner")
        del draft["process"]["purpose"]
        self.finds(draft, "process: has no purpose. Give null if no source gives one")
        draft["process"]["name"] = "Lend\na boat"
        self.finds(draft, "process: name has a line break")
        draft["process"].update(key="a b", purpose="", owner=3, quotes=[])
        draft["open_questions"] = "none"
        for words in ("process: key has to be", "process: purpose has no text", "process: owner has no text",
                      "process: has no quote", "open_questions is no list of texts"):
            self.finds(draft, words)
        self.finds({"sources": draft["sources"]}, "the draft has no process")
        self.finds({**fresh(), "elements": []}, "the draft has no elements")

    def test_an_exception_before_a_split_cannot_be_handled_inside_a_branch(self):
        """The way from A1 into the branch would leave the other branch out. At the choice itself it is right."""
        self.assertEqual(self.check(with_rework(at="D2"))[:2], (0, "17 elements checked, 0 problems\n"))
        status, out = self.check(with_rework(at="A1"))[:2]
        self.assertEqual(status, 1)
        self.assertIn("J1: can wait for ever", out)

    def test_a_purpose_that_no_source_gives_is_null_and_shows_as_a_gap(self):
        draft = fresh()
        self.assertNotIn("why the process exists", self.run_it("gaps", save(self.folder, draft))[1])
        draft["process"]["purpose"] = None
        self.assertEqual(self.check(draft)[0], 0)
        self.assertIn("  why the process exists\n", self.run_it("gaps", save(self.folder, draft))[1])

    def test_what_cannot_be_read_ends_with_2(self):
        for sources in ([], [{"id": "S1", "path": "gone.md", "kind": "document"}], [{"id": "S1", "path": "boat.md"}],
                        ["boat.md"], [{"id": "S1", "path": "boat.md", "kind": "document", "knid": 1}],
                        [{"id": "S1", "path": "boat.md", "kind": "document"}] * 2):
            status, _, err = self.check({**fresh(), "sources": sources})
            self.assertEqual(status, 2)
            self.assertIn("This could not run", err)
        for path in ("/tmp/boat.md", "C:\\boat.md"):
            self.assertIn("starts at the folder of the draft", self.check({**fresh(), "sources": [
                {"id": "S1", "path": path, "kind": "document"}]})[2])
        self.assertIn("two sources have the path", self.check({**fresh(), "sources": [
            {"id": "S1", "path": "boat.md", "kind": "document"}, {"id": "S2", "path": "./boat.md", "kind": "document"}]})[2])
        self.assertIn("and no others", self.check({**fresh(), "sources": [
            {"id": "S1", "path": "boat.md", "kind": "interview", "informant_role": "Clerk"}]})[2])
        for text in ("{", "[]", '{"process": "\\ud800"}'):
            (self.folder / "bad.json").write_text(text)
            self.assertEqual(self.run_it("check", self.folder / "bad.json")[0], 2)
        (self.folder / "empty.md").write_text("\n")
        self.assertEqual(self.run_it("lines", self.folder / "empty.md")[0], 2)

    def test_lines_are_numbered_as_the_check_counts_them(self):
        save(self.folder, fresh())
        status, out, _ = self.run_it("lines", self.folder / "boat.md")
        self.assertEqual(status, 0)
        self.assertIn("\n  11  - Nobody may row after dark.\n", out)

    def test_a_source_with_windows_line_breaks(self):
        path = save(self.folder, fresh())
        draft = fresh()
        element(draft, "E3")["quotes"] = [quote("9", "The boat is lent.\n")]
        self.assertEqual(self.check(draft)[0], 0)
        source = self.folder / "boat.md"
        source.write_bytes(source.read_bytes().replace(b"\n", b"\r\n"))
        self.assertEqual(self.run_it("check", path)[0], 0)

    def test_who_says_a_quote_has_to_be_named_in_an_interview_only(self):
        draft = fresh()
        self.finds({**draft, "sources": [{**draft["sources"][0], "kind": "interview"}]}, "A1: said_by has to name the role")
        element(draft, "A1")["quotes"][0]["said_by"] = "Clerk"
        self.finds(draft, "A1: said_by is no field of a quote from a source of the kind document")


class Gaps(Command):
    def test_it_names_what_is_left_out_and_what_the_source_does_not_say(self):
        status, out, _ = self.run_it("gaps", save(self.folder, fresh()))
        self.assertEqual(status, 0)
        self.assertEqual(out.splitlines(), ["Passages that no element quotes: 1 of 10",
                                            "  boat.md:13: The hut was painted in May.",
                                            "Longer parts of the other passages that no element quotes: 0",
                                            "What the sources do not say: 2",
                                            "  who performs A5: Hand over the oars",
                                            "  whether a person or a system does A5: Hand over the oars",
                                            "Open questions: 1",
                                            "  Who paints the hut?"])

    def test_a_passage_shows_when_its_element_is_taken_out(self):
        draft = fresh()
        draft["elements"] = [e for e in draft["elements"] if e["id"] != "R1"]
        draft["process"]["owner"] = None
        _, out, _ = self.run_it("gaps", save(self.folder, draft))
        self.assertIn("  boat.md:11: Nobody may row after dark.\n", out)
        self.assertIn("  who owns the process\n", out)

    def test_a_second_step_in_a_quoted_sentence_and_an_unnamed_informant_show(self):
        draft = fresh()
        draft["elements"] = [e for e in draft["elements"] if e["id"] != "A4"]
        draft["sources"][0]["kind"] = "interview"
        _, out, _ = self.run_it("gaps", save(self.folder, draft))
        self.assertIn("  boat.md:8: , and the pump empties the boat.\n", out)
        self.assertIn("  who says 13 of the quotes from boat.md\n", out)

    def test_a_quote_inside_a_longer_one_leaves_no_gap(self):
        text = "The clerk opens the hut and then carries all of the oars out.\n"
        source = process_draft.Source("S1", "hut.md", "document", text, "")
        draft = {"elements": [{"quotes": [quote("1", text.strip()), quote("1", "opens the hut")]}]}
        self.assertIn("Longer parts of the other passages that no element quotes: 0",
                      process_draft.gaps(draft, {"S1": source}))

    def test_the_place_of_a_part_and_what_counts_as_a_word(self):
        text = "The clerk opens the hut\nand then the guest carries the oars out.\n\n| 2.1 | The clerk | Shuts it |\n"
        source = process_draft.Source("S1", "hut.md", "document", text, "")
        draft = {"elements": [{"quotes": [quote("1", "The clerk opens the hut"), quote("4", "Shuts it")]}]}
        out = process_draft.gaps(draft, {"S1": source})
        self.assertIn("  hut.md:2: and then the guest carries the oars out.", out)
        self.assertIn("Longer parts of the other passages that no element quotes: 1", out)

    def test_a_text_without_spaces_between_its_words(self):
        text = "\u62c5\u5f53\u8005\u304c\u7533\u8acb\u66f8\u3092\u53d7\u3051\u53d6\u308a\u3001\u5185\u5bb9\u3092\u78ba\u8a8d\u3057\u3066\u5370\u3092\u62bc\u3059\u3002\u4e0a\u9577\u304c\u627f\u8a8d\u3059\u308b\u3002\n"
        source = process_draft.Source("S1", "sop.md", "document", text, "")
        out = process_draft.gaps({"elements": [{"quotes": [quote("1", text[4:11])]}]}, {"S1": source})
        self.assertIn("Passages that no element quotes: 1 of 2", out)
        self.assertIn("Longer parts of the other passages that no element quotes: 1", out)

    def test_lines_between_two_rules_are_no_front_matter(self):
        for text, count in (("---\nWe open.\n\n---\nWe shut.\n", 2), ("---\ntitle: Hut\ntags:\n  - a\n---\nWe shut.\n", 1),
                            ("---\n# metadata\n\"title\": Hut\nEffective date: 2026-01-01\n---\nWe shut.\n", 1),
                            ("---\nShop manager: I check.\nBaker: I bake.\nShop manager: I sell.\n---\nWe shut.\n", 4),
                            ("---\nShop manager: I check.\n\nBaker: I bake.\n---\nWe shut.\n", 3)):
            self.assertEqual(len(list(process_draft.passages(text))), count)

    def test_a_block_of_code_ends_only_with_its_own_mark(self):
        text = "~~~\n```\nrun\n~~~\n# Head\n````\n```\ngo\n````\n# Tail\n"
        found = [text[a:b].strip() for a, b in process_draft.passages(text)]
        self.assertEqual([line for line in found if line.strip("`~")], ["run", "go"])

    def test_front_matter_headings_and_code_marks_are_no_passages_but_table_rows_are(self):
        text = "---\ntitle: x\n---\n\n# Title\n\n| Who | What |\n|---|---|\n| Kim | Opens |\n\n```bash\n# run it\n```\n\n# End\n\n1. Open.\n2. Shut.\n"
        found = [text[a:b].strip() for a, b in process_draft.passages(text)]
        self.assertEqual(found, ["| Who | What |", "| Kim | Opens |", "# run it", "Open.", "Shut."])


class Compare(Command):
    def compare(self, *others):
        paths = [save(self.folder, draft, f"{n}.json") for n, draft in enumerate((fresh(), *others))]
        return self.run_it("compare", *paths)

    def test_the_same_drafts_do_not_differ(self):
        self.assertEqual(self.compare(fresh(), fresh())[:2], (0, "13 elements are in all 3 drafts, 0 differences, 0 other wordings\n"))

    def test_other_ids_and_other_words_are_no_difference(self):
        other = fresh()
        for e in other["elements"]:
            if e["id"] == "A2":
                e.update(id="Z7", name="Say no to the guest")
        element(other, "D1")["outcomes"][0]["next"] = "Z7"
        self.assertEqual(self.compare(other)[0], 0)

    def test_a_missing_element(self):
        other = fresh()
        other["elements"] = [e for e in other["elements"] if e["id"] != "R1"]
        status, out, _ = self.compare(other, fresh())
        self.assertEqual(status, 1)
        self.assertIn('rule "No rowing after dark" is only in draft 1, draft 3\n', out)

    def test_another_performer_and_another_order(self):
        other = fresh()
        element(other, "A5")["performer"] = "Harbor master"
        element(other, "E1")["next"] = "D1"
        status, out, _ = self.compare(other)
        self.assertEqual(status, 1)
        self.assertIn('activity "Hand over the oars": performer is Not stated in the sources in draft 1, '
                      "Harbor master in draft 2\n", out)
        self.assertIn('choice "Is there a licence?" follows start "A guest asks for a boat" only in draft 2\n', out)

    def test_outcomes_that_are_turned_round(self):
        other = fresh()
        outcomes = element(other, "D1")["outcomes"]
        outcomes[0]["next"], outcomes[1]["next"] = outcomes[1]["next"], outcomes[0]["next"]
        status, out, _ = self.compare(other)
        self.assertEqual(status, 1)
        self.assertIn('  draft 1: (Yes) -> split "Two things at once"; There is no licence -> activity "Refuse the boat"\n'
                      '  draft 2: (Yes) -> activity "Refuse the boat"; There is no licence -> split "Two things at once"\n', out)

    def test_every_other_wording_of_a_condition_or_rule_is_given_to_the_reader(self):
        other = fresh()
        other["process"]["owner"] = None
        element(other, "D1")["outcomes"][0]["condition"] = "The guest has no licence"
        element(other, "R1")["statement"] = "The guest shall not row after dark unless a guide is there."
        status, out, _ = self.compare(other)
        self.assertEqual(status, 1)
        self.assertIn("the owner of the process is Harbor master in draft 1, Not stated in the sources in draft 2", out)
        self.assertIn('The guest has no licence -> activity "Refuse the boat"', out)
        self.assertIn("  draft 1: The guest shall not row after dark.\n  draft 2: The guest shall not row after dark unless", out)
        self.assertIn("1 differences, 2 other wordings", out)

    def test_a_purpose_in_one_draft_only_is_a_difference_and_another_wording_is_for_the_reader(self):
        other = fresh()
        other["process"]["purpose"] = None
        out = self.compare(other)[1]
        self.assertIn("the purpose of the process is Guests can row in draft 1, Not stated in the sources in draft 2", out)
        self.assertIn("1 differences, 0 other wordings", out)
        other["process"]["purpose"] = "Boats earn money"
        out = self.compare(other)[1]
        self.assertIn("the purpose of the process:\n  draft 1: Guests can row\n  draft 2: Boats earn money\n", out)
        self.assertIn("0 differences, 1 other wordings", out)
        other["process"]["purpose"] = "guests  can row"
        self.assertEqual(self.compare(other)[0], 0)

    def test_another_handling_is_given_to_the_reader(self):
        other = fresh()
        element(other, "X1")["handling"] = "The clerk calls the police"
        self.assertIn("  draft 2: The clerk calls the police", self.compare(other)[1])

    def test_capitals_and_spaces_are_no_other_wording(self):
        other = fresh()
        other["process"]["owner"] = "harbor master"
        element(other, "D1")["outcomes"][0]["condition"] = "there is  no licence"
        element(other, "D1")["outcomes"].reverse()
        self.assertEqual(self.compare(other)[0], 0)

    def test_two_outcomes_that_lead_to_one_step(self):
        draft = fresh()
        element(draft, "D1")["outcomes"] = [{"label": label, "condition": condition, "next": to} for label, condition, to in (
            ("Too small", "below 5 kg", "A2"), ("Too large", "above 30 kg", "A2"), ("Right", None, "S1"))]
        self.assertEqual(self.run_it("compare", save(self.folder, draft, "a.json"), save(self.folder, draft, "b.json"))[0], 0)

    def test_a_process_that_is_no_object_is_compared_all_the_same(self):
        self.assertIn("the owner of the process is Harbor master in draft 1", self.compare({**fresh(), "process": "Boats"})[1])

    def test_what_a_rule_and_an_exception_belong_to(self):
        other = fresh()
        element(other, "R1").update(applies_to=["A5"], strength="soft")
        element(other, "X1")["at"] = "A5"
        out = self.compare(other)[1]
        self.assertIn('applies_to is nothing in draft 1, activity "Hand over the oars" in draft 2', out)
        self.assertIn("strength is hard in draft 1, soft in draft 2", out)
        self.assertIn('at is activity "Check the licence" in draft 1, activity "Hand over the oars" in draft 2', out)

    def test_two_activities_in_one_sentence_are_told_apart_by_their_names(self):
        one = fresh()
        whole = "the clerk says no and the guest leaves"
        one["elements"][3]["quotes"] = [quote("6", whole)]
        one["elements"].append(step("A9", "activity", "Leave the hut", [quote("6", whole)], performer="guest",
                                    done_by="person", next="E2"))
        other = fresh()
        other["elements"] = one["elements"][::-1]
        paths = [save(self.folder, draft, f"{n}.json") for n, draft in enumerate((one, other))]
        self.assertEqual(self.run_it("compare", *paths)[1], "14 elements are in all 2 drafts, 0 differences, 0 other wordings\n")

    def test_it_needs_two_drafts_of_the_same_sources(self):
        self.assertEqual(self.compare()[0], 2)
        first = save(self.folder, fresh())
        second = save(self.folder / "b", fresh())
        (self.folder / "b" / "boat.md").write_text("Another text.")
        self.assertIn("not made from the same sources", self.run_it("compare", first, second)[2])


class Records(Command):
    def make(self, draft, *more, out="out"):
        return self.run_it("records", save(self.folder, draft), self.folder / out, "--made-by", "test 1",
                           "--captured-on", "2026-12-29", *more)

    def entities(self, folder="out"):
        docs = [yaml.safe_load(path.read_text().split("---\n")[1]) for path in sorted((self.folder / folder).iterdir())]
        return {doc["entity"]["entity_id"]: doc for doc in docs}

    def test_the_records_pass_both_checkers_and_are_drafts_with_evidence(self):
        self.assertEqual(self.make(fresh())[0], 0)
        problems, count = records_check.run(ROOT / ".mif" / "ontologies", self.folder / "out")
        self.assertEqual(problems, [])
        done = subprocess.run([records_check.command(), "check", "--ontologies", ROOT / ".mif" / "ontologies", self.folder / "out"], capture_output=True, text=True, check=False)
        self.assertEqual((done.returncode, done.stdout), (0, f"{count} documents checked, 0 problems\n"))
        found = self.entities()
        self.assertEqual(len(found), count)
        for name, doc in found.items():
            if "status" in doc["entity"]:
                self.assertIn(doc["entity"]["status"], ("draft", "proposed"), name)
                self.assertEqual(doc["entity"]["evidence_level"], "quote-verified", name)
                self.assertIn("evidenced-by", [link["type"] for link in doc["relationships"]], name)
        item = next(d["entity"] for d in found.values() if d["entity"].get("exact_quote", "").startswith("The clerk checks"))
        self.assertEqual((item["exact_quote"], item["locator"]), ("The clerk checks the\nguest's licence.", "lines 5-6"))
        self.assertEqual(found["BOAT-ROLE-not-stated-in-the-sources"]["entity"]["responsibilities"], ["Hand over the oars"])
        self.assertEqual([found[f"BOAT-A{n}"]["entity"]["activity_type"] for n in (1, 4, 5)], ["manual", "service", "not-stated"])
        self.assertNotIn("known_ambiguities", found["BOAT-A5"]["entity"])
        ontology = yaml.safe_load((ROOT / ".mif" / "ontologies" / "business-process.ontology.yaml").read_text())["ontology"]
        self.assertEqual({doc["ontology"]["version"] for doc in found.values()}, {ontology["version"]})
        self.assertEqual(found["BOAT-D1"]["summary"], "Is there a licence? A draft taken from the sources.")
        self.assertEqual(found["BOAT-SYS-pump"]["entity"]["entity_type"], "component")

    def test_rework_in_a_branch_passes_both_checkers(self):
        self.assertEqual(self.make(with_rework(at="D2"))[0], 0)
        self.assertEqual(records_check.run(ROOT / ".mif" / "ontologies", self.folder / "out")[0], [])
        done = subprocess.run([records_check.command(), "check", "--ontologies", ROOT / ".mif" / "ontologies", self.folder / "out"],
                              capture_output=True, text=True, check=False)
        self.assertEqual(done.returncode, 0, done.stdout)

    def test_a_merge_and_a_choice_without_conditions_pass_both_checkers(self):
        draft = fresh()
        element(draft, "A3")["next"] = "D9"
        at = [quote("8", "the clerk writes the contract")]
        draft["elements"] += [
            step("D9", "choice", "Is a copy wanted?", at, question="Is a copy wanted?",
                 outcomes=[{"label": "Yes", "condition": None, "next": "A9"}, {"label": "No", "condition": None, "next": "M1"}]),
            step("A9", "activity", "Copy it", at, performer="clerk", done_by="person", next="M1"),
            step("M1", "merge", "Copied or not", at, next="J1")]
        self.assertEqual(self.make(draft)[0], 0)
        self.assertEqual(records_check.run(ROOT / ".mif" / "ontologies", self.folder / "out")[0], [])
        done = subprocess.run([records_check.command(), "check", "--ontologies", ROOT / ".mif" / "ontologies", self.folder / "out"], capture_output=True, text=True,
                              check=False)
        self.assertEqual(done.returncode, 0, done.stdout)
        choice = self.entities()["BOAT-D9"]["entity"]
        self.assertTrue(choice["judgment_needed"])
        self.assertFalse([row for row in choice["outcomes"] if "is_default" in row or "condition" in row])

    def test_two_names_that_look_alike_stay_two_performers(self):
        draft = fresh()
        for name, performer in (("A1", "C++ team"), ("A2", "C team"), ("A3", "\u62c5\u5f53\u80051"), ("A5", "\u8cac\u4efb\u80051")):
            element(draft, name).update(performer=performer, done_by="person")
        self.make(draft)
        roles = [d["entity"]["name"] for d in self.entities().values() if d["entity"]["entity_type"] == "role"]
        self.assertEqual(sorted(roles), ["C team", "C++ team", "Harbor master", "\u62c5\u5f53\u80051", "\u8cac\u4efb\u80051"])

    def test_another_quote_does_not_move_the_address_of_the_others(self):
        draft = fresh()
        self.make(draft)
        element(draft, "E1")["quotes"].append(quote("13", "The hut was painted in May."))
        self.make(draft, out="more")
        one, other = ({d["id"]: d["entity"]["exact_quote"] for d in self.entities(name).values()
                       if "exact_quote" in d["entity"]} for name in ("out", "more"))
        self.assertEqual(one, {i: text for i, text in other.items() if i in one})
        self.assertEqual(len(other), len(one) + 1)

    def test_a_process_that_was_only_observed(self):
        draft = fresh()
        draft["sources"][0]["kind"] = "in-person-observation"
        self.make(draft)
        self.assertEqual(self.entities()["BOAT"]["entity"]["model_state"], "as-observed")

    def test_an_empty_maker_is_refused_and_a_failed_write_leaves_nothing(self):
        path = save(self.folder, fresh())
        self.assertIn("--made-by is empty", self.run_it("records", path, self.folder / "out", "--made-by", " ")[2])
        with mock.patch.object(Path, "rename", side_effect=OSError("disk full")):
            self.assertEqual(self.make(fresh())[0], 2)
        self.assertEqual(sorted(p.name for p in self.folder.iterdir()), ["boat.md", "draft.json"])

    def test_the_same_draft_gives_the_same_bytes(self):
        self.make(fresh())
        self.make(fresh(), out="again")
        one, other = ({p.name: p.read_bytes() for p in (self.folder / name).iterdir()} for name in ("out", "again"))
        self.assertEqual(one, other)

    def test_a_draft_with_a_wrong_quote_gives_no_records(self):
        draft = fresh()
        element(draft, "A3")["quotes"][0]["text"] = "the clerk signs the contract"
        self.assertEqual(self.make(draft)[0], 1)
        self.assertFalse((self.folder / "out").exists())

    def test_without_the_comparison_the_level_is_extracted(self):
        draft = fresh()
        element(draft, "A3")["quotes"][0]["text"] = "the clerk signs the contract"
        self.assertEqual(self.make(draft, "--not-compared")[0], 0)
        levels = {d["entity"]["evidence_level"] for d in self.entities().values() if "evidence_level" in d["entity"]}
        self.assertEqual(levels, {"extracted"})
        element(draft, "A3")["quotes"][0]["text"] = ""
        self.assertEqual(self.make(draft, "--not-compared", out="more")[0], 1)

    def test_it_does_not_write_over_records(self):
        self.make(fresh())
        status, _, err = self.make(fresh())
        self.assertEqual(status, 2)
        self.assertIn("is not empty", err)

    def test_an_interview_gives_a_role_and_what_people_say(self):
        text = "**00:01:05 Clerk:** I open the hut.\n\n**00:02:10 Clerk:** Um, then\nI \"sweep\" it: \U0001f6a3 done.\n"
        draft = {"process": {"key": "HUT", "process_key": "hut", "name": "Open the hut", "purpose": "Guests can come in", "owner": None,
                             "quotes": [said("1", "I open the hut.")]},
                 "sources": [{"id": "S1", "path": "talk, first.md", "kind": "interview"}],
                 "elements": [step("E1", "start", "The day starts", [said("1", "I open the hut.")], next="A1"),
                              step("A1", "activity", "Sweep: the hut", [said("4", "I \"sweep\" it: \U0001f6a3 done")],
                                   performer="Clerk", done_by="person", next="E2"),
                              step("E2", "end", "Done", [said("4", "done.")])]}
        path = save(self.folder, draft)
        (self.folder / "talk, first.md").write_text(text, encoding="utf-8")
        self.assertEqual(self.run_it("records", path, self.folder / "out", "--made-by", "test")[0], 0)
        self.assertEqual(records_check.run(ROOT / ".mif" / "ontologies", self.folder / "out")[0], [])
        found = self.entities()
        self.assertEqual(found["HUT"]["entity"]["model_state"], "as-described")
        item = next(d["entity"] for d in found.values() if "sweep" in d["entity"].get("exact_quote", ""))
        self.assertEqual((item["exact_quote"], item["locator"], item["informant_role"]),
                         ("I \"sweep\" it: \U0001f6a3 done", "line 4", "Clerk"))

    def test_a_question_is_not_put_down_as_the_words_of_the_informant(self):
        text = "**00:01:05 Interviewer:** Who opens?\n\n**00:02:10 Clerk:** I open.\n"
        draft = {"process": {"key": "HUT", "process_key": "hut", "name": "Open [the] hut", "purpose": "x", "owner": "Clerk",
                             "quotes": [said("1", "Who opens?", "Interviewer")]},
                 "sources": [{"id": "S1", "path": "talk.md", "kind": "interview"}],
                 "elements": [step("E1", "start", "Asked", [said("1-3", "I open.")], next="A1"),
                              step("A1", "activity", "Open", [said("3", "I open.")], performer="Clerk",
                                   done_by="person", next="E2"),
                              step("E2", "end", "Open [now]", [said("3", "I open.")])]}
        path = save(self.folder, draft)
        (self.folder / "talk.md").write_text(text, encoding="utf-8")
        self.assertEqual(self.run_it("records", path, self.folder / "out", "--made-by", "test")[0], 0)
        found = [d["entity"] for d in self.entities().values()]
        roles = {(e["exact_quote"], e["locator"]): e.get("informant_role") for e in found if "exact_quote" in e}
        self.assertEqual(roles, {("Who opens?", "line 1"): None, ("I open.", "line 3"): "Clerk"})
        self.assertEqual([e["name"] for e in found if e["entity_type"] == "role"], ["Clerk"])
        self.assertIn(r"[Open \[now\]]", (self.folder / "out" / "hut-a1.md").read_text())

    def test_a_wide_place_is_made_exact_and_one_passage_is_one_record(self):
        draft = fresh()
        element(draft, "A3")["quotes"] = [quote("1-13", "the clerk writes the contract"), quote("8", "the clerk writes the contract")]
        self.make(draft)
        found = [d["entity"] for d in self.entities().values() if d["entity"].get("exact_quote") == "the clerk writes the contract"]
        self.assertEqual([e["locator"] for e in found], ["line 8"])

    def test_a_quote_that_stands_twice_in_its_range_keeps_the_range(self):
        source = process_draft.Source("S1", "talk.md", "interview", "Who says I open?\n\nI open.\nI open.\n\nI open, I open.\n", "")
        for lines, exact in (("1-3", "1-3"), ("1-2", "1"), ("2-3", "3"), ("5-6", "6")):
            made = process_draft.Records({"process": {"key": "X"}}, {"S1": source}, "test", "2026-12-29", True)
            made.evidence_of({"quotes": [said(lines, "I open")]})
            self.assertEqual([known[1] for known in made.evidence], [exact])

    def test_two_accounts_of_one_process_stay_apart_and_share_its_key(self):
        for key in ("BOAT-DOC", "BOAT-INT"):
            draft = fresh()
            draft["process"]["key"] = key
            self.make(draft, out=key)
        one, other = (next(d for d in self.entities(key).values() if d["entity"]["entity_type"] == "process-definition")
                      for key in ("BOAT-DOC", "BOAT-INT"))
        self.assertNotEqual(one["id"], other["id"])
        self.assertEqual(one["entity"]["process_key"], other["entity"]["process_key"])

    def test_an_unnamed_system_is_no_role(self):
        draft = fresh()
        element(draft, "A5")["done_by"] = "system"
        self.make(draft)
        self.assertTrue([d for d in self.entities().values() if d["summary"].startswith("The sources do not say which system")])

    def test_a_file_name_that_cannot_be_printed_is_still_an_error_message(self):
        done = subprocess.run([sys.executable, process_draft.__file__, "check", b"gone\xff.json"], capture_output=True,
                              cwd=self.folder, check=False)
        self.assertEqual(done.returncode, 2, done.stderr)

    def test_what_is_assumed_or_missing_can_be_seen_in_the_records(self):
        draft = fresh()
        draft["process"].update(owner=None, purpose=None)
        self.make(draft)
        found = self.entities()
        self.assertEqual(records_check.run(ROOT / ".mif" / "ontologies", self.folder / "out")[0], [])
        self.assertNotIn("purpose", found["BOAT"]["entity"])
        self.assertEqual(found["BOAT"]["summary"], "Lend a boat. The sources do not say why.")
        self.assertIn("works in a system", found["BOAT-A1"]["entity"]["known_ambiguities"][0])
        self.assertEqual(found["BOAT"]["entity"]["process_key"], "boat-lending")
        self.assertTrue([d for d in found.values() if d["summary"].startswith("The sources do not say who this is.")])

    def test_output_does_not_depend_on_the_computer(self):
        path = save(self.folder, fresh())
        (self.folder / "arrow.md").write_text("open \u2192 shut\n", encoding="utf-8")
        done = subprocess.run([sys.executable, process_draft.__file__, "lines", self.folder / "arrow.md"], capture_output=True,
                              env={"PYTHONIOENCODING": "ascii", "PYTHONDONTWRITEBYTECODE": "1"}, cwd=path.parent, check=False)
        self.assertEqual((done.returncode, "\u2192" in done.stdout.decode()), (0, True), done.stderr)

    def test_a_wrong_place_is_a_problem_also_without_the_comparison(self):
        draft = fresh()
        element(draft, "A3")["quotes"][0].update(lines="abc", text="x: the quote is not y")
        status, out, _ = self.make(draft, "--not-compared")
        self.assertEqual(status, 1)
        self.assertIn("A3: 'abc' is no place", out)

    def test_two_records_with_one_name_are_refused(self):
        draft = fresh()
        element(draft, "A2")["id"] = "ROLE-clerk"
        element(draft, "D1")["outcomes"][0]["next"] = "ROLE-clerk"
        self.assertIn("two records would have the name", self.make(draft)[2])


if __name__ == "__main__":
    unittest.main()
