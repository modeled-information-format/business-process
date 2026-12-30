"""Hold the DMN files to the official schema, and run every row of their tables in an independent engine.

  python3 -m unittest tests.test_export_dmn
"""
import datetime
import json
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

from lxml import etree

ROOT = Path(__file__).resolve().parent.parent
sys.path[:0] = [str(ROOT / "scripts"), str(ROOT / "tests")]
import check_process_records as check
import official_schemas as official
import other_tools
from test_export_bpmn import PROCESSES, front, sketched

NAMES = {"dmn": "https://www.omg.org/spec/DMN/20240513/MODEL/", "dmndi": "https://www.omg.org/spec/DMN/20230324/DMNDI/",
         "dc": "http://www.omg.org/spec/DMN/20180521/DC/"}


def meets(test, value):
    """What the ontology says about a test, without FEEL."""
    given = test["value"]
    if value is None:
        return False
    match test["operator"]:
        case "equal":
            return value == given
        case "not-equal":
            return value != given
        case "less":
            return value < given
        case "greater":
            return value > given
        case "between":
            return given[0] <= value <= given[1]
        case "one-of":
            return value in given


def is_date(value):
    return isinstance(value, str) and len(value) == 10 and value[4] == value[7] == "-"


def around(limit):
    """The limit of a test, and values just below and just above it."""
    if isinstance(limit, bool):
        return [limit, not limit]
    if isinstance(limit, (int, float)):
        return [limit - 0.001, limit, limit + 0.001]
    if is_date(limit):
        day = datetime.date.fromisoformat(limit)
        return [str(day + datetime.timedelta(step)) for step in (-1, 0, 1)]
    return [limit, limit + "x"]


def asked(value):
    return {"date": value} if is_date(value) else value


class ExportDmn(unittest.TestCase):
    maxDiff = None

    @classmethod
    def setUpClass(cls):
        tmp = tempfile.TemporaryDirectory()
        cls.addClassCleanup(tmp.cleanup)
        folder = Path(tmp.name)
        odd = json.loads((ROOT / "fixtures/dmn/odd-decisions.json").read_text())["records"]
        folders = {name: ROOT / path for name, (path, _) in PROCESSES.items()}
        folders["odd-decisions"] = sketched(folder / "odd", odd)
        cls.made = {}
        for name, records in folders.items():
            file = folder / f"{name}.dmn"
            done = subprocess.run([check.command(), "export-dmn", str(records), "--out", str(file)],
                                  capture_output=True, text=True, check=False)
            if done.returncode:
                raise RuntimeError(done.stderr)
            decisions = {one["entity"]["entity_id"]: one["entity"] for one in front(records)
                         if one["entity"]["entity_type"] == "decision-point"}
            cls.made[name] = (file, json.loads(done.stdout), decisions)

    def test_the_files_are_those_that_were_written_by_hand(self):
        for name in ("supplier-invoice", "odd-decisions"):
            with self.subTest(name):
                file, report, _ = self.made[name]
                self.assertEqual(file.read_text(), (ROOT / f"fixtures/dmn/{name}.dmn").read_text())
                self.assertEqual(report, json.loads((ROOT / f"fixtures/dmn/{name}.losses.json").read_text()))

    def test_each_file_passes_the_official_schema(self):
        for name, (file, _, _) in self.made.items():
            with self.subTest(name):
                self.assertEqual(official.problems(file), [])

    def test_each_decision_is_there_or_reported(self):
        for name, (file, report, decisions) in self.made.items():
            with self.subTest(name):
                shown = {one.get("id") for one in etree.parse(str(file)).iterfind("dmn:decision", NAMES)}
                lost = {one for entry in report["lost"] if entry["what"] == "Records of the type decision-point"
                        for one in entry["elements"]}
                self.assertEqual(shown, set(decisions) - lost)

    def test_each_row_gives_its_outcome_at_and_around_its_limits(self):
        questions, wanted = [], []
        for file, _, decisions in self.made.values():
            for decision in etree.parse(str(file)).iterfind("dmn:decision", NAMES):
                tests = {one["label"]: one["test"] for one in decisions[decision.get("id")]["outcomes"] if "test" in one}
                inputs = decision.findall(".//dmn:inputExpression/dmn:text", NAMES)
                for row in decision.iterfind(".//dmn:rule", NAMES):
                    label = json.loads(row.findtext("dmn:outputEntry/dmn:text", None, NAMES))
                    if label is None:
                        continue
                    cells = [one.text for one in row.iterfind("dmn:inputEntry/dmn:text", NAMES)]
                    (place, cell), = [(place, cell) for place, cell in enumerate(cells) if cell != "-"]
                    limits = tests[label]["value"]
                    for limit in limits if isinstance(limits, list) else [limits]:
                        for value in [*around(limit), None]:
                            questions.append([inputs[place].text, cell, asked(value)])
                            wanted.append(meets(tests[label], value))
        self.assertGreater(len(questions), 20)
        found = other_tools.ask(feel=questions)["feel"]
        self.assertEqual(list(zip(questions, found, strict=True)), list(zip(questions, wanted, strict=True)))

    def test_a_table_gives_its_default_only_if_that_is_right(self):
        file, _, decisions = self.made["odd-decisions"]
        given = {}
        for decision in etree.parse(str(file)).iterfind("dmn:decision[dmn:decisionTable]", NAMES):
            rows = [json.loads(one.text) for one in decision.iterfind(".//dmn:outputEntry/dmn:text", NAMES)]
            cells = [one.text for one in decision.iterfind(".//dmn:rule[last()]/dmn:inputEntry/dmn:text", NAMES)]
            default = decision.findtext(".//dmn:defaultOutputEntry/dmn:text", None, NAMES)
            self.assertEqual((None in rows, cells == ["null"]), (default is not None,) * 2, "a missing value would give the default")
            if default:
                given[decision.get("id")] = json.loads(default)
        self.assertEqual(given, {"D1": "Else"}, "D7 and D8 have an outcome without a row, D9 two inputs, and E1 needs a person")
        self.assertTrue({"D7", "D8", "D9", "E1"} <= decisions.keys())
        self.assertEqual(other_tools.ask(feel=[["Age", "null", None], ["Age", "null", 0]])["feel"], [True, False])

    def test_nothing_in_a_diagram_hides_anything_else(self):
        for name, (file, _, _) in self.made.items():
            with self.subTest(name):
                tree = etree.parse(str(file))
                areas = [tuple(float(one.get(key)) for key in ("x", "y", "width", "height"))
                         for one in tree.iterfind(".//dmndi:DMNShape/dc:Bounds", NAMES)]
                over = [(one, other) for place, one in enumerate(areas) for other in areas[:place]
                        if one[0] < other[0] + other[2] and other[0] < one[0] + one[2]
                        and one[1] < other[1] + other[3] and other[1] < one[1] + one[3]]
                self.assertEqual(over, [])


if __name__ == "__main__":
    unittest.main()
