"""Every record, and everything that writes records, names the version that the ontology has now.

A record with another version is refused by both checkers, but only if somebody checks its folder. This looks at every
file that git knows, also at programs, fixtures and files that no recipe checks.
"""
import re
import subprocess
import unittest
from pathlib import Path

import yaml

ROOT = Path(__file__).resolve().parent.parent
NOW = yaml.safe_load((ROOT / "ontologies" / "business-process.ontology.yaml").read_text())["ontology"]["version"]
# In YAML, JSON, Python and Rust, there may be quotes, commas and written line ends between the two
BETWEEN = r"""(?:["',\s]|\\n|\\")*"""
VERSION = rf"""version{BETWEEN}:{BETWEEN}(\d+(?:\.\d+)+)"""
NAME = rf"""\bid{BETWEEN}:{BETWEEN}business-process(?![\w.-])"""
REFERENCE = re.compile(rf"{NAME}{BETWEEN}{VERSION}|{VERSION}{BETWEEN}{NAME}")
# This test, and notes that say what an earlier version was like
LEFT_OUT = ("tests/test_ontology_version.py", "research_notes/")


# A program may keep the number in a constant at the start of a line, and name that constant in the reference
CONSTANT = re.compile(r"""^([A-Z][A-Z_]*) = ["'](\d+(?:\.\d+)+)["']""", re.MULTILINE)


def named(text):
    """The versions of this ontology that a text names, also through a constant."""
    for constant, number in CONSTANT.findall(text):
        text = re.sub(rf"(version{BETWEEN}:\s*){constant}\b", rf'\g<1>"{number}"', text)
    return [one or other for one, other in REFERENCE.findall(text)]


def files():
    listed = subprocess.run(["git", "ls-files", "-z", "--cached", "--others", "--exclude-standard"], cwd=ROOT,
                            capture_output=True, check=True).stdout.decode()
    return [name for name in listed.split("\0") if name and (ROOT / name).is_file()]


class OntologyVersion(unittest.TestCase):
    def test_each_file_names_the_version_of_now(self):
        found = {}
        for name in files():
            if not name.startswith(LEFT_OUT):
                versions = named((ROOT / name).read_bytes().decode(errors="replace"))
                found.update({name: versions} if versions else {})
        behind = {name: versions for name, versions in found.items() if set(versions) != {NOW}}
        self.assertEqual(behind, {}, f"the ontology has the version {NOW}")
        # The search still sees records, and what writes them
        self.assertGreater(len(found), 700)
        self.assertIn("skills/extract-process/scripts/process_draft.py", found)
        self.assertIn("examples/supplier-invoice/pay.md", found)

    def test_a_reference_is_found_in_each_form(self):
        for text in ("  id: business-process\n  version: 0.1.0\n", "id: 'business-process'\n  version: \"0.1.0\"",
                     '{"id": "business-process", "version": "0.1.0"}', "{'version': '0.1.0', 'id': 'business-process'}",
                     r'"ontology:\n  id: business-process\n  version: 0.1.0\n"', r'"{\"id\": \"business-process\", \"version\": \"0.1.0\"}"'):
            self.assertEqual(named(text), ["0.1.0"], text)
        through = 'NUMBER = "0.1.0"  # of the ontology\n{"id": "business-process", "version": NUMBER}'
        self.assertEqual(named(through), ["0.1.0"])
        self.assertEqual(named(through.replace("version\": NUMBER", "version\": OTHER")), [])
        for text in ("id: business-process-x\nversion: 0.1.0", "id: engineering-base\nversion: 0.1.0", "Ontology 0.1.0"):
            self.assertEqual(named(text), [], text)


if __name__ == "__main__":
    unittest.main()
