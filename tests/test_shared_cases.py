"""Both checkers on the shared cases of MIF (tests/shared-cases). shared_cases.yaml says which results differ."""
import hashlib
import re
import shutil
import sys
import tempfile
import unittest
from collections import Counter
from pathlib import Path

import yaml

ROOT = Path(__file__).resolve().parent.parent
sys.path[:0] = [str(ROOT / "scripts"), str(ROOT / "tests")]

import check_process_records as check
import rust

SUITE = ROOT / "tests" / "shared-cases"
LISTS = yaml.safe_load((ROOT / "tests" / "shared_cases.yaml").read_text())
CASES = sorted(path.name for path in (SUITE / "cases").iterdir() if path.is_dir())  # Finder adds files of its own
REPEATED = re.compile(r"(urn:mif:entity:.+?): several files claim this entity, .+")
MISSING = re.compile(r"(.+): (\S+): target (\S+) is not in the set")


def answer(case):
    """What the checker finds, as (code, id of the record or ontology, place). Two messages about one value count once."""
    try:
        onts = check.Ontologies(case / "ontologies")
        _, docs, of_entities, _ = check.read_set(case / "records")
    except check.Unreadable as error:  # the check stops with status 2
        for folder, text in (("ontologies", "no ontologies in"), ("records", "no MIF documents in")):
            if text in str(error):
                return [(f"no-{folder}", None, folder)]
        raise
    problems = [problem[:3] for problem in check.against_ontologies(onts, docs)]
    values = dict.fromkeys(problem for problem in problems if problem[1] == "wrong-value")
    found = [(code, docs[where]["id"] if where in docs else where.removeprefix("ontology "), place)
             for where, code, place in [*(problem for problem in problems if problem not in values), *values]]
    return found + by_process_rules(of_entities + check.check_processes(docs), docs)


def by_process_rules(lines, docs):
    """What the rules for a process say that the shared cases have too. They demand every target, in both checkers, and one
    file for each entity. The other process rules are not about the ontology."""
    found = [("repeated-entity", None, match[1]) for match in map(REPEATED.fullmatch, lines) if match]
    for path, kind, target in (match.groups() for match in map(MISSING.fullmatch, dict.fromkeys(lines)) if match):
        links = docs[path]["relationships"]
        found += [("missing-target", docs[path]["id"], f"relationships[{link['_at']}]")
                  for link in links if not link["_to"] and (link["type"], link["target"]) == (kind, target)]
    return found


def answer_of_command(case):
    """What `business-process check` finds, in the same form."""
    try:
        lines = rust.problems(case / "records", case / "ontologies")
    except RuntimeError as error:  # it stops with status 4
        for folder, text in (("ontologies", "no ontologies in"), ("records", "no MIF documents in")):
            if text in str(error):
                return [(f"no-{folder}", None, folder)]
        raise
    others, docs, *_ = check.read_set(case / "records")
    if rust.uncoded(lines) != others:  # what a process has to name, or that something was not checked
        raise AssertionError(f"{case.name}: {rust.uncoded(lines)} is not {others}")
    found = [(code, docs[where]["id"] if where in docs else where.removeprefix("ontology ") or None, place)
             for where, code, place in (match.groups(default="") for match in map(rust.CODED.fullmatch, lines) if match)]
    return found + by_process_rules(lines, docs)


def expected(case):
    """The shared result, or the one that shared_cases.yaml gives for a case that differs on purpose."""
    stated = LISTS["differences"].get(case.name) or yaml.safe_load((case / "expected.yaml").read_text())
    return [(p["code"], p.get("record", p.get("ontology")), p["place"]) for p in stated["problems"]]


def faults(suite, pending, answer=answer):
    """Each case whose result is not what the lists say."""
    out = []
    for name in CASES:
        found, right = Counter(answer(suite / name)), Counter(expected(suite / name))
        if (found == right) == (name in pending):
            out.append(f"{name} passes now: take it off the list" if found == right else
                       f"{name}: missing {list(right - found)}, too many {list(found - right)}")
    return out


class SharedCases(unittest.TestCase):
    maxDiff = None

    def setUp(self):
        # Inside this repository, its .mif folder would make it the bundle that the cases are in.
        folder = Path(tempfile.mkdtemp())
        self.addCleanup(shutil.rmtree, folder)
        self.suite = Path(shutil.copytree(SUITE / "cases", folder / "cases"))

    def test_every_case_that_is_not_listed_passes(self):
        self.assertEqual(faults(self.suite, set(LISTS["pending"])), [])

    def test_the_command_gives_the_same_result_on_every_case(self):
        self.assertEqual(faults(self.suite, {*LISTS["pending"], *LISTS["pending_in_command"]}, answer_of_command), [])

    def test_the_lists_name_cases_and_reasons(self):
        self.assertEqual({*LISTS["pending"], *LISTS["pending_in_command"], *LISTS["differences"]} - set(CASES), set())
        for name, stated in LISTS["differences"].items():
            self.assertTrue(stated["reason"])
            shared = yaml.safe_load((SUITE / "cases" / name / "expected.yaml").read_text())["problems"]
            self.assertNotEqual(stated["problems"], shared, f"{name} no longer differs: take it off the list")

    def test_links_to_one_missing_target_are_each_counted_once(self):
        path = next(p for p in (self.suite / "missing-target" / "records").rglob("*.md") if "relationships:" in p.read_text())
        before = Counter(answer(self.suite / "missing-target"))
        _, front, body = path.read_text().split("---\n", 2)
        data = yaml.safe_load(front)
        data["relationships"] *= 2
        path.write_text(f"---\n{yaml.safe_dump(data)}---\n{body}")
        found = Counter(answer(self.suite / "missing-target"))
        self.assertEqual((len(found), set(found.values())), (2 * len(before), {1}))

    def test_the_copy_is_unchanged(self):
        own = SUITE / ".mif" / "config.yaml"  # of this repository, see shared_cases.yaml
        files = sorted(path for path in SUITE.rglob("*") if path.is_file() and path.name != ".DS_Store" and path != own)
        lines = [f"{hashlib.sha256(p.read_bytes()).hexdigest()}  {p.relative_to(SUITE).as_posix()}\n" for p in files]
        self.assertEqual(hashlib.sha256("".join(lines).encode()).hexdigest(), LISTS["sha256"])

    def test_a_wrong_result_is_noticed(self):
        for name, old, new in (("wrong-value", "entity.status", "entity.name"), ("unknown-type", "unknown-type", "wrong-value"),
                               ("missing-target", "missing-target", "forbidden-target")):
            path = self.suite / name / "expected.yaml"
            text = path.read_text()
            self.assertIn(old, text)
            path.write_text(text.replace(old, new))
        for of, more in ((answer, []), (answer_of_command, LISTS["pending_in_command"])):
            found = faults(self.suite, {*LISTS["pending"], *more, "valid-record"}, of)
            self.assertEqual([line.split(":")[0] for line in found],
                             ["missing-target", "unknown-type", "valid-record passes now", "wrong-value"])


if __name__ == "__main__":
    unittest.main()
