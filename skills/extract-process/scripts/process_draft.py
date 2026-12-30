#!/usr/bin/env python3
"""Check a draft of a business process against its sources, and turn it into MIF records.

  python3 process_draft.py lines SOURCE                    print a source with its line numbers
  python3 process_draft.py check DRAFT                     find wrong quotes, places, fields and order
  python3 process_draft.py gaps DRAFT                      list what no element quotes, and what the sources do not say
  python3 process_draft.py compare DRAFT DRAFT...          show where repeated drafts of the same sources differ
  python3 process_draft.py records DRAFT FOLDER --made-by "assistant and model"

It needs Python 3.12 or newer and nothing else. It ends with 0 if all is well, 1 if there are problems or
differences, and 2 if it could not run.
"""
from __future__ import annotations

import argparse
import datetime
import hashlib
import io
import json
import re
import sys
import tempfile
import unicodedata
import uuid
from collections.abc import Iterator
from dataclasses import dataclass
from pathlib import Path, PureWindowsPath

ID = re.compile(r"[A-Za-z0-9][A-Za-z0-9_-]*")
PLACE = re.compile(r"([1-9][0-9]*)(?:-([1-9][0-9]*))?")
ARTICLE = re.compile(r"([Tt]he|[Aa]n|a)\s")  # not a capital A, which can be a letter: "A shift"
SENTENCE_END = re.compile(r"(?<=[.!?])[\"')*_]*\s+|(?<=[\u3002\uff01\uff1f])[\u300d\u300f\uff09]*")
UNSPACED = re.compile("[\u0e00-\u0eff\u1000-\u109f\u1780-\u17ff\u3040-\u30ff\u3400-\u9fff]")  # no spaces between words
FIELD = r"[^\s:#-][^:]{0,60}:(?:\s|$)"
FRONT_MATTER = re.compile(FIELD + r"|\s+\S|-\s|#")
SOURCE_KINDS = ("document", "interview", "workshop", "in-person-observation")
SPOKEN = ("interview", "workshop")
RULE_KINDS = ("regulatory", "contractual", "financial", "temporal", "organizational", "technical-platform",
              "architectural", "data", "security", "accessibility", "interoperability")
# The fields of each type of element besides id, type, name and quotes. Each one has to be there.
FIELDS: dict[str, tuple[str, ...]] = {
    "start": ("next",),
    "activity": ("performer", "done_by", "next"),
    "choice": ("question", "outcomes"),
    "split": ("outcomes",),
    "join": ("next",),
    "merge": ("next",),
    "wait": ("next",),
    "end": (),
    "rule": ("statement", "applies_to", "rule_kind", "strength"),
    "exception": ("exception_kind", "at", "handled_by", "handling"),
}
VALUES: dict[str, tuple[str | None, ...]] = {
    "done_by": ("person", "system", None),
    "rule_kind": RULE_KINDS,
    "strength": ("hard", "firm", "soft"),
    "exception_kind": ("exception", "workaround", "rework"),
}
MAY_BE_NULL = ("performer", "done_by", "handled_by", "handling")
COMPARED = ("performer", "done_by", "rule_kind", "strength", "applies_to", "exception_kind", "at", "handled_by")
NOT_A_STEP = ("rule", "exception")
JOINERS = "\u200c\u200d"  # needed in some scripts, and in joined signs
INTERVIEWER = "interviewer"  # who asks. Their words are no account of the process, so the evidence names no informant
LONG_PART = 5  # words of a sentence without a quote, from which on they can hold a step of their own
MOST_STATES = 20_000  # of parallel work. A flow with more is reported, never passed
TOO_MUCH = "the flow has too much parallel work to check"
MANUAL = "The draft does not say whether the person works in a system. The activity_type is manual either way"
ONTOLOGY_VERSION = "0.3.0"  # of the ontology business-process that the records follow
NOT_STATED = "Not stated in the sources"
SPACE = uuid.UUID("5d0c8f0e-6a55-5c0b-9f0e-3f3f6f1f7a10")  # makes the same ids from the same draft


class Unusable(Exception):
    """The command cannot do its work."""


@dataclass(frozen=True)
class Source:
    """One source: its text with line breaks as \\n, and the digest of the file as it is."""

    id: str
    path: str
    kind: str
    text: str
    digest: str


# Sources and quotes

def read_text(path: Path) -> tuple[str, str]:
    try:
        raw = path.read_bytes()
        text = raw.decode("utf-8-sig")
    except (OSError, UnicodeDecodeError) as error:
        raise Unusable(f"{path}: {error}") from error
    if not text.strip():
        raise Unusable(f"{path}: is empty")
    return text.replace("\r\n", "\n"), f"sha256:{hashlib.sha256(raw).hexdigest()}"


def line_starts(text: str) -> list[int]:
    return [0, *(m.end() for m in re.finditer("\n", text))]


def line_of(text: str, position: int) -> int:
    return text.count("\n", 0, position) + 1


def place_name(first: int, last: int) -> str:
    return f"line {first}" if first == last else f"lines {first}-{last}"


def place_of(lines: str) -> str:
    first, _, last = lines.partition("-")
    return place_name(int(first), int(last or first))


def locate(text: str, lines: object, quote: object) -> tuple[int, int] | str:
    """Where the quote is, if it is at those lines character for character. Otherwise, what is wrong."""
    if not isinstance(quote, str) or not re.search(r"\w", quote):
        return "the quote is empty"
    place = PLACE.fullmatch(str(lines))
    if not place:
        return f"{lines!r} is no place. Give a line such as \"12\", or lines such as \"12-14\""
    first, last = int(place[1]), int(place[2] or place[1])
    starts = line_starts(text)
    if first > last or last > len(starts):
        return f"the source has no lines {first}-{last}"
    begin, end = starts[first - 1], starts[last] if last < len(starts) else len(text)
    found = text.find(quote, begin, end)
    if found >= 0:
        return found, found + len(quote)
    elsewhere = text.find(quote)
    if elsewhere >= 0:
        there = place_name(line_of(text, elsewhere), line_of(text, elsewhere + len(quote) - 1))
        return f"the quote is not at {place_name(first, last)}, but at {there}"
    if " ".join(quote.split()) in " ".join(text.split()):
        return "the quote differs from the source in its spaces or line breaks. A line break in a quote is \\n"
    return "the quote is not in the source"


# The draft

def is_text(value: object) -> bool:
    return isinstance(value, str) and bool(value.strip())


def rows(value: object) -> list[dict]:
    return [row for row in value if isinstance(row, dict)] if isinstance(value, list) else []


def read_draft(path: Path) -> dict:
    try:
        draft = json.loads(path.read_text(encoding="utf-8"))
        json.dumps(draft, ensure_ascii=False).encode("utf-8")  # half of a character pair cannot be written
    except (OSError, ValueError) as error:
        raise Unusable(f"{path}: {error}") from error
    if not isinstance(draft, dict):
        raise Unusable(f"{path}: is not a JSON object")
    return draft


def source_rows(draft: dict) -> list[dict]:
    """What a draft says about its sources, if that can be right."""
    out: list[dict] = []
    given = draft.get("sources")
    for row in given if isinstance(given, list) else []:
        if not isinstance(row, dict) or row.keys() - {"id", "path", "kind"}:
            raise Unusable(f"a source has the fields id, path and kind, and no others: {row}")
        if not is_text(row.get("id")) or not is_text(row.get("path")) or row.get("kind") not in SOURCE_KINDS:
            raise Unusable(f"a source needs an id, a path, and a kind out of {', '.join(SOURCE_KINDS)}: {row}")
        if row["path"].startswith("/") or PureWindowsPath(row["path"]).drive:
            raise Unusable(f"the path of a source starts at the folder of the draft: {row['path']}")
        for name in ("id", "path"):
            if any(row[name] == other[name] for other in out):
                raise Unusable(f"two sources have the {name} {row[name]}")
        out.append(row)
    if not out:
        raise Unusable("the draft names no sources")
    return out


def read_sources(draft: dict, folder: Path) -> dict[str, Source]:
    """The sources of a draft. Their paths start at the folder of the draft."""
    out: dict[str, Source] = {}
    for row in source_rows(draft):
        if any((folder / row["path"]).resolve() == (folder / other.path).resolve() for other in out.values()):
            raise Unusable(f"two sources have the path {row['path']}")
        out[row["id"]] = Source(row["id"], row["path"], row["kind"], *read_text(folder / row["path"]))
    return out


def elements_of(draft: dict) -> list[dict]:
    return rows(draft.get("elements"))


def leads_to(element: dict) -> list[str]:
    """The ids of the steps that follow an element."""
    if element.get("type") in ("choice", "split"):
        following = [outcome.get("next") for outcome in rows(element.get("outcomes"))]
    else:
        following = [element.get("next")]
    return [step for step in dict.fromkeys(f for f in following if isinstance(f, str))]


def reached(flow: dict[str, list[str]], begin: list[str], stop: frozenset[str] = frozenset()) -> set[str]:
    """The steps on every way from the first ones, going no further than those in `stop`."""
    seen: set[str] = set()
    todo = list(begin)
    while todo:
        here = todo.pop()
        if here not in seen:
            seen.add(here)
            todo += [] if here in stop else flow.get(here, [])
    return seen


# Check

def quote_problems(owner: dict, sources: dict[str, Source], compared: bool) -> Iterator[str]:
    quotes = owner.get("quotes")
    if not isinstance(quotes, list) or not quotes:
        yield "has no quote"
        return
    for quote in quotes:
        if not isinstance(quote, dict) or str(quote.get("source")) not in sources:
            yield f"a quote names no source of the draft: {quote}"
            continue
        source = sources[str(quote["source"])]
        fields = {"source", "lines", "text", *(["said_by"] if source.kind in SPOKEN else [])}
        for name in sorted(quote.keys() - fields):
            yield f"{name} is no field of a quote from a source of the kind {source.kind}"
        if source.kind in SPOKEN and ("said_by" not in quote or not (quote["said_by"] is None or is_text(quote["said_by"]))):
            yield f"said_by has to name the role that says the quote, or null if the source does not tell: {quote.get('text')!r}"
        found = locate(source.text, quote.get("lines"), quote.get("text"))
        if isinstance(found, str) and (compared or not found.startswith(("the quote is not", "the quote differs"))):
            yield f"{found}: {quote.get('text')!r}"


def name_problems(owner: dict, *names: str) -> Iterator[str]:
    """Names become headings and links, and two spellings of a role become two records."""
    for name in names:
        value = owner.get(name)
        if not is_text(value):
            continue
        if any(unicodedata.category(c) in ("Cc", "Cf", "Zl", "Zp") and c not in JOINERS for c in value):
            yield f"{name} has a line break or a character that cannot be seen"
        if name != "name" and ARTICLE.match(value.strip()):
            yield f"{name} has to be a name without an article: {value}"


def field_problems(element: dict) -> Iterator[str]:
    kind = element["type"]
    fields = FIELDS[kind]
    for name in sorted(element.keys() - {"id", "type", "name", "quotes", *fields}):
        yield f"{name} is no field of {kind}"
    for name in fields:
        value = element.get(name)
        if name not in element:
            yield f"has no {name}"
        elif name in VALUES:
            if value not in VALUES[name]:
                yield f"{name} is {value!r}, which is not one of {', '.join(str(v) for v in VALUES[name])}"
        elif name == "outcomes":
            yield from outcome_problems(kind, value)
        elif name == "applies_to":
            if not isinstance(value, list) or not all(isinstance(v, str) for v in value):
                yield "applies_to is no list of ids"
        elif not is_text(value) and not (value is None and name in MAY_BE_NULL):
            yield f"{name} has no text"
    if not is_text(element.get("name")):
        yield "has no name"
    yield from name_problems(element, "name", "performer")
    if kind == "rule" and is_text(element.get("statement")) and not re.search(r"\bshall\b", element["statement"]):
        yield "the statement of a rule needs the word shall"


def outcome_problems(kind: str, outcomes: object) -> Iterator[str]:
    found = rows(outcomes)
    if isinstance(outcomes, list) and len(found) < len(outcomes):
        yield "an outcome is no object with fields"
    if len(found) < 2:
        yield "needs two outcomes or more"
    for outcome in found:
        if not is_text(outcome.get("label")) or not is_text(outcome.get("next")):
            yield f"an outcome needs a label and a next step: {outcome}"
        for name in sorted(outcome.keys() - {"label", "next", *(["condition"] if kind == "choice" else [])}):
            yield f"{name} is no field of an outcome of a {kind}"
    for outcome in found if kind == "choice" else []:
        if "condition" not in outcome or not (outcome["condition"] is None or is_text(outcome["condition"])):
            yield f"the condition of an outcome has to be a text or null: {outcome}"
    labels = [outcome["label"].strip().lower() for outcome in found if is_text(outcome.get("label"))]
    for label in sorted({x for x in labels if labels.count(x) > 1}):
        yield f"two outcomes have the label {label}"
    if kind == "split" and len({str(outcome.get("next")) for outcome in found}) < len(found):
        yield "two outcomes lead to the same step"


def flow_problems(elements: list[dict]) -> Iterator[str]:
    kinds = {e["id"]: e["type"] for e in elements}
    steps = {i for i, kind in kinds.items() if kind not in NOT_A_STEP}
    flow = {e["id"]: leads_to(e) for e in elements if e["id"] in steps}
    for here, following in flow.items():
        for step in following:
            if step not in steps:
                yield f"{here}: leads to {step}, which is no step of the draft"
            elif kinds[step] == "start":
                yield f"{here}: leads to the start {step}"
    for e in elements:
        named = e["applies_to"] if e["type"] == "rule" else [e["at"]] if e["type"] == "exception" else []
        for step in named:
            if step not in steps:
                yield f"{e['id']}: names {step}, which is no step of the draft"
        if e["type"] == "exception" and e["handled_by"] is not None and kinds.get(e["handled_by"]) != "activity":
            yield f"{e['id']}: is handled by {e['handled_by']}, which is no activity of the draft"
    for kind in ("start", "end"):
        if kind not in kinds.values():
            yield f"the draft has no {kind}"
    begin = [i for i, kind in kinds.items() if kind == "start"]
    ends = [i for i, kind in kinds.items() if kind == "end"]
    if not begin or not ends:
        return
    ways = {here: [*following, *handlers(elements).get(here, [])] for here, following in flow.items()}
    for step in sorted(steps - reached(ways, begin)):
        yield f"{step}: no way leads to it from a start"
    back: dict[str, list[str]] = {}
    for here, following in ways.items():
        for step in following:
            back.setdefault(step, []).append(here)
    stuck = sorted(steps - reached(back, ends))
    for step in stuck:
        yield f"{step}: no way leads from it to an end"
    if not stuck:
        yield from play(elements)[1]


def handlers(elements: list[dict]) -> dict[str, list[str]]:
    """The activities that only an exception leads to, by the step that it departs from.

    A handler that the usual ways reach already, such as the correction after a choice, has its place in the order there.
    """
    flow = {str(e.get("id")): leads_to(e) for e in elements if e.get("type") not in NOT_A_STEP}
    usual = reached(flow, [str(e.get("id")) for e in elements if e.get("type") == "start"])
    out: dict[str, list[str]] = {}
    for e in elements:
        if e.get("type") == "exception" and isinstance(e.get("at"), str) and isinstance(e.get("handled_by"), str) \
                and e["handled_by"] not in usual:
            out.setdefault(e["at"], []).append(e["handled_by"])
    return out


def play(elements: list[dict], keep: tuple[str, ...] = (), blocked: str = "") -> tuple[set[str], list[str]]:
    """Follow everything that can happen: which steps are reached, and what is wrong with the splits and joins.

    A state is the set of links on which work is on its way. A split puts work on all of its links, a choice on one of
    them, and a join waits until there is work on each link that leads to it. Two pieces of work on one link mean that
    a step runs twice. `blocked` is a step that never happens. Plain steps between two others are taken out first, apart
    from those in `keep`, because they only add states.
    """
    kinds = {str(e.get("id")): str(e.get("type")) for e in elements if e.get("type") not in NOT_A_STEP}
    departures = {at: [h for h in to if h in kinds and h != at] for at, to in handlers(elements).items()}
    links = [("", i) for i, kind in kinds.items() if kind == "start"]
    links += [(str(e.get("id")), step) for e in elements if str(e.get("id")) in kinds for step in leads_to(e) if step in kinds]
    from_exceptions = [(at, h) for at, to in departures.items() if at in kinds for h in to]
    aside = set(range(len(links), len(links) + len(from_exceptions)))
    links += from_exceptions
    before = [a for a, _ in links]  # the last step on each link, for the messages
    alive = set(range(len(links)))
    for step, kind in kinds.items():
        into = [n for n in alive if links[n][1] == step]
        out = [n for n in alive if links[n][0] == step]
        plain = kind in ("start", "activity", "wait", "merge") and step not in (*keep, blocked) and not departures.get(step)
        if plain and len(into) == len(out) == 1 and into != out:
            links[into[0]], before[into[0]] = (links[into[0]][0], links[out[0]][1]), before[out[0]]
            alive.discard(out[0])
    into_step: dict[str, set[int]] = {}
    out_of: dict[str, list[int]] = {}
    for n in sorted(alive):
        into_step.setdefault(links[n][1], set()).add(n)
        out_of.setdefault(links[n][0], []).append(n)
    reached_steps: set[str] = set()
    wrong: list[str] = []
    todo = [frozenset({n}) for n in out_of.get("", [])]
    seen = set(todo)
    while todo:
        state = todo.pop()
        moved = False
        for n in sorted(state):
            step = links[n][1]
            taken = into_step[step] if kinds[step] == "join" else {n}
            if step == blocked or not taken <= state:
                continue
            moved = True
            reached_steps.add(step)
            usual = [m for m in out_of.get(step, []) if m not in aside]
            given = [[m] for m in usual] if kinds[step] == "choice" else [usual]
            for new in [*given, *([m] for m in out_of.get(step, []) if m in aside)]:
                rest = state - taken
                if rest & set(new):
                    wrong.append(f"{step}: can run twice at the same time. Branches of a split need a join where they meet")
                    continue
                after = rest | set(new)
                if after not in seen:
                    seen.add(after)
                    todo.append(after)
        if state and not moved and not blocked:
            for join in sorted({links[n][1] for n in state}):
                missing = ", ".join(sorted({before[n] for n in into_step[join] - state}))
                wrong.append(f"{join}: can wait for ever for {missing}. Ways of one choice need a merge before a join, "
                             "and a choice that can end the process belongs after the join")
        if len(seen) > MOST_STATES:
            return reached_steps, [*dict.fromkeys(wrong), TOO_MUCH]
    return reached_steps, list(dict.fromkeys(wrong))


def check(draft: dict, sources: dict[str, Source], compared: bool = True) -> list[str]:
    """Everything that is wrong with a draft. The order is looked at once all fields are right."""
    process = draft.get("process")
    if not isinstance(process, dict):
        return ["the draft has no process"]
    out = [f"{name} is no field of a draft" for name in sorted(draft.keys() - {"process", "sources", "elements", "open_questions"})]
    out += [f"process: {name} is no field of a process"
            for name in sorted(process.keys() - {"key", "process_key", "name", "purpose", "owner", "quotes"})]
    if not is_text(process.get("name")):
        out.append("process: name has no text")
    out += [f"process: {line}" for line in name_problems(process, "name", "owner")]
    out += [f"process: {name} has to be letters, digits, - and _" for name in ("key", "process_key")
            if not isinstance(process.get(name), str) or not ID.fullmatch(process[name])]
    for name, missing in (("purpose", "gives one"), ("owner", "names one")):
        if name not in process:
            out.append(f"process: has no {name}. Give null if no source {missing}")
        elif process[name] is not None and not is_text(process[name]):
            out.append(f"process: {name} has no text")
    out += [f"process: {line}" for line in quote_problems(process, sources, compared)]
    questions = draft.get("open_questions", [])
    if not isinstance(questions, list) or not all(map(is_text, questions)):
        out.append("open_questions is no list of texts")
    given = draft.get("elements")
    if not isinstance(given, list) or not given:
        return [*out, "the draft has no elements"]
    seen: set[str] = set()
    whole = True
    for number, element in enumerate(given, 1):
        name = element.get("id") if isinstance(element, dict) else None
        if not isinstance(name, str) or not ID.fullmatch(name) or str(element.get("type")) not in FIELDS:
            out.append(f"element {number}: needs an id of letters, digits, - and _, and a type out of {', '.join(FIELDS)}")
            whole = False
            continue
        if name.lower() in seen:
            out.append(f"{name}: two elements have this id")
        seen.add(name.lower())
        wrong = list(field_problems(element))
        whole = whole and not wrong
        out += [f"{name}: {line}" for line in [*wrong, *quote_problems(element, sources, compared)]]
    return [*out, *performer_problems(given), *flow_problems(given)] if whole else out


def performer_problems(elements: list[dict]) -> Iterator[str]:
    """A name that is a system in one place and not in another would become two records."""
    does: dict[str, dict[bool, dict]] = {}
    for e in elements:
        if e["type"] == "activity" and e["performer"]:
            does.setdefault(slug(named(e["performer"])), {}).setdefault(e["done_by"] == "system", e)
    for places in does.values():
        if len(places) > 1:
            yield (f"{places[False]['id']}: done_by has to be the same as in {places[True]['id']}, "
                   f"where {named(places[True]['performer'])} is a system")


# Gaps

def passages(text: str) -> Iterator[tuple[int, int]]:
    """Each sentence, list item and row of a table. Headings, front matter and marks of the format are left out."""
    begin = 0
    if text.startswith("---\n"):
        close = text.find("\n---\n", 3)
        lines = text[4:max(close, 4)].split("\n")
        keys = [line.partition(":")[0] for line in lines if re.match(FIELD, line)]
        # Fields without an empty line, each once. The turns of a transcript look alike, but a speaker comes back
        if keys and len(set(keys)) == len(keys) and all(map(FRONT_MATTER.match, lines)):
            begin = close + 5
    blocks: list[tuple[int, int]] = []
    going = False
    fenced = ""
    for start, line in zip(line_starts(text), text.split("\n"), strict=True):
        fence = re.match(r"\s*(`{3,}|~{3,})(.*)", line) if start >= begin else None
        if fence and fenced and (not fence[1].startswith(fenced) or fence[2].strip()):
            fence = None  # another mark inside the block
        if fence:
            fenced = "" if fenced else fence[1]
        if start < begin or fence or not re.search(r"\w", line) or (not fenced and re.match(r"\s*#{1,6}\s", line)):
            going = False
            continue
        end = start + len(line)
        marker = None if fenced else re.match(r"\s*([-*+]|\d+[.)])\s+", line)
        start += marker.end() if marker else 0
        if going and not marker and not line.lstrip().startswith("|"):
            blocks[-1] = (blocks[-1][0], end)
        else:
            blocks.append((start, end))
        going = not line.lstrip().startswith("|")
    for start, end in blocks:
        here = start
        for stop in [*(m.end() for m in SENTENCE_END.finditer(text, start, end)), end]:
            if re.search(r"\w", text[here:stop]):
                yield here, stop
            here = stop


def quoted(draft: dict, sources: dict[str, Source]) -> dict[str, list[tuple[int, int]]]:
    """The places that the draft quotes, by source."""
    out: dict[str, list[tuple[int, int]]] = {name: [] for name in sources}
    process = draft.get("process")
    for owner in [process if isinstance(process, dict) else {}, *elements_of(draft)]:
        for quote in rows(owner.get("quotes")):
            source = str(quote.get("source"))
            if source in sources:
                place = locate(sources[source].text, quote.get("lines"), quote.get("text"))
                if not isinstance(place, str):
                    out[source].append(place)
    return out


def words_in(text: str) -> int:
    """How many words a text has. Where a script puts no spaces between words, two signs count as one."""
    spaced = UNSPACED.sub(" ", text)
    return sum(bool(re.search(r"\w", word)) for word in spaced.split()) + len(UNSPACED.findall(text)) // 2


def shown(source: Source, start: int, end: int) -> str:
    """A part of a source on one line, after its place."""
    start += len(source.text[start:end]) - len(source.text[start:end].lstrip())
    return f"  {source.path}:{line_of(source.text, start)}: {' '.join(source.text[start:end].split())}"


def gaps(draft: dict, sources: dict[str, Source]) -> list[str]:
    """What the draft leaves out of its sources, and what the sources leave out."""
    out: list[str] = []
    places = quoted(draft, sources)
    left, parts, total = [], [], 0
    for source in sources.values():
        for start, end in passages(source.text):
            total += 1
            here = sorted(place for place in places[source.id] if place[0] < end and start < place[1])
            if not here:
                left.append(shown(source, start, end))
                continue
            covered = start
            for begin, stop in [*here, (end, end)]:
                if words_in(source.text[covered:max(begin, covered)]) >= LONG_PART:
                    parts.append(shown(source, covered, begin))
                covered = max(covered, stop)
    out += [f"Passages that no element quotes: {len(left)} of {total}", *left]
    out += [f"Longer parts of the other passages that no element quotes: {len(parts)}", *parts]
    process = draft.get("process")
    silent = [f"  {words}" for name, words in (("purpose", "why the process exists"), ("owner", "who owns the process"))
              if not (isinstance(process, dict) and is_text(process.get(name)))]
    silent += [f"  who performs {e.get('id')}: {e.get('name')}" for e in elements_of(draft)
               if e.get("type") == "activity" and not is_text(e.get("performer"))]
    silent += [f"  whether a person or a system does {e.get('id')}: {e.get('name')}" for e in elements_of(draft)
               if e.get("type") == "activity" and e.get("done_by") is None]
    unnamed = [str(quote.get("source")) for owner in [process if isinstance(process, dict) else {}, *elements_of(draft)]
               for quote in rows(owner.get("quotes")) if quote.get("said_by") is None]
    silent += [f"  who says {unnamed.count(source.id)} of the quotes from {source.path}" for source in sources.values()
               if source.kind in SPOKEN and source.id in unnamed]
    out += [f"What the sources do not say: {len(silent)}", *silent]
    asked = draft.get("open_questions")
    questions = [f"  {question}" for question in asked] if isinstance(asked, list) else []
    return [*out, f"Open questions: {len(questions)}", *questions]


# Compare repeated drafts

@dataclass(frozen=True)
class Item:
    """One element of one draft, with the characters that it quotes."""

    element: dict
    at: frozenset[tuple[str, int]]


def words_of(name: object) -> set[str]:
    return set(re.findall(r"\w+", str(name).lower()))


def likeness(one: Item, other: Item) -> float:
    """How alike two elements are: the shared part of their quotes and of their names. 0 if they cannot be the same."""
    if one.element.get("type") != other.element.get("type") or not one.at & other.at:
        return 0.0
    names = words_of(one.element.get("name")), words_of(other.element.get("name"))
    return (len(one.at & other.at) / len(one.at | other.at)
            + len(names[0] & names[1]) / max(1, len(names[0] | names[1])))


def items(draft: dict, sources: dict[str, Source]) -> list[Item]:
    out = []
    for element in elements_of(draft):
        at: set[tuple[str, int]] = set()
        for name, places in quoted({"elements": [element]}, sources).items():
            at |= {(sources[name].digest, n) for start, end in places for n in range(start, end)}
        out.append(Item(element, frozenset(at)))
    return out


def grouped(drafts: list[list[Item]]) -> list[dict[int, Item]]:
    """The elements of all drafts, those that are the same together, by the number of their draft."""
    groups: list[dict[int, Item]] = []
    for number, found in enumerate(drafts):
        alike = sorted(((-max(likeness(item, other) for other in group.values()), g, i)
                        for g, group in enumerate(groups) for i, item in enumerate(found)))
        used: set[int] = set()
        taken: set[int] = set()
        for score, g, i in alike:
            if score < 0 and g not in used and i not in taken:
                groups[g][number] = found[i]
                used.add(g)
                taken.add(i)
        groups += [{number: item} for i, item in enumerate(found) if i not in taken]
    return groups


def compare(drafts: list[tuple[dict, dict[str, Source]]]) -> tuple[list[str], list[str], int]:
    """Where drafts of the same sources differ: in what they hold, and only in the wording of the purpose, conditions, rules and handling.

    Whether two wordings mean the same is for the reader to say, so every one that differs is given.
    """
    digests = [{source.digest for source in sources.values()} for _, sources in drafts]
    if any(other != digests[0] for other in digests[1:]):
        raise Unusable("the drafts were not made from the same sources")
    groups = grouped([items(draft, sources) for draft, sources in drafts])
    count = len(drafts)
    out: list[str] = []
    wordings: list[str] = []
    whole = [p if isinstance(p := draft.get("process"), dict) else {} for draft, _ in drafts]
    owners = [named(process.get("owner")) for process in whole]
    if len({owner.lower() for owner in owners}) > 1:
        out.append("the owner of the process is " + ", ".join(f"{o} in draft {n}" for n, o in enumerate(owners, 1)))
    purposes = [str(process.get("purpose") or NOT_STATED) for process in whole]
    if len(set(purposes)) > 1 and NOT_STATED in purposes:
        out.append("the purpose of the process is " + ", ".join(f"{p} in draft {n}" for n, p in enumerate(purposes, 1)))
    elif len({" ".join(purpose.lower().split()) for purpose in purposes}) > 1:
        wordings += ["the purpose of the process:", *(f"  draft {n}: {p}" for n, p in enumerate(purposes, 1))]
    names: dict[tuple[int, str], int] = {}
    for g, group in enumerate(groups):
        for number, item in group.items():
            names[number, str(item.element.get("id"))] = g

    def title(g: int) -> str:
        element = next(iter(groups[g].values())).element
        return f"{element.get('type')} \"{element.get('name')}\""

    def said(number: int, element: dict, name: str) -> str:
        """What a draft says in one field. An id stands for the element that it names."""
        value = element.get(name)
        if name in ("at", "handled_by", "applies_to"):
            ids = value if isinstance(value, list) else [] if value is None else [value]
            titles = {title(names[number, str(i)]) if (number, str(i)) in names else str(i) for i in ids}
            return ", ".join(sorted(titles)) or "nothing"
        return named(value) if name == "performer" else str(value or NOT_STATED)

    def ways(number: int, element: dict) -> str:
        """Each outcome of a choice: its condition, or its label if it has none, and where it leads."""
        return "; ".join(sorted(f"{o.get('condition') or f'({o.get("label")})'} -> "
                                f"{title(names[number, str(o.get('next'))]) if (number, str(o.get('next'))) in names else o.get('next')}"
                                for o in rows(element.get("outcomes"))))

    for g, group in enumerate(groups):
        if len(group) < count:
            out.append(f"{title(g)} is only in {', '.join(f'draft {n + 1}' for n in group)}")
        kind = str(next(iter(group.values())).element.get("type"))
        for name in [f for f in FIELDS.get(kind, ()) if f in COMPARED]:
            values = {n: said(n, item.element, name) for n, item in group.items()}
            if len({value.lower() for value in values.values()}) > 1:
                out.append(f"{title(g)}: {name} is " + ", ".join(f"{v} in draft {n + 1}" for n, v in values.items()))
        if kind in ("choice", "rule", "exception"):
            field = "statement" if kind == "rule" else "handling"
            texts = {n: ways(n, item.element) if kind == "choice" else str(item.element.get(field) or NOT_STATED)
                     for n, item in group.items()}
            if len({" ".join(text.lower().split()) for text in texts.values()}) > 1:
                wordings += [f"{title(g)}:", *(f"  draft {n + 1}: {text}" for n, text in texts.items())]
    follows: dict[tuple[int, int], list[int]] = {}
    for number, (draft, _) in enumerate(drafts):
        for element in elements_of(draft):
            here = names[number, str(element.get("id"))]
            for step in leads_to(element):
                there = names.get((number, step))
                if there is not None and len(groups[here]) == len(groups[there]) == count:
                    follows.setdefault((here, there), []).append(number)
    for (here, there), where in follows.items():
        if len(set(where)) < count:
            out.append(f"{title(there)} follows {title(here)} only in "
                       + ", ".join(f"draft {n + 1}" for n in dict.fromkeys(where)))
    return out, wordings, sum(len(group) == count for group in groups)


# Records

def scalar(value: object) -> str:
    """A value in YAML. A text is always in quotes, so that no reader takes it for a date or a number."""
    if not isinstance(value, str):
        return json.dumps(value)
    named = {'"': '\\"', "\\": "\\\\", "\n": "\\n", "\t": "\\t"}
    return '"' + "".join(named.get(c) or (c if c.isprintable() else f"\\U{ord(c):08x}") for c in value) + '"'


def yaml_lines(value: dict, indent: str = "") -> Iterator[str]:
    for key, item in value.items():
        if isinstance(item, dict):
            yield f"{indent}{key}:"
            yield from yaml_lines(item, indent + "  ")
        elif isinstance(item, list):
            yield f"{indent}{key}:"
            for row in item:
                if isinstance(row, dict):
                    inner = list(yaml_lines(row, indent + "  "))
                    yield f"{indent}- {inner[0].lstrip()}"
                    yield from inner[1:]
                else:
                    yield f"{indent}- {scalar(row)}"
        else:
            yield f"{indent}{key}: {scalar(item)}"


def named(performer: object) -> str:
    return performer.strip() if is_text(performer) else NOT_STATED


def digest(text: str) -> str:
    return hashlib.sha256(text.encode()).hexdigest()[:8]


def slug(name: str) -> str:
    """A name for an address. If it had to lose something, a digest keeps two names apart."""
    plain = " ".join(name.lower().split())
    out = re.sub(r"[^a-z0-9]+", "-", plain).strip("-")[:60]
    return out if out == plain.replace(" ", "-") else f"{out}-{digest(plain)}".strip("-")


def sentence(text: str) -> str:
    return text if text.rstrip().endswith((".", "?", "!")) else f"{text}."


class Records:
    """The MIF records of one draft."""

    def __init__(self, draft: dict, sources: dict[str, Source], made_by: str, day: str, compared: bool) -> None:
        self.draft, self.sources, self.made_by, self.day = draft, sources, made_by, day
        self.level = "quote-verified" if compared else "extracted"
        self.key: str = draft["process"]["key"]
        self.files: dict[str, str] = {}
        self.titles: dict[str, str] = {}
        self.evidence: dict[tuple[str, str, str, str], str] = {}
        self.performers: dict[str, dict] = {}

    def urn(self, entity_id: str) -> str:
        return f"urn:mif:{uuid.uuid5(SPACE, f'{self.key}/{entity_id}')}"

    def write(self, entity: dict, space: str, summary: str, links: list[tuple[str, str]]) -> None:
        """Add one record. The links name entity ids, whose titles are known by now."""
        kind, title, stamp = space.split("/")[0].strip("_"), entity["name"], f"{self.day}T00:00:00Z"
        links = list(dict.fromkeys(links))
        front: dict[str, object] = {
            "id": self.urn(entity["entity_id"]).removeprefix("urn:mif:"), "type": kind, "created": stamp, "modified": stamp,
            "title": title, "summary": summary, "namespace": space,
            "ontology": {"'@type'": "OntologyReference", "id": "business-process", "version": ONTOLOGY_VERSION}, "entity": entity}
        if links:
            front["relationships"] = [{"type": link, "target": self.urn(to)} for link, to in links]
        front["temporal"] = {"validFrom": stamp, "recordedAt": stamp}
        front["provenance"] = {"sourceType": "agent_inferred", "agent": self.made_by,
                               "sourceRef": ", ".join(source.path for source in self.sources.values())}
        body = ["---", *yaml_lines(front), "---", "", f"# {title}", "", summary]
        if links:
            body += ["", "## Relationships", "", *(f"- {link} [{re.sub(r'([][])', r'\\\1', self.titles[to])}]({self.urn(to)})" for link, to in links)]
        name = f"{entity['entity_id'].lower()}.md"
        if name in self.files:
            raise Unusable(f"two records would have the name {name}. Change an id in the draft")
        self.files[name] = "\n".join(body) + "\n"

    def evidence_of(self, owner: dict) -> list[tuple[str, str]]:
        """Links to the evidence of an element. The same quote is one record, however often it is used."""
        out = []
        for quote in owner["quotes"]:
            text = self.sources[str(quote["source"])].text
            at, lines = locate(text, quote["lines"], quote["text"]), str(quote["lines"])
            if not isinstance(at, str):  # the exact lines, unless the quote stands on several of the lines given
                until = [*line_starts(text), len(text)][int(lines.rpartition("-")[2])]
                exact = set()
                begin = at[0]
                while begin >= 0:
                    exact.add((line_of(text, begin), line_of(text, begin + len(quote["text"]) - 1)))
                    begin = text.find(quote["text"], begin + 1, until)
                if len(exact) == 1:
                    first, last = exact.pop()
                    lines = str(first) if first == last else f"{first}-{last}"
            known = (str(quote["source"]), lines, quote["text"], (quote.get("said_by") or "").strip())
            if known not in self.evidence:
                self.evidence[known] = f"{self.key}-EV-{digest(json.dumps([self.sources[known[0]].path, *known[1:]]))}"
                self.titles[self.evidence[known]] = self.evidence_name(known)
            out.append(("evidenced-by", self.evidence[known]))
        return out

    def evidence_name(self, known: tuple[str, str, str, str]) -> str:
        return f"{Path(self.sources[known[0]].path).name}, {place_of(known[1])}"

    def performer(self, name: str | None, system: bool, work: str | None = None) -> str:
        """The entity id of a role, or of a system."""
        name = named(name)
        found = f"{self.key}-{'SYS' if system else 'ROLE'}-{slug(name)}"
        entry = self.performers.setdefault(found, {"name": name[0].upper() + name[1:], "system": system, "work": []})
        entry["work"] += [work] if work else []
        self.titles[found] = entry["name"]
        return found

    def element(self, element: dict, order: int) -> None:
        kind, own = element["type"], f"{self.key}-{element['id']}"
        links = [("followed-by", f"{self.key}-{step}") for step in leads_to(element)]
        entity: dict[str, object] = {"name": element["name"], "entity_type": "", "entity_id": own}
        state = {"status": "proposed" if kind == "rule" else "draft", "evidence_level": self.level}
        if kind == "activity":
            system = element["done_by"] == "system"
            links.append(("activity-performed-by", self.performer(element["performer"], system, element["name"])))
            entity |= {"entity_type": "process-activity", "activity_type": "service" if system else "manual" if element["done_by"] else "not-stated",
                       "display_order": order}
            if element["done_by"] == "person":
                entity["known_ambiguities"] = [MANUAL]
        elif kind in ("start", "end", "wait"):
            entity |= {"entity_type": "process-event",
                       "event_position": "intermediate" if kind == "wait" else kind}
        elif kind in ("choice", "split", "join", "merge"):
            entity |= {"entity_type": "decision-point",
                       "gateway_kind": "exclusive" if kind in ("choice", "merge") else "parallel",
                       "direction": "join" if kind in ("join", "merge") else "split"}
            open_ways = sum(not is_text(row.get("condition")) for row in element.get("outcomes", []))
            if kind == "choice":
                entity |= {"question": element["question"], "judgment_needed": open_ways > 1}
            if kind in ("choice", "split"):
                entity["outcomes"] = [
                    {"label": row["label"], "target_id": f"{self.key}-{row['next']}",
                     **({"condition": row["condition"]} if is_text(row.get("condition"))
                        else {"is_default": True} if kind == "choice" and open_ways == 1 else {})} for row in element["outcomes"]]
        elif kind == "rule":
            entity |= {"entity_type": "process-rule", "statements": [element["statement"]],
                       "constraint_type": element["rule_kind"], "hardness": element["strength"],
                       "check_method": "not-checked"}
            links = [("governs-work", f"{self.key}-{step}") for step in element["applies_to"]] or [("governs-work", self.key)]
        else:
            entity |= {"entity_type": "process-exception", "exception_kind": element["exception_kind"],
                       "sanctioned": "unknown"}
            if element["handling"]:
                entity["handling"] = element["handling"]
            links = [("exception-of", f"{self.key}-{element['at']}")]
            if element["handled_by"]:
                links.append(("handled-by-activity", f"{self.key}-{element['handled_by']}"))
        self.write(entity | state, "_semantic/process-rules" if kind == "rule" else "_procedural/processes",
                   element["statement"] if kind == "rule" else f"{sentence(element['name'])} A draft taken from the sources.",
                   links + self.evidence_of(element))

    def make(self) -> dict[str, str]:
        process, elements = self.draft["process"], elements_of(self.draft)
        self.titles = {self.key: process["name"], **{f"{self.key}-{e['id']}": e["name"] for e in elements}}
        kinds = {source.kind for source in self.sources.values()}
        state = ("as-documented" if "document" in kinds else "as-described" if kinds & set(SPOKEN) else "as-observed")
        links = [("has-element", f"{self.key}-{e['id']}") for e in elements if e["type"] != "rule"]
        links += [("process-owned-by", self.performer(process.get("owner"), False)), *self.evidence_of(process)]
        self.write({"name": process["name"], "entity_type": "process-definition", "entity_id": self.key,
                    "process_key": process["process_key"].lower(), "model_state": state,
                    "definition_version": "1", **({"purpose": process["purpose"]} if process["purpose"] else {}),
                    "flow_style": "ordered", "status": "draft", "evidence_level": self.level},
                   "_procedural/processes", process["purpose"] or f"{sentence(process['name'])} The sources do not say why.", links)
        for order, element in enumerate(elements, 1):
            self.element(element, order)
        for entity_id, entry in self.performers.items():
            entity = {"name": entry["name"], "entity_type": "component" if entry["system"] else "role", "entity_id": entity_id}
            work = list(dict.fromkeys(entry["work"]))
            if entry["system"]:
                entity["responsibility"] = "; ".join(work)
            elif work:
                entity["responsibilities"] = work
            what = "which system this is" if entry["system"] else "who this is"
            missing = f"The sources do not say {what}. A person has to name it." if entry["name"] == NOT_STATED else ""
            self.write(entity, "_semantic/entities", missing or f"{sentence(entry['name'])} A draft taken from the sources.", [])
        for known, entity_id in self.evidence.items():
            self.write(self.evidence_entity(known, entity_id), "_episodic/evidence", "A passage from a source.", [])
        return self.files

    def evidence_entity(self, known: tuple[str, str, str, str], entity_id: str) -> dict:
        source, lines, text, said_by = self.sources[known[0]], *known[1:]
        entity = {"name": self.titles[entity_id], "entity_type": "evidence-item", "entity_id": entity_id,
                  "source_kind": source.kind, "source_ref": source.path, "source_digest": source.digest,
                  "locator": place_of(lines), "exact_quote": text, "captured_on": self.day,
                  "extraction_method": "model", "extractor_version": self.made_by}
        if said_by and said_by.strip().lower() != INTERVIEWER:
            entity["informant_role"] = said_by.strip()
        return entity


def write_records(files: dict[str, str], folder: Path) -> None:
    """Write all records or none: they go to a folder beside the target, which takes its place at the end."""
    if folder.exists() and any(folder.iterdir()):
        raise Unusable(f"{folder} is not empty. Give a new folder, so that no record is lost")
    folder.parent.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(prefix=".records-", dir=folder.parent) as name:
        ready = Path(name) / "records"
        ready.mkdir()
        for file, text in files.items():
            (ready / file).write_text(text, encoding="utf-8", newline="\n")
        if folder.exists():
            folder.rmdir()
        ready.rename(folder)


# Commands

def load(path: Path) -> tuple[dict, dict[str, Source]]:
    draft = read_draft(path)
    return draft, read_sources(draft, path.parent)


def run(args: argparse.Namespace) -> int:
    if args.command == "lines":
        text, _ = read_text(args.source)
        for number, line in enumerate(text.removesuffix("\n").split("\n"), 1):
            print(f"{number:4}  {line}")
        return 0
    if args.command == "compare":
        if len(args.drafts) < 2:
            raise Unusable("compare needs two drafts or more")
        different, wordings, same = compare([load(path) for path in args.drafts])
        read = ["The purpose, conditions, rules and handling in other words. Read whether they mean the same:", *wordings] if wordings else []
        for line in [*different, *read]:
            print(line)
        print(f"{same} elements are in all {len(args.drafts)} drafts, {len(different)} differences, "
              f"{sum(not line.startswith('  ') for line in wordings)} other wordings")
        return 1 if different or wordings else 0
    if args.command == "records" and not is_text(args.made_by):
        raise Unusable("--made-by is empty. Name the assistant and model that made the draft")
    draft, sources = load(args.draft)
    if args.command == "gaps":
        print("\n".join(gaps(draft, sources)))
        return 0
    wrong = check(draft, sources, args.command == "check" or not args.not_compared)
    if wrong or args.command == "check":
        print("\n".join([*wrong, f"{len(elements_of(draft))} elements checked, {len(wrong)} problems"]))
        return 1 if wrong else 0
    made = Records(draft, sources, args.made_by, args.captured_on.isoformat(), not args.not_compared).make()
    write_records(made, args.folder)
    print(f"{len(made)} records written to {args.folder}")
    return 0


def main() -> int:
    parser = argparse.ArgumentParser(description="Check a draft of a process against its sources, and make MIF records.")
    commands = parser.add_subparsers(dest="command", required=True)
    commands.add_parser("lines", help="print a source with its line numbers").add_argument("source", type=Path)
    for name, text in (("check", "find wrong quotes, places, fields and order"),
                       ("gaps", "list what no element quotes, and what the sources do not say")):
        commands.add_parser(name, help=text).add_argument("draft", type=Path)
    commands.add_parser("compare", help="show where repeated drafts differ").add_argument("drafts", type=Path, nargs="+")
    records = commands.add_parser("records", help="write the records of a draft without problems")
    records.add_argument("draft", type=Path)
    records.add_argument("folder", type=Path, help="a new or empty folder")
    records.add_argument("--made-by", required=True, help="the assistant and model that made the draft")
    records.add_argument("--captured-on", type=datetime.date.fromisoformat, default=datetime.datetime.now(datetime.UTC).date(),
                         help="the date of the records, such as 2026-12-29. Today in UTC, if left out")
    records.add_argument("--not-compared", action="store_true",
                         help="do not compare the quotes, and give every record the evidence level extracted")
    for stream in (sys.stdout, sys.stderr):
        if isinstance(stream, io.TextIOWrapper):
            stream.reconfigure(encoding="utf-8", errors=stream.errors)  # sources hold signs that not every computer prints by default
    try:
        return run(parser.parse_args())
    except (Unusable, OSError) as error:
        print(f"This could not run: {error}", file=sys.stderr)
        return 2


if __name__ == "__main__":
    raise SystemExit(main())
