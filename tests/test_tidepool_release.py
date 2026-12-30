"""Hold the Tidepool release fixture to its sources and its hand-made answers.

  python3 -m unittest discover tests
"""
import hashlib
import json
import re
import shutil
import subprocess
import sys
import tempfile
import unittest
from collections import Counter, defaultdict
from pathlib import Path

import yaml

ROOT = Path(__file__).resolve().parent.parent
sys.path[:0] = [str(ROOT / "scripts"), str(ROOT / "tests")]
import check_process_records as check
import rust

FIXTURE = ROOT / "fixtures" / "tidepool-release"
ONTOLOGIES = ROOT / ".mif" / "ontologies"


def expected(name):
    return yaml.safe_load((FIXTURE / "expected" / f"{name}.yaml").read_text())


def coded_by_python(records):
    """What the Python checker reports by the rules of MIF, in the form of `rust.coded`."""
    found = check.against_ontologies(check.Ontologies(ONTOLOGIES), check.read_set(records)[1])
    return {problem[:3] for problem in found}


class Graph:
    def __init__(self):
        docs = [record["data"] for record in check.read_records(FIXTURE / "records")]
        self.entity = {d["entity"]["entity_id"]: d["entity"] for d in docs}
        ids = {f"urn:mif:{d['id']}": d["entity"]["entity_id"] for d in docs}
        self.links = [(d["entity"]["entity_id"], r["type"], ids[r["target"]])
                      for d in docs for r in d.get("relationships") or []]

    def out(self, source, kind):
        return [t for s, k, t in self.links if (s, k) == (source, kind)]

    def of_type(self, kind):
        return [i for i, e in self.entity.items() if e["entity_type"] == kind]

    def reachable(self, without=None):
        seen = set()
        todo = [i for i in self.of_type("process-event") if self.entity[i]["event_position"] == "start"]
        while todo:
            here = todo.pop()
            if here not in seen and here != without:
                seen.add(here)
                todo += self.out(here, "followed-by")
        return seen

    def answer(self, q):
        ask, element = q["ask"], q.get("element")
        if ask == "path":
            here = next(o["target_id"] for o in self.entity[q["from"]]["outcomes"] if o["label"] == q["outcome"])
            path = [here]
            while len(path) < q["steps"]:
                path += self.out(path[-1], "followed-by")
            return path
        if ask == "always-before":
            return [i for i in self.reachable() if i != element and element not in self.reachable(without=i)]
        if ask == "irreversible":
            return [i for i, e in self.entity.items() if e.get("reversible") is False]
        if ask == "performed-by":
            return self.out(element, "activity-performed-by")
        if ask == "ends":
            return [i for i in self.of_type("process-event") if self.entity[i]["event_position"] == "end"]
        if ask == "condition":
            return [o["condition"] for o in self.entity[q["from"]]["outcomes"] if o["target_id"] == q["to"]]
        if ask == "test":
            return [o["test"] for o in self.entity[q["from"]]["outcomes"] if o["target_id"] == q["to"]]
        if ask == "next":
            return self.out(element, "followed-by")
        if ask == "linked-from":
            return sorted({s for s, _, t in self.links if t == element})
        if ask == "disagreements":
            return self.of_type("source-disagreement")
        raise ValueError(f"unknown question kind {ask}")


class TidepoolRelease(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.graph = Graph()
        cls.log = json.loads((FIXTURE / "sources" / "release-log.ocel.json").read_text())

    def test_records_have_no_problems(self):
        self.assertEqual(check.run(ONTOLOGIES, FIXTURE / "records")[0], [])

    def test_records_and_procedure_are_valid_mif(self):
        self.assertIsNotNone(shutil.which("mif-cli"), "mif-cli is needed for this test")
        jobs = [(p, "3") for p in sorted((FIXTURE / "records").glob("*.md"))] + [(FIXTURE / "sources" / "sop.md", "1")]
        for path, level in jobs:
            with self.subTest(path.name):
                done = subprocess.run(["mif-cli", "validate", str(path), "--level", level], check=False, capture_output=True, text=True)
                self.assertEqual(done.returncode, 0, done.stderr[:300])

    def test_every_quote_is_at_its_place_in_its_source(self):
        items = [self.graph.entity[i] for i in self.graph.of_type("evidence-item")]
        self.assertTrue(items)
        for e in items:
            with self.subTest(e["entity_id"]):
                path = FIXTURE / e["source_ref"]
                self.assertEqual(e["source_digest"], "sha256:" + hashlib.sha256(path.read_bytes()).hexdigest())
                text = path.read_text()
                if e["source_kind"] == "interview":
                    place = next(line for line in text.splitlines() if line.startswith(f"**{e['locator']} "))
                else:
                    sections = dict(re.findall(r"^#+ (.+)\n((?:(?!^#).*\n?)*)", text, re.MULTILINE))
                    place = sections[e["locator"]]
                self.assertIn(e["exact_quote"], place)

    def test_log_counts_match_the_hand_count(self):
        want, cases = expected("log-summary"), defaultdict(list)
        for event in self.log["events"]:
            cases[event["relationships"][0]["objectId"].removeprefix("release-")].append(event["type"])
        self.assertEqual(len(cases), want["cases"])
        self.assertEqual(Counter(e["type"] for e in self.log["events"]), want["events_by_activity"])
        for found, first, second in (("tagged_without_approval", "Push the tag", "Approve or refuse the release"),
                                     ("announced_without_verification", "Announce the version", "Verify the signatures")):
            self.assertEqual([c for c, names in cases.items() if first in names and second not in names], want[found])

    def test_run_record_matches_the_log(self):
        want, run = expected("log-summary"), self.graph.entity["RUN-1"]
        log = FIXTURE / run["log_ref"]
        self.assertEqual(run["log_digest"], "sha256:" + hashlib.sha256(log.read_bytes()).hexdigest())
        self.assertEqual(run["case_count"], want["cases"])
        self.assertEqual((run["started"], run["ended"]), (self.log["events"][0]["time"], self.log["events"][-1]["time"]))
        self.assertEqual(run["unmatched_activities"], want["unmatched_activities"])
        self.assertEqual({d["decision_id"]: {o["outcome_label"]: [o["count"], d["count"]] for o in d["outcome_counts"]}
                          for d in run["decision_counts"]}, want["decision_counts"])
        events = {name: number for name, number in want["events_by_activity"].items() if name not in want["unmatched_activities"]}
        self.assertEqual({self.graph.entity[a["activity_id"]]["name"]: a["count"] for a in run["activity_counts"]}, events)
        self.assertEqual(run["definition_version"], self.graph.entity["REL"]["definition_version"])
        results = Counter((e["type"], a["value"]) for e in self.log["events"] for a in e["attributes"])
        for decision, activity, labels in (("REL-D1", "Run the release check", {"Pass": "pass", "Fail": "fail"}),
                                           ("REL-D2", "Approve or refuse the release", {"Approved": "approved", "Refused": "refused"}),
                                           ("REL-D5", "Verify the signatures", {"Verified": "pass", "Not verified": "fail"})):
            for label, value in labels.items():
                self.assertEqual(results[(activity, value)], want["decision_counts"][decision][label][0])

    def test_structured_tests_give_the_logged_shares(self):
        """The value that each outcome tests for is in the log as often as the outcome was taken."""
        want = expected("log-summary")
        results = Counter((e["type"], a["value"]) for e in self.log["events"] for a in e["attributes"])
        for decision, activity in (("REL-D1", "REL-A2"), ("REL-D5", "REL-A8")):
            output = self.graph.entity[activity]["work_outputs"][0]["label"]
            for outcome in self.graph.entity[decision]["outcomes"]:
                with self.subTest(outcome["label"]):
                    self.assertEqual((outcome["test"]["input"], outcome["test"]["operator"]), (output, "equal"))
                    self.assertEqual(results[(self.graph.entity[activity]["name"], outcome["test"]["value"])],
                                     want["decision_counts"][decision][outcome["label"]][0])

    def test_logged_activities_are_recorded_or_listed_as_unmatched(self):
        names = {self.graph.entity[i]["name"] for i in self.graph.of_type("process-activity")}
        logged = {t["name"] for t in self.log["eventTypes"]}
        self.assertEqual(sorted(logged - names), expected("log-summary")["unmatched_activities"])
        self.assertEqual(names - logged, set())

    def test_questions_get_the_hand_made_answers(self):
        for q in expected("questions"):
            with self.subTest(q["question"]):
                found = self.graph.answer(q)
                same = self.assertEqual if q["ask"] == "path" else self.assertCountEqual
                same(found, q["answer"])

    def test_evidence_is_as_strong_as_counted_by_hand(self):
        self.assertEqual(rust.evidence_strength(FIXTURE / "records"), expected("evidence"))

    def test_planted_faults(self):
        for f in expected("faults"):
            with self.subTest(f["fault"]), tempfile.TemporaryDirectory() as tmp:
                records = Path(tmp) / "records"
                shutil.copytree(FIXTURE / "records", records)
                path = records / f"{f['record']}.md"
                _, front, body = path.read_text().split("---\n", 2)
                data = yaml.safe_load(front)
                data["entity"].update(f.get("set", {}))
                if "drop_links" in f:
                    data["relationships"] = [r for r in data["relationships"] if r["type"] != f["drop_links"]]
                if "add_link" in f:
                    link = dict(f["add_link"])
                    link["target"] = f"urn:mif:{rust.front(records / (link.pop('to') + '.md'))['id']}"
                    data["relationships"].append(link)
                path.write_text(f"---\n{yaml.safe_dump(data, sort_keys=False)}---\n{body}")
                problems = check.run(ONTOLOGIES, records)[0]
                in_process = rust.process_problems(records)
                self.assertEqual(rust.coded(rust.problems(records)), coded_by_python(records))
                self.assertLessEqual(set(rust.without_splits(in_process)), set(problems))
                reported = any(f["expect"] in p for p in {*problems, *in_process})
                if "pending" in f:
                    self.assertFalse(reported, "now reported: remove its pending mark")
                else:
                    self.assertTrue(reported, f"{f['expect']!r} not in {problems}")


if __name__ == "__main__":
    unittest.main()
