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
import uuid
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


def example_records(folder, example):
    """The process of one example in doubts.json, as the Rust test import_log_doubts writes it."""
    def id_of(name):  # MIF finds a record only by a UUID
        return str(uuid.uuid5(uuid.NAMESPACE_URL, f"urn:example:{name}"))

    def write(name, entity, links=()):
        front = {"id": id_of(name), "type": "procedural", "entity": {"entity_id": name, "name": name, **entity},
                 "ontology": {"@type": "OntologyReference", "id": "business-process", "version": "0.5.0"},
                 "relationships": [{"type": kind, "target": f"urn:mif:{id_of(to)}"} for kind, to in links]}
        (folder / f"{name}.md").write_text(f"---\n{json.dumps(front)}\n---\n")
    steps = {name: to.split(",") for name, to in (step.split(">") for step in example["flow"].split())}
    gateways = {"D": ("exclusive", "split"), "P": ("parallel", "split"), "J": ("parallel", "join")}
    for name, following in {**steps, "end": []}.items():
        entity = {"entity_type": "process-event" if name[0].islower() else "process-activity"}
        if name[0] in gateways and (len(name) == 1 or name[-1].isdigit()):
            kind, direction = gateways[name[0]]
            entity = {"entity_type": "decision-point", "gateway_kind": kind, "direction": direction}
        if name == "D":
            entity["outcomes"] = [{"label": label, "target_id": to, "test": {"input": "Result", "operator": "equal", "value": value}}
                                  for label, value, to in zip(("Yes", "No"), ("ok", "bad"), following, strict=True)]
        elif name in example["gives"].split():
            entity["work_outputs"] = [{"label": "Result"}]
        write(name, entity, [("followed-by", to) for to in following])
    write("Whole", {"entity_type": "process-definition"}, [("has-element", name) for name in [*steps, "end"]])


def example_log(example):
    """The log of one example, with one case."""
    events = []
    for place, text in enumerate(example["log"].split()):
        event, _, value = text.partition("=")
        name, _, hour = event.partition("@")
        events.append({"id": f"e{place}", "type": name, "time": f"2026-03-01T{hour:0>2}:00:00Z" if hour else "",
                       "attributes": [{"name": "w", "value": value}], "relationships": [{"objectId": "c"}]})
    return json.dumps({"objects": [{"id": "c", "type": "case"}], "events": events})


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
            self.assertEqual(rust.problems(together), [])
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
                       "--out", str(record), "--id", "RUN-2", "--log-ref", "sources/release-log.ocel.json", "--definition-version", "1")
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

    def test_the_record_of_each_doubtful_case_passes_both_checkers(self):
        for example in json.loads((LOGS / "doubts.json").read_text()):
            with self.subTest(example["name"]), tempfile.TemporaryDirectory() as tmp:
                records, log, record = Path(tmp) / "records", Path(tmp) / "log", Path(tmp) / "run.md"
                records.mkdir()
                example_records(records, example)
                log.write_text(example_log(example))
                _, found = import_log(log, records, "--decision", "D", "w", "--out", str(record), "--id", "RUN")
                self.assertEqual([note for note in found["notes"] if note.startswith("D: ")], example["notes"])
                self.assertEqual([counts[0] for counts in found["decision_counts"]["D"].values()], example["taken"])
                valid = subprocess.run(["mif-cli", "validate", str(record), "--level", "3"], capture_output=True, text=True, check=False)
                self.assertEqual(valid.returncode, 0, valid.stderr)
                shutil.copy(record, records / "run.md")
                # The process is only sketched, so what the checkers say about its other records does not matter
                for problems in (check.run(ONTOLOGIES, records)[0], rust.problems(records)):
                    self.assertTrue(problems, "the checkers read the folder")
                    self.assertEqual([line for line in problems if "run.md" in line], [])


if __name__ == "__main__":
    unittest.main()
