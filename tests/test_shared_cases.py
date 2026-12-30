"""The Python checker on the shared cases of MIF (tests/shared-cases). shared_cases.yaml says which results differ."""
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
sys.path.insert(0, str(ROOT / "scripts"))

import check_process_records as check

SUITE = ROOT / "tests" / "shared-cases"
LISTS = yaml.safe_load((ROOT / "tests" / "shared_cases.yaml").read_text())
CASES = sorted(path.name for path in (SUITE / "cases").iterdir())
MISSING = re.compile(r"(.+): (\S+): target (\S+) is not in the set")


def answer(case):
    """What the checker finds, as (code, id of the record or ontology, place)."""
    try:
        onts = check.Ontologies(case / "ontologies")
        docs = check.read_set(case / "records")[1]
    except check.Unreadable as error:  # the check stops with status 2
        for folder, text in (("ontologies", "no *.ontology.yaml in"), ("records", "no MIF documents in")):
            if text in str(error):
                return [(f"no-{folder}", None, folder)]
        raise
    found = [(code, docs[where]["id"] if where in docs else where.removeprefix("ontology "), place)
             for where, code, place, _ in check.against_ontologies(onts, docs)]
    # The rules for a process demand every target, in both checkers. The other process rules are not about the ontology.
    for path, kind, target in (match.groups() for match in map(MISSING.fullmatch, check.check_processes(docs)) if match):
        links = docs[path]["relationships"]
        found += [("missing-target", docs[path]["id"], f"relationships[{link['_at']}]")
                  for link in links if not link["_to"] and (link["type"], link["target"]) == (kind, target)]
    return found


def expected(case):
    problems = yaml.safe_load((case / "expected.yaml").read_text())["problems"]
    return [(p["code"], p.get("record", p.get("ontology")), p["place"]) for p in problems]


def faults(suite, listed):
    """Each case whose result is not what the lists say."""
    out = []
    for name in CASES:
        found, right = Counter(answer(suite / name)), Counter(expected(suite / name))
        if (found == right) == (name in listed):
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
        self.assertEqual(faults(self.suite, {*LISTS["pending"], *LISTS["differences"]}), [])

    def test_the_lists_name_cases_and_reasons(self):
        self.assertEqual({*LISTS["pending"], *LISTS["differences"]} - set(CASES), set())
        self.assertTrue(all(LISTS["differences"].values()))

    def test_the_copy_is_unchanged(self):
        files = sorted(path for path in SUITE.rglob("*") if path.is_file())
        lines = [f"{hashlib.sha256(p.read_bytes()).hexdigest()}  {p.relative_to(SUITE).as_posix()}\n" for p in files]
        self.assertEqual(hashlib.sha256("".join(lines).encode()).hexdigest(), LISTS["sha256"])

    def test_a_wrong_result_is_noticed(self):
        for name, old, new in (("wrong-value", "entity.status", "entity.name"), ("unknown-type", "unknown-type", "wrong-value"),
                               ("missing-target", "missing-target", "forbidden-target")):
            path = self.suite / name / "expected.yaml"
            text = path.read_text()
            self.assertIn(old, text)
            path.write_text(text.replace(old, new))
        found = faults(self.suite, {*LISTS["pending"], *LISTS["differences"], "valid-record"})
        self.assertEqual([line.split(":")[0] for line in found],
                         ["missing-target", "unknown-type", "valid-record passes now", "wrong-value"])


if __name__ == "__main__":
    unittest.main()
