"""Run each row of docs/reference/two-checkers.md through both checkers.

A test fails if the two agree again, if one of them says something else, or if a row has no example here.
"""
import re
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

PAGE = ROOT / "docs" / "reference" / "two-checkers.md"
OTHER = "8b0c2a52-6f0e-4b7e-9d58-0c1f3e0a1b22"
EVIDENCE = {"type": "evidenced-by", "target": "urn:mif:8b0c2a52-6f0e-4b7e-9d58-0c1f3e0a1b24"}


class Folder:
    """A copy of the supplier invoice example in `docs`, and of the ontologies. Each folder is a bundle of its own."""
    def __init__(self, tmp):
        self.top, self.docs, self.onts = tmp, tmp / "docs", tmp / "ontologies"
        shutil.copytree(ROOT / "examples" / "supplier-invoice", self.docs)
        shutil.copytree(ROOT / ".mif" / "ontologies", self.onts)
        own = self.onts / "business-process.ontology.yaml"  # a link to the file in this repository
        text = own.read_text()
        own.unlink()
        own.write_text(text)
        self.write(".mif/config.yaml", "linked_bundles: []\n")

    def write(self, place, text):
        path = self.top / place
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(text)

    def id(self, name):
        return rust.front(self.docs / f"{name}.md")["id"]

    def edit(self, name, change):
        path = self.docs / f"{name}.md"
        data = rust.front(path)
        change(data)
        path.write_text(f"---\n{yaml.safe_dump(data, sort_keys=False)}---\n")

    def kind(self, name, change):
        """Changes the definition of an entity type."""
        self.ontology(lambda data: change(next(t for t in data["entity_types"] if t["name"] == name)))

    def ontology(self, change):
        path = self.onts / "business-process.ontology.yaml"
        data = yaml.safe_load(path.read_text())
        change(data)
        path.write_text(yaml.safe_dump(data, sort_keys=False))

    def link(self, name, kind, target):
        self.edit(name, lambda d: d["relationships"].append({"type": kind, "target": target}))

    def copy(self, name, place, **changes):
        """Another record like one of the example, with an id and an entity_id of its own unless `changes` gives them."""
        data = rust.front(self.docs / f"{name}.md")
        data["id"] = changes.pop("id", OTHER)
        data["entity"]["entity_id"] = changes.pop("entity_id", "OTHER")
        self.write(place, f"---\n{yaml.safe_dump(data, sort_keys=False)}---\n")

    def answers(self):
        """The exit status and the problems of the Rust command, and of the Python checker, without the path of the folder."""
        for program in ([check.command(), "check"], [sys.executable, str(ROOT / "scripts" / "check_process_records.py")]):
            done = subprocess.run([*program, "--ontologies", str(self.onts), str(self.docs)], capture_output=True, text=True, check=False)
            lines = done.stdout.split("\n")[:-2] if done.returncode < 2 else done.stderr.splitlines()[:1]
            yield done.returncode, [line.replace(str(self.top.resolve()), "").replace(str(self.top), "") for line in lines]


def value(schema, value):
    """An attribute `extra` with this definition, and a rule with this value."""
    def change(folder):
        folder.kind("process-rule", lambda t: t["schema"]["properties"].update(extra=schema))
        folder.edit("rule-1", lambda d: d["entity"].update(extra=value))
    return change


def entity(text="type: role\nid: clerk\n", urn="urn:mif:entity:role:clerk"):
    """The activity has a further link to an entity that has a file in `.mif/entities/`."""
    def change(folder):
        folder.write(".mif/entities/clerk.yaml", text)
        folder.link("pay-a1", "activity-performed-by", urn)
    return change


def linked_entity(folder):
    entity()(folder)
    path = folder.top / ".mif" / "entities" / "clerk.yaml"
    path.rename(folder.top / "clerk.yaml")
    path.symlink_to(folder.top / "clerk.yaml")


def hidden_entity(folder):
    entity()(folder)
    folders = folder.top / ".mif" / "entities"
    (folders / ".h").mkdir()
    (folders / "clerk.yaml").rename(folders / ".h" / "clerk.yaml")


def without_config(folder):
    entity()(folder)
    (folder.top / ".mif" / "config.yaml").unlink()


def inside_a_bundle(folder):
    (folder.docs / ".mif").mkdir()


def renamed(name, new, target):
    def change(folder):
        (folder.docs / f"{name}.md").rename(folder.docs / new)
        if target:
            folder.link("pay-a1", "activity-performed-by", target)
    return change


def other_id(folder):
    old = folder.id("role-ac")
    for path in folder.docs.glob("*.md"):
        path.write_text(path.read_text().replace(old, "clerk"))


def needs_content(folder):
    folder.ontology(lambda d: d.setdefault("traits", {}).update(written={"description": "Has a text", "requires": ["content"]}))
    folder.kind("process-rule", lambda t: t.setdefault("traits", []).append("written"))
    path = folder.docs / "rule-1.md"
    path.write_text(path.read_text() + "\nInvented.\n")


def shared_id(folder):
    """The first of the two is an activity, which may not perform one."""
    folder.copy("pay-a2", "docs/a.md", id=folder.id("role-ac"), entity_id="OTHER")


def blanks(folder):
    folder.edit("role-ac", lambda d: d["entity"].update(entity_id="ROLE-AC "))
    folder.link("pay-a1", "activity-performed-by", "urn:mif:entity:role:ROLE-AC")


def out_of_the_bundle(by_path):
    def change(folder):
        folder.write("docs/in/.mif/config.yaml", "linked_bundles: []\n")
        folder.copy("rule-1", "docs/in/r.md")
        target = "../pay-a2.md" if by_path else f"urn:mif:{folder.id('pay-a2')}"
        folder.edit("in/r", lambda d: d.update(relationships=[{"type": "governs-work", "target": target}, EVIDENCE]))
        folder.copy("ev-01", "docs/in/e.md", id=EVIDENCE["target"].removeprefix("urn:mif:"), entity_id="E")
    return change


def linked_bundle_below(folder):
    out_of_the_bundle(False)(folder)
    shutil.rmtree(folder.docs / "in" / ".mif")
    folder.write(".mif/config.yaml", "linked_bundles:\n- {name: in, location: docs/in}\n")


def own_bundle_below(folder):
    folder.write("docs/in/.mif/config.yaml", "linked_bundles: []\n")
    folder.copy("role-ac", "docs/in/r.md")
    folder.link("pay-a1", "activity-performed-by", f"urn:mif:{OTHER}")


def open_split(folder):
    """A choice of one branch, and behind it a join that waits for two of them."""
    after = rust.front(folder.docs / "pay-a2.md")["relationships"][0]["target"]
    step, join = f"urn:mif:{OTHER}", "urn:mif:8b0c2a52-6f0e-4b7e-9d58-0c1f3e0a1b23"
    folder.copy("pay-a2", "docs/x.md", entity_id="X")
    folder.copy("pay-d1", "docs/j.md", entity_id="J", id=join.removeprefix("urn:mif:"))
    for name in ("x", "pay-a2"):
        folder.edit(name, lambda d: d["relationships"][0].update(target=join))

    def joins(data):
        data["entity"].update(direction="join", gateway_kind="parallel")
        for name in ("outcomes", "question", "judgment_needed"):
            data["entity"].pop(name)
        data["relationships"] = [{"type": "followed-by", "target": after},
                                 *(link for link in data["relationships"] if link["type"] == "evidenced-by")]

    folder.edit("j", joins)
    folder.edit("pay-d1", lambda d: d["entity"]["outcomes"].append({"label": "Unclear", "condition": "Else", "target_id": "X"}))
    folder.link("pay-d1", "followed-by", step)
    for target in (step, join):
        folder.link("pay", "has-element", target)
    folder.edit("run-01", lambda d: d["entity"].pop("decision_counts"))


def own(change):
    return lambda folder: folder.ontology(change)


def missing(at, name="pay-a1"):
    return rf"/docs/{name}\.md: missing-target at relationships\[{at}\]: .+"


NOTHING = (0, [])
WRONG = (1, [r"/docs/rule-1\.md: wrong-value at entity\.extra: .+"])
CLERK = [missing(1), missing(2, "pay-d1")]
NOT_COMPLETE = "the check is not complete: "
# For each row of the page, by its first cell: examples, each with what it changes, and then the exit status and all lines
# of the Rust command and of the Python checker, as patterns
ROWS = {
    "Branches that run at the same time do not meet again at a join, or a join waits for a branch that may never come": [
        (open_split, (1, [rf"/docs/pay\.md: J can wait for {name} without end" for name in ("PAY-A2", "X")]), NOTHING)],
    "A parent type or the end of a link that nothing defines, or a subtype that does not require all that its parent requires": [
        (lambda f: f.kind("process-definition", lambda t: t["subtype_of"].append("gone")),
         NOTHING, (1, ["ontology business-process: type process-definition: parent type gone is not defined"])),
        (own(lambda d: d["relationships"]["run-of"]["to"].append("gone")),
         NOTHING, (1, ["ontology business-process: relationship run-of: to names gone, which is not defined"])),
        (lambda f: f.kind("process-rule", lambda t: t["schema"]["required"].remove("statements")),
         NOTHING, (1, ["ontology business-process: type process-rule: must require statements, as constraint does"]))],
    "An ontology that the schema of MIF refuses, or one that extends itself": [
        (lambda f: f.kind("process-measure", lambda t: t["schema"]["properties"]["unit"].update(type="gone")),
         (4, [".+ failed ontology schema validation: .+"]),
         (1, ["ontology business-process: type process-measure: schema is not valid: .+",
              *(rf"/docs/meas-{n}\.md: the schema of process-measure cannot be used, .+" for n in (1, 2))])),
        (own(lambda d: d["ontology"]["extends"].append("business-process")),
         (4, [".+ ontology 'business-process' is part of an extends cycle"]), (1, ["ontology business-process: extends itself"])),
        (lambda f: f.kind("process-measure", lambda t: t.update(aliases=5)), (4, [".+ failed ontology schema validation: .+"]), NOTHING)],
    "A rule for a whole entity type, such as `minProperties`": [
        (lambda f: f.kind("process-rule", lambda t: t["schema"].update(minProperties=1)),
         (1, [NOT_COMPLETE + "the keyword 'minProperties' .+"]), NOTHING)],
    "The schema of an entity type is not one of an object, such as `type: array`": [
        (lambda f: f.kind("process-rule", lambda t: t["schema"].update(type="array")),
         NOTHING, (1, [r"/docs/rule-1\.md: entity: .+ is not of type 'array'"]))],
    "No ontology in the folder": [
        (lambda f: (shutil.rmtree(f.onts), f.onts.mkdir()),
         (4, ["Error: no ontologies in '/ontologies'"]), (2, ["The check could not run: no ontologies in '/ontologies'"]))],
    "Several wrong values in one attribute": [
        (lambda f: f.edit("pay-a2", lambda d: d["entity"].update(instructions=[1, 2])),
         (1, [r"/docs/pay-a2\.md: wrong-value at entity\.instructions: 1 .+"]),
         (1, [rf"/docs/pay-a2\.md: instructions\.{at}: {at + 1} is not .+" for at in (0, 1)]))],
    "A date in the year 0": [
        (lambda f: f.edit("pay", lambda d: d["entity"].update(last_confirmed="0000-01-01")),
         NOTHING, (1, [r"/docs/pay\.md: last_confirmed: '0000-01-01' is not a 'date'"]))],
    r"A `pattern` with `$`, `\d`, `\w` or `.`, and a value with a line end or a letter or digit of another script": [
        (value({"type": "string", "pattern": "^[a-z]+$"}, "abc\n"), WRONG, NOTHING),
        (value({"type": "string", "pattern": r"^\d$"}, "\u0663"), WRONG, NOTHING),
        (value({"type": "string", "pattern": r"^\w$"}, "\u00e9"), WRONG, NOTHING),
        (value({"type": "string", "pattern": "^.$"}, "\u2028"), WRONG, NOTHING)],
    r"A `pattern` with `\p`, or with `\s` for the character U+FEFF": [
        (value({"type": "string", "pattern": r"^\p{L}$"}, "\u00e9"), NOTHING, (1, [r"/docs/rule-1\.md: the schema of process-rule cannot be used, .+ a pattern that Python does not know"])),
        (value({"type": "string", "pattern": r"^\s$"}, "\ufeff"), NOTHING, (1, [r"/docs/rule-1\.md: extra: .+ does not match .+"]))],
    "The format `email`, or the old keyword `dependencies`": [
        (value({"type": "string", "format": "email"}, "a@"), WRONG, NOTHING),
        (value({"type": "object", "dependencies": {"a": ["b"]}}, {"a": 1}), WRONG, NOTHING)],
    "A decimal number with `multipleOf`, such as 0.3 with 0.1": [
        (value({"type": "number", "multipleOf": 0.1}, 0.3), NOTHING, (1, [r"/docs/rule-1\.md: extra: 0\.3 is not a multiple of 0\.1"]))],
    "A trait that requires `content`": [
        (needs_content, NOTHING, (1, [r"/docs/rule-1\.md: trait written needs content"]))],
    "The target is a record whose `id` is no UUID, or whose file is `index.md` or `log.md`": [
        (other_id, (1, CLERK), NOTHING),
        (renamed("role-ac", "index.md", None), (1, CLERK), NOTHING),
        (renamed("role-ac", "log.md", "log.md"), (1, [*CLERK, missing(8)]), NOTHING)],
    "The `entity_id` of the target has blanks around it, or a path holds `%20` or reads as a web address, such as `step:b.md`": [
        (blanks, (1, [missing(8)]), NOTHING),
        (renamed("role-ac", "role%20ac.md", "role%20ac.md"), (1, [missing(8)]), NOTHING),
        (renamed("role-ac", "step:b.md", "step:b.md"), (1, [missing(8)]), NOTHING)],
    "The identifier of an entity holds `#` or `?`, a file name holds `#`, or a path goes through a folder that is not there": [
        *((entity(f"type: role\nid: 'A{sign}B'\n", f"urn:mif:entity:role:A{sign}B"), (1, [missing(8)]), NOTHING) for sign in "#?"),
        (renamed("role-ac", "r#1.md", "r#1.md"), (1, [missing(8)]), NOTHING),
        (lambda f: f.link("pay-a1", "activity-performed-by", "gone/../role-ac.md"), (1, [missing(8)]), NOTHING)],
    "One end of the link is in a subfolder that is a bundle of its own, by its `config.yaml` or because `linked_bundles` names it": [
        (own_bundle_below, (1, [missing(8)]), NOTHING),
        (out_of_the_bundle(False), (1, [missing(0, "in/r")]), NOTHING),
        (out_of_the_bundle(True), (1, [missing(0, "in/r")]), NOTHING),
        (linked_bundle_below, (1, [missing(0, "in/r")]), NOTHING)],
    "The target has a type such as `Role` in place of `role`": [
        (lambda f: f.edit("role-ac", lambda d: d["entity"].update(entity_type="Role")),
         (1, [r"/docs/role-ac\.md: unknown-type at .+"]),
         (1, [r"/docs/role-ac\.md: entity type Role is not defined", r"/docs/pay-a1\.md: activity-performed-by: to may not be Role; .+",
              r"/docs/pay-d1\.md: decided-by: to may not be Role; .+"]))],
    "Two records have the `id` of the target": [
        (shared_id,
         (1, [r"/docs/pay-a1\.md: forbidden-target at .+", r"/docs/pay-d1\.md: forbidden-target at .+", r"/docs/role-ac\.md: id .+ is also in .+"]),
         (1, [r"/docs/role-ac\.md: id .+ is also in .+"]))],
    "A file outside the folder that you check claims an entity that a record claims or links to, or has an `id` that a link names": [
        (lambda f: f.copy("role-ac", "out/r.md", entity_id="ROLE-AC"),
         (1, ["repeated-entity at urn:mif:entity:role:ROLE-AC: .+"]), NOTHING),
        (lambda f: f.copy("role-ac", "out/r.md", id=f.id("role-ac")),
         (1, [NOT_COMPLETE + "2 documents have the id .+"]), NOTHING)],
    "A page in the folder that has no `id` claims the entity of a record": [
        (lambda f: f.write("docs/n.md", "---\ntitle: A page\nentity: {entity_type: role, entity_id: ROLE-AC}\n---\n"),
         (1, ["repeated-entity at urn:mif:entity:role:ROLE-AC: .+"]), NOTHING)],
    "A file elsewhere in the bundle, or a linked bundle, that cannot be read": [
        (lambda f: f.write("out/n.md", "---\nid: [\n---\n"), (1, [NOT_COMPLETE + r".+/out/n\.md is not used: .+"]), NOTHING),
        (lambda f: f.write(".mif/config.yaml", "linked_bundles:\n- {name: far, location: 'https://example.com/x'}\n"),
         (1, [NOT_COMPLETE + ".+"]), NOTHING)],
    "A `.mif/config.yaml` with a mistake in `linked_bundles`": [
        (lambda f: f.write(".mif/config.yaml", "linked_bundles: 5\n"),
         (4, [".+ cannot use the bundle configuration .+"]), NOTHING)],
    "A `.mif/config.yaml` that states a name twice, or a relationship type whose name is a number": [
        *((lambda f, text=text: f.write(".mif/config.yaml", text), NOTHING, (2, ["The check could not run: .+"]))
          for text in ("a: 1\na: 2\n", "relationship_types:\n- {name: 5}\n"))],
    "A `.mif` folder without a `config.yaml`": [
        (without_config, (1, [missing(8)]), NOTHING),
        (inside_a_bundle, (1, [NOT_COMPLETE + r"/docs/\.mif has no config\.yaml, .+"]), NOTHING)],
    "A file in `.mif/entities/` that is a symbolic link, is in a hidden folder, or starts with a byte order mark": [
        (hidden_entity, (1, [missing(8)]), NOTHING),
        (linked_entity, (1, [missing(8)]), NOTHING),
        (entity("\ufefftype: role\nid: clerk\n"), (1, [missing(8), NOT_COMPLETE + r".+clerk\.yaml is not used: .+"]), NOTHING)],
}


class TwoCheckers(unittest.TestCase):
    maxDiff = None

    def folder(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        return Folder(Path(tmp.name))

    def test_each_row_of_the_page_has_an_example_here(self):
        cells = [re.split(r" ?(?<!\\)\| ?", line)[1:-1] for line in PAGE.read_text().splitlines() if line.startswith("|")]
        rows = [row for row in cells if row[0] not in ("Case", "---")]
        self.assertEqual([row[0] for row in rows], list(ROWS))
        self.assertEqual({len(row) for row in rows}, {4})
        self.assertTrue(all(row[3] for row in rows), "each row has its reason")

    def test_both_find_nothing_in_the_folder_that_the_examples_change(self):
        folder = self.folder()
        self.assertEqual(list(folder.answers()), [NOTHING, NOTHING])
        entity()(folder)  # nor in a link to an entity
        self.assertEqual(list(folder.answers()), [NOTHING, NOTHING])

    def test_both_read_these_alike(self):
        """What once was a difference."""
        def started(text):
            return lambda f: f.edit("run-01", lambda d: d["entity"].update(started=text))

        def declared(name, link, prefix=""):
            def change(folder):
                folder.write(".mif/config.yaml", f"linked_bundles: []\nrelationship_types:\n- {{name: {name}{prefix}}}\n")
                folder.link("pay-a1", link, f"urn:mif:{folder.id('role-ac')}")
            return change

        def needs(folder, field="summary"):
            if field != "summary":
                folder.edit("rule-1", lambda d: d.update({field: d.pop("summary")}))
            folder.ontology(lambda d: d.setdefault("traits", {}).update(
                written={"description": "Has both", "requires": ["timestamp", "description"]}))
            folder.kind("process-rule", lambda t: t.setdefault("traits", []).append("written"))

        def grows(folder):
            folder.ontology(lambda d: d["relationships"].update(grows_in={"description": "Grows there"}))
            folder.link("pay-a1", "grows_in", f"urn:mif:{folder.id('role-ac')}")

        def other_ending(folder):
            path = folder.onts / "business-process.ontology.yaml"
            path.rename(folder.onts / "own.yml")

        for change, status in (
                (started("2026-05-01 00:00:00Z"), 0), (started("2026-05-01T00:00:60Z"), 0), (started("2026-05-01"), 0),
                (started("2026-05-01t00:00:00.5+05:30"), 0), (started("2026-05-01T24:00:00Z"), 1), (started("2026-05-01T00:00:00"), 1),
                (started("2026-02-30T00:00:00Z"), 1), (started("2026-05-01T00:00:00Z\n"), 1),
                (declared("escalates_to", "escalates-to"), 0), (declared("EscalatesTo", "escalates-to"), 0),
                (declared("escalates_to", "escalates_to"), 1), (declared("X", "acme:x", ", namespace: Acme"), 0),
                (declared("BredBy", "farm:bred-by", ", namespace: farm, inverse: 'farm:Breeds'"), 0),
                (declared("'farm:BredBy'", "farm:bred-by", ", namespace: farm"), 0),
                (declared("'a_-b'", "a--b"), 0), (declared("ab", "ab", ", namespace: ''"), 1),
                (lambda f: f.edit("role-ac", lambda d: d.update({"@id": f"urn:mif:{OTHER}"})), 1),
                (lambda f: f.edit("role-ac", lambda d: d.update({"@id": f"urn:mif:{d['id']}"})), 0),
                (lambda f: needs(f, "description"), 0), (lambda f: needs(f, "note"), 1),
                (lambda f: (needs(f), f.edit("rule-1", lambda d: d.update(modified=None))), 1),
                (needs, 0), (grows, 1), (other_ending, 0)):
            folder = self.folder()
            change(folder)
            with self.subTest(change, at=folder.top):
                answers = list(folder.answers())
                self.assertEqual([answer[0] for answer in answers], [status, status], answers)
                self.assertEqual(len(answers[0][1]), len(answers[1][1]), answers)

    def test_the_two_differ_as_each_row_says(self):
        for case, examples in ROWS.items():
            for number, (change, *expected) in enumerate(examples, 1):
                folder = self.folder()
                change(folder)
                for program, (status, lines), (right, patterns) in zip(("Rust", "Python"), folder.answers(), expected, strict=True):
                    with self.subTest(case, example=number, program=program):
                        self.assertEqual(status, right, lines)
                        self.assertEqual(len(lines), len(patterns), lines)
                        for pattern in patterns:
                            self.assertEqual(len([line for line in lines if re.fullmatch(pattern, line)]), 1, f"{pattern}: {lines}")


if __name__ == "__main__":
    unittest.main()
