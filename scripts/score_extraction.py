#!/usr/bin/env python3
"""Score recorded drafts of the extraction skill against the marked elements. No model takes part.

  uv run python scripts/score_extraction.py                 print the scores of all recorded runs
  uv run python scripts/score_extraction.py --details       and say what was missed, wrong or not kept
  uv run python scripts/score_extraction.py --check         fail if RESULTS.md is not what the recorded runs give
  uv run python scripts/score_extraction.py --write         write RESULTS.md
"""
from __future__ import annotations

import argparse
import hashlib
import json
import sys
from collections.abc import Iterable, Sequence
from dataclasses import dataclass, field
from pathlib import Path, PurePosixPath

ROOT = Path(__file__).resolve().parent.parent
SKILL = ROOT / "skills" / "extract-process"
sys.path[:0] = [str(ROOT / "scripts"), str(SKILL / "scripts")]
import extraction_cases as cases
import process_draft as drafts

PAGES = ROOT / "evals" / "extract-process"
RUNS = PAGES / "runs"
RESULTS = PAGES / "RESULTS.md"
TOO_LONG = 200
PROCESS_NOTES = ("no quote of the process", "no text gives a purpose", "the purpose is not", "the draft does not say whether")


@dataclass(frozen=True)
class Score:
    """What code counts in one draft, or in several together."""

    marked: int = 0
    found: int = 0
    extracted: int = 0
    correct: int = 0
    quotes: int = 0
    exact: int = 0
    pairs: int = 0
    in_order: int = 0
    changes: int = 0
    kept: int = 0
    drafts: int = 0
    accepted: int = 0
    optional: int = 0
    wholes: int = 0  # texts whose marks say what names the process
    named: int = 0
    purposes: int = 0
    purposes_right: int = 0
    notes: tuple[str, ...] = field(default=())

    def __add__(self, other: Score) -> Score:
        return Score(*(getattr(self, name) + getattr(other, name) for name in self.__dataclass_fields__))

    @property
    def share_found(self) -> float:
        return self.found / self.marked if self.marked else 0.0

    @property
    def share_correct(self) -> float:
        return self.correct / self.extracted if self.extracted else 0.0


def ranges(text: str, passage: str) -> list[tuple[int, int]]:
    out, start = [], text.find(passage)
    while start >= 0:
        out.append((start, start + len(passage)))
        start = text.find(passage, start + 1)
    return out


def quote_places(case: cases.Case, draft: dict, owner: dict) -> tuple[list[tuple[str, int, int]], int]:
    """The exact quotes of an element, as places in the texts, and the number of all its quotes."""
    names = {str(row.get("id")): Path(str(row.get("path"))).name for row in drafts.rows(draft.get("sources"))}
    quotes = owner.get("quotes")
    given = quotes if isinstance(quotes, list) else []
    out = []
    for quote in drafts.rows(given):
        name = names.get(str(quote.get("source")), "")
        place = drafts.locate(case.texts.get(name, ""), quote.get("lines"), quote.get("text"))
        if not isinstance(place, str):
            out.append((name, *place))
    return out, len(given)


def fits(case: cases.Case, mark: cases.Mark, element: dict, places: Iterable[tuple[str, int, int]]) -> bool:
    """Whether an element is the marked one: its type, its performer, its name, and a quote that shows it.

    The quote covers half of the marked passage or lies half within it. It has two words or more, and is at most
    TOO_LONG characters longer than the passage.
    """
    if element.get("type") not in mark.types:
        return False
    name = str(element.get("name")).lower()
    if mark.words and element.get("type") == "activity" and not any(word.lower() in name for word in mark.words):
        return False
    performer = drafts.named(element.get("performer")).lower()
    if mark.by and performer not in [who.lower() for who in mark.by]:
        return False
    return shows(case, mark.at, places)


def shows(case: cases.Case, passages: Iterable[str], places: Iterable[tuple[str, int, int]]) -> bool:
    """Whether one of the quotes shows one of the passages."""
    return any(end - start <= stop - begin + TOO_LONG and len(case.texts[text][start:end].split()) > 1
               and 2 * (min(end, stop) - max(start, begin)) >= min(end - start, stop - begin)
               for text, start, end in places for passage in passages
               for begin, stop in ranges(case.texts[text], passage))


def of_the_process(case: cases.Case, process: dict, places: list[tuple[str, int, int]]) -> tuple[int, int, list[str]]:
    """Whether the quotes of the process name it, whether its purpose is that of the text, and what is wrong."""
    named = shows(case, case.whole, places)
    purpose = process.get("purpose")
    wrong = [] if named else ["no quote of the process names it"]
    if "purpose" not in process:
        wrong.append("the draft does not say whether there is a purpose")
    elif case.purpose is None and purpose is not None:
        wrong.append(f"no text gives a purpose, but the draft does: {purpose!r}")
    elif case.purpose is not None and not (drafts.is_text(purpose) and shows(case, case.purpose, places)):
        wrong.append("the purpose is not given with the passage that states it")
    return int(named), int(len(wrong) == int(not named)), wrong


def pair_up(options: Sequence[Sequence[int]]) -> dict[int, int]:
    """The most marks that can each have an element of their own: mark to element."""
    taken: dict[int, int] = {}

    def place(mark: int, seen: set[int]) -> bool:
        for element in options[mark]:
            if element not in seen:
                seen.add(element)
                if element not in taken or place(taken[element], seen):
                    taken[element] = mark
                    return True
        return False

    for mark in range(len(options)):
        place(mark, set())
    return {mark: element for element, mark in taken.items()}


def comes_before(draft: dict, first: str, then: str) -> bool:
    """Whether `then` can happen, but only once `first` has happened.

    If a choice leads to the activity that handles an exception, that is the way to it. The draft may name an earlier
    step as the one that the exception departs from, but that is no second way.
    """
    elements = drafts.elements_of(draft)
    chosen = {step for e in elements if e.get("type") == "choice" for step in drafts.leads_to(e)}
    elements = [e for e in elements if e.get("type") != "exception" or e.get("handled_by") not in chosen]
    usual, without = (drafts.play(elements, (first, then), blocked) for blocked in ("", first))
    if drafts.TOO_MUCH in without[1]:
        return False  # the search was cut off, so it does not show that `then` cannot happen
    return first != then and then in usual[0] and then not in without[0]


def score(case: cases.Case, draft: dict | None) -> Score:
    """Compare one draft with the marks of its text. No draft has found nothing and kept nothing."""
    if draft is None:
        return Score(marked=len(case.marks), pairs=len(case.before), changes=int(case.kept is not None), drafts=1,
                     wholes=int(bool(case.whole)), purposes=int(bool(case.whole)),
                     notes=(f"{case.id}: there is no draft that can be read",))
    elements = [e for e in drafts.elements_of(draft) if e.get("type") != "merge"]  # it only helps to draw the flow
    merges = [quote_places(case, draft, e) for e in drafts.elements_of(draft) if e.get("type") == "merge"]
    placed = [quote_places(case, draft, element) for element in elements]
    process = p if isinstance(p := draft.get("process"), dict) else {}
    own = quote_places(case, draft, process)
    options = [[i for i, element in enumerate(elements) if fits(case, mark, element, placed[i][0])]
               for mark in (*case.marks, *case.optional)]
    needed = pair_up(options[:len(case.marks)])
    used = set(needed.values())
    allowed = pair_up([[i for i in row if i not in used] for row in options[len(case.marks):]])
    ids = {mark.id: str(elements[needed[m]].get("id")) for m, mark in enumerate(case.marks) if m in needed}
    notes = [f"{case.id}: missed {mark.id}, {'/'.join(mark.types)}: {mark.at[0]!r}"
             for m, mark in enumerate(case.marks) if m not in needed]
    notes += [f"{case.id}: not marked: {element.get('type')} {element.get('name')!r}, by {element.get('performer')}"
              for i, element in enumerate(elements) if i not in used and i not in allowed.values()]

    def holds(pair: tuple[str, str]) -> bool:
        return pair[0] in ids and pair[1] in ids and comes_before(draft, ids[pair[0]], ids[pair[1]])

    lost = [pair for pair in case.before if not holds(pair)]
    notes += [f"{case.id}: {first} does not come before {then}" for first, then in lost]
    kept = 0
    if case.kept:
        names = [str(e.get("name")).lower() for e in elements if e.get("type") == "activity"]
        wrong = [f"{i} is not found" for i in case.kept.found if i not in ids]
        wrong += [f"an activity still has {word!r}" for word in case.kept.absent if any(word in name for name in names)]
        wrong += [f"{a} does not come before {b}" for a, b in case.kept.before if not holds((a, b))]
        kept = int(not wrong)
        notes += [f"{case.id}: CHANGE NOT KEPT: {line}" for line in wrong]
    quotes = own[1] + sum(count for _, count in placed + merges)
    exact = len(own[0]) + sum(len(places) for places, _ in placed + merges)
    if exact < quotes:
        notes.append(f"{case.id}: {quotes - exact} quotes are not exact")
    named, right, wrong = of_the_process(case, process, own[0]) if case.whole else (0, 0, [])
    notes += [f"{case.id}: {line}" for line in wrong]
    problems = problems_of(case, draft)
    notes += [f"{case.id}: the draft has a problem: {line}" for line in problems]
    return Score(len(case.marks), len(needed), len(elements) - len(allowed), len(needed), quotes, exact, len(case.before),
                 len(case.before) - len(lost), int(case.kept is not None), kept, 1, int(not problems), len(allowed),
                 int(bool(case.whole)), named, int(bool(case.whole)), right, tuple(notes))


def problems_of(case: cases.Case, draft: dict) -> list[str]:
    """What the skill's own check would say about a recorded draft."""
    return [*source_problems(case, draft), *drafts.check(draft, sources_of(case, draft))]


def source_problems(case: cases.Case, draft: dict) -> list[str]:
    """What is wrong with the sources that it names. The live runs put the texts in the folder `sources`."""
    try:
        paths = [PurePosixPath(row["path"]) for row in drafts.source_rows(draft)]
    except drafts.Unusable as error:
        return [str(error)]
    if len(set(paths)) < len(paths):
        return ["two sources have the same path"]
    return [f"there is no source {path}" for path in paths if path.parent != PurePosixPath("sources") or path.name not in case.texts]


def sources_of(case: cases.Case, draft: dict) -> dict[str, drafts.Source]:
    """The sources that a draft names, with the texts of its case."""
    return {str(row.get("id")): drafts.Source(str(row.get("id")), str(row.get("path")), str(row.get("kind")),
                                              case.texts.get(Path(str(row.get("path"))).name, ""), "")
            for row in drafts.rows(draft.get("sources"))}


# Recorded runs

def digest_of(folder: Path) -> str:
    """One digest for the skill: its instructions, and the script that tells an assistant what to correct."""
    total = hashlib.sha256()
    for path in [folder / "SKILL.md", *sorted((folder / "references").glob("*.md")), *sorted((folder / "scripts").glob("*.py"))]:
        total.update(path.relative_to(folder).as_posix().encode() + b"\0" + path.read_bytes() + b"\0")
    return f"sha256:{total.hexdigest()}"


@dataclass(frozen=True)
class Recorded:
    """The drafts that one assistant made of one set of cases, several times."""

    name: str
    about: dict
    runs: tuple[tuple[Score, Score], ...]  # for each run: the texts as they were written, and the changed versions
    texts: tuple[tuple[str, Score], ...] = ()  # each text of each run by itself
    same_cases: bool = True  # whether the texts and marks are those that the runs were made for


def read_targets() -> dict:
    return json.loads((PAGES / "targets.json").read_text(encoding="utf-8"))


def read_or_none(path: Path) -> dict | None:
    try:
        return drafts.read_draft(path)
    except drafts.Unusable:
        return None


def grade(case: cases.Case, draft: dict | None, targets: dict) -> list[dict]:
    """Whether each statement about a case holds, and why, in the form of skill-creator."""
    s = score(case, draft)
    notes = [note.removeprefix(f"{case.id}: ") for note in s.notes]

    def told(*starts: str) -> str:
        chosen = [note for note in notes if note.startswith(starts)]
        return "".join(f"\n- {note}" for note in chosen)

    results = (
        (s.accepted == 1, f"{s.accepted} of 1 drafts without problems{told('the draft has', 'there is no draft')}"),
        (s.exact == s.quotes > 0, f"{s.exact} of {s.quotes} quotes are exact"),
        (s.share_found >= targets["share_found"], f"{s.found} of {s.marked} found, {percent(s.share_found)}{told('missed', *PROCESS_NOTES)}"),
        (s.share_correct >= targets["share_correct"],
         f"{s.correct} of {s.extracted} correct, {percent(s.share_correct)}{told('not marked')}"),
        (s.kept == s.changes, f"{s.kept} of {s.changes} changes kept{told('CHANGE NOT KEPT')}"))
    return [{"text": text, "passed": passed, "evidence": evidence}
            for text, (passed, evidence) in zip(case.graders.values(), results, strict=False)]


def read_recorded(folder: Path, all_cases: list[cases.Case]) -> Recorded:
    about = json.loads((folder / "run.json").read_text(encoding="utf-8"))
    chosen = [case for case in all_cases if case.set == about["set"]]
    runs, single = [], []
    for number in range(1, about["runs"] + 1):
        here = folder / str(number)
        strange = {path.stem for path in here.glob("*.json")} - {case.id for case in chosen}
        if strange or not here.is_dir():
            raise cases.BadCase(f"{here}: does not fit the cases {', '.join(sorted(strange))}")
        plain, altered = Score(), Score()
        for case in chosen:
            one = score(case, read_or_none(here / f"{case.id}.json"))
            single.append((case.id, one))
            if case.kept:
                altered += one
            else:
                plain += one
        runs.append((plain, altered))
    if not runs:
        raise cases.BadCase(f"{folder}: has no runs")
    same = about.get("cases_digest") == cases.digest_of(chosen)
    return Recorded(folder.name, about, tuple(runs), tuple(single), same)


def meets(recorded: Recorded, targets: dict) -> bool:
    """Whether every run reaches every target, in the texts as written and in the changed versions."""
    return len(recorded.runs) >= targets["runs"] and all(
        one.share_found >= targets["share_found"] and one.share_correct >= targets["share_correct"]
        and one.exact >= targets["quotes_exact"] * one.quotes > 0 and one.kept >= targets["changes_kept"] * one.changes
        for run in recorded.runs for one in run)


def verdict(recorded: Recorded, targets: dict, skill_digest: str) -> str:
    if not recorded.same_cases:
        return "No proof of the target: the texts or their marks have changed since these runs"
    if recorded.about["skill_digest"] is None:
        return "Without the skill, for comparison"
    result = "Target reached" if meets(recorded, targets) else "Target missed"
    if recorded.about["skill_digest"] != skill_digest:
        earlier = f"{result} by an earlier version of the skill. " if recorded.about["set"] in cases.PROOFS else ""
        return f"{earlier}No proof of the target: the skill has changed since these runs"
    if recorded.about["set"] == cases.PROOFS[-1]:
        return result
    return "No proof of the target: these texts are used up" if recorded.about["set"] in cases.PROOFS else "With the skill"


def percent(value: float) -> str:
    return f"{int(value * 1000) / 10:.1f}%"  # rounded down, so that 89.96 never looks like 90


def report(all_recorded: list[Recorded], targets: dict, skill_digest: str) -> str:
    """The results as a page. The same recorded runs always give the same page."""
    out = ["# Results of the extraction skill", "",
           "Written by `scripts/score_extraction.py --write` from the recorded runs. Do not edit it.", "",
           (f"**Target, in the worst run:** {percent(targets['share_found'])} of the marked elements found, "
            f"{percent(targets['share_correct'])} of the extracted elements correct, every quote exact, every change kept. "
            f"It has to be reached both in the texts as written and in the changed versions.")]
    note = PAGES / "what-it-shows.md"
    if note.is_file():
        out += ["", note.read_text(encoding="utf-8").strip()]
    for name in cases.SETS[::-1]:
        group = [r for r in all_recorded if r.about["set"] == name]
        title = ("Tuning set: no result, because the skill was improved with it" if name not in cases.PROOFS
                 else "Reported result" if name == cases.PROOFS[-1] else f"Earlier result, with the texts of the set {name}")
        out += ["", f"## {title}"]
        if not group:
            out += ["", "No runs are recorded."]
        for recorded in group:
            about = recorded.about
            out += ["", (f"Made by {about['made_by']} on {about['date']}, runs of each text: {len(recorded.runs)}. "
                     f"**{verdict(recorded, targets, skill_digest)}.**")]
            for label, part in (("Texts as written", 0), ("Changed versions", 1)):
                scores = [run[part] for run in recorded.runs]
                if not any(s.marked for s in scores):
                    continue
                whole = any(s.wholes for s in scores)
                out += ["", (f"| {label} | Found | Correct | Optional, not counted | Quotes exact | Changes kept "
                             f"| Pairs in order | Drafts without problems |{' Process quoted | Purpose right |' if whole else ''}"),
                        "|---|---|---|---|---|---|---|---|" + "---|---|" * whole]
                for number, s in enumerate(scores, 1):
                    out.append(f"| Run {number} | {s.found} of {s.marked}, {percent(s.share_found)} "
                               f"| {s.correct} of {s.extracted}, {percent(s.share_correct)} | {s.optional} | {s.exact} of {s.quotes} "
                               f"| {f'{s.kept} of {s.changes}' if s.changes else 'none'} | {s.in_order} of {s.pairs} "
                               f"| {s.accepted} of {s.drafts} |"
                               + f" {s.named} of {s.wholes} | {s.purposes_right} of {s.purposes} |" * whole)
                found, correct = [s.share_found for s in scores], [s.share_correct for s in scores]
                out.append(f"| **Worst** | {percent(min(found))} | {percent(min(correct))} | | | | | |" + " | |" * whole)
                out.append(f"| **Average** | {percent(sum(found) / len(found))} "
                           f"| {percent(sum(correct) / len(correct))} | | | | | |" + " | |" * whole)
            if recorded.texts:
                low = min(recorded.texts, key=lambda row: (row[1].share_found, row[1].share_correct))
                wrong = min(recorded.texts, key=lambda row: row[1].share_correct)
                out += ["", (f"The weakest single text in one run: {percent(low[1].share_found)} found (`{low[0]}`), "
                             f"{percent(wrong[1].share_correct)} correct (`{wrong[0]}`). The target does not test single texts.")]
    return "\n".join(out) + "\n"


def main() -> int:
    parser = argparse.ArgumentParser(description="Score the recorded runs of the extraction skill.")
    parser.add_argument("--runs", type=Path, default=RUNS, help="the folder with the recorded runs")
    parser.add_argument("--results", type=Path, default=RESULTS, help="the page with the results")
    parser.add_argument("--details", action="store_true", help="say what was missed, wrong or not kept")
    how = parser.add_mutually_exclusive_group()
    how.add_argument("--check", action="store_true", help="fail if the page is not what the runs give")
    how.add_argument("--write", action="store_true", help="write the page")
    args = parser.parse_args()
    try:
        all_cases = cases.load_cases()
        targets = read_targets()
        folders = sorted(path.parent for path in args.runs.glob("*/run.json"))
        if not folders:
            raise cases.BadCase(f"{args.runs} holds no recorded runs")
        recorded = [read_recorded(folder, all_cases) for folder in folders]
        page = report(recorded, targets, digest_of(SKILL))
        if args.check and args.results.read_text(encoding="utf-8") != page:
            print(f"{args.results} is not what the recorded runs give. Run the command with --write", file=sys.stderr)
            return 1
    except (cases.BadCase, OSError, KeyError, TypeError, ValueError) as error:
        print(f"The runs could not be scored: {error}", file=sys.stderr)
        return 2
    if args.write:
        args.results.write_text(page, encoding="utf-8")
    print(page, end="")
    if args.details:
        for one in recorded:
            for number, run in enumerate(one.runs, 1):
                print("\n".join([f"\n{one.name}, run {number}", *(f"  {note}" for part in run for note in part.notes)]))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
