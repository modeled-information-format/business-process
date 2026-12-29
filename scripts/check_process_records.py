#!/usr/bin/env python3
"""Check MIF documents against their ontology, and process records as a graph.

  python3 scripts/check_process_records.py [--ontologies DIR] FOLDER...

The MIF validators check the format of a document. They do not check it against
its ontology. This script loads the ontologies in DIR (default .mif/ontologies)
and checks:

- ontology, for each one a document names: every trait, parent type, and relationship end it names exists, a
  subtype requires all that its parent requires, and unrelated parents do not state one relationship differently.
- document: known entity type, right base type, declared namespace, right ontology
  version (`latest` is always right), unique entity_id, no unknown attribute, and values that fit the type's schema
  and its traits.
- link: a declared relationship, allowed ends (a subtype stands for its parent, and a
  symmetric relationship may run either way), and a target that is in the set. The nine
  core types of MIF, and types declared in the bundle's .mif/config.yaml, need no
  declaration in the ontology.
- process: start and end events, every element reachable, every outcome of a split
  matched by a link, one performer or more for each activity, an owner, evidence
  for each element past draft, shares that name real outcomes, an automation made from
  the current version, and an assessment and owner behind each approved automation.

Needs PyYAML and jsonschema. It reads only. Exit status: 0 no problems, 1 problems,
2 the check could not run.
"""
import argparse
import functools
import json
import math
import os
import re
import sys
from collections import Counter, defaultdict
from decimal import Decimal
from pathlib import Path

import yaml
from jsonschema import Draft202012Validator, SchemaError
from referencing.exceptions import Unresolvable
from yaml.constructor import ConstructorError

ELEMENTS = {"process-activity", "decision-point", "process-event", "process-exception"}
FLOW = {"process-activity", "decision-point", "process-event"}
# The core relationship types of MIF (SPECIFICATION.md 8.2)
CORE_LINKS = {"relates-to", "derived-from", "supersedes", "conflicts-with", "part-of", "implements", "uses", "created",
              "mentioned-in"}
FORMATS = Draft202012Validator.FORMAT_CHECKER
# These namespace roots mean the same with and without the underscore.
ROOTS = {"_semantic", "_episodic", "_procedural"}
# What the checks read of an ontology and of .mif/config.yaml. A part that is empty is null in YAML.
TEXT, SOME_TEXT, PART = {"type": "string", "minLength": 1}, {"type": ["string", "null"]}, {"type": ["object", "null"]}
TEXTS = {"type": ["array", "null"], "items": {"type": "string"}}


def rows_of(required, **fields):
    """The shape of a list of definitions."""
    return {"type": ["array", "null"], "items": {"type": "object", "required": required, "properties": fields}}


def named(**fields):
    """The shape of definitions by name."""
    return {**PART, "additionalProperties": {**PART, "properties": fields}}


ONTOLOGY = {
    "type": "object", "required": ["ontology"], "$defs": {"spaces": named(children={"$ref": "#/$defs/spaces"})},
    "properties": {
        "ontology": {"type": "object", "required": ["id", "version"], "properties": {"id": TEXT, "extends": TEXTS}},
        "entity_types": rows_of(["name", "base"], name=TEXT, base=TEXT, traits=TEXTS, subtype_of=TEXTS,
                                schema={**PART, "properties": {"required": TEXTS, "properties": PART}}),
        "relationships": named(**{"from": TEXTS, "to": TEXTS}),
        "traits": named(requires=TEXTS, fields=PART),
        "namespaces": {"$ref": "#/$defs/spaces"}}}
CONFIG = {**PART, "properties": {"relationship_types": rows_of(["name"], name=TEXT, namespace=SOME_TEXT, inverse=SOME_TEXT)}}
# How a record starts: `---` on the first line that is not blank. Anything else after the dashes is a mistake
# if the next line gives a key of a record. As mif_frontmatter::opens_with_frontmatter.
OPENING = re.compile(r"""(?:[ \t\f\v]*[\r\n])*---(?:[ \t\f\v]*[\r\n]
    |[^\r\n]*[\r\n](?:[ \t\f\v]*[\r\n])*["']*(?:@?id|@?type|@context|conceptType)["']*[ \t]*:)""".replace("\n    ", ""))


class Unreadable(Exception):
    """A folder, file or front matter that cannot be read. The check stops."""


class Loader(yaml.SafeLoader):
    """Reads plain values as the MIF tools do: `yes`, `010`, `12:30` and dates are text."""

    def construct_mapping(self, node, deep=False):
        """A mapping as in JSON, with text for keys. A repeated key is an error."""
        fields = {}
        for key_node, value_node in node.value:
            key = self.construct_object(key_node, deep=True)
            if key is None or isinstance(key, (list, dict)):
                raise ConstructorError(None, None, "a field has no name", key_node.start_mark)
            key = shown(key)
            if key in fields:
                raise ConstructorError(None, None, f"{key} is stated twice", key_node.start_mark)
            fields[key] = self.construct_object(value_node, deep=deep)
        return fields

    def scan_to_next_token(self):
        """Skips a tab between two parts of a line, as the MIF tools do."""
        super().scan_to_next_token()
        while self.peek() == "\t" and (self.flow_level or not self.allow_simple_key):
            self.forward()
            super().scan_to_next_token()

    def construct_tagged(self, suffix, node):
        """A value with a tag of its own, such as `!foo 5`: a set of fields with the tag as its only name."""
        plain = {yaml.ScalarNode: "scalar", yaml.SequenceNode: "seq", yaml.MappingNode: "map"}[type(node)]
        tag = self.resolve(type(node), node.value, (not node.style, False)) if plain == "scalar" else f"tag:yaml.org,2002:{plain}"
        value = type(node)(tag, node.value, node.start_mark, node.end_mark)
        return {f"!{suffix}": self.construct_object(value, deep=True)}

    def construct_number(self, node):
        """A number that JSON can hold: `.inf` is nothing, and one that is too large for a decimal stays text."""
        text = node.value
        if WHOLE.fullmatch(text):
            if not -2**63 <= int(text, 0) < 2**64:
                raise ConstructorError(None, None, f"{text} is too large", node.start_mark)
            return int(text, 0)
        if text.lower().endswith(("inf", "nan")):
            return None
        return float(text) if math.isfinite(float(text)) else text


WHOLE = re.compile(r"[-+]?(?:0|[1-9][0-9]*|0x[0-9a-fA-F]+|0o[0-7]+|0b[01]+)")
DECIMAL = re.compile(r"[-+]?(?:(?:\.[0-9]+|[0-9]+\.[0-9]*)(?:[eE][-+]?[0-9]+)?|[0-9]+[eE][-+]?[0-9]+)|[-+]?\.(?:inf|Inf|INF)|\.(?:nan|NaN|NAN)")
NUMBER = "tag:mif,number"
Loader.yaml_implicit_resolvers = {}
Loader.add_implicit_resolver("tag:yaml.org,2002:null", re.compile("^(?:~|null|Null|NULL|)$"), ["~", "n", "N", ""])
Loader.add_implicit_resolver("tag:yaml.org,2002:bool", re.compile("^(?:true|True|TRUE|false|False|FALSE)$"), list("tTfF"))
Loader.add_implicit_resolver(NUMBER, re.compile(f"^(?:{WHOLE.pattern}|{DECIMAL.pattern})$"), list("-+.0123456789"))
Loader.add_constructor(NUMBER, Loader.construct_number)
for name in ("timestamp", "binary"):
    Loader.add_constructor(f"tag:yaml.org,2002:{name}", Loader.construct_yaml_str)
for name, as_what in (("set", Loader.construct_yaml_map), ("omap", Loader.construct_yaml_seq)):
    Loader.add_constructor(f"tag:yaml.org,2002:{name}", as_what)
Loader.add_multi_constructor("!", Loader.construct_tagged)


def load(path, text=None):
    """The YAML of a file, or of the part of it given as `text`."""
    try:
        data = yaml.load(path.read_text(encoding="utf-8-sig") if text is None else text, Loader)
        json.dumps(data, ensure_ascii=False).encode()  # refuses a value inside itself, and half a character
        return data
    except (OSError, ValueError, KeyError, yaml.YAMLError) as error:  # KeyError: `!!bool maybe`
        raise Unreadable(f"{path}: {error}") from error


def load_as(path, shape):
    """The YAML of a file that must have this shape."""
    data = load(path)
    for error in Draft202012Validator(shape).iter_errors(data):
        where = ".".join(str(p) for p in error.absolute_path)
        raise Unreadable(f"{path}: {where + ': ' if where else ''}{error.message}")
    return data


def markdown_files(folder):
    """Every Markdown file below a folder. A folder that cannot be listed stops the check."""
    def stop(error):
        raise Unreadable(error) from error

    found = []
    for place, folders, files in os.walk(folder, onerror=stop):
        links = [name for name in folders if (Path(place) / name).is_symlink()]  # not followed, so read as files
        found += [Path(place) / name for name in files + links if name.endswith(".md")]
    return sorted(found)


def shown(value):
    """A value as a person would write it."""
    if value is None:
        return "nothing"
    return value if isinstance(value, str) else as_json(value)


def as_json(value):
    if isinstance(value, dict):
        return "{" + ",".join(f"{as_json(k)}:{as_json(v)}" for k, v in value.items()) + "}"
    if isinstance(value, list):
        return "[" + ",".join(map(as_json, value)) + "]"
    if isinstance(value, float):  # as the Rust command writes it: 0.00001 and 1e-7
        small = 1e-5 <= abs(value) < 1e-4
        return f"{Decimal(repr(value)):f}" if small else repr(value).replace("e-0", "e-")
    return json.dumps(value, ensure_ascii=False)


def rows(entity, name):
    """The entries of a list attribute. The schema check reports an entry that has no fields."""
    value = entity.get(name)
    return [v if isinstance(v, dict) else {} for v in value] if isinstance(value, list) else []


def text_of(fields, name):
    value = fields.get(name)
    return value if isinstance(value, str) else ""


def space_key(path):
    """A namespace without the underscore of a base-type root."""
    root, slash, rest = path.partition("/")
    return (root[1:] if root in ROOTS else root) + slash + rest


def link_token(name, prefix=None):
    """The form in which a record writes a relationship type of .mif/config.yaml (SPECIFICATION.md 8.1.1)."""
    token = re.sub(r"(?<!^)(?=[A-Z])", "-", name).lower()
    return f"{prefix}:{token}" if prefix else token


def config_links(folder):
    """The relationship types that the nearest .mif/config.yaml at or above `folder` declares, with their inverses."""
    folder = Path(folder).resolve()
    for place in (folder, *folder.parents):
        path = place / ".mif" / "config.yaml"
        if path.is_file():
            declared = (load_as(path, CONFIG) or {}).get("relationship_types") or []
            return {link_token(t[key], t.get("namespace")) for t in declared for key in ("name", "inverse") if t.get(key)}
    return set()


def same_value(value):
    """A value to compare: the order of the names in `from` and `to` means nothing."""
    return sorted(value) if isinstance(value, list) else value


class Ontologies:
    def __init__(self, folder):
        self.files = {}
        for path in sorted(Path(folder).glob("*.ontology.yaml")):
            data = load_as(path, ONTOLOGY)
            for name in ("relationships", "traits"):  # a name with nothing after it is a definition without fields
                data[name] = {key: value or {} for key, value in (data.get(name) or {}).items()}
            oid = data["ontology"]["id"]
            if oid in self.files:
                raise Unreadable(f"{path}: another file in the folder also holds the ontology {oid}")
            self.files[oid] = data
        if not self.files:
            raise Unreadable(f"no *.ontology.yaml in {folder}")
        self.chains = {}

    def chain(self, oid):
        if oid in self.chains:
            return self.chains[oid]
        merged = {"types": {}, "traits": {}, "spaces": set(), "missing": []}
        seen = set()

        def spaces(tree, prefix=""):
            for name, node in (tree or {}).items():
                path = f"{prefix}{name}"
                merged["spaces"].add(space_key(path))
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
            merged["traits"].update(data.get("traits") or {})
            spaces(data.get("namespaces"))

        visit(oid)
        merged["rels"], merged["conflicts"] = self.relationships(oid, seen)
        self.chains[oid] = merged
        return merged

    def stated(self, oid, name, field, path=()):
        """The nearest ontologies that state a field of a relationship, with what each one says."""
        data = self.files.get(oid)
        if data is None or oid in path:
            return {}
        own = (data.get("relationships") or {}).get(name) or {}
        if field in own:
            return {oid: own[field]}
        found = {}
        for parent in data["ontology"].get("extends") or []:
            found.update(self.stated(parent, name, field, (*path, oid)))
        # One that another of them extends is further away, so it does not count.
        return {o: v for o, v in found.items() if not any(self.extends(other, o) for other in found if other != o)}

    def extends(self, oid, ancestor):
        todo, seen = [oid], set()
        while todo:
            here = todo.pop()
            if here not in seen and here in self.files:
                seen.add(here)
                todo += self.files[here]["ontology"].get("extends") or []
                if ancestor in (self.files[here]["ontology"].get("extends") or []):
                    return True
        return False

    def relationships(self, oid, members):
        """Each relationship of the chain, field by field, and the fields that unrelated parents state differently."""
        fields = defaultdict(set)
        for member in members & set(self.files):
            for name, rel in (self.files[member].get("relationships") or {}).items():
                fields[name] |= set(rel or {})
        rels, conflicts = {name: {} for name in fields}, []
        for name in sorted(fields):
            for field in sorted(fields[name]):
                stated = self.stated(oid, name, field)
                values = [same_value(v) for v in stated.values()]
                if any(v != values[0] for v in values):
                    conflicts.append((name, field, sorted(stated)))
                elif stated:
                    rels[name][field] = next(iter(stated.values()))
        return rels, conflicts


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
    for name, field, parents in chain["conflicts"]:
        out.append(f"relationship {name}: {field} differs between {' and '.join(parents)}; state it here")
    return [f"ontology {oid}: {line}" for line in out]


def read(path):
    """The front matter of a record, or None for a file that is no record."""
    try:
        text = path.read_bytes().decode("utf-8-sig")
    except (OSError, UnicodeDecodeError) as error:
        raise Unreadable(f"{path}: {error}") from error
    text = re.sub("\r+\n", "\n", text)
    if not OPENING.match(text):
        return None
    front = re.match(r"---\n(.*?\n)---", text, re.DOTALL)
    if front is None:
        raise Unreadable(f"{path}: the front matter must start on the first line with --- and end with ---")
    doc = load(path, front[1])
    if not isinstance(doc or {}, dict):
        raise Unreadable(f"{path}: the front matter is not a set of fields")
    if doc is None or "id" not in doc:
        return None
    if not isinstance(doc["id"], str):
        raise Unreadable(f"{path}: the id is not text")
    return doc


def tidy(doc):
    """Takes out what has the wrong shape, so that the other checks can go on. Returns what it found."""
    out = []
    for name in ("entity", "ontology"):
        if not isinstance(doc.get(name, {}), (dict, type(None))):
            out.append(f"{name} is not a set of fields")
            doc[name] = {}
    links = [] if doc.get("relationships") is None else doc["relationships"]
    fine = [link for link in links if isinstance(link, dict) and text_of(link, "type") and text_of(link, "target")
            ] if isinstance(links, list) else []
    doc["_links_wrong"] = fine != links
    doc["relationships"] = fine
    return out


def root_of(path, folder):
    """The root of the bundle that holds a file: the folder with its .mif folder, or else the folder to check."""
    return next((place for place in Path(path).resolve().parents if (place / ".mif").is_dir()), Path(folder))


def follow(target, path, root, files, ids):
    """The file of the record that a target names, by address or by path (SPECIFICATION.md 5.3), or None."""
    if target.lower().startswith("urn:mif:"):
        return ids.get(target.lower())
    try:
        place = root / target.lstrip("/") if target.startswith("/") else Path(path).parent / target
        return files.get(place.resolve(strict=True))
    except (OSError, ValueError):
        return None


def wrong_ends(types, rel, ends):
    out = []
    for side, end in zip(("from", "to"), ends, strict=True):
        allowed = set(rel.get(side) or [])
        if allowed and not allowed & ancestors(types, end):
            out.append(f"{side} may not be {end}; allowed: {', '.join(sorted(allowed))}")
    return out


def check_document(doc, onts, docs, declared=frozenset()):
    out = []
    ref, entity = doc.get("ontology") or {}, doc.get("entity") or {}
    oid = text_of(ref, "id")
    if oid not in onts.files:
        return [f"ontology {shown(ref.get('id'))} is not loaded"]
    chain, kind = onts.chain(oid), text_of(entity, "entity_type")
    have = onts.files[oid]["ontology"]["version"]
    if str(ref.get("version")) not in (str(have), "latest"):
        out.append(f"names ontology version {ref.get('version')}, but {have} is loaded")
    if space_key(str(doc.get("namespace", ""))) not in chain["spaces"]:
        out.append(f"namespace {doc.get('namespace')} is not declared")
    spec = chain["types"].get(kind)
    if spec is None:
        return out + [f"entity type {shown(entity.get('entity_type'))} is not defined"]
    if doc.get("type") != spec["base"]:
        out.append(f"type is {doc.get('type')}, but {kind} is {spec['base']}")
    schemas = [{"type": "object", **(spec.get("schema") or {})}]
    for trait in spec.get("traits") or []:
        own = (spec.get("schema") or {}).get("properties") or {}
        fields = (chain["traits"].get(trait) or {}).get("fields") or {}
        schemas.append({"type": "object", "properties": {k: v for k, v in fields.items() if k not in own}})
        for need in (chain["traits"].get(trait) or {}).get("requires") or []:
            if not doc.get(need):
                out.append(f"trait {trait} needs {need}")
    fields = {"name", "entity_type", "entity_id"}.union(*(s.get("properties") or {} for s in schemas))
    for extra in sorted(set(entity) - fields):
        out.append(f"attribute {extra} is not defined for {kind}")
    for schema in schemas:
        try:
            Draft202012Validator.check_schema(schema)
            errors = list(Draft202012Validator(schema, format_checker=FORMATS).iter_errors(entity))
        except (SchemaError, Unresolvable):
            out.append(f"the schema of {kind} is not valid, so its values are not checked")
            continue
        for error in errors:
            where = ".".join(str(p) for p in error.absolute_path) or "entity"
            out.append(f"{where}: {error.message}")
    for link in doc.get("relationships") or []:
        name, target = link.get("type"), docs.get(link["_to"])
        rel = chain["rels"].get(name)
        if rel is None and name not in CORE_LINKS | declared:
            out.append(f"relationship {name} is not declared")
            continue
        if target is None:
            continue  # check_processes names it
        ends = (kind, text_of(target.get("entity") or {}, "entity_type"))
        wrong = wrong_ends(chain["types"], rel or {}, ends)
        if wrong and rel.get("symmetric") and not wrong_ends(chain["types"], rel, ends[::-1]):
            wrong = []
        out += [f"{name}: {line}" for line in wrong]
    return out


def check_processes(docs):
    """Rules that need the whole set of records, not one document."""
    out = []
    links = defaultdict(list)
    for path, doc in docs.items():
        for link in doc["relationships"]:
            if link["_to"]:
                links[(path, link["type"])].append(link["_to"])

    def kind(path):
        return text_of(docs[path].get("entity") or {}, "entity_type")

    def eid(path):
        return text_of(docs[path].get("entity") or {}, "entity_id") or docs[path]["_urn"]

    first, by_id = {}, {}
    for path, doc in docs.items():
        ref = text_of(doc.get("entity") or {}, "entity_id")
        for name, value in (("id", doc["_urn"]), ("entity_id", ref)):
            if not value:
                out.append(f"{path}: has no entity_id")
            elif (name, value) in first:
                out.append(f"{path}: {name} {value.removeprefix('urn:mif:')} is also in {first[name, value]}")
            else:
                first[name, value] = path
        if ref:
            by_id[ref] = doc
    handlers = defaultdict(list)  # the activities that handle the exceptions of each step
    for path in [p for p in docs if kind(p) == "process-exception"]:
        for step in links[(path, "exception-of")]:
            handlers[step] += links[(path, "handled-by-activity")]
    for path, doc in docs.items():
        entity = doc.get("entity") or {}
        k = text_of(entity, "entity_type")

        def bad(text, path=path):
            out.append(f"{path}: {text}")

        if doc["_links_wrong"]:
            bad("has a relationship without a type and a target")
        for link in doc["relationships"]:
            if not link["_to"]:
                bad(f"{link['type']}: target {link['target']} is not in the set")
        if k == "process-definition":
            parts = [t for t in links[(path, "has-element")]]
            flow = [p for p in parts if kind(p) in FLOW]
            events = [p for p in flow if kind(p) == "process-event"]
            starts = [p for p in events if docs[p]["entity"].get("event_position") == "start"]
            ends = {p for p in events if docs[p]["entity"].get("event_position") == "end"}
            if not links[(path, "process-owned-by")]:
                bad("has no process-owned-by link")
            if text_of(entity, "flow_style") in ("", "ordered") and parts:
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
                    todo += links[(here, "followed-by")] + handlers[here]
                for p in flow:
                    if starts and p not in seen:
                        bad(f"{eid(p)} cannot be reached from a start event")
                    if p in ends and links[(p, "followed-by")]:
                        bad(f"{eid(p)} is an end event but leads on")
                    if p not in ends and not links[(p, "followed-by")]:
                        bad(f"{eid(p)} leads nowhere and is not an end event")
                for p in sorted(seen - set(parts)):
                    bad(f"{eid(p)} is in the flow but is not an element")
        if k == "decision-point" and entity.get("direction") == "split":
            outcomes = {shown(o.get("target_id")) for o in rows(entity, "outcomes")}
            linked = {eid(t) for t in links[(path, "followed-by")]}
            if len(rows(entity, "outcomes")) < 2:
                bad("is a split with fewer than two outcomes")
            named_twice = Counter(shown(o.get("target_id")) for o in rows(entity, "outcomes"))
            for target in sorted(t for t in named_twice if named_twice[t] > 1):
                if entity.get("gateway_kind") in ("parallel", "inclusive"):
                    bad(f"more than one outcome leads to {target}, so it can run more than once")
            for missing in sorted(outcomes - linked):
                bad(f"outcome target {missing} has no followed-by link")
            for extra in sorted(linked - outcomes):
                bad(f"followed-by link to {extra} has no outcome")
        if k == "process-activity":
            if not links[(path, "activity-performed-by")]:
                bad("has no activity-performed-by link")
            if entity.get("activity_type") == "subprocess" and not links[(path, "decomposed-as")]:
                bad("is a subprocess with no decomposed-as link")
        needs_evidence = k in ELEMENTS | {"process-definition", "process-rule"}
        if needs_evidence and entity.get("status") not in ("draft", "proposed") and not links[(path, "evidenced-by")]:
            bad("is past draft but has no evidenced-by link")
        if k == "source-disagreement":
            for ref in [shown(claim.get("evidence_id")) for claim in rows(entity, "claims")]:
                if ref not in by_id:
                    bad(f"claim names evidence {ref}, which is not in the set")
                elif text_of(by_id[ref].get("entity") or {}, "entity_type") not in ("evidence-item", "process-run"):
                    bad(f"claim names {ref}, which is no evidence or run")
            if entity.get("resolution_state") != "open" and not links[(path, "decided-by")]:
                bad("is settled but has no decided-by link")
        if k == "process-rule":
            named = entity.get("applies_to_ids")
            for ref in [shown(ref) for ref in named] if isinstance(named, list) else []:
                if ref not in by_id:
                    bad(f"applies to {ref}, which is not in the set")
        if k == "process-run":
            for share in rows(entity, "outcome_shares"):
                point = by_id.get(text_of(share, "decision_id"), {}).get("entity") or {}
                if shown(share.get("outcome_label")) not in [shown(o.get("label")) for o in rows(point, "outcomes")]:
                    bad(f"share names {shown(share.get('decision_id'))} {shown(share.get('outcome_label'))}, "
                        "which is no outcome")
        if k == "automation-specification":
            source = text_of(entity, "source_definition_id")
            made_from = shown(entity.get("source_definition_version"))
            now = shown((by_id.get(source, {}).get("entity") or {}).get("definition_version"))
            if now == "nothing" or made_from != now:
                bad(f"was made from {source or 'nothing'} version {made_from}; the set holds {now}")
            paths = [case.get("expected_path") for case in rows(entity, "test_cases")]
            for ref in [ref for path in paths if isinstance(path, list) for ref in path]:
                if shown(ref) not in by_id:
                    bad(f"a test case passes through {shown(ref)}, which is not in the set")
        if k == "automation-specification" and entity.get("status") in ("approved", "running"):
            for need in ("based-on-assessment", "process-owned-by", "automates"):
                if not links[(path, need)]:
                    bad(f"is {entity['status']} but has no {need} link")
            if not rows(entity, "test_cases"):
                bad(f"is {entity['status']} but has no test cases")
    return out


def run(ontology_dir, folders):
    onts = Ontologies(ontology_dir)
    problems = []
    docs, ids, files, roots, read_before, links_near = {}, {}, {}, {}, set(), functools.cache(config_links)
    for folder in folders:
        count = 0
        for path in markdown_files(folder):
            doc = read(path)
            if doc is None:
                continue
            count += 1
            place = path.parent.resolve() / path.name  # one file, however its folder is written
            if place in read_before:
                continue
            read_before.add(place)
            problems += [f"{path}: {line}" for line in tidy(doc)]
            doc["_urn"] = f"urn:mif:{doc['id']}".lower()
            docs[str(path)], roots[str(path)] = doc, root_of(path, folder)
            ids[doc["_urn"]] = files[path.resolve()] = str(path)
        if not count:
            raise Unreadable(f"no MIF documents in {folder}")
    for path, doc in docs.items():
        for link in doc["relationships"]:
            link["_to"] = follow(link["target"], path, roots[path], files, ids)
    for oid in sorted({text_of(d.get("ontology") or {}, "id") for d in docs.values()} & set(onts.files)):
        problems += check_ontology(oid, onts.files[oid], onts.chain(oid))
    for path, doc in docs.items():
        problems += [f"{path}: {line}" for line in check_document(doc, onts, docs, links_near(Path(path).parent))]
    return problems + check_processes(docs), len(docs)


def main():
    parser = argparse.ArgumentParser(description="Check MIF process records against their ontology.")
    parser.add_argument("--ontologies", default=".mif/ontologies")
    parser.add_argument("folders", nargs="+", metavar="FOLDER")
    args = parser.parse_args()
    try:
        problems, count = run(args.ontologies, args.folders)
    except Unreadable as error:
        print(f"The check could not run: {error}", file=sys.stderr)
        return 2
    for line in problems:
        print(line)
    print(f"{count} documents checked, {len(problems)} problems")
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main())
