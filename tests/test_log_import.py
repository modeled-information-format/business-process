"""Hold `business-process import-log` to the counts that were made by hand.

  python3 -m unittest tests.test_log_import
"""
import hashlib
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

LOGS = ROOT / "fixtures" / "event-logs"
INVOICES = ROOT / "examples" / "supplier-invoice"
TIDEPOOL = ROOT / "fixtures" / "tidepool-release"
ONTOLOGIES = ROOT / ".mif" / "ontologies"
TIDEPOOL_QUESTION = ("--decision", "REL-D1", "result", "--decision", "REL-D2", "decision", "--decision", "REL-D5", "result",
                     "--without", "Push the tag", "Approve or refuse the release",
                     "--without", "Announce the version", "Verify the signatures")
INVOICE_QUESTIONS = {
    "invoices.ocel.json": ("--case-type", "invoice", "--without", "Send payment", "Approve payment"),
    "invoices.xes": ("--without", "Approve payment", "Send payment"),
}


def import_log(log, records, *options):
    """The exit status and the counts."""
    done = subprocess.run([check.command(), "import-log", str(log), "--records", str(records), *options],
                          capture_output=True, text=True, check=False)
    if done.stderr:
        raise RuntimeError(done.stderr)
    return done.returncode, json.loads(done.stdout)


class LogImport(unittest.TestCase):
    maxDiff = None

    def assert_record_is_right(self, records, record):
        """The record belongs in the set of records, whatever checks it."""
        with tempfile.TemporaryDirectory() as tmp:
            together = Path(tmp) / "records"
            shutil.copytree(records, together)
            shutil.copy(record, together / "new-run.md")
            self.assertEqual(check.run(ONTOLOGIES, together)[0], [])
            self.assertEqual(rust.process_problems(together), [])
        valid = subprocess.run(["mif-cli", "validate", str(record), "--level", "3"], capture_output=True, text=True, check=False)
        self.assertEqual(valid.returncode, 0, valid.stderr)

    def test_invented_logs_give_the_hand_made_counts(self):
        for name, want in yaml.safe_load((LOGS / "expected.yaml").read_text()).items():
            with self.subTest(name):
                status, found = import_log(LOGS / name, INVOICES, "--decision", "PAY-D1", "match", *INVOICE_QUESTIONS[name])
                self.assertEqual(found.pop("log_digest"), "sha256:" + hashlib.sha256((LOGS / name).read_bytes()).hexdigest())
                self.assertEqual(found, want)
                self.assertEqual(status, 1, "something was left out")

    def test_the_tidepool_log_gives_the_hand_made_counts(self):
        want = yaml.safe_load((TIDEPOOL / "expected" / "log-summary.yaml").read_text())
        status, found = import_log(TIDEPOOL / "sources" / "release-log.ocel.json", TIDEPOOL / "records", *TIDEPOOL_QUESTION)
        # The same releases as in `without`: they went on after a decision that no event shows
        more = "that passed the decision more often than it has values, and only the values are counted"
        self.assertEqual((status, found["notes"]), (1, [f"REL-D2: 2 cases {more}", f"REL-D5: 1 case {more}"]))
        for lack, name in zip(found["without"], ("tagged_without_approval", "announced_without_verification"), strict=True):
            found[name] = [case.removeprefix("release-") for case in lack["cases"]]
        self.assertEqual({name: found[name] for name in want}, want)

    def test_the_tidepool_record_says_what_the_hand_made_one_says(self):
        with tempfile.TemporaryDirectory() as tmp:
            record = Path(tmp) / "run.md"
            import_log(TIDEPOOL / "sources" / "release-log.ocel.json", TIDEPOOL / "records", *TIDEPOOL_QUESTION,
                       "--out", str(record), "--id", "RUN-2", "--log-ref", "sources/release-log.ocel.json")
            self.assert_record_is_right(TIDEPOOL / "records", record)
            made, hand = rust.front(record), rust.front(TIDEPOOL / "records" / "run-1.md")
        # Only a person says these three in their own words
        for front in (made, hand):
            for name in ("name", "entity_id", "discovery_settings"):
                del front["entity"][name]
        del hand["entity"]["run_outcome"]
        self.assertEqual(made["entity"], hand["entity"])
        self.assertEqual((made["relationships"], made["ontology"]), (hand["relationships"], hand["ontology"]))

    def test_records_of_logs_with_gaps_are_valid(self):
        for name, question in INVOICE_QUESTIONS.items():
            with self.subTest(name), tempfile.TemporaryDirectory() as tmp:
                record = Path(tmp) / "run.md"
                _, found = import_log(LOGS / name, INVOICES, "--decision", "PAY-D1", "match", *question,
                                      "--out", str(record), "--id", "RUN-02")
                self.assert_record_is_right(INVOICES, record)
                settings = rust.front(record)["entity"]["discovery_settings"]
                for note in found["notes"]:
                    self.assertIn(note, settings)


if __name__ == "__main__":
    unittest.main()
