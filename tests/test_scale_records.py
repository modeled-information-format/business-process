"""The invented records of scripts/scale_records.py: the same bytes each time, and answers that are held to their plan.

`just scale` does the same with several thousand records.
"""
import contextlib
import io
import json
import re
import sqlite3
import sys
import tempfile
import unittest
from pathlib import Path
from unittest import mock

ROOT = Path(__file__).resolve().parent.parent
sys.path[:0] = [str(ROOT / "scripts"), str(ROOT / "tests")]
import check_process_records as check
import rust
import scale_records as scale


def quietly(run, *words, **more):
    """What a function returns, and what it prints."""
    with contextlib.redirect_stdout(io.StringIO()) as said, contextlib.redirect_stderr(said):
        return run(*words, **more), said.getvalue()


class Scale(unittest.TestCase):
    def setUp(self):
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.folder = Path(folder.name) / "made"
        self.expected = scale.make(self.folder, 12, 2026)

    def record(self, name):
        return self.folder / "records" / f"{name.lower()}.md"

    def hold(self):
        return quietly(scale.hold, self.folder, check.command())[0]

    def test_the_same_seed_gives_the_same_bytes_and_another_one_does_not(self):
        def content(folder):
            return {path.relative_to(folder): path.read_bytes() for path in folder.rglob("*") if path.is_file()}
        first = content(self.folder)
        for name, seed, is_same in (("again", 2026, True), ("other", 7, False)):
            folder = self.folder.parent / name
            scale.make(folder, 12, seed)
            self.assertEqual(content(folder) == first, is_same)

    def test_the_records_pass_the_check_and_every_answer_is_right(self):
        self.assertEqual(rust.problems(self.folder / "records"), [])
        files = list((self.folder / "records").glob("*.md"))
        links = sum(path.read_text().split("---\n")[1].count("\n- type: ") for path in files)
        self.assertEqual([len(files), links], [self.expected["records"], self.expected["links"]])
        self.assertIn(3, [len(plan.all()) for plan in scale.plans(12, 2026)[0]])
        self.assertEqual(self.hold(), [])

    def test_a_wrong_condition_a_lost_performer_and_a_lost_record_are_found(self):
        decision = next(one["ask"][2] for one in self.expected["questions"] if one["ask"][0] == "next")
        path = self.record(decision)
        path.write_text(path.read_text().replace("has no fault", "has one fault", 1))
        self.assertTrue(any(line.startswith(f"next --element {decision}: expected") for line in self.hold()))

        scale.make(self.folder.parent / "performer", 12, 2026)
        self.folder = self.folder.parent / "performer"
        role = next(one for one in self.expected["questions"] if one["ask"][-1].startswith("ROLE-") and one["ask"][0] == "steps")
        path = self.record(next(name for name in role["answer"] if "-A" in name))
        path.write_text(re.sub(r"- type: activity-performed-by\n.*\n", "", path.read_text()))
        found = self.hold()
        self.assertTrue(any(line.startswith(" ".join(role["ask"])) for line in found), found)
        self.assertTrue(any(line.startswith("graph: expected") for line in found), found)

        scale.make(self.folder.parent / "record", 12, 2026)
        self.folder = self.folder.parent / "record"
        self.record(decision).unlink()
        self.assertTrue(any("no record is named" in line for line in self.hold()))

    def test_the_index_is_counted_without_the_links_that_it_adds(self):
        file = self.folder / "index.db"
        with contextlib.closing(sqlite3.connect(file)) as index:
            index.executescript("""CREATE TABLE doc_meta (id); INSERT INTO doc_meta VALUES (1), (2);
                CREATE TABLE edges (origin, derived);
                INSERT INTO edges VALUES ('relationship', 0), ('relationship', 1), ('entity', 0);""")
        self.assertEqual(scale.in_index(file), [2, 1])

    def test_the_command_makes_and_checks_and_says_what_is_wrong(self):
        folder = self.folder.parent / "command"

        def run(*words):
            with mock.patch.object(sys, "argv", ["scale_records.py", *map(str, words)]), \
                 mock.patch.object(scale, "fast", check.command):
                return quietly(scale.main)
        status, said = run("make", folder, "--processes", 2)
        self.assertEqual((status, "questions" in said), (0, True))
        self.assertEqual(run("make", folder)[0], 2)
        self.assertEqual(run("make", folder.parent / "many", "--processes", 9999)[0], 2)
        self.assertEqual(run("check", folder.parent / "nowhere")[0], 2)
        status, said = run("check", folder)
        self.assertEqual((status, said.splitlines()[-1]), (0, "0 answers or numbers are not as expected"))
        file = folder / "expected.json"
        file.write_text(json.dumps(json.loads(file.read_text()) | {"links": 1}))
        status, said = run("check", folder)
        self.assertEqual(status, 1)
        self.assertIn("Wrong: graph: expected", said)


if __name__ == "__main__":
    unittest.main()
