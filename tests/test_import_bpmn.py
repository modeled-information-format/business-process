"""Hold the import of BPMN to records written by hand, and to our own records on their way out and back.

  python3 -m unittest tests.test_import_bpmn
"""
import json
import os
import random
import re
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
sys.path[:0] = [str(ROOT / "scripts"), str(ROOT / "tests")]
import check_process_records as check
import other_tools
from test_export_bpmn import PROCESSES, front, invented, sketched

# What a new record has to state, whatever the file says
NEW = {"status": "draft", "evidence_level": "extracted", "model_state": "as-documented", "exception_kind": "exception"}
# What may differ after the way back, by the entry of the loss report that says so. None: the whole record is gone
MEANS = {
    "A step leads to this start event": ["event_position"],
    "This end event leads to a step": ["event_position"],
    "An AI model or agent does it": ["activity_type"],
    "It has steps of its own": ["activity_type"],
    "An exception that no step of the process deals with": None,
    "BPMN 2.0.2 has no event of this `event_kind`": ["event_kind"],
    "A link `exception-of`": ["exception-of"],
    "A link `has-element`": ["has-element"],
    "A link `followed-by`": ["followed-by", "outcomes"],
    "A link `handled-by-activity`": ["handled-by-activity"],
    "An outcome that does not lead": ["outcomes"],
    "Every process but the first": ["decomposed-as"],
    "A link to a stand-in for somebody": ["activity-performed-by", "decided-by"],
    "A link to a record that is not in the folder": ["activity-performed-by", "decided-by", "followed-by", "has-element", "outcomes",
                                                    "decomposed-as", "exception-of", "handled-by-activity"],
    "Everybody but the first": ["activity-performed-by", "decided-by"],
    "The `test` of an outcome": ["outcomes"],
    "`is_default` of an outcome": ["outcomes"],
    "Records of the type": None,
}
PERFORMED = {"process-activity": "activity-performed-by", "decision-point": "decided-by"}
# The definition gets a link to each of these
UNNAMED = "The definition does not name it with `has-element`"
# These entries are about the drawing, and the way back is right in spite of them
STAYS = ("The record of this step is retired", "The records do not say who is responsible", "The records state no condition",
         "The text of a record", "In BPMN 2.0.2, an event-based decision", UNNAMED)


def allowed(report):
    """For each record what may differ, and which records may be gone."""
    fields, gone = {}, set()
    for entry in report["shown_otherwise"] + report["lost"]:
        what = entry["what"]
        if what.startswith(STAYS):
            continue
        field = re.match(r"`(\w+)` of a [\w-]+$|The links `([\w-]+)`$", what)
        means = [field[1] or field[2]] if field else next(value for start, value in MEANS.items() if what.startswith(start))
        for one in entry["elements"]:
            if means is None:
                gone.add(one)
            else:
                fields.setdefault(one, set()).update(means)
    return fields, gone


def contents(data):
    """What a record says: its fields and links, in a form in which two can be compared."""
    found = {key: value for key, value in data["entity"].items() if value not in (None, [])}
    for link in data.get("relationships") or []:
        found.setdefault(link["type"], set()).add(link["target"])
    if found.get("instructions"):
        found["instructions"] = [one for one in found["instructions"] if one.strip()]
    if found["entity_type"] == "process-event":
        found.setdefault("event_kind", "none")
    if found["entity_type"] == "decision-point" and found.get("outcomes"):
        outcomes = [{key: value for key, value in one.items() if (key, value) != ("is_default", False)} for one in found["outcomes"]]
        found["outcomes"] = sorted(outcomes, key=lambda one: json.dumps(one, sort_keys=True))
    return found


def unexplained(missing, losses, before):
    """The problems that do not follow from a loss that the export names: such a one is a fault of the import."""
    lost = {}
    for entry in losses["lost"]:
        lost.setdefault(entry["what"].split(" of a ")[0], set()).update(entry["elements"])
    gives = {output["label"] for one in lost.get("`work_outputs`", ()) for output in before[one]["entity"]["work_outputs"]}
    stand_in = set().union(*(found for what, found in lost.items() if what.startswith("A link to a stand-in")))
    follows = {
        r"has no process-owned-by link": lambda one, _: one in lost.get("The links `process-owned-by`", ()),
        r"has no activity-performed-by link": lambda one, _: one in stand_in,
        r"missing-attribute at entity\.(\w+): .*": lambda one, field: one in lost.get(f"`{field}`", ()),
        r"outcome .* tests (.*), which no earlier step of the process gives": lambda _, label: label in gives,
    }
    def is_explained(entry):
        for text, is_so in follows.items():
            if found := re.fullmatch(text, entry["what"]):
                return is_so(entry["elements"][0], (*found.groups(), None)[0])
        return False
    return [entry for entry in missing if not is_explained(entry)]


class ImportBpmn(unittest.TestCase):
    maxDiff = None

    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.folder = Path(tmp.name)
        self.command = check.command()

    def run_command(self, *arguments, says=lambda report: ""):
        done = subprocess.run([self.command, *map(str, arguments)], capture_output=True, text=True, check=False)
        report = json.loads(done.stdout or "null")
        self.assertEqual((done.returncode, done.stderr), (0, says(report)))
        return report

    def take_in(self, file, name):
        report = self.run_command(
            "import-bpmn", file, "--out", self.folder / name, "--id", "SOURCE", "--source-ref", "invented",
            "--ontologies", ROOT / ".mif/ontologies", says=lambda report: "The records are drafts. Problems that the check still finds: "
            f"{len(report['still_missing'])}. See `still_missing`\n")
        return self.folder / name, report

    def problems(self, folder):
        """What `check` finds, in the form of `still_missing`."""
        done = subprocess.run([self.command, "check", folder, "--ontologies", ROOT / ".mif/ontologies"], capture_output=True, text=True, check=False)
        ids = {one["path"]: one["data"]["entity"]["entity_id"] for one in check.read_folder(folder)["records"] if one["data"].get("entity")}
        lines = [line.split(": ", 1) for line in done.stdout.splitlines()[:-1]]
        return [{"what": what, "elements": [ids[path]]} for path, what in lines]

    def out_and_back(self, records, process, name):
        file = self.folder / f"{name}.bpmn"
        losses = self.run_command("export-bpmn", records, "--out", file, *(["--process", process] if process else []))
        folder, report = self.take_in(file, name)
        return losses, folder, report

    def assert_unchanged(self, records, process, name):
        losses, folder, report = self.out_and_back(records, process, name)
        fields, gone = allowed(losses)
        for entry in report["left_out"]:
            # The ontology does not allow such a link, so a new record does not get it
            if entry["what"] == "A flow from an exception to something that is no activity":
                for flow in entry["elements"]:
                    fields.setdefault(flow.split("_to_")[0], set()).add("handled-by-activity")
        before = {one["entity"]["entity_id"]: one for one in front(records)}
        after = {one["entity"]["entity_id"]: one for one in front(folder)}
        source = after.pop("SOURCE")
        unnamed = {before[one]["id"] for entry in losses["shown_otherwise"] if entry["what"].startswith(UNNAMED) for one in entry["elements"]}
        links = [{"type": "has-element", "target": f"urn:mif:{one}"} for one in unnamed]
        before[losses["process"]].setdefault("relationships", []).extend(links)
        self.assertEqual(set(after) - set(before), set(), "records that were not there before")
        self.assertEqual(set(before) - set(after) - gone, set(), "records that are gone, and not reported")
        for one, data in after.items():
            old, new = contents(before[one]), contents(data)
            if one == losses["process"]:
                # A record that is reported as gone cannot be named either
                old["has-element"] -= {f"urn:mif:{before[lost]['id']}" for lost in gone - set(after) if lost in before}
            self.assertEqual(data["id"], before[one]["id"])
            may = fields.get(one, set())
            for entry in losses["lost"]:
                if "but the first" in entry["what"] and one in entry["elements"]:
                    link = "decomposed-as" if "decomposed-as" in entry["what"] else PERFORMED[data["entity"]["entity_type"]]
                    self.assertEqual(len(new.get(link, ())), 1, f"{one} {link}: the first one is lost too")
            for key in sorted(old.keys() | new.keys()):
                if key == "evidenced-by":
                    self.assertEqual(new[key], {f"urn:mif:{source['id']}"})
                elif old.get(key) != new.get(key):
                    is_new = new.get(key) == NEW.get(key, one if key == "process_key" else ...)
                    self.assertTrue(key in may or (is_new and key not in old), f"{one} {key}: {old.get(key)} -> {new.get(key)}")
                    if isinstance(old.get(key), set):
                        self.assertLessEqual(new.get(key, set()), old[key], f"{one} {key}: a link that was not there")
        return losses, report

    def test_the_file_of_another_tool_gives_the_records_that_were_written_by_hand(self):
        expected = json.loads((ROOT / "fixtures/bpmn/other-tool.records.json").read_text())
        folder, report = self.take_in(ROOT / "fixtures/bpmn/other-tool.bpmn", "other")
        self.assertEqual(report, expected["report"])
        found = {one["entity"]["entity_id"]: one for one in front(folder)}
        ids = {f"urn:mif:{one['id']}": name for name, one in found.items()}
        source = found.pop("SOURCE")["entity"]
        self.assertEqual((source["source_kind"], source["source_ref"]), ("document", "invented"))
        self.assertEqual(found.keys(), expected["records"].keys())
        for name, one in found.items():
            with self.subTest(name):
                record = {key: value for key, value in one["entity"].items() if key != "entity_id"}
                for link in one.get("relationships", []):
                    record.setdefault(link["type"], []).append(ids[link["target"]])
                wanted = dict(expected["records"][name])
                if wanted["entity_type"] != "role":
                    wanted |= {"status": "draft", "evidence_level": "extracted", "evidenced-by": ["SOURCE"]}
                self.assertEqual({key: sorted(value) if "-" in key else value for key, value in record.items()}, wanted)

    def test_records_return_unchanged_apart_from_the_losses_that_are_listed(self):
        odd = json.loads((ROOT / "fixtures/bpmn/odd-cases.json").read_text())["records"]
        folders = {name: (ROOT / path, process) for name, (path, process) in PROCESSES.items()}
        folders["odd-cases"] = (sketched(self.folder / "odd", odd), "P")
        for name, (records, process) in folders.items():
            with self.subTest(name):
                self.assert_unchanged(records, process, name)

    def test_a_file_that_bpmn_js_has_saved_gives_the_same_records(self):
        files = {name: self.folder / f"{name}.bpmn" for name in PROCESSES}
        for name, (path, process) in PROCESSES.items():
            self.run_command("export-bpmn", ROOT / path, "--out", files[name], *(["--process", process] if process else []))
        other = ROOT / "fixtures/bpmn/other-tool.bpmn"
        texts = [file.read_text() for file in files.values()]
        # That file has no drawing, which bpmn-js needs. So it is only taken in, in the test above
        self.assertNotIn("BPMNDiagram", other.read_text())
        for (name, file), text, found in zip(files.items(), texts, other_tools.ask(edited=texts)["edited"], strict=True):
            with self.subTest(name):
                drawn = set(re.findall(r'<bpmndi:BPMN(?:Shape|Edge|Plane) [^>]*bpmnElement="([^"]+)"', text))
                self.assertEqual(found["warnings"], [])
                self.assertEqual(set(found["drawn"]), drawn)
                saved = self.folder / f"{name}-saved.bpmn"
                saved.write_text(found["saved"])
                self.assertNotEqual(found["saved"], text)
                records = []
                for number, one in enumerate((file, saved)):
                    folder, report = self.take_in(one, f"{name}-{number}")
                    found_there = {data["entity"]["entity_id"]: (data["id"], contents(data)) for data in front(folder)}
                    del found_there["SOURCE"]
                    for _, content in found_there.values():
                        content.pop("evidenced-by", None)
                    records.append((found_there, report))
                self.assertGreater(len(records[0][0]), 5)
                self.assertEqual(*records)

    def test_a_process_that_nobody_has_seen_returns_too(self):
        for seed in range(int(os.environ.get("INVENTED", "150"))):
            with self.subTest(seed):
                records = sketched(self.folder / f"seed-{seed}", invented(random.Random(seed)))
                self.assert_unchanged(records, None, f"back-{seed}")

    def test_the_import_lists_every_problem_that_the_check_finds(self):
        _, invoice, report = self.out_and_back(ROOT / "examples/supplier-invoice", "PAY", "invoice")
        self.assertEqual(report["still_missing"], [
            {"what": "outcome Agree tests Match result, which no earlier step of the process gives", "elements": ["PAY-D1"]},
            {"what": "outcome Differ tests Match result, which no earlier step of the process gives", "elements": ["PAY-D1"]},
            {"what": "has no process-owned-by link", "elements": ["PAY"]}])
        self.assertEqual(report["still_missing"], self.problems(invoice))

    def test_what_is_missing_after_the_way_back_follows_from_a_loss_that_is_listed(self):
        for name, (path, process) in PROCESSES.items():
            with self.subTest(name):
                already = self.problems(ROOT / path)
                # The roles of that account are in the folder of the first one
                self.assertEqual(bool(already), name == "second-account")
                losses, folder, report = self.out_and_back(ROOT / path, process, name)
                before = {one["entity"]["entity_id"]: one for one in front(ROOT / path)}
                self.assertEqual(report["still_missing"], self.problems(folder))
                new = [one for one in report["still_missing"] if one not in already]
                self.assertEqual(unexplained(new, losses, before), [])

    def test_a_fault_of_the_import_is_not_taken_for_something_that_is_missing(self):
        records = ROOT / "examples/supplier-invoice"
        losses, folder, report = self.out_and_back(records, "PAY", "good")
        before = {one["entity"]["entity_id"]: one for one in front(records)}
        step = next(one for one in front(folder) if one["entity"]["entity_id"] == "PAY-A3")
        faults = {
            "another version": lambda text: text.replace('version: "0.3.0"', 'version: "0.2.0"'),
            "a link to nowhere": lambda text: text.replace(step["id"], "00000000-0000-8000-8000-000000000000") if f'id: "{step["id"]}"' not in text else text,
            "a flow that is gone": lambda text: text.replace('type: "followed-by"', 'type: "has-element"') if 'entity_id: "PAY-A2"' in text else text,
            "a type that is unknown": lambda text: text.replace('entity_type: "process-event"', 'entity_type: "process-evnt"'),
            "a performer that is gone": lambda text: text.replace('type: "activity-performed-by"', 'type: "governed-by-rule"'),
        }
        for name, damage in faults.items():
            with self.subTest(name):
                damaged = self.folder / name.replace(" ", "-")
                damaged.mkdir()
                for file in folder.iterdir():
                    (damaged / file.name).write_text(damage(file.read_text()))
                found = self.problems(damaged)
                self.assertNotEqual(found, report["still_missing"], "the damage changed nothing")
                self.assertNotEqual(unexplained(found, losses, before), [])


if __name__ == "__main__":
    unittest.main()
