"""The cases that the extraction skill is measured with, and the check that their marks fit their texts."""
import contextlib
import io
import json
import shutil
import sys
import tempfile
import unittest
from pathlib import Path
from unittest import mock

import yaml

ROOT = Path(__file__).resolve().parent.parent
sys.path[:0] = [str(ROOT / "scripts")]
import extraction_cases as cases


def run_main(*args):
    out, err = io.StringIO(), io.StringIO()
    with mock.patch.object(sys, "argv", ["extraction_cases.py", *map(str, args)]), \
            contextlib.redirect_stdout(out), contextlib.redirect_stderr(err):
        return cases.main(), out.getvalue(), err.getvalue()


class TheCases(unittest.TestCase):
    def setUp(self):
        self.cases = {case.id: case for case in cases.load_cases()}

    def test_the_command_counts_both_sets(self):
        status, out, _ = run_main()
        self.assertEqual(status, 0)
        self.assertRegex(out, r"(?m)^tuning: 7 texts, 9 changed versions")
        self.assertRegex(out, r"(?m)^reported: ")

    def test_the_texts_have_every_kind_of_change_and_every_type_of_element(self):
        self.assertEqual({case.change for case in self.cases.values() if case.change}, set(cases.KINDS))
        self.assertEqual({kind for case in self.cases.values() for m in case.marks for kind in m.types}, set(cases.TYPES))

    def test_no_text_is_in_both_sets(self):
        used = [text for name in cases.SETS
                for text in {text for case in self.cases.values() if case.set == name for text in case.texts.values()}]
        self.assertEqual(len(used), len(set(used)))

    def test_a_changed_version_differs_from_its_text_and_from_the_marks_of_its_text(self):
        for case in self.cases.values():
            if case.change:
                base = self.cases[case.id.split("--")[0]]
                self.assertNotEqual(case.texts, base.texts, case.id)
                self.assertNotEqual((case.marks, case.before), (base.marks, base.before), case.id)

    def test_the_targets_are_those_that_the_owner_set(self):
        targets = json.loads((ROOT / "evals" / "extract-process" / "targets.json").read_text())
        self.assertEqual([targets[k] for k in ("runs", "share_found", "share_correct", "quotes_exact", "changes_kept")],
                         [5, 0.9, 0.9, 1.0, 1.0])


class PlantedFaults(unittest.TestCase):
    """Each fault is planted in a copy with one small text. The check has to name it."""

    def setUp(self):
        self.folder = Path(tempfile.mkdtemp())
        self.addCleanup(shutil.rmtree, self.folder)
        self.case = self.folder / "door"
        self.name, self.tags, self.graders = "door", ["skill-creator", "tuning"], list(cases.GRADERS)
        self.marks = {
            "elements": [{"id": "A1", "type": "activity", "at": "opens the door", "words": ["open"]},
                         {"id": "A2", "type": "activity", "at": "rings the bell", "words": ["ring"]}],
            "change": "moved", "kept": {"found": ["A1"], "before": [["A1", "A2"]]}}

    def check(self):
        shutil.rmtree(self.case, ignore_errors=True)
        (self.case / "files" / "sources").mkdir(parents=True)
        (self.case / "graders").mkdir()
        (self.case / "files" / "sources" / "door.md").write_text("Kim opens the door. Kim rings the bell.")
        (self.case / "marks.yaml").write_text(yaml.safe_dump(self.marks))
        (self.case / "case.yaml").write_text(yaml.safe_dump({"name": self.name}))
        (self.case / "prompt.md").write_text(f"---\ntags: {json.dumps(self.tags)}\n---\n\nDo it\n")
        for name in self.graders:
            (self.case / "graders" / f"{name}.md").write_text("---\ntype: llm\n---\n\nIt holds\n")
        status, _, err = run_main(self.folder)
        return status, err

    def fails(self, words):
        status, err = self.check()
        self.assertEqual(status, 1)
        self.assertIn(words, err)

    def test_without_a_fault_it_passes(self):
        self.assertEqual(self.check(), (0, ""))
        case = cases.load_cases(self.folder)[0]
        self.assertEqual((case.prompt, case.set, case.graders["05-change-kept"]), ("Do it", "tuning", "It holds"))

    def test_one_changed_character_in_a_marked_passage(self):
        self.marks["elements"][0]["at"] = "opens the d0or"
        self.fails("door: A1: the passage 'opens the d0or' is not in the text")

    def test_an_unknown_type(self):
        self.marks["elements"][0]["type"] = "gateway"
        self.fails("gateway is no type of element")

    def test_a_misspelled_field_at_each_level(self):
        for row in (self.marks, self.marks["elements"][0], self.marks["kept"]):
            row["optionals"] = []
            self.fails("unknown field optionals")
            del row["optionals"]

    def test_marks_that_measure_nothing(self):
        self.marks["before"] = [["A1"]]
        self.fails("[['A1']] is no list of pairs")
        self.marks = {"elements": []}
        self.fails("has no marked elements")
        self.marks = {"elements": [1]}
        self.fails("The cases cannot be used")
        with self.assertRaises(cases.BadCase):  # so the scorer can report it too
            cases.load_cases(self.folder)
        self.marks = None
        self.fails("marks.yaml holds no marks")

    def test_the_same_mark_twice(self):
        self.marks["elements"].append(self.marks["elements"][0])
        self.fails("A1 is marked twice")

    def test_a_mark_without_a_passage_and_one_without_words(self):
        self.marks["elements"][0]["at"] = []
        del self.marks["elements"][1]["words"]
        self.fails("A1: has no passage")
        self.fails("A2: is an activity without words for its name")

    def test_an_order_that_names_no_element(self):
        self.marks["before"] = [["A1", "A9"]]
        self.fails("A9 is named, but it is no required element")

    def test_a_change_that_nothing_shows(self):
        self.marks["kept"] = {"found": ["A1"]}
        self.fails("does not say how to see that the change was kept")
        del self.marks["kept"]
        self.fails("has a change without what shows it")

    def test_marks_of_the_process(self):
        self.tags = ["skill-creator", cases.PROOFS[-1]]
        self.fails("process: has no passage that says which process this is")
        self.marks["process"] = {"at": "Kim opens", "purpose": None}
        self.assertEqual(self.check(), (0, ""))
        self.assertIsNone(cases.load_cases(self.folder)[0].purpose)
        self.marks["process"]["purpose"] = "Nobody waits outside"
        self.fails("process: the passage 'Nobody waits outside' of purpose is not in the text")
        self.marks["process"]["purpose"] = []
        self.fails("process: purpose is empty")
        self.marks["process"] = {"at": None, "purpose": "Kim opens"}
        self.tags = ["skill-creator", "tuning"]
        self.fails("process: has a purpose, but no passage")
        self.marks["process"] = {"at": "Kim opens", "purpose": None, "owner": "Kim"}
        self.fails("unknown field owner")

    def test_the_digest_changes_with_a_mark_and_with_a_text(self):
        def digest():
            self.assertEqual(self.check(), (0, ""))
            return cases.digest_of(cases.load_cases(self.folder))
        first = digest()
        self.assertEqual(digest(), first)
        self.marks["elements"][0]["words"] = ["open", "unlock"]
        self.assertNotEqual(digest(), first)
        self.assertEqual(first, "sha256:889b3d5f2bf7f291e0ce35638768324104e3b9dd9ac91d2c5f5a3a8e076c42b9", "a change of this script must not change the digest of what it reads")

    def test_an_unknown_kind_of_change(self):
        self.marks["change"] = "improved"
        self.fails("improved is no kind of change")

    def test_statements_that_are_missing_or_not_known(self):
        self.graders.pop()
        self.fails("its graders are 01-passes-the-check")
        self.graders.append("05-is-nice")
        self.fails("05-is-nice")

    def test_a_case_in_no_set_and_in_two(self):
        for tags in (["practice"], ["tuning", "reported"]):
            self.tags = tags
            self.fails("its tags have to name one set")

    def test_a_folder_with_another_name_and_no_cases_at_all(self):
        self.name = "gate"
        self.fails("case.yaml has another name")
        shutil.rmtree(self.case)
        self.assertIn("there are no cases", run_main(self.folder)[2])


if __name__ == "__main__":
    unittest.main()
