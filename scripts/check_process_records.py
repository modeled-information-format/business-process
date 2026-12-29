#!/usr/bin/env python3
"""Check MIF documents against their ontology, and process records as a graph.

  python3 scripts/check_process_records.py [--ontologies DIR] FOLDER...

The MIF validators check the format of a document. They do not check it against
its ontology. This script loads the ontologies in DIR (default .mif/ontologies)
and checks:

- ontology, for each one a document names: every trait, parent type, and relationship end it names exists, and a
  subtype requires all that its parent requires.
- document: known entity type, right base type, declared namespace, right ontology
  version, unique entity_id, no unknown attribute, and values that fit the type's schema
  and its traits.
- link: a declared relationship, allowed ends (a subtype stands for its parent),
  and a target that is in the set.
- process: start and end events, every element reachable, every outcome of a split
  matched by a link, one performer or more for each activity, an owner, evidence
  for each element past draft, shares that name real outcomes, an automation made from
  the current version, and an assessment and owner behind each approved automation.

Needs PyYAML and jsonschema. It reads only. Exit status: 0 no problems, 1 problems,
2 the check could not run.
"""
import argparse
import datetime
import sys
from collections import defaultdict
from pathlib import Path

import yaml
from jsonschema import Draft202012Validator, SchemaError

ELEMENTS = {"process-activity", "decision-point", "process-event", "process-exception"}
FLOW = {"process-activity", "decision-point", "process-event"}


def as_json(value):
    """YAML dates become text, as they do in JSON."""
    if isinstance(value, dict):
        return {k: as_json(v) for k, v in value.items()}
    if isinstance(value, list):
        return [as_json(v) for v in value]
    if isinstance(value, (datetime.date, datetime.datetime)):
        return value.isoformat()
    return value


class Ontologies:
    def __init__(self, folder):
        self.files = {}
        for path in sorted(Path(folder).glob("*.ontology.yaml")):
            data = yaml.safe_load(path.read_text())
            self.files[data["ontology"]["id"]] = data
        if not self.files:
            raise FileNotFoundError(f"no *.ontology.yaml in {folder}")
        self.chains = {}

    def chain(self, oid):
        if oid in self.chains:
            return self.chains[oid]
        merged = {"types": {}, "rels": {}, "traits": {}, "spaces": set(), "missing": []}
        seen = set()

        def spaces(tree, prefix=""):
            for name, node in (tree or {}).items():
                path = f"{prefix}{name.lstrip('_')}"
                merged["spaces"].add(path)
                spaces((node or {}).get("children"), path + "/")

        def visit(name):
            if name in seen:
                return
            seen.add(name)
            data = self.files.get(name)
            if data is None:
                merged["missing"].append(name)
                return
            for parent in data["ontology"].get("extends") or []:
                visit(parent)
            merged["types"].update({t["name"]: t for t in data.get("entity_types") or []})
            merged["rels"].update(data.get("relationships") or {})
            merged["traits"].update(data.get("traits") or {})
            spaces(data.get("namespaces"))

        visit(oid)
        self.chains[oid] = merged
        return merged


def ancestors(types, name):
    found, todo = set(), [name]
    while todo:
        current = todo.pop()
        if current in found:
            continue
        found.add(current)
        todo += (types.get(current) or {}).get("subtype_of") or []
    return found


def check_ontology(oid, data, chain):
    out = [f"extends {m}, which is not in the folder" for m in chain["missing"]]
    types = chain["types"]
    for t in data.get("entity_types") or []:
        for trait in t.get("traits") or []:
            if trait not in chain["traits"]:
                out.append(f"type {t['name']}: trait {trait} is not defined")
        required = set((t.get("schema") or {}).get("required") or [])
        for parent in t.get("subtype_of") or []:
            if parent not in types:
                out.append(f"type {t['name']}: parent type {parent} is not defined")
                continue
            for field in (types[parent].get("schema") or {}).get("required") or []:
                if field not in required:
                    out.append(f"type {t['name']}: must require {field}, as {parent} does")
        try:
            Draft202012Validator.check_schema({"type": "object", **(t.get("schema") or {})})
        except SchemaError as error:
            out.append(f"type {t['name']}: schema is not valid: {error.message}")
    for name, rel in (data.get("relationships") or {}).items():
        for side in ("from", "to"):
            for end in rel.get(side) or []:
                if end not in types:
                    out.append(f"relationship {name}: {side} names {end}, which is not defined")
    return [f"ontology {oid}: {line}" for line in out]


def read(path):
    text = path.read_text()
    if not text.startswith("---\n"):
        return None
    return as_json(yaml.safe_load(text.split("\n---\n", 1)[0][4:]))


def check_document(doc, onts, ids):
    out = []
    ref, entity = doc.get("ontology") or {}, doc.get("entity") or {}
    oid = ref.get("id")
    if oid not in onts.files:
        return [f"ontology {oid} is not loaded"]
    chain, kind = onts.chain(oid), entity.get("entity_type")
    have = onts.files[oid]["ontology"]["version"]
    if str(ref.get("version")) != str(have):
        out.append(f"names ontology version {ref.get('version')}, but {have} is loaded")
    space = "/".join(p.lstrip("_") for p in str(doc.get("namespace", "")).split("/"))
    if space not in chain["spaces"]:
        out.append(f"namespace {doc.get('namespace')} is not declared")
    spec = chain["types"].get(kind)
    if spec is None:
        return out + [f"entity type {kind} is not defined"]
    if doc.get("type") != spec["base"]:
        out.append(f"type is {doc.get('type')}, but {kind} is {spec['base']}")
    schemas = [{"type": "object", **(spec.get("schema") or {})}]
    for trait in spec.get("traits") or []:
        own = (spec.get("schema") or {}).get("properties") or {}
        fields = (chain["traits"].get(trait) or {}).get("fields") or {}
        schemas.append({"type": "object", "properties": {k: v for k, v in fields.items() if k not in own}})
        for need in (chain["traits"].get(trait) or {}).get("requires") or []:
            if need == "citations" and not doc.get("citations"):
                out.append(f"trait {trait} needs citations")
    fields = {"name", "entity_type", "entity_id"}.union(*(s.get("properties") or {} for s in schemas))
    for extra in sorted(set(entity) - fields):
        out.append(f"attribute {extra} is not defined for {kind}")
    for schema in schemas:
        for error in Draft202012Validator(schema).iter_errors(entity):
            where = ".".join(str(p) for p in error.absolute_path) or "entity"
            out.append(f"{where}: {error.message}")
    for link in doc.get("relationships") or []:
        name, target = link.get("type"), ids.get(link.get("target"))
        rel = chain["rels"].get(name)
        if rel is None:
            out.append(f"relationship {name} is not declared")
            continue
        if target is None:
            out.append(f"{name}: target {link.get('target')} is not in the set")
            continue
        for side, end in (("from", kind), ("to", (target.get("entity") or {}).get("entity_type"))):
            allowed = set(rel.get(side) or [])
            if allowed and not allowed & ancestors(chain["types"], end):
                out.append(f"{name}: {side} may not be {end}; allowed: {', '.join(sorted(allowed))}")
    return out


def check_processes(docs, ids):
    """Rules that need the whole set of records, not one document."""
    out = []
    links = defaultdict(list)
    for doc in docs.values():
        for link in doc.get("relationships") or []:
            if link.get("target") in ids:
                links[(doc["_urn"], link["type"])].append(link["target"])

    def kind(urn):
        return (ids[urn].get("entity") or {}).get("entity_type")

    def eid(urn):
        return ids[urn]["entity"].get("entity_id")

    by_id = {(d.get("entity") or {}).get("entity_id"): d for d in docs.values()}
    known = set(by_id)
    for path, doc in docs.items():
        urn, entity = doc["_urn"], doc.get("entity") or {}
        k = entity.get("entity_type")

        def bad(text, path=path):
            out.append(f"{path}: {text}")

        if k == "process-definition":
            parts = [t for t in links[(urn, "has-element")]]
            flow = [p for p in parts if kind(p) in FLOW]
            starts = [p for p in flow if ids[p]["entity"].get("event_position") == "start"]
            ends = {p for p in flow if ids[p]["entity"].get("event_position") == "end"}
            if not links[(urn, "process-owned-by")]:
                bad("has no process-owned-by link")
            if entity.get("flow_style", "ordered") == "ordered" and parts:
                if not starts:
                    bad("has no start event")
                if not ends:
                    bad("has no end event")
                seen, todo = set(), list(starts)
                while todo:
                    here = todo.pop()
                    if here in seen:
                        continue
                    seen.add(here)
                    todo += links[(here, "followed-by")]
                for p in flow:
                    if starts and p not in seen:
                        bad(f"{eid(p)} cannot be reached from a start event")
                    if p not in ends and not links[(p, "followed-by")]:
                        bad(f"{eid(p)} leads nowhere and is not an end event")
                for p in seen - set(parts):
                    bad(f"{eid(p)} is in the flow but is not an element")
        if k == "decision-point" and entity.get("direction") == "split":
            outcomes = {o.get("target_id") for o in entity.get("outcomes") or []}
            linked = {eid(t) for t in links[(urn, "followed-by")]}
            if len(entity.get("outcomes") or []) < 2:
                bad("is a split with fewer than two outcomes")
            for missing in sorted(outcomes - linked, key=str):
                bad(f"outcome target {missing} has no followed-by link")
            for extra in sorted(linked - outcomes, key=str):
                bad(f"followed-by link to {extra} has no outcome")
        if k == "process-activity":
            if not links[(urn, "activity-performed-by")]:
                bad("has no activity-performed-by link")
            if entity.get("activity_type") == "subprocess" and not links[(urn, "decomposed-as")]:
                bad("is a subprocess with no decomposed-as link")
        needs_evidence = k in ELEMENTS | {"process-definition", "process-rule"}
        if needs_evidence and entity.get("status") not in ("draft", "proposed") and not links[(urn, "evidenced-by")]:
            bad("is past draft but has no evidenced-by link")
        if k == "source-disagreement":
            for claim in entity.get("claims") or []:
                if claim.get("evidence_id") not in known:
                    bad(f"claim names evidence {claim.get('evidence_id')}, which is not in the set")
            if entity.get("resolution_state") != "open" and not links[(urn, "decided-by")]:
                bad("is settled but has no decided-by link")
        if k == "process-rule":
            for ref in entity.get("applies_to_ids") or []:
                if ref not in known:
                    bad(f"applies to {ref}, which is not in the set")
        if k == "process-run":
            for share in entity.get("outcome_shares") or []:
                point = by_id.get(share.get("decision_id"), {}).get("entity") or {}
                if share.get("outcome_label") not in {o.get("label") for o in point.get("outcomes") or []}:
                    bad(f"share names {share.get('decision_id')} {share.get('outcome_label')}, which is no outcome")
        if k == "automation-specification":
            source = by_id.get(entity.get("source_definition_id"), {}).get("entity") or {}
            made_from, now = entity.get("source_definition_version"), source.get("definition_version")
            if now is None or str(made_from) != str(now):
                bad(f"was made from {entity.get('source_definition_id')} version {made_from}; the set holds {now}")
        if k == "automation-specification" and entity.get("status") in ("approved", "running"):
            for need in ("based-on-assessment", "process-owned-by", "automates"):
                if not links[(urn, need)]:
                    bad(f"is {entity['status']} but has no {need} link")
            if not entity.get("test_cases"):
                bad(f"is {entity['status']} but has no test cases")
    return out


def run(ontology_dir, folders):
    onts = Ontologies(ontology_dir)
    problems = []
    docs, ids, entity_ids = {}, {}, {}
    for folder in folders:
        paths = sorted(Path(folder).rglob("*.md"))
        for path in paths:
            doc = read(path)
            if doc is None or "id" not in doc:
                continue
            doc["_urn"] = f"urn:mif:{doc['id']}"
            if doc["_urn"] in ids:
                problems.append(f"{path}: id {doc['id']} is used twice")
            docs[str(path)], ids[doc["_urn"]] = doc, doc
            ref = (doc.get("entity") or {}).get("entity_id")
            if ref is None:
                problems.append(f"{path}: has no entity_id")
            elif ref in entity_ids:
                problems.append(f"{path}: entity_id {ref} is also in {entity_ids[ref]}")
            entity_ids[ref] = path
    if not docs:
        raise FileNotFoundError(f"no MIF documents in {', '.join(map(str, folders))}")
    for oid in sorted({(d.get("ontology") or {}).get("id") for d in docs.values()} & set(onts.files)):
        problems += check_ontology(oid, onts.files[oid], onts.chain(oid))
    for path, doc in docs.items():
        problems += [f"{path}: {line}" for line in check_document(doc, onts, ids)]
    return problems + check_processes(docs, ids), len(docs)


def main():
    parser = argparse.ArgumentParser(description="Check MIF process records against their ontology.")
    parser.add_argument("--ontologies", default=".mif/ontologies")
    parser.add_argument("folders", nargs="+", metavar="FOLDER")
    args = parser.parse_args()
    try:
        problems, count = run(args.ontologies, args.folders)
    except (FileNotFoundError, yaml.YAMLError) as error:
        print(f"The check could not run: {error}", file=sys.stderr)
        return 2
    for line in problems:
        print(line)
    print(f"{count} documents checked, {len(problems)} problems")
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main())
