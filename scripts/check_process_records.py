#!/usr/bin/env python3
"""Check MIF documents against their ontology, and process records as a graph.

  python3 scripts/check_process_records.py [--ontologies DIR] FOLDER

The MIF validators check the format of a document. They do not check it against
its ontology. This script loads the ontologies in DIR (default .mif/ontologies)
and checks:

- ontology, for each one that a document names and all that it extends: every trait, parent type, and relationship
  end it names exists, each schema in it is valid (a pattern or a reference is tried only when a record needs it),
  a subtype requires all that its parent requires, nothing extends itself, and nothing is in conflict: two traits of a type that define one
  attribute, or two unrelated parents that state one relationship or type hint.
- document: known entity type, right base type, declared namespace, right ontology
  version (`latest` is always right), unique entity_id, no unknown attribute, and values that fit the type's schema
  and its traits, and the MIF fields that these traits require.
- link: a declared relationship, allowed ends (a subtype stands for its parent, and a
  symmetric relationship may run either way), and a target that is in the set: a record, or an
  entity that a record or a file in the bundle's .mif/entities describes. The nine
  core types of MIF, and types declared in the bundle's .mif/config.yaml, need no
  declaration in the ontology.
- process: start and end events, every element reachable, every outcome of a split
  matched by a link, a test of an outcome that names one work output of an
  earlier step and a value it can have, no two outcomes with the same test where only one is taken, one performer or more for each activity, an owner, evidence
  and its level for each element past draft, a level that the evidence or the confirmations can bear, roles of the set behind each confirmation, a run whose version the process has or had, and whose counts fit together and name its
  activities, splits and outcomes, a log name that belongs to one activity, an automation made from the current version, an assessment and owner behind each approved automation, and actions that its tool rules make exact.

The Rust command `business-process check` holds the records to the same rules. docs/reference/two-checkers.md lists where the two differ.

The Rust command `business-process read` reads the records, so this needs cargo, PyYAML and jsonschema. It changes no record. Exit status: 0 no problems, 1 problems,
2 wrong use or the check could not run, 5 writing the result failed.
"""
import argparse
import copy
import functools
import io
import json
import operator
import os
import re
import string
import subprocess
import sys
from collections import Counter, defaultdict
from decimal import Decimal
from pathlib import Path

import yaml
from jsonschema import Draft202012Validator, FormatChecker, SchemaError
from jsonschema_specifications import REGISTRY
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
SYMMETRIC_CORE = {"relates-to", "conflicts-with"}
# What nobody can tell of a record while an ontology that its own one extends is not there
UNKNOWN = {"unknown-type", "undeclared-attribute", "undeclared-metadata", "undeclared-namespace", "undeclared-relationship"}
# A phrase of these words alone says no relationship (SPECIFICATION.md 10.8.8)
SMALL_WORDS = frozenset(["a", "an", "the", "am", "are", "be", "been", "being", "is", "was", "were", "did", "do", "does", "doing",
                         "done", "had", "has", "have", "having"])
# The metadata that every relationship takes; the schema of MIF has their form (SPECIFICATION.md 8.5)
WINDOW = {"validFrom", "validUntil"}
# The types whose content the rules for a process read. A record in .mif/entities has none of it.
NEEDS_RECORD = ELEMENTS | {"process-definition", "process-rule", "process-run", "process-measure", "work-commitment", "evidence-item",
                           "source-disagreement", "automation-assessment", "automation-specification"}
FORMATS = copy.deepcopy(Draft202012Validator.FORMAT_CHECKER)
# As MIF tools read it: a date alone, or with a time after `T` or a blank. Second 60 is a leap second.
DATE_TIME = re.compile(r"([0-9]{4}-[0-9]{2}-[0-9]{2})([Tt ]([01][0-9]|2[0-3]):[0-5][0-9]:([0-5][0-9]|60)([.][0-9]+)?"
                       r"([Zz]|[+-]([01][0-9]|2[0-3]):[0-5][0-9]))?")
NO_FORMATS = FormatChecker(formats=())
REFERENCE_ERRORS = (Unresolvable, RecursionError, TypeError, AttributeError, LookupError, ValueError)
# What jsonschema raises for a schema that it cannot use, and what to say of it. Its own texts are for programmers.
UNUSABLE = {SchemaError: "it is not valid", re.error: "it has a pattern that Python does not know",
            ArithmeticError: "it has a limit or a pattern that is too large to use",
            REFERENCE_ERRORS: "it has a reference that does not lead to a schema, or something is nested too deep"}
# The fields that a MIF document has by another one
GIVEN_BY = {"timestamp": ["modified", "created"], "description": ["summary", "description"]}
# These namespace roots mean the same with and without the underscore.
ROOTS = {"_semantic", "_episodic", "_procedural"}
# What the checks read of an ontology and of .mif/config.yaml. A part that is empty is null in YAML.
TEXT, SOME_TEXT, PART = {"type": "string", "minLength": 1}, {"type": ["string", "null"]}, {"type": ["object", "null"]}
TEXTS = {"type": ["array", "null"], "items": {"type": "string"}}


@FORMATS.checks("date-time")
def is_date_time(value):
    parts = DATE_TIME.fullmatch(value) if isinstance(value, str) else None
    return not isinstance(value, str) or bool(parts and FORMATS.conforms(parts[1], "date"))


def rows_of(required, **fields):
    """The shape of a list of definitions."""
    return {"type": ["array", "null"], "items": {"type": "object", "required": required, "properties": fields}}


def named(**fields):
    """The shape of definitions by name."""
    return {**PART, "additionalProperties": {**PART, "properties": fields}}


ONTOLOGY = {
    "type": "object", "required": ["ontology"], "$defs": {"spaces": named(children={"$ref": "#/$defs/spaces"})},
    "properties": {
        "ontology": {"type": "object", "required": ["id", "version"], "properties": {"id": TEXT, "version": TEXT, "extends": TEXTS}},
        "entity_types": rows_of(["name", "base"], name=TEXT, base=TEXT, traits=TEXTS, subtype_of=TEXTS,
                                schema={**PART, "properties": {"required": TEXTS, "properties": PART}}),
        "relationships": named(**{"from": TEXTS, "to": TEXTS, "symmetric": {"type": ["boolean", "null"]}, "metadata": PART,
                                  "phrases": {**PART, "additionalProperties": TEXTS}}),
        "traits": named(requires=TEXTS, extends=TEXTS, fields=PART),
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


def read_folder(folder):
    """The records and entities of a folder as the Rust command reads them, so that there is one reader and not two."""
    done = subprocess.run([command(), "read", "--", str(folder)], capture_output=True, encoding="utf-8", check=False)
    if done.returncode:
        raise Unreadable(done.stderr.strip())
    return json.loads(done.stdout)


def read_records(folder):
    return read_folder(folder)["records"]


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


def listed(entity, name):
    """The entries of a list attribute, whatever they are."""
    value = entity.get(name)
    return value if isinstance(value, list) else []


def results(work):
    """What an automated element gives, with the values that the process allows. The result of a decision has its name."""
    found = [(shown(one.get("label")), one.get("allowed_values")) for one in rows(work, "work_outputs")]
    if text_of(work, "direction") == "split":
        found.append((text_of(work, "name"), [one.get("label") for one in rows(work, "outcomes")]))
    return found


def unclear_results(work):
    """The results that two automated elements give with other values, so that nobody can tell which ones a step may use."""
    values, found = {}, set()
    for label, allowed in [one for entity in work for one in results(entity)]:
        allowed = {shown(one) for one in allowed} if isinstance(allowed, list) else None
        if values.setdefault(label, allowed) != allowed:
            found.add(f"automates work that gives {label} with different allowed values")
    return sorted(found)


def exact_actions(entity):
    """Where the exact form of the actions of an automation contradicts itself or the text for people."""
    limits = [("the threshold_test", (entity.get("approval") if isinstance(entity.get("approval"), dict) else {}).get("threshold_test"))]
    limits += [(f"the stop rule {shown(rule.get('label'))}", rule.get("test")) for rule in rows(entity, "stop_rules")]
    for name, test in limits:
        for line in empty_range(test) if isinstance(test, dict) else []:
            yield f"{name} tests {line}"
    rules = rows(entity, "tool_rules")
    for rule in rules:
        of = {"permit": "permitted_actions", "forbid": "forbidden_actions"}.get(text_of(rule, "rule"))
        if of and rule.get("action") not in listed(entity, of):
            yield f"has a tool rule for {shown(rule.get('action'))}, which is not in {of}"
    permits = [rule for rule in rules if rule.get("rule") == "permit"]
    for number, rule in enumerate(permits):
        if any((other.get("tool"), other.get("operation")) == (rule.get("tool"), rule.get("operation"))
               and other.get("effect") != rule.get("effect") for other in permits[:number]):
            yield f"has two rules for {shown(rule.get('operation'))} in {shown(rule.get('tool'))} with different effects"
    for step in rows(entity, "workflow_steps"):
        mine = [r for r in rules if (r.get("tool"), r.get("operation")) == (step.get("tool"), step.get("operation"))]
        name = f"{shown(step.get('operation'))} in {shown(step.get('tool'))}"
        said = {text_of(rule, "rule") for rule in mine}
        if "forbid" in said or "permit" not in said:
            yield f"has the step {name}, which its tool rules do not permit"
        # A rule that does not say what the operation changes counts as one that commits
        if any(rule.get("rule") == "permit" and text_of(rule, "effect") not in ("none", "read", "draft")
               for rule in mine):
            for key in listed(entity, "duplicate_key"):
                if key not in listed(step, "inputs"):
                    yield f"the step {name} commits, but {shown(key)} of the duplicate_key is none of its inputs"


def unfinished(entity):
    """What an automation still lacks before code can control it."""
    rules = rows(entity, "tool_rules")
    for of, kind in (("permitted_actions", "permit"), ("forbidden_actions", "forbid")):
        for action in listed(entity, of):
            if not any(rule.get("action") == action and rule.get("rule") == kind for rule in rules):
                yield f"has no tool rule to {kind} {shown(action)}"
    if any(rule.get("rule") == "permit" and rule.get("effect") is None for rule in rules):
        yield "has a tool rule that permits without an effect"
    if not listed(entity, "workflow_steps"):
        yield "has no workflow_steps"
    approval = entity.get("approval") if isinstance(entity.get("approval"), dict) else {}
    if approval.get("needed") != "none" and approval.get("approver_role") is None:
        yield "does not say which role approves"
    if approval.get("needed") == "above-threshold" and approval.get("threshold_test") is None:
        yield "has no threshold_test"


def comparable(name):
    """The name of a step in the form in which two are compared: an address without capitals."""
    return name.lower() if name.lower().startswith("urn:mif:") else name


def space_key(path):
    """A namespace without the underscore of a base-type root."""
    root, slash, rest = path.partition("/")
    return (root[1:] if root in ROOTS else root) + slash + rest


def link_token(name, prefix=None):
    """The form in which a record writes a relationship type of .mif/config.yaml (SPECIFICATION.md 8.1.1), as MIF tools make it.
    A name that has a prefix already gets no other one."""
    token = ""
    for letter in name if prefix is None or ":" in name else f"{prefix}:{name}":
        gap = letter.isspace() or letter == "_"
        if (gap or (letter in string.ascii_uppercase and token and not token.endswith(":"))) and not token.endswith("-"):
            token += "-"
        token += "" if gap else letter.lower()
    return token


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


def nearest(stating, above):
    """Those that no other one of them has above it. What these state holds; if it differs, that is a conflict."""
    return [one for one in stating if not any(one != by and one in above(by) for by in stating)]


def same(one, other):
    """Whether two parts of a definition say the same. For Python alone, true is 1, and `.nan` is not itself."""
    if one is other:
        return True
    if isinstance(one, dict) and isinstance(other, dict):
        return one.keys() == other.keys() and all(same(one[key], other[key]) for key in one)
    if isinstance(one, list) and isinstance(other, list):
        return len(one) == len(other) and all(map(same, one, other))
    return isinstance(one, bool) == isinstance(other, bool) and one == other


def read_part(definition):
    """What a check reads of an attribute: not its matches to outside terms (SPECIFICATION.md 10.8.9)."""
    return {key: value for key, value in definition.items() if key != "mappings"} if isinstance(definition, dict) else definition


def as_compared(key, value):
    """A statement in the form in which two are compared. For phrases, the order, capitals and spaces mean nothing."""
    if key[0] == "relationship" and key[2] == "phrases":
        return {way: sorted({" ".join(text.lower().split()) for text in texts or []}) for way, texts in value.items()}
    return value


def with_extended(traits, names):
    """The traits with these names, and all that they extend."""
    found, todo = [], list(names or [])
    while todo:
        name = todo.pop(0)
        if name in traits and name not in found:
            found.append(name)
            todo += traits[name].get("extends") or []
    return found


def attributes(chain, kind):
    """The definition of each attribute of an entity type, and the traits that differ on one, by attribute."""
    traits, spec = chain["traits"], chain["types"][kind]
    own = (spec.get("schema") or {}).get("properties") or {}
    found, conflicts, having = dict(own), {}, with_extended(traits, spec.get("traits"))
    for field in sorted({field for trait in having for field in traits[trait].get("fields") or {}} - set(own)):
        near = nearest([t for t in having if field in (traits[t].get("fields") or {})], lambda t: with_extended(traits, [t]))
        stated = [traits[trait]["fields"][field] for trait in near]
        if not all(same(read_part(one), read_part(stated[0])) for one in stated):
            conflicts[field] = sorted(near)
        found[field] = stated[0] if stated and field not in conflicts else {}
    return found, conflicts


class Ontologies:
    def __init__(self, folder):
        self.files = {}
        for path in sorted(path for path in Path(folder).glob("*") if path.suffix in (".yaml", ".yml")):
            data = load_as(path, ONTOLOGY)
            for name in ("relationships", "traits"):  # a name with nothing after it is a definition without fields
                data[name] = {key: value or {} for key, value in (data.get(name) or {}).items()}
            oid = data["ontology"]["id"]
            if oid in self.files:
                raise Unreadable(f"{path}: another file in the folder also holds the ontology {oid}")
            self.files[oid] = data
        if not self.files:
            raise Unreadable(f"no ontologies in '{folder}'")
        self.spaces = {oid: self.own_spaces(data.get("namespaces")) for oid, data in self.files.items()}
        self.stated = {oid: dict(self.statements(oid)) for oid in self.files}
        self.members, self.chain = functools.cache(self.members), functools.cache(self.chain)

    def parents(self, oid):
        return self.files[oid]["ontology"].get("extends") or []

    def members(self, oid):
        """The ontology and all that it extends, parents first. Each is read once, at its first place."""
        order, seen = [], set()

        def visit(name):
            if name in self.files and name not in seen:
                seen.add(name)
                for parent in self.parents(name):
                    visit(parent)
                order.append(name)

        visit(oid)
        return order

    def own_spaces(self, tree, prefix=""):
        """The namespaces that an ontology declares, by path. The two forms of a base-type root are one path."""
        found = {}
        for name, node in (tree or {}).items():
            found.setdefault(space_key(f"{prefix}{name}"), {}).update(node or {})
            for path, inner in self.own_spaces((node or {}).get("children"), f"{prefix}{name}/").items():
                found.setdefault(path, {}).update(inner)
        return found

    def statements(self, oid):
        """What an ontology itself says of its relationships and namespaces, by (kind, name, field)."""
        for name, rel in self.files[oid]["relationships"].items():
            for field, value in rel.items():
                if field in ("from", "to"):  # the order means nothing, and an empty list is a statement too
                    yield ("relationship", name, field), sorted(set(value or []))
                elif field not in ("description", "mappings") and value is not None:  # they change nothing for a record
                    yield ("relationship", name, field), value
        for path, node in self.spaces[oid].items():
            if node.get("type_hint") is not None:
                yield ("namespace", path, "type_hint"), node["type_hint"]

    def chain(self, oid):
        """What holds for the records of an ontology, with all that it extends."""
        members = self.members(oid)
        merged = {"types": {}, "traits": {}, "rels": {}, "conflicts": {}, "spaces": {p for m in members for p in self.spaces[m]},
                  "whole": all(parent in self.files for m in members for parent in self.parents(m))}
        for data in (self.files[member] for member in members):  # a later definition replaces an earlier one
            merged["types"].update({t["name"]: t for t in data.get("entity_types") or []})
            merged["traits"].update(data["traits"])
            merged["rels"].update({name: {} for name in data["relationships"]})
        for key in sorted({key for member in members for key in self.stated[member]}):
            near = nearest([m for m in members if key in self.stated[m]], self.members)
            values = [self.stated[one][key] for one in near]
            if not all(same(as_compared(key, value), as_compared(key, values[0])) for value in values):
                merged["conflicts"][key] = sorted(near)
            elif values and key[0] == "relationship":
                merged["rels"][key[1]][key[2]] = values[0]
        for kind in merged["types"]:
            merged["conflicts"].update({("type", kind, f): traits for f, traits in attributes(merged, kind)[1].items()})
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


def in_circles(traits):
    """The traits that extend themselves, directly or through others."""
    return {name for name in traits if name in with_extended(traits, traits[name].get("extends"))}


def check_circles(onts, oid):
    """What extends itself, so that nobody can tell what holds."""
    parents = [parent for parent in onts.parents(oid) if parent in onts.files]
    out = [(None, "", "extends itself")] if any(oid in onts.members(parent) for parent in parents) else []
    above = {name for parent in parents for name in in_circles(onts.chain(parent)["traits"])}
    return out + [(None, "", f"trait {name}: extends itself") for name in sorted(in_circles(onts.chain(oid)["traits"]) - above)]


def check_conflicts(onts, oid):
    """The conflicts that arise in this ontology. One that a parent has already is reported there, and only there, as in
    the checker of MIF: also if other traits or ontologies differ on the same field here."""
    out, above = [], {key for parent in onts.parents(oid) if parent in onts.files for key in onts.chain(parent)["conflicts"]}
    for (kind, name, field), sources in sorted(onts.chain(oid)["conflicts"].items()):
        between = " and ".join(sources)
        if (kind, name, field) in above:
            continue
        if kind == "type":
            out.append(("trait-conflict", f"entity_types.{name}.{field}",
                        f"type {name}: the traits {between} define {field} differently; define it in the type"))
        else:
            out.append((f"{kind}-conflict", f"{kind}s.{name}.{field}",
                        f"{kind} {name}: {field} differs between {between}; state it here"))
    return out


def unused_phrases(onts, oid, name):
    """The phrases of a relationship that a tool does not use, by their place in `phrases`, with the reason."""
    rel = onts.chain(oid)["rels"].get(name) or {}
    symmetric = name in SYMMETRIC_CORE or (name not in CORE_LINKS and rel.get("symmetric") is True)
    unused = {}
    for way, texts in (rel.get("phrases") or {}).items():
        if way == "backward" and symmetric:
            unused[way] = "a symmetric relationship has only 'forward'"
            continue
        for at, text in enumerate(texts or []):
            if SMALL_WORDS.issuperset(re.findall(r"[^\W_]+", text.lower())):
                unused[f"{way}[{at}]"] = f"the phrase '{text}' has no word that says a relationship"
    return unused


def check_phrases(onts, oid):
    """The phrases that no tool uses. One that a parent states is reported there, unless this ontology states its own."""
    out, parents = [], [parent for parent in onts.parents(oid) if parent in onts.files]
    for name, own in onts.files[oid]["relationships"].items():
        for place, reason in unused_phrases(onts, oid, name).items():
            if "phrases" in own or not any(place in unused_phrases(onts, parent, name) for parent in parents):
                out.append(("unusable-phrase", f"relationships.{name}.phrases.{place}", f"relationship {name}: {reason}"))
    return out


def check_ontology(onts, oid):
    """(code, place, message) for each problem. A rule that the shared cases of MIF do not have gives no code."""
    data, chain = onts.files[oid], onts.chain(oid)
    out = [("ontology-not-found", f"ontology.extends[{i}]", f"extends {parent}, which is not in the folder")
           for i, parent in enumerate(onts.parents(oid)) if parent not in onts.files]
    types, whole = chain["types"], chain["whole"]  # what an ontology that is not there defines, nobody can tell
    for t in data.get("entity_types") or []:
        for trait in t.get("traits") or []:
            if whole and trait not in chain["traits"]:
                out.append((None, "", f"type {t['name']}: trait {trait} is not defined"))
        required = set((t.get("schema") or {}).get("required") or [])
        for parent in t.get("subtype_of") or []:
            if whole and parent not in types:
                out.append((None, "", f"type {t['name']}: parent type {parent} is not defined"))
            for field in ((types.get(parent) or {}).get("schema") or {}).get("required") or []:
                if field not in required:
                    out.append((None, "", f"type {t['name']}: must require {field}, as {parent} does"))
        try:
            check_schema({"type": "object", **(t.get("schema") or {})})
        except SchemaError as error:
            out.append((None, "", f"type {t['name']}: schema is not valid: {error.message}"))
    for name, trait in data["traits"].items():
        for field, schema in (trait.get("fields") or {}).items():
            try:
                check_schema(schema)
            except SchemaError as error:
                out.append((None, "", f"trait {name}: the schema of {field} is not valid: {error.message}"))
        for other in trait.get("extends") or []:
            if whole and other not in chain["traits"]:
                out.append((None, "", f"trait {name}: extends {other}, which is not defined"))
    for name, rel in data["relationships"].items():
        for side in ("from", "to"):
            for end in rel.get(side) or []:
                if whole and end not in types:
                    out.append((None, "", f"relationship {name}: {side} names {end}, which is not defined"))
    return out + check_circles(onts, oid) + check_phrases(onts, oid) + check_conflicts(onts, oid)


def tidy(doc, targets, ends):
    """Takes out what has the wrong shape, so that the other checks can go on. Returns what it found.

    `targets` has what each link leads to, or None, and `ends` the record or entity by that name."""
    out = []
    for name in ("entity", "ontology"):
        if not isinstance(doc.get(name, {}), (dict, type(None))):
            out.append(f"{name} is not a set of fields")
            doc[name] = {}
    doc["_absent"] = {name for name, value in doc.items() if value is None} | ({"relationships"} - doc.keys())
    links = [] if doc.get("relationships") is None else doc["relationships"]
    fine = [link for link in links if isinstance(link, dict) and text_of(link, "type") and text_of(link, "target")
            ] if isinstance(links, list) else []
    doc["_links_wrong"] = fine != links
    for at, (link, target) in enumerate(zip(links if isinstance(links, list) else [], targets, strict=True)):
        if isinstance(link, dict):
            link["_to"], link["_end"], link["_at"] = target, ends.get(target), at
    doc["relationships"] = fine
    return out


def demands(doc):
    """What each record of a process has to name. MIF leaves these to the record."""
    out = []
    if not text_of(doc.get("ontology") or {}, "id"):
        out.append(f"ontology {shown((doc.get('ontology') or {}).get('id'))} is not loaded")
    elif doc["ontology"].get("version") is None:
        out.append("names no version of its ontology")
    if doc.get("@id") not in (None, f"urn:mif:{doc['id']}"):
        out.append(f"the @id {shown(doc['@id'])} is not that of its id")
    if doc.get("namespace") is None:
        out.append("namespace nothing is not declared")
    if not text_of(doc.get("entity") or {}, "entity_type"):
        out.append(f"entity type {shown((doc.get('entity') or {}).get('entity_type'))} is not defined")
    return out


def end_of(doc):
    """The entity type of a record at one end of a link, and the ontology that it names."""
    doc = doc or {}
    return text_of(doc.get("entity") or {}, "entity_type"), text_of(doc.get("ontology") or {}, "id")


def fits(onts, oid, allowed, end):
    """Whether a link of the ontology `oid` allows this end. Its own ontology may also say what it is a subtype of.

    An end is not judged without an entity type, or if an ontology that is not there could say more about it."""
    name, own = end
    if not allowed or not name:
        return True
    known, kinds = [], set()
    for chain in [onts.chain(one) if one in onts.files else None for one in (oid, own or oid)]:
        types = chain["types"] if chain else {}
        above = ancestors(types, name)
        kinds |= above
        known.append(above <= types.keys())
        if name in types and not known[-1] and not chain["whole"]:
            return True
    whole = all(one in onts.files and onts.chain(one)["whole"] for one in (oid, own or oid))
    return bool(kinds & set(allowed)) or not (any(known) or whole)


def wrong_ends(onts, oid, name, rel, ends):
    """(end, message) for each end of a link that its relationship type does not allow."""
    sides = tuple(zip(("from", "to"), ("source", "target"), ends, strict=True))
    if (name in SYMMETRIC_CORE or rel.get("symmetric")) and all(
            fits(onts, oid, rel.get(side), end) for side, end in zip(("to", "from"), ends, strict=True)):
        return []
    return [(role, f"{side} may not be {end[0]}; allowed: {', '.join(rel[side])}")
            for side, role, end in sides if not fits(onts, oid, rel.get(side), end)]


def check_schema(schema):
    """Raises SchemaError for one that is not valid. As in MIF, the text of a pattern or an address is not judged here,
    because one that is right for JavaScript can be unknown to Python."""
    Draft202012Validator.check_schema(schema, format_checker=NO_FORMATS)


def value_errors(schema, value, part=None):
    """(what the schema does not allow, None), or (None, the reason) if it cannot be used. Nothing is fetched: a reference
    to another place leads nowhere, because the registry has only the schemas of JSON Schema itself. `part` is the part of the
    schema to hold the value to, if not all of it."""
    try:
        check_schema(schema if part is None else part)
        validator = Draft202012Validator(schema, registry=REGISTRY, format_checker=FORMATS)
        return list(validator.iter_errors(value) if part is None else validator.descend(value, part)), None
    except (SchemaError, re.error, ArithmeticError, *REFERENCE_ERRORS) as error:
        return None, next(reason for kinds, reason in UNUSABLE.items() if isinstance(error, kinds))


def apart(schema, entity):
    """What can be said of an entity whose schema cannot be used as a whole: what is missing, and each value alone."""
    parts = {"required": schema.get("required")}, *({"properties": {name: one}} for name, one in (schema.get("properties") or {}).items())
    return [error for part in parts for error in value_errors(schema, entity, part)[0] or []]


def check_values(entity, chain, kind):
    """The attributes of a record against its entity type and the traits of that."""
    spec = chain["types"][kind]
    own = {"type": "object", **(spec.get("schema") or {})}
    found, _ = attributes(chain, kind)
    out = [("undeclared-attribute", f"entity.{extra}", f"attribute {extra} is not defined for {kind}")
           for extra in sorted(set(entity) - {"name", "entity_type", "entity_id", *found, *(own.get("required") or [])})]
    # The definition of a trait's field is a schema of its own, as in MIF: a $ref in it leads to a part of itself.
    schemas = [(kind, own, entity, [])] + [
        (f"{field}, from a trait of {kind},", one, entity[field], [field])
        for field, one in found.items() if field in entity and field not in (own.get("properties") or {})]
    for name, schema, value, start in schemas:
        errors, reason = value_errors(schema, value)
        if errors is None:
            out.append((None, "", f"the schema of {name} cannot be used, so not every value is checked: {reason}"))
            errors = apart(schema, value) if name == kind else []
        for error in errors:
            path = [*start, *error.absolute_path]
            if error.validator == "required" and not path:
                out += [("missing-attribute", f"entity.{gone}", f"entity: {gone!r} is a required property")
                        for gone in error.validator_value if gone not in entity]
            else:  # the place is the attribute, also for a value inside it
                out.append(("wrong-value", ".".join(["entity", *map(str, path[:1])]),
                            f"{'.'.join(map(str, path)) or 'entity'}: {error.message}"))
    return list(dict.fromkeys(out))  # each missing one is an error of its own, and names them all


def check_metadata(metadata, taken, name, place):
    """The metadata of a link against what the ontology says that its relationship takes. If it says nothing, all is allowed."""
    out = []
    if taken is None or not isinstance(metadata, dict):
        return out
    for key, value in metadata.items():
        if key in WINDOW:
            continue
        if key not in taken:
            out.append(("undeclared-metadata", f"{place}.metadata.{key}", f"{name}: the relationship does not take the metadata {key}"))
            continue
        errors, reason = value_errors(taken[key] or {}, value)
        if errors is None:
            out.append((None, "", f"the schema of the metadata {key} of {name} cannot be used, so its value is not checked: {reason}"))
        out += [("wrong-value", f"{place}.metadata.{key}", f"{name}: metadata {key}: {error.message}") for error in errors or []]
    return list(dict.fromkeys(out))


def check_document(doc, onts, declared=frozenset()):
    """(code, place, message) for each problem, as in check_ontology."""
    out = []
    ref, (kind, oid) = doc.get("ontology") or {}, end_of(doc)
    if not oid:
        return out  # `demands` reports it
    if oid not in onts.files:
        return [("ontology-not-found", "ontology.id", f"ontology {oid} is not loaded")]
    chain, have = onts.chain(oid), onts.files[oid]["ontology"]["version"]
    if ref.get("version") not in (None, have, "latest"):
        out.append(("version-mismatch", "ontology.version", f"names ontology version {shown(ref['version'])}, but {have} is loaded"))
    space = doc.get("namespace")
    if space is not None and (not isinstance(space, str) or space_key(space) not in chain["spaces"]):
        out.append(("undeclared-namespace", "namespace", f"namespace {space} is not declared"))
    spec = chain["types"].get(kind)
    if spec:
        if doc.get("type") != spec["base"]:
            out.append(("wrong-base-type", "type", f"type is {doc.get('type')}, but {kind} is {spec['base']}"))
        needs = {need: trait for trait in reversed(with_extended(chain["traits"], spec.get("traits")))
                 for need in chain["traits"][trait].get("requires") or []}  # a field that two of them need is named once
        out += [("missing-attribute", need, f"trait {trait} needs {need}")
                for need, trait in sorted(needs.items()) if doc.keys().isdisjoint(given := [n for n in GIVEN_BY.get(need, [need]) if n in doc][:1]) or given[0] in doc["_absent"]]
        out += check_values(doc["entity"], chain, kind)
    elif kind:
        out.append(("unknown-type", "entity.entity_type", f"entity type {kind} is not defined"))
    for link in doc.get("relationships") or []:
        name, place = link["type"], f"relationships[{link['_at']}]"
        rel = chain["rels"].get(name)
        if name != link_token(name):  # MIF tools do not know a relationship of an ontology that is spelled otherwise
            rel, name = None, f"{name}, which is not in lowercase with hyphens,"
        if rel is None and name not in CORE_LINKS | declared:
            out.append(("undeclared-relationship", place, f"relationship {name} is not declared"))
        # A target that is not in the set is not judged here; check_processes names it.
        ends = end_of(doc), end_of(link["_end"])
        out += [(f"forbidden-{end}", place, f"{name}: {line}") for end, line in wrong_ends(onts, oid, name, rel or {}, ends)]
        out += check_metadata(link.get("metadata"), (rel or {}).get("metadata"), name, place)
    return [problem for problem in out if chain["whole"] or problem[0] not in UNKNOWN]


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


def repeated(names):
    return sorted(name for name, times in Counter(names).items() if times > 1)


def is_older(version, than):
    """Whether a version comes before another: numbers divided by dots or hyphens, perhaps after a `v`."""
    def parts(text):
        found = re.split("[.-]", re.sub("^[vV]", "", text))
        if not all(re.fullmatch("[0-9]+", one) for one in found):
            return None
        digits = [one.lstrip("0") for one in found]
        return [(len(one), one) for one in digits]  # sorted by length first, digits sort as numbers of any size do

    one, other = parts(version), parts(than)
    if one is None or other is None:
        return False
    longest = max(len(one), len(other))
    return one + [(0, "")] * (longest - len(one)) < other + [(0, "")] * (longest - len(other))


def wrong_counts(entity, processes):
    """What is wrong with the version and the counts of a run. `processes` has those that it is of: the entity of each,
    the entities of its elements, and whether the run names it directly."""
    version, activities, decisions = entity.get("definition_version"), rows(entity, "activity_counts"), rows(entity, "decision_counts")
    skipped = rows(entity, "skipped_counts")
    if version is None and not activities and not decisions and not skipped:
        return []
    if not processes:
        return ["has counts or a version, but no run-of link that leads to a process"]
    out, versions = [], [shown(process.get("definition_version")) for process, _, _ in processes]
    # The set no longer holds an older version, so nobody can tell what elements it had
    moved_on = [version is not None and is_older(shown(version), now) for now in versions]
    same = [version is None or shown(version) == now for now in versions]
    whole = not any(moved_on)
    # Of the processes that share the activity that the run is of, the version tells which one it was
    chosen = any(is_same and not direct for (_, _, direct), is_same in zip(processes, same, strict=True))
    held = [e for (_, parts, direct), is_same, moved in zip(processes, same, moved_on, strict=True)
            if not moved and (direct or is_same or not chosen) for e in parts]
    changed = [e for (_, parts, _), moved in zip(processes, moved_on, strict=True) if moved for e in parts]
    if whole and not any(same):
        out.append(f"followed version {shown(version)}, which is not the version in the set and no older one; "
                   f"the set holds {', '.join(sorted(set(versions)))}")

    def part(kind, ref):
        def is_it(e):
            return text_of(e, "entity_type") == kind and ref and text_of(e, "entity_id") == ref

        # An element of a process that has moved on may have changed with it
        return None if any(map(is_it, changed)) else next(filter(is_it, held), None)

    for listed, counts in ((activities, "counts activity"), (skipped, "counts the skips of activity")):
        counted = [shown(row.get("activity_id")) for row in listed]
        out += [f"{counts} {ref} more than once" for ref in repeated(counted)]
        out += [f"{counts} {ref}, which is no activity of the process" for ref in sorted(set(counted))
                if whole and part("process-activity", ref) is None]
    out += [line for row in skipped for line in wrong_skips(row, entity.get("case_count"))]
    out += [f"counts decision {ref} more than once" for ref in repeated(shown(row.get("decision_id")) for row in decisions)]
    for row in decisions:
        ref = shown(row.get("decision_id"))
        split = part("decision-point", ref)
        split = split if split and split.get("direction") == "split" else None
        if whole and split is None:
            out.append(f"counts decision {ref}, which is no split of the process")
        else:
            out += wrong_decision(ref, row, split)
    return out


def wrong_automation(entity, is_there):
    """What is wrong with what a run says about an automation. `is_there` tells whether the set has that automation."""
    ref, departures = entity.get("automation_id"), rows(entity, "departures")
    if ref is None:
        fields = (name for name in ("open_case_count", "other_records_count", "departures") if entity.get(name) is not None)
        return [f"has {name}, but names no automation_id" for name in list(fields)[:1]]
    out = [] if is_there else [f"is of the automation {shown(ref)}, which is not in the set"]
    if not is_number(entity.get("case_count")):
        return [*out, "is of an automation, but has no case_count"]
    cases = float(entity["case_count"])
    left, others = (float(entity[name]) if is_number(entity.get(name)) else 0.0 for name in ("open_case_count", "other_records_count"))
    if left + others > cases:
        out.append(f"open_case_count and other_records_count add up to {plain(left + others)}, more than its case_count {plain(cases)}")
    names = [f"{shown(row.get('reason'))}: {shown(row.get('operation'))}" for row in departures]
    known = cases - others
    out += [f"the departure {name} has the case_count {plain(float(row['case_count']))}, more than the {plain(known)} cases that were held against the records"
            for name, row in zip(names, departures, strict=True) if is_number(row.get("case_count")) and row["case_count"] > known]
    return out + [f"has the departure {name} more than once" for name in repeated(names)]


def is_number(value):
    return isinstance(value, (int, float)) and not isinstance(value, bool)


def plain(number):
    """A number as the Rust command writes it."""
    return f"{Decimal(repr(number)):f}".removesuffix(".0").replace("Infinity", "inf")


def wrong_skips(row, cases):
    """What is wrong with the counts of the cases that lack an activity, in a run of this many cases."""
    ref, count = shown(row.get("activity_id")), row.get("case_count")
    if not is_number(count):  # the check against the ontology reports it
        return []
    count = float(count) + 0.0
    if is_number(cases) and count > float(cases):
        return [f"the skips of {ref} have the case_count {plain(count)}, more than the {plain(float(cases) + 0.0)} of the run"]
    numbers = [row.get(name) for name in ("without_count", "late_count", "unclear_count")]
    if not all(map(is_number, numbers)):
        return []
    total = functools.reduce(operator.add, map(float, numbers), 0.0)
    return [f"the skipped, late and unclear cases of {ref} add up to {plain(total)}, more than its case_count {plain(count)}"
            ] if total > count else []


def wrong_decision(ref, row, split):
    """What is wrong with the counts of one decision. Without its split, only what holds for every kind."""
    taken = rows(row, "outcome_counts")
    labels = [shown(one.get("outcome_label")) for one in taken]
    out = [f"counts outcome {label} of {ref} more than once" for label in repeated(labels)]
    if split:
        own = {shown(one.get("label")) for one in rows(split, "outcomes")}
        out += [f"counts outcome {label} of {ref}, which it does not have" for label in sorted(set(labels) - own)]
        out += [f"has no count for outcome {label} of {ref}" for label in sorted(own - set(labels))]
    unclear = 0 if row.get("unclear_count") is None else row["unclear_count"]
    numbers = [row.get("count"), unclear, *(one.get("count") for one in taken)]
    # The check against the ontology reports a number that is missing or of the wrong kind
    if out or not all(map(is_number, numbers)):
        return out
    count, unclear, *numbers = (float(one) + 0.0 for one in numbers)  # as the Rust command reads them, with 0 for -0
    return wrong_sums(ref, text_of(split or {}, "gateway_kind"), count, unclear, dict(zip(labels, numbers, strict=True)))


def wrong_sums(ref, kind, count, unclear, taken):
    """Whether the counts of the outcomes fit how often the decision came up."""
    clear, total = count - unclear, functools.reduce(operator.add, taken.values(), 0.0)  # sum() rounds in another way than Rust
    if clear < 0:
        return [f"{ref} has the count {plain(count)}, but the higher unclear_count {plain(unclear)}"]
    times = f"{plain(clear)}, the times that its outcome is clear"
    if kind in ("exclusive", "event-based"):
        return [f"the outcomes of {ref} add up to {plain(total)}, not to {times}"] if total != clear else []
    out = [f"the outcomes of {ref} add up to {plain(total)}, less than {times}"] if kind == "inclusive" and total < clear else []
    for label, number in taken.items():
        if number > clear or (kind == "parallel" and number < clear):
            than = "more than" if number > clear else "less than"
            out.append(f"outcome {label} of {ref} has the count {plain(number)}, {than} {times}")
    return out


def shared_log_names(activities):
    """The log names that belong to more than one activity of a process, each given as its name and its entity. The same own
    name of two activities, neither with a list, says nothing about a log."""
    names, listed = defaultdict(list), set()
    for step, entity in activities:
        own = entity.get("log_names")
        found = {one for one in own if isinstance(one, str)} if isinstance(own, list) else {text_of(entity, "name")}
        for name in found:
            names[name].append(step)
        listed |= found if isinstance(own, list) else set()
    return [f"log name {name} belongs to more than one activity: {', '.join(names[name])}"
            for name in sorted(listed) if len(names[name]) > 1]


def check_processes(docs, entity_problems=(), roles=()):
    """Rules that need the whole set of records, not one document. The reader finds the problems of the entities, and the
    `roles` that no record describes, by their id."""
    out = list(entity_problems)
    ends = docs | {link["_to"]: link["_end"] for doc in docs.values() for link in doc["relationships"] if link["_to"]}
    links = defaultdict(list)
    for path, doc in docs.items():
        for link in doc["relationships"]:
            if link["_to"]:
                links[(path, link["type"])].append(link["_to"])

    def kind(path):
        return text_of(ends[path].get("entity") or {}, "entity_type")

    def eid(path):
        return text_of(ends[path].get("entity") or {}, "entity_id") or ends[path]["_urn"]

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

    def followed(run):
        """The processes that a run is of, directly or by one of their activities, with their elements."""
        of = set(links[(run, "run-of")])
        return [(docs[p]["entity"], [ends[part].get("entity") or {} for part in links[(p, "has-element")]], p in of) for p in docs
                if kind(p) == "process-definition" and of & {p, *links[(p, "has-element")]}]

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
            found.append(([rows(ends[p]["entity"], "work_outputs") for p in steps], named))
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
            elif link["_to"] not in docs and kind(link["_to"]) in NEEDS_RECORD:
                bad(f"{link['type']}: target {link['target']} is only an entity, but a {kind(link['_to'])} needs a MIF record")
        if k == "process-definition":
            parts = [t for t in links[(path, "has-element")]]
            for line in shared_log_names([(eid(p), ends[p]["entity"]) for p in dict.fromkeys(parts) if kind(p) == "process-activity"]):
                bad(line)
            flow = [p for p in parts if kind(p) in FLOW]
            events = [p for p in flow if kind(p) == "process-event"]
            starts = [p for p in events if ends[p]["entity"].get("event_position") == "start"]
            finals = {p for p in events if ends[p]["entity"].get("event_position") == "end"}
            if not links[(path, "process-owned-by")]:
                bad("has no process-owned-by link")
            if text_of(entity, "flow_style") in ("", "ordered") and parts:
                if not starts:
                    bad("has no start event")
                if not finals:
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
                    if p in finals and links[(p, "followed-by")]:
                        bad(f"{eid(p)} is an end event but leads on")
                    if p not in finals and not links[(p, "followed-by")]:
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
        confirming = {shown(one.get("role_id")) for one in rows(entity, "confirmations")}
        for ref in sorted(confirming):
            if ref not in by_id and ref not in roles:
                bad(f"is confirmed by role {ref}, which is not in the set")
            elif ref in by_id and text_of(by_id[ref].get("entity") or {}, "entity_type") != "role":
                bad(f"is confirmed by {ref}, which is no role")
            else:
                continue
            confirming.remove(ref)
        if level == "confirmed-by-one-person" and not confirming:
            bad("is confirmed-by-one-person but has no confirmation by a role of the set")
        if level == "confirmed-by-two-roles" and len(confirming) < 2:
            bad("is confirmed-by-two-roles but has no confirmations by two different roles of the set")
        behind = [ends[p].get("entity") or {} for p in links[(path, "evidenced-by")]]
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
            for line in wrong_counts(entity, followed(path)):
                bad(line)
            followed_sheet = (by_id.get(shown(entity.get("automation_id")), {}).get("entity") or {})
            for line in wrong_automation(entity, followed_sheet.get("entity_type") == "automation-specification"):
                bad(line)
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
            for line in exact_actions(entity):
                bad(line)
            of = next((p for p in docs if eid(p) == source), None)
            for work in links[(path, "automates")] if of else []:
                if work not in links[(of, "has-element")]:
                    bad(f"automates {eid(work)}, which is no element of {source}")
            for line in unclear_results([docs[work]["entity"] for work in links[(path, "automates")]]):
                bad(line)
        if k == "automation-specification" and entity.get("status") in ("approved", "running"):
            for need in ("based-on-assessment", "process-owned-by", "automates"):
                if not links[(path, need)]:
                    bad(f"is {entity['status']} but has no {need} link")
            assessments = links[(path, "based-on-assessment")]
            assessed = {work for one in assessments for work in links[(one, "assesses")]}
            for work in links[(path, "automates")] if assessments else []:
                if work not in assessed:
                    bad(f"is {entity['status']} but no assessment that it is based on is of {eid(work)}")
            if not rows(entity, "test_cases"):
                bad(f"is {entity['status']} but has no test cases")
            for lack in unfinished(entity):
                bad(f"is {entity['status']} but {lack}")
    return out


def against_ontologies(onts, docs):
    """(ontology or file, code, place, message) for each problem of the records, of the ontologies that they name, and of
    all that these extend."""
    found, links_near = [], functools.cache(config_links)
    for oid in sorted({member for doc in docs.values() for member in onts.members(end_of(doc)[1])}):
        found += [(f"ontology {oid}", *problem) for problem in check_ontology(onts, oid)]
    for path, doc in docs.items():
        found += [(path, *problem) for problem in check_document(doc, onts, links_near(Path(path).parent))]
    return found


def read_set(folder):
    """What is wrong with the shape of the records of a folder, the records by file, what is wrong with the entities, and
    the ids of the roles that no record describes."""
    whole = read_folder(folder)
    problems, docs = [], {record["path"]: record["data"] for record in whole["records"]}
    entities = {one["path"]: {"_urn": one["id"], "entity": {"entity_type": one["type"]}} for one in whole["entities"]}
    for record in whole["records"]:
        path, doc = record["path"], record["data"]
        doc["_urn"] = f"urn:mif:{doc['id']}"
        problems += [f"{path}: {line}" for line in tidy(doc, record["targets"], docs | entities) + demands(doc)]
    prefix = "urn:mif:entity:role:"
    claimed_twice = {one["id"] for one in whole["entities"] if not one["type"]}
    roles = {one["id"].removeprefix(prefix) for one in whole["entities"]
             if one["id"].startswith(prefix) and one["id"] not in claimed_twice}
    return problems, docs, whole["problems"], roles


def run(ontology_dir, folder):
    onts = Ontologies(ontology_dir)
    problems, docs, entity_problems, roles = read_set(folder)
    problems += [f"{where}: {text}" for where, _, _, text in against_ontologies(onts, docs)]
    return problems + check_processes(docs, entity_problems, roles), len(docs)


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


def one_line(problem):
    """The text without line ends and tabs from a record, as the Rust command writes it."""
    return re.sub(r"[\x00-\x1f\x7f-\x9f]", " ", problem)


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
    if not say("\n".join([*map(one_line, problems), f"{count} documents checked, {len(problems)} problems"]), sys.stdout):
        return 5
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main())
