#!/usr/bin/env python3
"""Make several thousand invented process records, and hold the tools to the answers that are known for them.

  python3 scripts/scale_records.py make FOLDER [--processes NUMBER] [--seed NUMBER]
  python3 scripts/scale_records.py check FOLDER [--index]

`make` writes the records to FOLDER/records, a bundle of its own, and to FOLDER/expected.json the numbers of records and
links and the answers to some questions. The answers come from the plan of the processes, not from the records. The same
seed gives the same bytes.

`check` asks `business-process` each question and makes the graph. With --index it also makes the index of
`mif-retrieval` and counts the records and links in it. It prints one line for each run, with the time and the most memory
that it took. These vary by computer, so nothing depends on them. Exit status: 0 all is as expected, 1 something is not,
2 wrong use or a tool could not run.
"""
import argparse
import itertools
import json
import os
import random
import sqlite3
import subprocess
import sys
import tempfile
import time
import uuid
from dataclasses import dataclass, field
from pathlib import Path

import check_process_records as check
import yaml

SPACE = uuid.UUID("6f1c7a0e-3d0b-5c53-9a55-0f2f7f0f4a11")
AT = "2026-12-30T00:00:00Z"
WORDS = {
    "quality": [
        "amber", "brisk", "cedar", "dusty", "early", "fallow", "gentle", "hollow", "inland", "jade", "keen", "lunar",
        "maple", "narrow", "olive", "plain", "quiet", "rustic", "sandy", "tidal", "upland", "velvet", "windy",
        "young", "zinc",
    ],
    "thing": [
        "anchor", "basket", "candle", "drum", "easel", "ferry", "garden", "harness", "inkwell", "jacket", "kettle",
        "ladder", "mirror", "needle", "orchard", "pillow", "quilt", "ribbon", "saddle", "tile", "urn", "violin",
        "wagon", "yarn", "zither",
    ],
    "work": [
        "assay", "blend", "calibrate", "decant", "engrave", "file", "glaze", "heat", "inspect", "join", "knead",
        "label", "measure", "notch", "order", "polish",
    ],
    "person": [
        "archivist", "baker", "cooper", "dyer", "engraver", "farrier", "glazier", "hatter", "joiner", "keeper",
        "lacemaker", "miller", "potter", "ropemaker", "sawyer", "tanner", "upholsterer", "weaver",
    ],
}
BASES = {"process-rule": ("semantic", "_semantic/process-rules"), "evidence-item": ("episodic", "_episodic/evidence"),
         "role": ("semantic", "semantic/business-architecture/organization"), "technology": ("semantic", "_semantic/entities")}


@dataclass
class Plan:
    """One process: what is done to which thing, by whom, and which process does its second activity."""
    key: str
    thing: str
    works: list
    roles: list
    decider: str
    system: str
    sources: int
    child: "Plan | None" = None
    is_inside: bool = False
    steps: list = field(default_factory=list)

    def last(self):
        """The activity after the decision. It handles the exception too."""
        return self.steps[-1]

    def ways(self):
        """Each way through the process: the steps, and whether it ends well."""
        first, *middle, last = self.steps
        start, choice, good, bad = (f"{self.key}-{name}" for name in ("E1", "D1", "E2", "E3"))
        inner = [steps for steps, _ in self.child.ways()] if self.child else [[]]
        for inside in inner:
            before = [start, first, middle[0], *inside, *middle[1:], choice]
            yield [*before, last, good], True
            yield [*before, bad], False
        yield [start, first, last, good], True

    def all(self):
        """This process, and those inside it."""
        return [self, *(self.child.all() if self.child else [])]


def plans(processes, seed):
    """The processes and the roles, by chance from the seed."""
    chance = random.Random(seed)
    things = [f"{one} {two}" for one in WORDS["quality"] for two in WORDS["thing"]]
    if not 2 <= processes <= len(things):
        raise ValueError(f"give from 2 to {len(things)} processes")
    roles = [f"{one} {two}" for one in WORDS["quality"][:3] for two in WORDS["person"]]
    made = []
    for number, thing in enumerate(chance.sample(things, processes)):
        works = chance.sample(WORDS["work"], chance.randint(3, 6))
        key = f"P{number:03}"
        made.append(Plan(key, thing, works, [chance.choice(roles) for _ in works], chance.choice(roles),
                         f"System {chance.randint(1, 12)}", chance.randint(1, 3), steps=[f"{key}-A{n}" for n in range(1, len(works) + 1)]))
    depth = 0
    for outer, inner in itertools.pairwise(made):
        # At most three levels
        depth = depth + 1 if depth < 2 and chance.random() < 0.4 else 0
        if depth:
            outer.child, inner.is_inside = inner, True
    return made, roles


def urn(name):
    return f"urn:mif:{uuid.uuid5(SPACE, name)}"


def record(folder, name, title, summary, kind, attributes, links=()):
    """Writes one record, and returns how many links it has."""
    base, namespace = BASES.get(kind, ("procedural", "_procedural/processes"))
    front = {"id": urn(name).removeprefix("urn:mif:"), "type": base, "created": AT, "modified": AT, "title": title, "summary": summary,
             "namespace": namespace, "ontology": {"@type": "OntologyReference", "id": "business-process", "version": "0.3.0"},
             "entity": {"name": title, "entity_type": kind, "entity_id": name, **attributes},
             "relationships": [{"type": link, "target": urn(to)} for link, to in links],
             "temporal": {"validFrom": AT, "recordedAt": AT},
             "provenance": {"sourceType": "agent_inferred", "sourceRef": "invented-example", "agent": "scale-records"}}
    if not links:
        del front["relationships"]
    text = yaml.safe_dump(front, sort_keys=False, allow_unicode=True, width=1000)
    lines = "".join(f"- {link} [{to}]({urn(to)})\n" for link, to in links)
    more = f"\n## Relationships\n\n{lines}" if lines else ""
    (folder / f"{name.lower()}.md").write_text(f"---\n{text}---\n\n# {title}\n\n{summary}\n\nThis record is invented.\n{more}")
    return len(links)


def write(folder, made, roles):
    """Writes all records, and returns the numbers of records and links."""
    counts = []

    def add(*words):
        counts.append(record(folder, *words))

    for role in roles:
        add(role_id(role), role.capitalize(), f"The {role} works in the workshop.", "role", {})
    for system in sorted({plan.system for plan in made}):
        add(system_id(system), system, f"{system} is an application.", "technology", {})
    for plan in made:
        key, thing = plan.key, plan.thing
        sources = [f"{key}-V{n}" for n in range(1, plan.sources + 1)]
        proof = [("evidenced-by", source) for source in sources]
        said = {"status": "confirmed", "evidence_level": "quote-verified"}
        parts = [f"{key}-E1", *plan.steps, f"{key}-D1", f"{key}-E2", f"{key}-E3", f"{key}-X1"]
        add(key, f"Make the {thing}", f"How the workshop makes the {thing}.", "process-definition",
            {"process_key": key.lower(), "model_state": "as-described", "flow_style": "ordered", **said},
            [*(("has-element", part) for part in parts), ("process-owned-by", role_id(plan.decider)), *proof])
        add(f"{key}-E1", f"The {thing} is ordered", f"A customer orders the {thing}.", "process-event",
            {"event_position": "start", **said}, [("followed-by", plan.steps[0]), *proof])
        after = [*plan.steps[1:-1], f"{key}-D1", f"{key}-E2"]
        # The decision stands before the last activity
        for step, work, role, to in zip(plan.steps, plan.works, plan.roles, after, strict=True):
            inside = [("decomposed-as", plan.child.key)] if plan.child and step == plan.steps[1] else []
            add(step, f"{work.capitalize()} the {thing}", f"The {role} has to {work} the {thing}.", "process-activity",
                {"activity_type": "subprocess" if inside else "user", **said},
                [("followed-by", to), ("activity-performed-by", role_id(role)), ("supported-by-system", system_id(plan.system)), *inside, *proof])
        outcomes = [{"label": "Good", "condition": f"The {thing} has no fault", "target_id": plan.last()},
                    {"label": "Bad", "condition": f"The {thing} has a fault", "target_id": f"{key}-E3"}]
        add(f"{key}-D1", f"Quality of the {thing}", f"Somebody decides whether the {thing} can be sold.", "decision-point",
            {"gateway_kind": "exclusive", "direction": "split", "question": f"Is the {thing} good?", "outcomes": outcomes, **said},
            [("followed-by", plan.last()), ("followed-by", f"{key}-E3"), ("decided-by", role_id(plan.decider)), *proof])
        for end, words in (("E2", "sold"), ("E3", "thrown away")):
            add(f"{key}-{end}", f"The {thing} is {words}", f"The {thing} is {words}, and the work ends.", "process-event",
                {"event_position": "end", **said}, proof)
        add(f"{key}-X1", f"The {thing} is made already", f"Another workshop made the {thing}.", "process-exception",
            {"exception_kind": "exception", "detected_when": f"The {thing} arrives finished", "handling": "The work in between is left out", **said},
            [("exception-of", plan.steps[0]), ("handled-by-activity", plan.last()), *proof])
        add(f"{key}-R1", f"Care for the {thing}", f"A rule for the {thing}.", "process-rule",
            {"statements": [f"The workshop shall keep the {thing} dry."], "constraint_type": "organizational", "hardness": "firm",
             "modalities": ["obligation"], **said, "status": "active"}, [("governs-work", plan.last()), *proof])
        for number, source in enumerate(sources, 1):
            add(source, f"Workshop book, page {number} on the {thing}", f"The workshop book on the {thing}.", "evidence-item",
                {"source_kind": "document", "source_ref": f"urn:example:{key.lower()}:{number}", "locator": f"Page {number}",
                 "exact_quote": f"Keep the {thing} dry.", "captured_on": "2026-12-30", "extraction_method": "person"})
    return len(counts), sum(counts)


def role_id(role):
    return "ROLE-" + role.upper().replace(" ", "-")


def system_id(system):
    return system.upper().replace(" ", "-")


def questions(made, roles, seed):
    """Questions about some processes, each with the parts of the answer that are held to the plan."""
    chance = random.Random(seed + 1)
    outer = [plan for plan in made if not plan.is_inside]
    deep = max(outer, key=lambda plan: (len(plan.all()), plan.key))
    asked = []
    for plan in [deep, *chance.sample(outer, min(3, len(outer)))]:
        key = plan.key
        good = [steps for steps, is_good in plan.ways() if is_good]
        asked += [
            (["next", "--element", f"{key}-D1"], [[plan.last(), "Good", f"The {plan.thing} has no fault"], [f"{key}-E3", "Bad", f"The {plan.thing} has a fault"]]),
            (["paths", "--from", f"{key}-E1", "--to", f"{key}-E2", "--limit", "1000"], sorted(good, key=lambda steps: (len(steps), steps))),
            (["nested", "--process", key], [[one.steps[1], one.child.key] for one in plan.all() if one.child]),
            (["steps", "--process", key, "--by", role_id(plan.roles[0])], sorted(does(plan.all(), plan.roles[0]))),
            (["evidence", "--element", plan.last()], [f"{key}-V{n}" for n in range(1, plan.sources + 1)]),
            (["affects", "--element", f"{key}-R1"], [plan.last()]),
        ]
    for role in chance.sample(roles, 3):
        owned = [plan.key for plan in made if plan.decider == role]
        asked.append((["affects", "--element", role_id(role)], sorted(does(made, role) + owned)))
    return [{"ask": ask, "answer": answer} for ask, answer in asked]


def does(made, role):
    """The steps that a role does or decides."""
    steps = [step for plan in made for step, by in zip(plan.steps, plan.roles, strict=True) if by == role]
    return steps + [f"{plan.key}-D1" for plan in made if plan.decider == role]


def held(ask, answer):
    """The parts of an answer that are held to the plan."""
    kind = ask[0]
    if kind == "next":
        return [[way["to"], way["outcome"], way["condition"]] for way in answer]
    if kind == "paths":
        lengths = [len(way["steps"]) for way in answer]
        steps = [way["steps"] for way in answer]
        # The shortest first. Which of two equal ones is first is not in the plan
        return sorted(steps, key=lambda steps: (len(steps), steps)) if lengths == sorted(lengths) else steps
    if kind == "nested":
        return [[row["activity"], row["subprocess"]] for row in answer]
    if kind == "steps":
        return sorted(row["element"] for row in answer)
    if kind == "affects":
        return sorted(row["element"] for row in answer if row["distance"] == 1)
    return answer[0]["evidence"]


def make(folder, processes, seed):
    made, roles = plans(processes, seed)
    records = folder / "records"
    records.mkdir(parents=True)
    (records / ".mif").mkdir()
    (records / ".mif" / "config.yaml").write_text("linked_bundles: []\n")
    count, links = write(records, made, roles)
    expected = {"seed": seed, "processes": processes, "records": count, "links": links, "questions": questions(made, roles, seed)}
    (folder / "expected.json").write_text(json.dumps(expected, indent=1) + "\n")
    return expected


def run(name, *words):
    """Runs a program, and prints how long it took and the most memory that it held."""
    began = time.monotonic()
    with tempfile.TemporaryFile("w+") as output, tempfile.TemporaryFile("w+") as errors:
        with subprocess.Popen([str(word) for word in words], stdout=output, stderr=errors, cwd=check.ROOT) as process:
            _, status, used = os.wait4(process.pid, 0)
            process.returncode = os.waitstatus_to_exitcode(status)
        # macOS counts bytes, and Linux kilobytes
        memory = used.ru_maxrss / (1_000_000 if sys.platform == "darwin" else 1_000)
        print(f"{name}: {time.monotonic() - began:.1f} s, {memory:.0f} MB", flush=True)
        output.seek(0)
        errors.seek(0)
        return process.returncode, output.read(), errors.read()


def fast():
    """Builds the optimized business-process command, which users have, and returns its path."""
    built = subprocess.run(["cargo", "build", "--quiet", "--locked", "--release", "--message-format", "json-render-diagnostics"],
                           cwd=check.ROOT, check=True, stdout=subprocess.PIPE, text=True).stdout
    made = [json.loads(line).get("executable") for line in built.splitlines() if line.startswith("{")]
    return next(path for path in made if path)


def hold(folder, program, with_index=False):
    """What is not as expected."""
    expected = json.loads((folder / "expected.json").read_text())
    records, wrong = folder / "records", []
    counts = [expected["records"], expected["links"]]
    for one in expected["questions"]:
        name = " ".join(one["ask"])
        status, output, errors = run(name, program, "ask", one["ask"][0], records, *one["ask"][1:])
        if status not in (0, 1):
            wrong.append(f"{name}: {errors.strip()}")
            continue
        told = json.loads(output)
        found = held(one["ask"], told["answer"])
        if found != one["answer"] or told["problems"]:
            wrong.append(f"{name}: expected {one['answer']}, found {found}, with {len(told['problems'])} problems")
    status, output, errors = run("graph", program, "graph", records)
    found = [int(part.split()[0]) for part in errors.splitlines()[-1].split(", ")[:2]] if status == 0 else errors[-500:]
    if found != counts:
        wrong.append(f"graph: expected {counts} records and links, found {found}")
    if with_index:
        file = folder / "index.db"
        status, _, errors = run("index", "mif-retrieval", "index", records, "--index", file, "--log-level", "off")
        found = in_index(file) if status == 0 else errors[-500:]
        if found != counts:
            wrong.append(f"index: expected {counts} records and links, found {found}")
    return wrong


def in_index(file):
    """The numbers of records and links in an index of mif-retrieval."""
    with sqlite3.connect(f"file:{file}?mode=ro", uri=True) as index:
        one = index.execute("SELECT (SELECT count(*) FROM doc_meta), (SELECT count(*) FROM edges WHERE origin = 'relationship' AND NOT derived)")
        return list(one.fetchone())


def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    commands = parser.add_subparsers(dest="command", required=True)
    making = commands.add_parser("make")
    making.add_argument("folder", type=Path)
    making.add_argument("--processes", type=int, default=300)
    making.add_argument("--seed", type=int, default=2026)
    checking = commands.add_parser("check")
    checking.add_argument("folder", type=Path)
    checking.add_argument("--index", action="store_true")
    options = parser.parse_args()
    try:
        if options.command == "make":
            made = make(options.folder, options.processes, options.seed)
            print(f"{made['records']} records, {made['links']} links, {len(made['questions'])} questions")
            return 0
        wrong = hold(options.folder, fast(), options.index)
    except (OSError, ValueError, subprocess.CalledProcessError) as error:
        print(f"Error: {error}", file=sys.stderr)
        return 2
    for line in wrong:
        print(f"Wrong: {line}")
    print(f"{len(wrong)} answers or numbers are not as expected")
    return 1 if wrong else 0


if __name__ == "__main__":
    sys.exit(main())
