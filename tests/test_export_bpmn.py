"""Hold every BPMN file that we write to the official schema, to its records, and to the rules of its drawing.

  python3 -m unittest tests.test_export_bpmn
"""
import itertools
import json
import os
import random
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

NAMES = {"bpmn": "http://www.omg.org/spec/BPMN/20100524/MODEL", "di": "http://www.omg.org/spec/DD/20100524/DI",
         "bpmndi": "http://www.omg.org/spec/BPMN/20100524/DI", "dc": "http://www.omg.org/spec/DD/20100524/DC"}
RECORD = "{urn:mif:business-process}record"
# Folder and process. The two releases are here for their size
PROCESSES = {
    "supplier-invoice": ("examples/supplier-invoice", "PAY"),
    "second-account": ("fixtures/comparison/second-account", None),
    "tidepool": ("fixtures/tidepool-release/records", None),
    "mif-rs": ("processes/mif-release/mif-rs", None),
    "organization": ("processes/mif-release/organization", None),
}
STEPS = ("process-activity", "decision-point", "process-event")


def front(folder):
    """The front matter of each record that has an entity."""
    return [one["data"] for one in check.read_folder(folder)["records"] if one["data"].get("entity")]


def sketched(folder, records):
    """Writes the records that a fixture sketches: each by its type, its fields, and its links by entity_id."""
    folder.mkdir()
    for name, record in records.items():
        entity, links = {"entity_id": name, "name": name}, []
        for key, value in record.items():
            if key == "type":
                entity["entity_type"] = value
            elif "-" in key:
                links += [{"type": key, "target": f"urn:mif:{to}"} for to in value]
            else:
                entity[key] = value
        front = {"id": name, "entity": entity, "relationships": links}
        (folder / f"{name}.md").write_text(f"---\n{json.dumps(front)}\n---\n")
    return folder


def box(element):
    x, y, width, height = (float(element.get(key)) for key in ("x", "y", "width", "height"))
    return x, y, x + width, y + height


def is_over(one, other):
    return one[0] < other[2] and other[0] < one[2] and one[1] < other[3] and other[1] < one[3]


def is_inside(inner, outer):
    return outer[0] <= inner[0] and outer[1] <= inner[1] and inner[2] <= outer[2] and inner[3] <= outer[3]


class Drawing:
    """The areas and lines of a drawing, by the element that they show."""

    def __init__(self, tree):
        self.tree = tree
        shapes = self.all("//bpmndi:BPMNShape")
        self.areas = {shape.get("bpmnElement"): box(shape.find("dc:Bounds", NAMES)) for shape in shapes}
        labels = self.all("//bpmndi:BPMNLabel")
        self.labels = {label.getparent().get("bpmnElement"): box(label.find("dc:Bounds", NAMES)) for label in labels}
        self.lines = {edge.get("bpmnElement"): [(float(point.get("x")), float(point.get("y")))
                                               for point in edge.findall("di:waypoint", NAMES)]
                      for edge in self.all("//bpmndi:BPMNEdge")}
        self.hosts = {one.get("id"): one.get("attachedToRef") for one in self.all("//bpmn:boundaryEvent")}
        flows = self.all("//bpmn:sequenceFlow")
        self.flows = {flow.get("id"): (flow.get("sourceRef"), flow.get("targetRef")) for flow in flows}
        frames = {one.get("id") for one in self.all("//bpmn:participant | //bpmn:lane")}
        self.nodes = {name: area for name, area in self.areas.items() if name not in frames}
        self.frames = {name: area for name, area in self.areas.items() if name in frames}

    def all(self, path):
        return self.tree.xpath(path, namespaces=NAMES)

    def problems(self):
        """What a reader could take in the wrong way."""
        for one, other in itertools.combinations(self.nodes, 2):
            is_border = self.hosts.get(one) == other or self.hosts.get(other) == one
            if is_over(self.nodes[one], self.nodes[other]) and not is_border:
                yield f"{one} is over {other}"
        for (one, first), (other, second) in itertools.combinations(self.labels.items(), 2):
            if is_over(first, second):
                yield f"the label of {one} is over that of {other}"
        for (of, label), (name, node) in itertools.product(self.labels.items(), self.nodes.items()):
            if is_over(label, node):
                yield f"the label of {of} is over {name}"
        for flow, points in self.lines.items():
            yield from self.line_problems(flow, points)
        for one, other in itertools.combinations(self.lines, 2):
            if set(self.flows[one]).isdisjoint(self.flows[other]) and self.is_shared(one, other):
                yield f"{one} runs on the line of {other}"
        pool = next(iter(self.frames.values()))
        for name, area in [*self.areas.items(), *self.labels.items()]:
            if not is_inside(area, pool):
                yield f"{name} is not in the pool"

    def is_shared(self, one, other):
        """Whether two flows have a part of a line in common, and not only cross."""
        for first, second in itertools.product(*(itertools.pairwise(self.lines[flow]) for flow in (one, other))):
            for along, across in ((0, 1), (1, 0)):
                level = {point[across] for point in (*first, *second)}
                start = max(min(point[along] for point in part) for part in (first, second))
                end = min(max(point[along] for point in part) for part in (first, second))
                if len(level) == 1 and start < end:
                    return True
        return False

    def line_problems(self, flow, points):
        source, target = self.flows[flow]
        for end, node in ((points[0], source), (points[-1], target)):
            if not is_inside((*end, *end), self.nodes[node]):
                yield f"{flow} does not touch {node}"
        for (x, y), (to_x, to_y) in itertools.pairwise(points):
            if x != to_x and y != to_y:
                yield f"{flow} has a slanted part"
            part = (min(x, to_x), min(y, to_y), max(x, to_x), max(y, to_y))
            for name, area in self.nodes.items():
                if is_over(part, area) and self.hosts.get(source) != name:
                    yield f"{flow} goes through {name}"
            for name, area in self.labels.items():
                if is_over(part, area):
                    yield f"{flow} goes through the label of {name}"


def invented(chance):
    """A process that nobody would draw by hand: loops, long names, exceptions, and steps that nothing leads to."""
    words = ["check", "the", "invoice", "responsibilities", "of", "a", "supplier", "again", "and", "Donaudampfschifffahrt"]
    steps = [f"S{number}" for number in range(chance.randint(1, 14))]
    roles = [f"R{number}" for number in range(chance.randint(0, 4))]
    records = {role: {"type": "role", "name": " ".join(chance.choices(words, k=chance.randint(1, 12)))} for role in roles}
    for step in steps:
        name = " ".join(chance.choices(words, k=chance.randint(1, 9)))
        kind = chance.choice(STEPS)
        to = chance.sample(steps, min(len(steps), chance.choice([0, 1, 1, 1, 2, 3])))
        records[step] = {"type": kind, "name": name, "followed-by": to}
        if kind == "process-activity":
            records[step] |= {"activity_type": "manual", "activity-performed-by": chance.sample(roles, min(len(roles), chance.choice([1, 1, 2, 3])))}
            if chance.random() < 0.4:
                records[step]["work_outputs"] = [{"label": " ".join(chance.choices(words, k=3)), "allowed_values": chance.choices(words, k=2)}]
        elif kind == "decision-point":
            outcomes = [{"label": " ".join(chance.choices(words, k=chance.randint(1, 5))), "target_id": one} for one in to]
            records[step] |= {"gateway_kind": chance.choice(["exclusive", "parallel", "inclusive", "event-based"]),
                              "direction": "split", "outcomes": outcomes}
        else:
            records[step] |= {"event_position": chance.choice(["start", "intermediate", "end"]),
                              "event_kind": chance.choice(["none", "message", "timer", "condition"])}
    for number in range(chance.randint(0, 4)):
        host = chance.choice(steps)
        records[f"X{number}"] = {"type": "process-exception", "name": " ".join(chance.choices(words, k=chance.randint(1, 6))),
                                 "exception-of": [host], "handled-by-activity": [chance.choice([host, *chance.choices(steps, k=2)])]}
    return {"P": {"type": "process-definition", "has-element": steps}, **records}


def broken_rules(tree, report):
    """The rules of BPMN about gateways that its schema does not hold."""
    def ends(node, name):
        return len(node.findall(f"bpmn:{name}", NAMES))

    nodes = {one.get("id"): one for one in tree.xpath("//bpmn:process/*[@id]", namespaces=NAMES)}
    told = {one for entry in report["shown_otherwise"] if "a tool can refuse" in entry["what"] for one in entry["elements"]}
    for name, node in nodes.items():
        direction = node.get("gatewayDirection")
        many = (ends(node, "incoming") > 1, ends(node, "outgoing") > 1)
        right = {(False, False): "Unspecified", (True, False): "Converging", (False, True): "Diverging", (True, True): "Mixed"}
        if direction and direction != right[many]:
            yield f"{name} is {direction}"
        if etree.QName(node).localname == "eventBasedGateway":
            targets = [nodes[flow.get("targetRef")] for flow in nodes.values() if flow.get("sourceRef") == name]
            is_right = all(etree.QName(one).localname == "intermediateCatchEvent" and ends(one, "incoming") == 1 for one in targets)
            if is_right == (name in told):
                yield f"{name} is {'wrongly' if is_right else 'not'} reported"


class Export(unittest.TestCase):
    maxDiff = None

    @classmethod
    def setUpClass(cls):
        tmp = tempfile.TemporaryDirectory()
        cls.addClassCleanup(tmp.cleanup)
        folder = Path(tmp.name)
        odd = json.loads((ROOT / "fixtures/bpmn/odd-cases.json").read_text())["records"]
        folders = {name: (ROOT / path, process) for name, (path, process) in PROCESSES.items()}
        folders["odd-cases"] = (sketched(folder / "odd", odd), "P")
        cls.command = check.command()
        cls.made = {}
        for name, (records, process) in folders.items():
            file = folder / f"{name}.bpmn"
            more = ["--process", process] if process else []
            done = subprocess.run([cls.command, "export-bpmn", str(records), "--out", str(file), *more],
                                  capture_output=True, text=True, check=False)
            if done.returncode:
                raise RuntimeError(done.stderr)
            cls.made[name] = (records, file, json.loads(done.stdout))

    def test_each_file_passes_the_official_schema(self):
        for name, (_, file, _) in self.made.items():
            with self.subTest(name):
                self.assertEqual(official.problems(file), [])
                self.assertEqual(list(broken_rules(etree.parse(str(file)), self.made[name][2])), [])

    def test_an_independent_reader_opens_each_file_and_finds_all_that_is_drawn(self):
        files = [file for _, file, _ in self.made.values()]
        for file, found in zip(files, other_tools.ask(bpmn=[file.read_text() for file in files])["bpmn"], strict=True):
            with self.subTest(file.name):
                drawing = Drawing(etree.parse(str(file)))
                self.assertEqual(found["warnings"], [])
                self.assertCountEqual(found["drawn"], [*drawing.areas, *drawing.lines])

    def test_the_conditions_of_the_flows_can_be_decided(self):
        tree = etree.parse(str(self.made["odd-cases"][1]))
        texts = [one.text for one in tree.iterfind(".//bpmn:conditionExpression", NAMES)]
        inputs = {"Sent on": {"date": "2025-12-31"}, "Fee": 2.5, "Word": "c\\d", "Paid": False}
        found = other_tools.ask(conditions=[[text, inputs] for text in texts])["conditions"]
        self.assertEqual(found, [True] * 4)

    def test_each_step_is_drawn_once_or_reported(self):
        for name, (folder, file, report) in self.made.items():
            with self.subTest(name):
                drawing = Drawing(etree.parse(str(file)))
                steps = {one["entity"]["entity_id"]: one["id"] for one in front(folder) if one["entity"]["entity_type"] in STEPS}
                self.assertGreater(len(steps), 5)
                shown = [one.get(RECORD).removeprefix("urn:mif:") for one in drawing.all("//bpmn:process/*[@id]")
                         if one.get(RECORD)]
                self.assertEqual(len(shown), len(set(shown)))
                lost = {one for entry in report["lost"] if entry["what"].startswith("Records of") for one in entry["elements"]}
                missing = {name for name, record in steps.items() if record.removeprefix("urn:mif:") not in shown}
                self.assertEqual(missing, lost & set(steps))
                self.assertEqual(set(drawing.nodes), {one.get("id") for one in drawing.all("//bpmn:process/*[@id]")
                                                      if one.get(RECORD)})
                self.assertEqual(set(drawing.lines), set(drawing.flows))

    def test_nothing_in_a_drawing_hides_or_crosses_a_step(self):
        for name, (_, file, _) in self.made.items():
            with self.subTest(name):
                self.assertEqual(list(Drawing(etree.parse(str(file))).problems()), [])

    def test_a_process_that_nobody_has_seen_is_drawn_rightly(self):
        with tempfile.TemporaryDirectory() as folder:
            for seed in range(int(os.environ.get("INVENTED", "150"))):
                with self.subTest(seed=seed):
                    records = sketched(Path(folder) / str(seed), invented(random.Random(seed)))
                    file = Path(folder) / f"{seed}.bpmn"
                    done = subprocess.run([self.command, "export-bpmn", str(records), "--out", str(file)],
                                          capture_output=True, text=True, check=False)
                    self.assertEqual(done.stderr, "")
                    self.assertEqual(official.problems(file), [])
                    tree = etree.parse(str(file))
                    self.assertEqual(list(broken_rules(tree, json.loads(done.stdout))), [])
                    self.assertEqual(list(Drawing(tree).problems()), [])

    def test_the_lines_of_two_exceptions_side_by_side_stay_apart(self):
        records = {"P": {"type": "process-definition", "has-element": ["A1", "A2", "A3"]}}
        for number in (1, 2, 3):
            after = [f"A{number + 1}"] if number < 3 else []
            records[f"A{number}"] = {"type": "process-activity", "activity_type": "manual", "followed-by": after}
        records["X"] = {"type": "process-exception", "exception-of": ["A2"], "handled-by-activity": ["A1"]}
        records["Z"] = {"type": "process-exception", "exception-of": ["A3"], "handled-by-activity": ["A3"]}
        with tempfile.TemporaryDirectory() as folder:
            file = Path(folder) / "file.bpmn"
            subprocess.run([self.command, "export-bpmn", str(sketched(Path(folder) / "records", records)), "--out", str(file)],
                           capture_output=True, check=True)
            self.assertEqual(list(Drawing(etree.parse(str(file))).problems()), [])

    def test_the_check_of_the_drawing_finds_what_it_is_for(self):
        tree = etree.parse(str(self.made["supplier-invoice"][1]))
        shapes = {one.get("bpmnElement"): one for one in tree.iterfind(".//bpmndi:BPMNShape", NAMES)}
        shapes["PAY-A2"].find("dc:Bounds", NAMES).set("x", "400")
        shapes["PAY-A2"].find("dc:Bounds", NAMES).set("y", "110")
        found = "\n".join(Drawing(tree).problems())
        first, *_, last = Drawing(tree).lines
        lines = {one.get("bpmnElement"): one for one in tree.iterfind(".//bpmndi:BPMNEdge", NAMES)}
        for point, copy in zip(lines[last].findall("di:waypoint", NAMES), lines[first].findall("di:waypoint", NAMES), strict=False):
            point.attrib.update(copy.attrib)
        found = "\n".join(Drawing(tree).problems())
        self.assertIn(f"{first} runs on the line of {last}", found)
        for text in ("PAY-A1 is over PAY-A2", "goes through PAY-A2", "does not touch PAY-A2"):
            self.assertIn(text, found)


if __name__ == "__main__":
    unittest.main()
