"""Hold `business-process compare` to the disagreements that were planted in the Tidepool release.

  python3 -m unittest tests.test_compare
"""
import json
import shutil
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

import yaml

ROOT = Path(__file__).resolve().parent.parent
sys.path[:0] = [str(ROOT / "scripts"), str(ROOT / "tests")]
import check_process_records as check
import rust

TIDEPOOL = ROOT / "fixtures" / "tidepool-release"
ONTOLOGIES = ROOT / ".mif" / "ontologies"
INVOICE = ROOT / "examples" / "supplier-invoice"
SECOND = ROOT / "fixtures" / "comparison" / "second-account"
WANT = yaml.safe_load((TIDEPOOL / "expected" / "disagreements.yaml").read_text())


def run(*arguments):
    """The exit status and the result."""
    done = subprocess.run([check.command(), *map(str, arguments)], capture_output=True, text=True, check=False)
    if done.returncode > 1:
        raise RuntimeError(done.stderr)
    return done.returncode, json.loads(done.stdout)


class Compare(unittest.TestCase):
    maxDiff = None

    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.records = Path(tmp.name) / "records"
        shutil.copytree(TIDEPOOL / "records", self.records)

    def test_the_recorded_disagreements_are_found_as_recorded(self):
        _, found = run("compare", self.records)
        self.assertEqual(found["disagreements"], [])
        recorded = [(one["kind"], one["elements"], one["record"], one["state"]) for one in found["already_recorded"]]
        self.assertEqual(recorded, [(one["kind"], one["elements"], one["recorded"], "open") for one in WANT])

    def test_the_planted_disagreements_are_found_from_the_log_itself(self):
        address = rust.front(self.records / "run-1.md")["id"]
        for name in ("dis-1", "dis-2", "run-1"):
            (self.records / f"{name}.md").unlink()
        run("import-log", TIDEPOOL / "sources" / "release-log.ocel.json", "--records", self.records,
            "--out", self.records / "run.md", "--id", "RUN-1", "--definition-version", "1")
        # The other records link to the address of the hand-made record
        made = self.records / "run.md"
        made.write_text(made.read_text().replace(rust.front(made)["id"], address))
        new = self.records / "new"
        status, found = run("compare", self.records, "--out", new)
        self.assertEqual(status, 1)
        disagreements = [(one["kind"], one["elements"], [claim["evidence_id"] for claim in one["claims"]])
                         for one in found["disagreements"]]
        self.assertEqual(disagreements, [(one["kind"], one["elements"], one["evidence"]) for one in WANT])
        self.assertEqual([one["elements"] for one in found["not_sure"]], [["RUN-1"]])
        self.assertEqual([one["names"] for one in found["not_sure"][0]["lists"]], [["Restart the publish job"]])

        # The new records belong in the set, whatever checks it, and hold the differences
        files = sorted(new.iterdir())
        self.assertEqual(len(files), len(WANT))
        for file in files:
            valid = subprocess.run(["mif-cli", "validate", str(file), "--level", "3"], capture_output=True, text=True, check=False)
            self.assertEqual(valid.returncode, 0, valid.stderr)
        self.assertEqual(check.run(ONTOLOGIES, self.records)[0], [])
        self.assertEqual(rust.process_problems(self.records), [])
        _, again = run("compare", self.records)
        self.assertEqual((again["disagreements"], len(again["already_recorded"])), ([], len(WANT)))


class TwoAccounts(unittest.TestCase):
    """The supplier invoice, as the clerk and as the finance manager tell it."""
    maxDiff = None

    def test_the_likely_pairs_are_only_suggested_until_a_person_names_them(self):
        want = json.loads(SECOND.with_suffix(".json").read_text())
        with tempfile.TemporaryDirectory() as tmp:
            records = Path(tmp) / "records"
            shutil.copytree(INVOICE, records)
            shutil.copytree(SECOND, records, dirs_exist_ok=True)
            self.assertEqual(check.run(ONTOLOGIES, records)[0], [])
            for answer, options in (("first", []), ("then", want["options"])):
                status, found = run("compare", records, "--process", "PAY", *options)
                self.assertEqual(status, 1)
                asked = [[one["kind"], one["name"], one["elements"]] for one in found["disagreements"]]
                self.assertCountEqual(asked, want[answer]["disagreements"])
                self.assertEqual([one["record"] for one in found["already_recorded"]], want["recorded"])
                left = [one for one in want["first"]["not_sure"] if answer == "first" or "lists" not in one]
                self.assertEqual(found["not_sure"], left)


if __name__ == "__main__":
    unittest.main()
