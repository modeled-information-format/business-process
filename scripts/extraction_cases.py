#!/usr/bin/env python3
"""Read the cases that the extraction skill is measured with, and check that their marks fit their texts.

  uv run python scripts/extraction_cases.py
"""
from __future__ import annotations

import argparse
import hashlib
import json
import sys
from collections.abc import Iterator
from dataclasses import dataclass
from pathlib import Path

import yaml

CASES = Path(__file__).resolve().parent.parent / "skills" / "extract-process" / "evals"
SETS = ("tuning", "reported", "reported-2")
PROOFS = SETS[1:]  # each set of texts can prove one version of the skill. The last one is for the version that is here
KINDS = ("moved", "removed", "replaced")
STEPS = ("activity", "choice", "split", "join", "start", "end", "wait")
TYPES = (*STEPS, "rule", "exception")
GRADERS = ("01-passes-the-check", "02-quotes-are-exact", "03-elements-found", "04-elements-correct", "05-change-kept")


class BadCase(Exception):
    """A case that cannot be used to measure anything."""


@dataclass(frozen=True)
class Mark:
    """One element that a text holds: its type, the passages that state it, and what its name and performer may be."""

    id: str
    types: tuple[str, ...]
    at: tuple[str, ...]
    words: tuple[str, ...]
    by: tuple[str, ...]


@dataclass(frozen=True)
class Kept:
    """What shows that a draft kept the change of a text."""

    found: tuple[str, ...]
    absent: tuple[str, ...]
    before: tuple[tuple[str, str], ...]


@dataclass(frozen=True)
class Case:
    """One text, or a changed version of it, with its marked elements and the statements that a run is graded by."""

    id: str
    set: str
    prompt: str
    texts: dict[str, str]
    marks: tuple[Mark, ...]
    optional: tuple[Mark, ...]
    before: tuple[tuple[str, str], ...]
    graders: dict[str, str]
    change: str | None = None
    kept: Kept | None = None
    whole: tuple[str, ...] = ()  # the passages that say which process this is
    purpose: tuple[str, ...] | None = None  # those that say why it exists. None if no text says it


def digest_of(chosen: list[Case]) -> str:
    """Of the tasks, the texts and the marks, so that runs only count for what they were made for.

    Each value has its fixed place in a list, so that another name of a field in this script does not change the digest.
    """
    def marked(m: Mark) -> list:
        return [m.id, m.types, m.at, m.words, m.by]
    values = [[c.id, c.set, c.prompt, sorted(c.texts.items()), [marked(m) for m in c.marks], [marked(m) for m in c.optional],
               c.before, c.change, c.kept and [c.kept.found, c.kept.absent, c.kept.before], c.whole, c.purpose]
              for c in sorted(chosen, key=lambda c: c.id)]
    return "sha256:" + hashlib.sha256(json.dumps(values, ensure_ascii=False).encode()).hexdigest()


def several(value: object) -> tuple[str, ...]:
    if value is None:
        return ()
    return tuple(value) if isinstance(value, list) else (str(value),)


def pairs(value: object) -> tuple[tuple[str, str], ...]:
    given = value if isinstance(value, list) else []
    if (value is not None and value is not given) or any(not isinstance(p, list) or len(p) != 2 for p in given):
        raise BadCase(f"{value} is no list of pairs")
    return tuple((first, then) for first, then in given)


def only(row: dict, known: set[str], where: str) -> None:
    """Refuse a misspelled name, which would otherwise change the scores without a word."""
    if row.keys() - known:
        raise BadCase(f"{where}: unknown field {', '.join(sorted(row.keys() - known))}")


def mark(row: dict) -> Mark:
    only(row, {"id", "type", "at", "words", "by"}, str(row.get("id")))
    return Mark(row["id"], several(row["type"]), several(row["at"]), several(row.get("words")), several(row.get("by")))


def problems(case: Case) -> Iterator[str]:
    """What is wrong with the marks of a case."""
    if not case.marks:
        yield "has no marked elements"
    ids = [m.id for m in (*case.marks, *case.optional)]
    for twice in sorted({i for i in ids if ids.count(i) > 1}):
        yield f"{twice} is marked twice"
    for m in (*case.marks, *case.optional):
        if not set(m.types) <= set(TYPES):
            yield f"{m.id}: {', '.join(m.types)} is no type of element"
        if not m.at:
            yield f"{m.id}: has no passage"
        for passage in m.at:
            if not any(passage in text for text in case.texts.values()):
                yield f"{m.id}: the passage {passage!r} is not in the text"
        if m.types == ("activity",) and not m.words:
            yield f"{m.id}: is an activity without words for its name"
    if case.set == PROOFS[-1] and not case.whole:
        yield "process: has no passage that says which process this is"
    if case.purpose and not case.whole:
        yield "process: has a purpose, but no passage that says which process this is, so nothing would be counted"
    if case.purpose == ():
        yield "process: purpose is empty. Give null if no text says it"
    for name, given in (("at", case.whole), ("purpose", case.purpose or ())):
        there = [any(passage in text for text in case.texts.values()) for passage in given]
        if given and not (any(there) if case.change else all(there)):
            yield f"process: a passage of {name} is not in the text"
    named = {i for pair in case.before for i in pair}
    if case.change not in (None, *KINDS):
        yield f"{case.change} is no kind of change"
    if (case.change is None) != (case.kept is None):
        yield "has a change without what shows it, or the other way round"
    if tuple(case.graders) != GRADERS[:5 if case.change else 4]:
        yield f"its graders are {', '.join(case.graders)}"
    if case.kept:
        named |= {*case.kept.found, *(i for pair in case.kept.before for i in pair)}
        if not case.kept.found or not (case.kept.absent or case.kept.before):
            yield "does not say how to see that the change was kept"
    for missing in sorted(named - {m.id for m in case.marks}):
        yield f"{missing} is named, but it is no required element"


def load_cases(folder: Path = CASES) -> list[Case]:
    """Every case. Any fault in the files is a BadCase."""
    try:
        cases = [read_case(path) for path in sorted(folder.iterdir()) if path.is_dir()]
    except (OSError, AttributeError, IndexError, KeyError, TypeError, ValueError, yaml.YAMLError) as error:
        raise BadCase(f"{folder}: {type(error).__name__}: {error}") from error
    wrong = [f"{case.id}: {line}" for case in cases for line in problems(case)]
    if wrong or not cases:
        raise BadCase("\n".join(wrong) or "there are no cases")
    return cases


def body(path: Path) -> tuple[dict, str]:
    """The settings at the top of a page, and the text below them."""
    _, settings, text = path.read_text(encoding="utf-8").split("---\n", 2)
    return yaml.safe_load(settings), text.strip()


def read_case(folder: Path) -> Case:
    settings, prompt = body(folder / "prompt.md")
    sets = [name for name in SETS if name in settings["tags"]]
    if len(sets) != 1:
        raise BadCase(f"{folder.name}: its tags have to name one set, {' or '.join(SETS)}")
    if yaml.safe_load((folder / "case.yaml").read_text(encoding="utf-8"))["name"] != folder.name:
        raise BadCase(f"{folder.name}: case.yaml has another name")
    marks = yaml.safe_load((folder / "marks.yaml").read_text(encoding="utf-8"))
    if not isinstance(marks, dict):
        raise BadCase(f"{folder.name}: marks.yaml holds no marks")
    only(marks, {"process", "elements", "optional", "before", "change", "kept"}, folder.name)
    process = marks.get("process", {"at": None, "purpose": None})
    only(process, {"at", "purpose"}, f"{folder.name}, process")
    kept = marks.get("kept")
    if kept is not None:
        only(kept, {"found", "absent", "before"}, folder.name)
        kept = Kept(several(kept.get("found")), several(kept.get("absent")), pairs(kept.get("before")))
    texts = {path.name: path.read_text(encoding="utf-8") for path in sorted((folder / "files" / "sources").glob("[!.]*"))}
    graders = {path.stem: body(path)[1] for path in sorted((folder / "graders").glob("*.md"))}
    return Case(folder.name, sets[0], prompt, texts, tuple(map(mark, marks["elements"])),
                tuple(map(mark, marks.get("optional", []))), pairs(marks.get("before")), graders, marks.get("change"), kept,
                several(process["at"]), None if process["purpose"] is None else several(process["purpose"]))


def main() -> int:
    parser = argparse.ArgumentParser(description="Check the marked texts of the extraction skill.")
    parser.add_argument("folder", nargs="?", type=Path, default=CASES)
    try:
        cases = load_cases(parser.parse_args().folder)
    except BadCase as error:
        print(f"The cases cannot be used: {error}", file=sys.stderr)
        return 1
    for name in SETS:
        group = [case for case in cases if case.set == name]
        kinds = [case.change for case in group if case.change]
        if not group:
            print(f"{name}: no texts yet")
            continue
        print(f"{name}: {len(group) - len(kinds)} texts, {len(kinds)} changed versions ({', '.join(sorted(kinds))}), "
              f"{sum(len(case.marks) for case in group)} marked elements")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
