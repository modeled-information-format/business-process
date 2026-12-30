"""Hold the graph of `business-process graph` to another JSON-LD program, and to the records themselves.

pyld, which shares no code with the command, turns the JSON-LD that `mif-cli emit-jsonld` writes into RDF. Both have to
give the same graph. That both use one context proves nothing about the context, so a second test counts each attribute
of the records in the graph.
"""
import json
import re
import subprocess
import sys
import unittest
from collections import Counter
from pathlib import Path

from pyld import jsonld

ROOT = Path(__file__).resolve().parent.parent
sys.path[:0] = [str(ROOT / "scripts"), str(ROOT / "tests")]
import check_process_records as check
import rust

FOLDERS = [ROOT / "examples" / "supplier-invoice", ROOT / "fixtures" / "tidepool-release" / "records"]
MAPPINGS = ROOT / "ontologies" / "business-process.mappings.ttl"
CONTEXTS = [json.loads((ROOT / "ontologies" / name).read_text())["@context"]
            for name in ("mif.context.jsonld", "business-process.context.jsonld")]
NS = "https://mif-spec.dev/ns/"
RDF = "http://www.w3.org/1999/02/22-rdf-syntax-ns#"
# The attributes that have a term of MIF: their addresses
OF_MIF = {"name": "https://schema.org/name", "entity_type": f"{NS}entity_type", "entity_id": f"{NS}entity_id"}
# Names that were looked up by hand in the files of the ontologies: which one they come from. `status` is stated again in others
BY_HAND = {"attribute/outcomes": "business-process", "attribute/activity_type": "business-process",
           "attribute/responsibilities": "enterprise-architecture", "attribute/status": "shared-traits",
           "relationship/followed-by": "business-process"}


def run(*words):
    return subprocess.run([check.command(), *map(str, words)], capture_output=True, text=True, check=False, cwd=ROOT)


def graph(folder, *more):
    """The statements of the graph, one in each line."""
    done = run("graph", folder, *more)
    if done.returncode:
        raise RuntimeError(done.stderr)
    return done.stdout.splitlines()


def files(folder):
    return sorted(folder.glob("*.md"))


def by_pyld(path):
    """The statements of one record, with the names of its nodes made its own."""
    text = subprocess.run(["mif-cli", "emit-jsonld", str(path)], capture_output=True, text=True, check=True).stdout
    document = json.loads(text) | {"@context": CONTEXTS}
    quads = jsonld.to_rdf(document, {"format": "application/n-quads", "base": "https://records.invalid/"})
    return re.sub(r"_:b(\d+)", rf"_:x{document['@id'][-12:]}n\1", quads).splitlines()


def canonical(lines):
    """The same text for the same graph, whatever the names of its nodes."""
    options = {"algorithm": "URDNA2015", "inputFormat": "application/n-quads", "format": "application/n-quads"}
    return jsonld.normalize("\n".join(lines) + "\n", options).splitlines()


def added(folder):
    """What the command adds to the JSON-LD: the type of each record, and each link from record to record."""
    names = CONTEXTS[1]["relationships"]["@context"]["type"]["@context"]
    for path in files(folder):
        data = rust.front(path)
        own = f"<urn:mif:{data['id']}>"
        yield f"{own} <{RDF}type> <{NS}entityType/{data['entity']['entity_type']}> ."
        for link in data.get("relationships", []):
            yield f"{own} <{names[link['type']].replace('mif:', NS)}> <{link['target']}> ."


class Graph(unittest.TestCase):
    maxDiff = 2000

    def test_another_json_ld_program_gives_the_same_graph(self):
        for folder in FOLDERS:
            with self.subTest(folder.name):
                expected = [line for path in files(folder) for line in by_pyld(path)] + list(added(folder))
                self.assertGreater(len(expected), 900)
                self.assertEqual(canonical(set(graph(folder))), canonical(set(expected)))

    def test_every_attribute_of_every_record_is_in_the_graph(self):
        for folder in FOLDERS:
            with self.subTest(folder.name):
                expected = Counter()
                for path in files(folder):
                    expected.update(key for key, value in rust.front(path)["entity"].items() if value is not None)
                predicates = Counter(re.sub(r"^\S+ <([^>]+)>.*", r"\1", line) for line in graph(folder))
                found = Counter()
                for predicate, count in predicates.items():
                    if match := re.fullmatch(NS + r"ontology/[^/]+/attribute/(.+)", predicate):
                        found[match[1]] += count
                for name in OF_MIF:
                    found[name] = predicates[OF_MIF[name]]
                self.assertGreater(len(expected), 30)
                self.assertEqual(found, expected)

    def test_the_addresses_are_those_of_the_ontology_that_states_the_name(self):
        text = "\n".join(graph(FOLDERS[0]))
        for name, ontology in BY_HAND.items():
            self.assertIn(f"<{NS}ontology/{ontology}/{name}>", text)

    def test_every_mapping_is_in_the_graph(self):
        without, whole = set(graph(FOLDERS[0])), set(graph(FOLDERS[0], "--mappings", MAPPINGS))
        # Notes hold the same signs as statements, so they go first
        text = re.sub(r'"""[\s\S]*?"""|"[^"\n]*"', "NOTE", MAPPINGS.read_text())
        text = "\n".join(line for line in text.splitlines() if not line.startswith(("#", "@prefix")))
        expected = 0
        for block in filter(str.strip, re.split(r"\s\.(?:\s|$)", text)):
            subject = block.split()[0]
            address = subject.replace("type:", f"{NS}entityType/").replace("rel:", f"{NS}ontology/business-process/relationship/")
            count = sum(len(part.split(",")) for part in block.split(";"))
            self.assertEqual(sum(line.startswith(f"<{address}> ") for line in whole), count, subject)
            expected += count
        self.assertGreater(expected, 20)
        self.assertEqual(len(whole - without), expected)
        self.assertFalse(without - whole)


if __name__ == "__main__":
    unittest.main()
