#!/usr/bin/env python3
"""Prepare, grade and record runs of the extraction skill. No model takes part: skill-creator describes how to make the runs.

  uv run python scripts/extraction_runs.py prepare WORKSPACE/iteration-1 --set tuning --runs 1
  uv run python scripts/extraction_runs.py grade   WORKSPACE/iteration-1
  uv run python scripts/extraction_runs.py record  WORKSPACE/iteration-1 --made-by "assistant and model"

`prepare` makes the folder of each run, with its task and its sources. The marks are never in it. `grade` writes `grading.json`
for each run in the form of skill-creator. `record` copies the drafts into the repository, where `just check` scores them.
"""
from __future__ import annotations

import argparse
import datetime
import hashlib
import json
import shutil
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
sys.path[:0] = [str(ROOT / "scripts")]
import extraction_cases as cases
import score_extraction as scorer

CONFIGURATIONS = ("with_skill", "without_skill")
TASK = """Execute this task.

- {given}
- Working folder: {folder}. It is "this folder" in the task, and it holds the input files.

Task:

{prompt}

Read and write only in the working folder, and read {page}. Look at no other folder: this is a test, and other
folders may hold its solution. Start no other agents. End with one line that says whether draft.json is written.
"""


def write(path: Path, value: dict) -> None:
    path.write_text(json.dumps(value, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")


def digest_of(chosen: list[cases.Case]) -> str:
    """Of the tasks, the texts and the marks, so that runs are only graded by what they were made for."""
    return hashlib.sha256(repr(chosen).encode()).hexdigest()


def prepare(folder: Path, name: str, runs: int) -> str:
    chosen = [case for case in cases.load_cases() if case.set == name]
    if not chosen:
        raise cases.BadCase(f"the {name} set has no cases yet")
    folder = folder.resolve()
    folder.mkdir(parents=True)  # never into an older iteration
    shutil.copytree(scorer.SKILL, folder / "skill", ignore=shutil.ignore_patterns("evals", "__pycache__"))
    shutil.copyfile(scorer.PAGES / "draft-form.md", folder / "draft-form.md")
    for case in chosen:
        for configuration in CONFIGURATIONS:
            page = folder / ("skill/SKILL.md" if configuration == "with_skill" else "draft-form.md")
            given = f"Skill path: {page}. Read it first, and follow it. Change nothing in its folder." \
                if configuration == "with_skill" else f"The form of draft.json: {page}"
            for number in range(1, runs + 1):
                run = folder / case.id / configuration / f"run-{number}"
                sources = run / "outputs" / "sources"
                sources.mkdir(parents=True)
                (run / "task.md").write_text(TASK.format(
                    given=given, folder=run / "outputs", prompt=case.prompt,
                    page="the folder of the skill" if configuration == "with_skill" else "that page"), encoding="utf-8")
                for source, text in case.texts.items():
                    (sources / source).write_text(text, encoding="utf-8")
    write(folder / "prepared.json", {"set": name, "runs": runs, "skill_digest": scorer.digest_of(folder / "skill"),
                                     "cases_digest": digest_of(chosen)})
    return f"{len(chosen)} cases, {runs} runs each with and without the skill, are ready in {folder}"


def prepared(folder: Path) -> tuple[dict, list[cases.Case]]:
    about = json.loads((folder / "prepared.json").read_text(encoding="utf-8"))
    if scorer.digest_of(folder / "skill") != about["skill_digest"]:
        raise cases.BadCase(f"{folder / 'skill'} was changed after it was prepared, so its runs prove nothing")
    chosen = [case for case in cases.load_cases() if case.set == about["set"]]
    if digest_of(chosen) != about.get("cases_digest"):
        raise cases.BadCase(f"the cases of the {about['set']} set have changed since the runs were prepared, or an older version of this script prepared them")
    return about, chosen


def grade(folder: Path) -> str:
    about, chosen = prepared(folder)
    targets = scorer.read_targets()
    passed = total = 0
    for case in chosen:
        write(folder / case.id / "eval_metadata.json",
              {"eval_name": case.id, "prompt": case.prompt, "assertions": list(case.graders.values())})
        for configuration in CONFIGURATIONS:
            for number in range(1, about["runs"] + 1):
                run = folder / case.id / configuration / f"run-{number}"
                rows = scorer.grade(case, scorer.read_or_none(run / "outputs" / "draft.json"), targets)
                good = sum(row["passed"] for row in rows)
                write(run / "grading.json", {"expectations": rows, "summary": {
                    "passed": good, "failed": len(rows) - good, "total": len(rows), "pass_rate": round(good / len(rows), 4)}})
                passed, total = passed + good, total + len(rows)
    return f"{passed} of {total} statements hold"


def record(folder: Path, made_by: str, date: str, to: Path) -> str:
    about, chosen = prepared(folder)
    places = {configuration: to / f"{about['set']}-{configuration}" for configuration in CONFIGURATIONS}
    for place in places.values():
        if place.exists():
            raise cases.BadCase(f"{place} holds an older recording. Remove it first")
    missing = 0
    for configuration in CONFIGURATIONS:
        place = places[configuration]
        place.mkdir(parents=True)
        for number in range(1, about["runs"] + 1):
            (place / str(number)).mkdir()
            for case in chosen:
                draft = folder / case.id / configuration / f"run-{number}" / "outputs" / "draft.json"
                if draft.is_file():
                    shutil.copyfile(draft, place / str(number) / f"{case.id}.json")
                else:
                    missing += 1
        write(place / "run.json", {"made_by": made_by, "date": date, "set": about["set"], "runs": about["runs"],
                                   "skill_digest": about["skill_digest"] if configuration == "with_skill" else None})
    return f"Recorded in {to}. {missing} drafts are missing, and count as nothing found"


def main() -> int:
    parser = argparse.ArgumentParser(description="Prepare, grade and record runs of the extraction skill.")
    commands = parser.add_subparsers(dest="command", required=True)
    for name, words in (("prepare", "make the folders of the runs"), ("grade", "write grading.json for every run"),
                        ("record", "copy the drafts into the repository")):
        commands.add_parser(name, help=words).add_argument("folder", type=Path, help="the folder of the iteration")
    commands.choices["prepare"].add_argument("--set", choices=cases.SETS, default="tuning")
    commands.choices["prepare"].add_argument("--runs", type=int, default=1, help="how often each case is run")
    commands.choices["record"].add_argument("--made-by", required=True, help="the assistant and the model")
    commands.choices["record"].add_argument("--date", default=datetime.date.today().isoformat())
    commands.choices["record"].add_argument("--to", type=Path, default=scorer.RUNS)
    args = parser.parse_args()
    if args.command == "prepare" and args.runs < 1:
        parser.error("--runs has to be 1 or more")
    try:
        if args.command == "prepare":
            print(prepare(args.folder, args.set, args.runs))
        elif args.command == "grade":
            print(grade(args.folder))
        else:
            print(record(args.folder, args.made_by, args.date, args.to))
    except (cases.BadCase, OSError, KeyError, TypeError, ValueError) as error:
        print(f"This could not run: {error}", file=sys.stderr)
        return 2
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
