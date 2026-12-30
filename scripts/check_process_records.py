#!/usr/bin/env python3
"""Check MIF documents against their ontology, and process records as a graph.

  python3 scripts/check_process_records.py [--ontologies DIR] FOLDER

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
  matched by a link, a test of an outcome that names one work output of an
  earlier step and a value it can have, no two outcomes with the same test where only one is taken, one performer or more for each activity, an owner, evidence
  and its level for each element past draft, a level that the evidence can bear, shares that name real outcomes, an automation made from
  the current version, and an assessment and owner behind each approved automation.

The Rust command `business-process read` reads the records, so this needs cargo, PyYAML and jsonschema. It changes no record. Exit status: 0 no problems, 1 problems,
2 wrong use or the check could not run, 5 writing the result failed.
"""
import argparse
import functools
import io
import json
import os
import re
import subprocess
import sys
from collections import Counter, defaultdict
from decimal import Decimal
from pathlib import Path

import yaml
from jsonschema import Draft202012Validator, SchemaError
from referencing.exceptions import Unresolvable
from yaml.constructor import ConstructorError

ROOT = Path(__file__).resolve().parent.parent
ELEMENTS = {"process-activity", "decision-point", "process-event", "process-exception"}
FLOW = {"process-activity", "decision-point", "process-event"}
# The kinds of source that show what happened, and not what someone said or wrote
OBSERVED = ("in-person-observation", "event-log", "desktop-observation")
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
        "relationships": named(**{"from": TEXTS, "to": TEXTS, "symmetric": {"type": ["boolean", "null"]}}),
        "traits": named(requires=TEXTS, fields=PART),
        "namespaces": {"$ref": "#/$defs/spaces"}}}
CONFIG = {**PART, "properties": {"relationship_types": rows_of(["name"], name=TEXT, namespace=SOME_TEXT, inverse=SOME_TEXT)}}

class Unreadable(Exception):
    """A folder, file or front matter that cannot be read. The check stops."""


class Loader(yaml.SafeLoader):
    """Reads an ontology or a configuration: `yes`, `12:30` and dates are text, and each name is text, stated once."""

    def construct_mapping(self, node, deep=False):
        names = [key.value for key, _ in node.value]
        for key, _ in node.value:
            if not isinstance(key, yaml.ScalarNode) or names.count(key.value) > 1:
                raise ConstructorError(None, None, f"{key.value} is no name, or is stated twice", key.start_mark)
            if key.value == "<<":  # kept as a name, it would hide the rules that it stands for
                raise ConstructorError(None, None, "a merge with << is not read here", key.start_mark)
        return {key.value: self.construct_object(value, deep=deep) for key, value in node.value}


# A tag such as !!timestamp or !!pairs has no meaning here, and is refused.
Loader.yaml_constructors = {tag: Loader.yaml_constructors[tag] for tag in (
    None, *(f"tag:yaml.org,2002:{kind}" for kind in ("null", "bool", "int", "float", "str", "seq", "map")))}
# The same words as in a record that `business-process read` reads. There too, no number and infinity give null.
# The two differ only in numbers that are too large for 64 bits.
Loader.yaml_implicit_resolvers = {}
for tag, pattern, start in (("null", r"~|null|Null|NULL||[-+]?\.(?:inf|Inf|INF)|\.(?:nan|NaN|NAN)", ["~", "n", "N", "", *"-+."]),
                            ("bool", "true|True|TRUE|false|False|FALSE", list("tTfF")),
                            ("int", "[-+]?(?:0|[1-9][0-9]*|0x[0-9a-fA-F]+|0o[0-7]+|0b[01]+)", "-+0123456789"),
                            ("float", r"[-+]?(?:(?:[0-9]+\.[0-9]*|\.[0-9]+)(?:[eE][-+]?[0-9]+)?|[0-9]+[eE][-+]?[0-9]+)", "-+.0123456789")):
    Loader.add_implicit_resolver(f"tag:yaml.org,2002:{tag}", re.compile(f"^(?:{pattern})$"), list(start))


def bounded(data):
    """The data, if it is of a size to check. An alias can make a part that holds itself, or a small file that grows."""
    todo, count = [(data, 0)], 0
    while todo:
        part, depth = todo.pop()
        count += 1
        if depth > 50 or count > 100_000:  # the largest published ontology has a depth of 10 and 1,164 parts
            raise ValueError("it is too large or nested too deeply, or a part of it holds itself")
        inner = part.values() if isinstance(part, dict) else part if isinstance(part, list) else ()
        todo += [(one, depth + 1) for one in inner]
    return data


def load(path):
    try:
        return bounded(yaml.load(path.read_text(encoding="utf-8-sig"), Loader))
    except RecursionError:
        raise Unreadable(f"{path}: it is nested too deeply") from None
    except (OSError, ValueError, LookupError, TypeError, yaml.YAMLError) as error:
        raise Unreadable(f"{path}: {error}") from error


def load_as(path, shape):
    """The YAML of a file that must have this shape."""
    data = load(path)
    error = next(Draft202012Validator(shape).iter_errors(data), None)
    if error:
        where = ".".join(str(p) for p in error.absolute_path)
        raise Unreadable(f"{path}: {where + ': ' if where else ''}{error.message}")
    return data


@functools.cache
def command():
    """Builds the business-process command once and returns its path."""
    try:
        built = subprocess.run(["cargo", "build", "--quiet", "--locked", "--message-format", "json-render-diagnostics"],
                               cwd=ROOT, check=True, stdout=subprocess.PIPE, text=True).stdout
    except (OSError, subprocess.CalledProcessError) as error:
        raise Unreadable(f"the business-process command could not be built: {error}") from error
    made = [json.loads(line).get("executable") for line in built.splitlines() if line.startswith("{")]
    return next(path for path in made if path)


def read_records(folder):
    """The records of a folder as the Rust command reads them, so that there is one reader and not two."""
    done = subprocess.run([command(), "read", "--", str(folder)], capture_output=True, encoding="utf-8", check=False)
    if done.returncode:
        raise Unreadable(done.stderr.strip())
    return json.loads(done.stdout)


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


def comparable(name):
    """The name of a step in the form in which two are compared: an address without capitals."""
    return name.lower() if name.lower().startswith("urn:mif:") else name


def space_key(path):
    """A namespace without the underscore of a base-type root."""
    root, slash, rest = path.partition("/")
    return (root[1:] if root in ROOTS else root) + slash + rest


def link_token(name, prefix=None):
    """The form in which a record writes a relationship type of .mif/config.yaml (SPECIFICATION.md 8.1.1)."""
    token = re.sub(r"(?<!^)(?=[A-Z])", "-", name).lower()
    return f"{prefix}:{token}" if prefix else token


def config_links(folder):
    """The relationship types that the bundle of `folder` declares, with their inverses. Its root is the nearest folder with a .mif."""
    folder = Path(folder).resolve()
    for place in (folder, *folder.parents):
        path = place / ".mif" / "config.yaml"
        if path.parent.is_dir():
            if not path.is_file():
                break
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


def check_ontology(data, chain):
    """(code, place, message) for each problem. A rule that the shared cases of MIF do not have gives no code."""
    out = [("ontology-not-found", f"ontology.extends[{i}]", f"extends {m}, which is not in the folder")
           for i, m in enumerate(chain["missing"])]
    types = chain["types"]
    for t in data.get("entity_types") or []:
        for trait in t.get("traits") or []:
            if trait not in chain["traits"]:
                out.append((None, "", f"type {t['name']}: trait {trait} is not defined"))
        required = set((t.get("schema") or {}).get("required") or [])
        for parent in t.get("subtype_of") or []:
            if parent not in types:
                out.append((None, "", f"type {t['name']}: parent type {parent} is not defined"))
                continue
            for field in (types[parent].get("schema") or {}).get("required") or []:
                if field not in required:
                    out.append((None, "", f"type {t['name']}: must require {field}, as {parent} does"))
        try:
            Draft202012Validator.check_schema({"type": "object", **(t.get("schema") or {})})
        except SchemaError as error:
            out.append((None, "", f"type {t['name']}: schema is not valid: {error.message}"))
    for name, rel in (data.get("relationships") or {}).items():
        for side in ("from", "to"):
            for end in rel.get(side) or []:
                if end not in types:
                    out.append((None, "", f"relationship {name}: {side} names {end}, which is not defined"))
    for name, field, parents in chain["conflicts"]:
        out.append(("relationship-conflict", f"relationships.{name}.{field}",
                    f"relationship {name}: {field} differs between {' and '.join(parents)}; state it here"))
    return out


def tidy(doc, targets):
    """Takes out what has the wrong shape, so that the other checks can go on. Returns what it found.

    `targets` has the file that each link leads to, or None."""
    out = []
    for name in ("entity", "ontology"):
        if not isinstance(doc.get(name, {}), (dict, type(None))):
            out.append(f"{name} is not a set of fields")
            doc[name] = {}
    links = [] if doc.get("relationships") is None else doc["relationships"]
    fine = [link for link in links if isinstance(link, dict) and text_of(link, "type") and text_of(link, "target")
            ] if isinstance(links, list) else []
    doc["_links_wrong"] = fine != links
    for at, (link, target) in enumerate(zip(links if isinstance(links, list) else [], targets, strict=True)):
        if isinstance(link, dict):
            link["_to"], link["_at"] = target, at
    doc["relationships"] = fine
    return out


def wrong_ends(types, rel, ends):
    out = []
    for side, role, end in zip(("from", "to"), ("source", "target"), ends, strict=True):
        allowed = set(rel.get(side) or [])
        if allowed and not allowed & ancestors(types, end):
            out.append((role, f"{side} may not be {end}; allowed: {', '.join(sorted(allowed))}"))
    return out


def check_document(doc, onts, docs, declared=frozenset()):
    """(code, place, message) for each problem, as in check_ontology."""
    out = []
    ref, entity = doc.get("ontology") or {}, doc.get("entity") or {}
    oid = text_of(ref, "id")
    if oid not in onts.files:
        return [("ontology-not-found", "ontology.id", f"ontology {shown(ref.get('id'))} is not loaded")]
    chain, kind = onts.chain(oid), text_of(entity, "entity_type")
    have = onts.files[oid]["ontology"]["version"]
    if str(ref.get("version")) not in (str(have), "latest"):
        out.append(("version-mismatch", "ontology.version", f"names ontology version {ref.get('version')}, but {have} is loaded"))
    if space_key(str(doc.get("namespace", ""))) not in chain["spaces"]:
        out.append(("undeclared-namespace", "namespace", f"namespace {doc.get('namespace')} is not declared"))
    spec = chain["types"].get(kind)
    if spec is None:
        return [*out, ("unknown-type", "entity.entity_type", f"entity type {shown(entity.get('entity_type'))} is not defined")]
    if doc.get("type") != spec["base"]:
        out.append(("wrong-base-type", "type", f"type is {doc.get('type')}, but {kind} is {spec['base']}"))
    schemas = [{"type": "object", **(spec.get("schema") or {})}]
    for trait in spec.get("traits") or []:
        own = (spec.get("schema") or {}).get("properties") or {}
        fields = (chain["traits"].get(trait) or {}).get("fields") or {}
        schemas.append({"type": "object", "properties": {k: v for k, v in fields.items() if k not in own}})
        for need in (chain["traits"].get(trait) or {}).get("requires") or []:
            if not doc.get(need):
                out.append(("missing-attribute", need, f"trait {trait} needs {need}"))
    fields = {"name", "entity_type", "entity_id"}.union(*(s.get("properties") or {} for s in schemas))
    for extra in sorted(set(entity) - fields):
        out.append(("undeclared-attribute", f"entity.{extra}", f"attribute {extra} is not defined for {kind}"))
    for schema in schemas:
        try:
            Draft202012Validator.check_schema(schema)
            errors = list(Draft202012Validator(schema, format_checker=FORMATS).iter_errors(entity))
        except (SchemaError, Unresolvable, RecursionError):  # the last for a schema that refers to itself
            out.append((None, "", f"the schema of {kind} is not valid, so its values are not checked"))
            continue
        for error in errors:
            where = ".".join(str(p) for p in error.absolute_path)
            if error.validator == "required" and not where:
                gone = next(name for name in error.validator_value if name not in entity and f"'{name}'" in error.message)
                out.append(("missing-attribute", f"entity.{gone}", f"entity: {error.message}"))
            else:
                out.append(("wrong-value", f"entity.{where}", f"{where or 'entity'}: {error.message}"))
    for link in doc.get("relationships") or []:
        name, target, place = link.get("type"), docs.get(link["_to"]), f"relationships[{link['_at']}]"
        rel = chain["rels"].get(name)
        if rel is None and name not in CORE_LINKS | declared:
            out.append(("undeclared-relationship", place, f"relationship {name} is not declared"))
            continue
        if target is None:
            continue  # check_processes names it
        ends = (kind, text_of(target.get("entity") or {}, "entity_type"))
        wrong = wrong_ends(chain["types"], rel or {}, ends)
        if wrong and rel.get("symmetric") and not wrong_ends(chain["types"], rel, ends[::-1]):
            wrong = []
        out += [(f"forbidden-{end}", place, f"{name}: {line}") for end, line in wrong]
    return out


def equal_tests(entity):
    """Outcomes that a program cannot choose between, where only one may be taken."""
    out, first = [], {}
    for outcome in rows(entity, "outcomes") if entity.get("gateway_kind") == "exclusive" else []:
        test, label = outcome.get("test"), shown(outcome.get("label"))
        if isinstance(test, dict):
            if not (text_of(test, "input") and text_of(test, "operator")) or test.get("value") is None:
                continue  # the schema check reports it
            same = meaning(test)
            if same in first:
                out.append(f"outcomes {first[same]} and {label} have the same test")
            first.setdefault(same, label)
    return out


def meaning(test):
    """What a test compares, equal for tests that mean the same: 1 is 1.0, and the order of a one-of list does not count."""
    def plain(value):
        # Whole numbers stay as they are written: a decimal number cannot tell two neighbours above 2^53 apart
        whole = isinstance(value, float) and value.is_integer()
        return as_json(int(value) if whole else value)

    value = test["value"]
    values = [plain(one) for one in value] if isinstance(value, list) else plain(value)
    if test["operator"] == "one-of" and isinstance(value, list):
        values = sorted(set(values))
    return as_json([test["input"], test["operator"], values])


def wrong_input(name, test, outputs, steps):
    """What is wrong with the input of a test, and with its value. `outputs` has those of each step that can give one."""
    named = [[o for o in of_step if o.get("label") == name] for of_step in outputs]
    if any(len(of_step) > 1 for of_step in named):
        return [f"{name}, which one step gives more than once"]
    # Several steps may give it, on two branches or in a loop, so every value of each is allowed.
    # Which of them ran last is not worked out here.
    named = [o for of_step in named for o in of_step]
    if not named:
        return [f"{name}, which no {steps} gives"]
    lists, value, out = [o.get("allowed_values") for o in named], test.get("value"), []
    if all(isinstance(one, list) for one in lists):
        allowed = [value for one in lists for value in one]
        # The limit of a comparison only has to lie between the values, so it need not be one of them
        is_limit = test.get("operator") in ("less", "greater", "between")
        for one in value if isinstance(value, list) else [value]:
            if isinstance(one, (int, float)):
                out.append(f"for {shown(one)}, but the allowed values of {name} are texts")
            elif isinstance(one, str) and not is_limit and one not in allowed:
                out.append(f"for {shown(one)}, which {name} cannot be")
        out += unmet(name, test, allowed)
    return out


def unmet(name, test, allowed):
    """A comparison with dates that no allowed value can meet, so the outcome is never chosen."""
    def is_date(one):  # dates in this form sort by time
        return isinstance(one, str) and re.fullmatch("[0-9]{4}-[0-9]{2}-[0-9]{2}", one) and FORMATS.conforms(one, "date")

    operator, value = test.get("operator"), test.get("value")
    limits = value if operator == "between" and isinstance(value, list) else [value]
    if operator not in ("less", "greater", "between") or len(limits) != 1 + (operator == "between"):
        return []
    if not all(map(is_date, limits)) or limits[0] > limits[-1]:
        return []  # the schema check or empty_range reports it
    low, high = limits[0], limits[-1]
    dates = [one for one in allowed if is_date(one)]
    if operator == "between":
        met, limit = any(low <= one <= high for one in dates), f"between {low} and {high}"
    elif operator == "less":
        met, limit = any(one < low for one in dates), f"less than {low}"
    else:
        met, limit = any(one > low for one in dates), f"greater than {low}"
    return [] if met else [f"{limit}, which no allowed value of {name} meets"]


def empty_range(test):
    value = test.get("value")
    if test.get("operator") != "between" or not isinstance(value, list) or len(value) != 2:
        return []
    low, high = value
    if all(isinstance(v, (int, float)) and not isinstance(v, bool) for v in value):
        empty = float(low) > float(high)  # as the Rust command compares them
    else:
        empty = all(isinstance(v, str) for v in value) and low > high
    return [f"between {shown(low)} and {shown(high)}, which holds nothing"] if empty else []


def wrong_tests(entity, processes):
    """What is wrong with the tests of a split. `processes` has, for each process that it is in, the work outputs
    that it can test and which steps give them. The schema check reports a test or value of the wrong shape."""
    out = equal_tests(entity)
    for outcome in rows(entity, "outcomes"):
        test = outcome.get("test")
        name = text_of(test, "input") if isinstance(test, dict) else ""
        if name:
            wrong = [line for process in processes for line in wrong_input(name, test, *process)]
            lines = [f"outcome {shown(outcome.get('label'))} tests {line}" for line in wrong + empty_range(test)]
            out += [line for line in dict.fromkeys(lines) if line not in out]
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
        if not ref:
            out.append(f"{path}: has no entity_id")
        if not doc["id"]:
            out.append(f"{path}: has no id")
        for name, value, key in (("id", doc["id"], doc["id"].lower()), ("entity_id", ref, ref)):
            if value and (name, key) in first:
                out.append(f"{path}: {name} {value} is also in {first[name, key]}")
            elif value:
                first[name, key] = path
        if ref:
            by_id[ref] = doc
    handlers = defaultdict(list)  # the activities that handle the exceptions of each step
    for path in [p for p in docs if kind(p) == "process-exception"]:
        for step in links[(path, "exception-of")]:
            handlers[step] += links[(path, "handled-by-activity")]
    ways = defaultdict(list)  # the steps that lead to each step
    for path in docs:
        for step in links[(path, "followed-by")] + handlers[path]:
            ways[step].append(path)

    def inputs(split):
        """The work outputs that a split can test, by step, and which steps these are, for each process that it is in."""
        before, todo, found = set(), list(ways[split]), []  # the steps that lead to the split, also by way of a loop
        while todo:
            here = todo.pop()
            if here not in before:
                before.add(here)
                todo += ways[here]
        processes = [p for p in docs if kind(p) == "process-definition" and split in links[(p, "has-element")]]
        for path in processes:
            parts = sorted(set(links[(path, "has-element")]))
            ordered = text_of(docs[path]["entity"], "flow_style") in ("", "ordered")
            steps = [p for p in parts if kind(p) == "process-activity" and (p in before or not ordered)]
            named = f"{'earlier ' if ordered else ''}step of the process" + (f" {eid(path)}" if len(processes) > 1 else "")
            found.append(([rows(docs[p]["entity"], "work_outputs") for p in steps], named))
        return found or [([], "step of the process")]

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
            targets = [shown(o.get("target_id")) for o in rows(entity, "outcomes")]
            outcomes = {comparable(name): name for name in reversed(targets)}  # by the form to compare, as first written
            linked = {comparable(name): name for name in map(eid, reversed(links[(path, "followed-by")]))}
            if len(rows(entity, "outcomes")) < 2:
                bad("is a split with fewer than two outcomes")
            named_twice = Counter(map(comparable, targets))
            for target in sorted(t for t in named_twice if named_twice[t] > 1 and t != "nothing"):
                if entity.get("gateway_kind") in ("parallel", "inclusive"):
                    bad(f"more than one outcome leads to {outcomes[target]}, so it can run more than once")
            for missing in sorted(outcomes.keys() - linked.keys()):
                bad(f"outcome target {outcomes[missing]} has no followed-by link")
            for extra in sorted(linked.keys() - outcomes.keys()):
                bad(f"followed-by link to {linked[extra]} has no outcome")
            for line in wrong_tests(entity, inputs(path)):
                bad(line)
        if k == "process-activity":
            if not links[(path, "activity-performed-by")]:
                bad("has no activity-performed-by link")
            if entity.get("activity_type") == "subprocess" and not links[(path, "decomposed-as")]:
                bad("is a subprocess with no decomposed-as link")
        needs_evidence = k in ELEMENTS | {"process-definition", "process-rule"}
        if needs_evidence and entity.get("status") not in ("draft", "proposed") and not links[(path, "evidenced-by")]:
            bad("is past draft but has no evidenced-by link")
        level = entity.get("evidence_level")
        if needs_evidence and entity.get("status") not in ("draft", "proposed") and level is None:
            bad("is past draft but has no evidence_level")
        behind = [docs[p].get("entity") or {} for p in links[(path, "evidenced-by")]]
        if level == "observed-in-practice" and not any(e.get("entity_type") == "process-run" or e.get("source_kind") in OBSERVED
                                                       for e in behind):
            bad("is observed-in-practice but links to no run, log or observation")
        if level == "quote-verified" and not any(text_of(e, "exact_quote").strip() for e in behind):
            bad("is quote-verified but links to no evidence with an exact_quote")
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


def against_ontologies(onts, docs):
    """(ontology or file, code, place, message) for each problem of the records and of the ontologies that they name."""
    found, links_near = [], functools.cache(config_links)
    for oid in sorted({text_of(d.get("ontology") or {}, "id") for d in docs.values()} & set(onts.files)):
        found += [(f"ontology {oid}", *problem) for problem in check_ontology(onts.files[oid], onts.chain(oid))]
    for path, doc in docs.items():
        found += [(path, *problem) for problem in check_document(doc, onts, docs, links_near(Path(path).parent))]
    return found


def read_set(folder):
    """The records of a folder by file, and what is wrong with their shape."""
    problems, docs = [], {}
    for record in read_records(folder):
        path, doc = record["path"], record["data"]
        problems += [f"{path}: {line}" for line in tidy(doc, record["targets"])]
        doc["_urn"] = f"urn:mif:{doc['id']}"
        docs[path] = doc
    return problems, docs


def run(ontology_dir, folder):
    onts = Ontologies(ontology_dir)
    problems, docs = read_set(folder)
    problems += [f"{where}: {text}" for where, _, _, text in against_ontologies(onts, docs)]
    return problems + check_processes(docs), len(docs)


def say(text, stream):
    """Whether the text could be written. If not, the stream is closed off, or Python fails again as it ends."""
    if stream is None:  # closed by the caller, who wants no output. The Rust command goes on too.
        return True
    try:
        print(text, file=stream, flush=True)
    except OSError:
        os.dup2(os.open(os.devnull, os.O_WRONLY), stream.fileno())
        return False
    return True


def main():
    parser = argparse.ArgumentParser(description="Check MIF process records against their ontology.")
    parser.add_argument("--ontologies", default=".mif/ontologies")
    parser.add_argument("folder", metavar="FOLDER")
    args = parser.parse_args()
    for stream in (sys.stdout, sys.stderr):
        if isinstance(stream, io.TextIOWrapper):
            stream.reconfigure(encoding="utf-8")  # as the Rust command writes, whatever the computer is set to
    try:
        problems, count = run(args.ontologies, args.folder)
    except Unreadable as error:
        return 2 if say(f"The check could not run: {error}", sys.stderr) else 5
    if not say("\n".join([*problems, f"{count} documents checked, {len(problems)} problems"]), sys.stdout):
        return 5
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main())
