"""The extraction skill itself: its form, its example, its recorded runs, and the command around them."""
import contextlib
import io
import json
import re
import shutil
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path
from unittest import mock

import yaml

ROOT = Path(__file__).resolve().parent.parent
sys.path[:0] = [str(ROOT / "scripts"), str(ROOT / "tests")]
import check_process_records as records_check
import extraction_cases as cases
import extraction_runs
import score_extraction as scorer

SKILL = scorer.SKILL
PAGES = [SKILL / "SKILL.md", *sorted((SKILL / "references").glob("*.md"))]


class Folder(unittest.TestCase):
    def setUp(self):
        self.folder = Path(tempfile.mkdtemp())
        self.addCleanup(shutil.rmtree, self.folder)


class TheSkill(Folder):
    def test_it_follows_the_open_specification(self):
        """The rules of https://agentskills.io/specification, as they stood on 2026-12-30."""
        _, front, body = PAGES[0].read_text().split("---\n", 2)
        front = yaml.safe_load(front)
        self.assertLessEqual(front.keys(), {"name", "description", "license", "compatibility", "metadata", "allowed-tools"})
        self.assertEqual(front["name"], SKILL.name)
        self.assertRegex(front["name"], r"\A[a-z0-9]+(-[a-z0-9]+)*\Z")
        self.assertLessEqual(len(front["name"]), 64)
        self.assertTrue(0 < len(front["description"]) <= 1024)
        self.assertNotRegex(front["description"], "[<>]")
        self.assertTrue(0 < len(front.get("compatibility", "x")) <= 500)
        self.assertLess(len(body.splitlines()), 500)
        for page in PAGES:  # paths start at the folder of the skill, and go one level deep
            for named in re.findall(r"(?:scripts|references|assets)/[\w./-]*\w", page.read_text()):
                self.assertTrue((SKILL / named).is_file(), f"{page.name}: {named}")
                self.assertEqual(named.count("/"), 1, f"{page.name}: {named}")
        for page in PAGES[1:]:
            self.assertIn(f"references/{page.name}", body)
            self.assertNotIn("](", page.read_text(), "a page that leads to further pages")

    def test_it_names_no_product_and_no_key(self):
        for path in [*PAGES, *(SKILL / "scripts").glob("*.py")]:
            found = re.search(r"(?i)claude|anthropic|codex|openai|gpt|copilot|gemini|cursor|api.key|mcp", path.read_text())
            self.assertIsNone(found, f"{path}: {found}")

    def test_its_links_lead_to_files(self):
        for page in PAGES:
            for link in re.findall(r"\]\(([^)#]+)", page.read_text()):
                self.assertTrue((page.parent / link).is_file(), f"{page.name}: {link}")

    def test_its_example_is_a_right_draft_of_its_source(self):
        text = (SKILL / "references" / "draft-format.md").read_text()
        source = re.search(r"```text\n(.*?)```", text, re.DOTALL)[1]
        (self.folder / "sources").mkdir()
        (self.folder / "sources" / "bread.md").write_text("".join(line[4:] + "\n" for line in source.splitlines()))
        draft = self.folder / "draft.json"
        draft.write_text(re.search(r"```json\n(.*?)```", text, re.DOTALL)[1])
        for command, words in (("check", "10 elements checked, 0 problems"), ("gaps", "Passages that no element quotes: 0 of 8")):
            done = subprocess.run([sys.executable, SKILL / "scripts" / "process_draft.py", command, draft],
                                  capture_output=True, text=True, check=False)
            self.assertEqual(done.returncode, 0, done.stdout)
            self.assertIn(words, done.stdout)

    def test_it_uses_nothing_from_the_reported_texts(self):
        """Sentences of six words that a reported text shares with the skill would give its answers away."""
        def runs_of_words(text):
            words = re.findall(r"\w+", text.lower())
            return {tuple(words[n:n + 6]) for n in range(len(words) - 5)}
        own = set().union(*(runs_of_words(page.read_text()) for page in PAGES))
        for case in cases.load_cases():
            if case.set in cases.PROOFS:
                self.assertFalse(own & set().union(*map(runs_of_words, case.texts.values())), case.id)


class TheRecordedRuns(Folder):
    def test_the_page_of_results_is_what_they_give(self):
        with mock.patch.object(sys, "argv", ["score", "--check"]), contextlib.redirect_stdout(io.StringIO()), \
                contextlib.redirect_stderr(io.StringIO()) as err:
            self.assertEqual(scorer.main(), 0, err.getvalue())

    def readable(self, pattern):
        """The recorded drafts that can be read. The page of results counts the others as nothing found."""
        for path in sorted(scorer.RUNS.glob(pattern)):
            with contextlib.suppress(scorer.drafts.Unusable):
                yield path, scorer.drafts.read_draft(path)

    def test_a_change_of_the_instructions_or_of_the_script_shows(self):
        copy = self.folder / "skill"
        shutil.copytree(SKILL, copy)
        self.assertEqual(scorer.digest_of(copy), scorer.digest_of(SKILL))
        for name in ("SKILL.md", "references/elements.md", "scripts/process_draft.py"):
            before = scorer.digest_of(copy)
            with (copy / name).open("a") as file:
                file.write("\n")
            self.assertNotEqual(scorer.digest_of(copy), before, name)

    def test_a_draft_of_the_unchanged_text_never_counts_as_a_kept_change(self):
        """The planted fault: an assistant that writes down the usual process instead of the changed one.

        The marks of one text cannot see it. The fault was found after the runs, when the marks were frozen, so the owner
        accepted it on 2026-12-30 for this text only. what-it-shows.md names it.
        """
        tried, not_seen = 0, set()
        for case in cases.load_cases():
            for _, draft in self.readable(f"*/*/{case.id.split('--')[0]}.json") if case.kept else []:
                tried += 1
                if scorer.score(case, draft).kept:
                    not_seen.add(case.id)
        self.assertGreater(tried, 0)
        self.assertEqual(not_seen, {"press-corrections--no-legal-reading"})
        self.assertIn("**Known exception, `press-corrections--no-legal-reading`:**", scorer.RESULTS.read_text(encoding="utf-8"))

    def test_the_records_of_every_accepted_draft_of_the_first_run_pass_the_checks_as_drafts_with_evidence(self):
        texts = {case.id: case for case in cases.load_cases()}
        right = [(path, draft) for path, draft in self.readable("*/1/*.json")
                 if not scorer.problems_of(texts[path.stem], draft)]
        self.assertTrue(right)
        for path, draft in right:
            place = self.folder / path.relative_to(scorer.RUNS).with_suffix("")
            for source in draft["sources"]:
                to = place / source["path"]
                to.parent.mkdir(parents=True, exist_ok=True)
                to.write_text(texts[path.stem].texts[to.name])
            shutil.copyfile(path, place / "draft.json")
            with mock.patch.object(sys, "argv", ["x", "records", str(place / "draft.json"), str(place / "records"),
                                                 "--made-by", "test", "--captured-on", "2026-12-29"]), \
                    contextlib.redirect_stdout(io.StringIO()) as out:
                self.assertEqual(scorer.drafts.main(), 0, out.getvalue())
            problems, count = records_check.run(ROOT / ".mif" / "ontologies", place / "records")
            self.assertEqual(problems, [], path)
            self.assertGreater(count, 10)
            done = subprocess.run([records_check.command(), "check", "--ontologies", ROOT / ".mif" / "ontologies", place / "records"], capture_output=True, text=True,
                                  check=False)
            self.assertEqual((done.returncode, done.stdout), (0, f"{count} documents checked, 0 problems\n"), path)
            for record in (place / "records").iterdir():
                doc = yaml.safe_load(record.read_text().split("---\n")[1])
                if "status" in doc["entity"]:
                    self.assertIn(doc["entity"]["status"], ("draft", "proposed"))
                    self.assertIn("evidenced-by", [link["type"] for link in doc["relationships"]], record)


class TheRuns(Folder):
    """From the folders of the runs to a recording. A draft that is written by hand stands in for the assistant."""

    def setUp(self):
        super().setUp()
        self.iteration = self.folder / "iteration-1"

    def run_main(self, *args):
        out, err = io.StringIO(), io.StringIO()
        with mock.patch.object(sys, "argv", ["runs", *map(str, args)]), \
                contextlib.redirect_stdout(out), contextlib.redirect_stderr(err):
            return extraction_runs.main(), out.getvalue(), err.getvalue()

    def test_a_run_never_sees_a_mark(self):
        self.assertEqual(self.run_main("prepare", self.iteration, "--set", "reported")[0], 0)
        files = [path.relative_to(self.iteration).as_posix() for path in self.iteration.rglob("*") if path.is_file()]
        self.assertIn("cold-room-defrost/without_skill/run-1/outputs/sources/rb-07.md", files)
        self.assertIn("skill/scripts/process_draft.py", files)
        self.assertFalse([name for name in files if re.search("marks|evals|graders|case.yaml|metadata", name)])

    def test_from_the_drafts_to_the_grades_and_the_recording(self):
        self.run_main("prepare", self.iteration, "--set", "reported")
        case = next(case for case in cases.load_cases() if case.id == "cold-room-defrost")
        kept = next(iter(sorted(scorer.RUNS.glob("*-with_skill/*/cold-room-defrost.json"))))
        shutil.copyfile(kept, self.iteration / "cold-room-defrost" / "with_skill" / "run-1" / "outputs" / "draft.json")
        self.assertEqual(self.run_main("grade", self.iteration)[0], 0)
        told = json.loads((self.iteration / "cold-room-defrost" / "eval_metadata.json").read_text())
        self.assertEqual((told["eval_name"], told["prompt"]), (case.id, case.prompt))
        good, none = (json.loads((self.iteration / "cold-room-defrost" / name / "run-1" / "grading.json").read_text())
                      for name in extraction_runs.CONFIGURATIONS)
        self.assertEqual([row["text"] for row in good["expectations"]], told["assertions"])
        self.assertGreater(good["summary"]["passed"], 0)
        self.assertEqual(none["summary"], {"passed": 0, "failed": 4, "total": 4, "pass_rate": 0.0})
        to = self.folder / "runs"
        status, out, _ = self.run_main("record", self.iteration, "--made-by", "a test", "--to", to)
        self.assertEqual(status, 0)
        self.assertIn("31 drafts are missing", out)
        self.assertEqual((to / "reported-with_skill" / "1" / "cold-room-defrost.json").read_text(), kept.read_text())
        about = json.loads((to / "reported-without_skill" / "run.json").read_text())
        self.assertIsNone(about["skill_digest"])
        self.assertEqual(about["cases_digest"], cases.digest_of([case for case in cases.load_cases() if case.set == "reported"]))
        self.assertEqual(self.run_main("record", self.iteration, "--made-by", "a test", "--to", to)[0], 2)

    def test_a_skill_that_was_changed_after_the_start_proves_nothing(self):
        self.run_main("prepare", self.iteration, "--set", "reported")
        with (self.iteration / "skill" / "SKILL.md").open("a") as file:
            file.write("x")
        self.assertIn("was changed after it was prepared", self.run_main("grade", self.iteration)[2])

    def test_a_case_that_was_changed_after_the_start_is_not_graded(self):
        self.run_main("prepare", self.iteration, "--set", "reported")
        with mock.patch.object(extraction_runs.cases, "load_cases", return_value=cases.load_cases()[:-1]):
            self.assertIn("have changed since the runs were prepared", self.run_main("grade", self.iteration)[2])

    def test_a_recording_that_is_half_there_is_left_alone(self):
        self.run_main("prepare", self.iteration, "--set", "reported")
        (self.folder / "runs" / "reported-without_skill").mkdir(parents=True)
        said = self.run_main("record", self.iteration, "--made-by", "a test", "--to", self.folder / "runs")
        self.assertIn("holds an older recording", said[2])
        self.assertFalse((self.folder / "runs" / "reported-with_skill").exists())

    def test_it_refuses_an_older_folder_a_set_without_cases_and_no_runs(self):
        self.iteration.mkdir()
        self.assertEqual(self.run_main("prepare", self.iteration, "--set", "reported")[0], 2)
        with mock.patch.object(extraction_runs.cases, "load_cases", return_value=[]):
            self.assertIn("has no cases yet", self.run_main("prepare", self.folder / "new")[2])
        with self.assertRaises(SystemExit):
            self.run_main("prepare", self.folder / "new", "--runs", "0")


if __name__ == "__main__":
    unittest.main()
