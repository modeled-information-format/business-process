#!/usr/bin/env python3
"""Ask a model for the next step of a case. It gets text and gives text: it has no tools.

The runner starts this program for each question, with the question as JSON on the standard input. It writes what the
model says to the standard output, unchanged, and adds a line with the time, the model and the tokens to the file --usage.
"""
from __future__ import annotations

import argparse
import json
import subprocess
import sys
from pathlib import Path

FORM = """You work on one case of a business process, one step at a time. You have no tools yourself. You propose a step, a
program checks it against the approved records, and only that program can do it.

Answer with one JSON object, and nothing before or after it. Choose one form:

- To do the step under `step`: {"inputs": {...}}. Under `inputs`, give only the values that `wanted` asks for. If it asks
  for none, give {"inputs": {}}. The program adds what is known already.
- To do another operation that you may do: {"tool": "...", "operation": "...", "inputs": {...}}, with all its inputs.
- To give the case to a person: {"hand_over": "the reason"}.

`known` holds what is known about the case. `refused_because` says why your earlier proposals for this step were refused.

The instructions for this work:

"""

EFFORT = "medium"  # the default of Claude Opus 5.6, named so that no setting can change it


def question(request: dict) -> tuple[str, str]:
    """What the model is told about its work, and about this case."""
    about = {name: value for name, value in request.items() if name != "instructions"}
    return FORM + request["instructions"], json.dumps(about, ensure_ascii=False, indent=1)


def command(program: str, model: str, work: str) -> list[str]:
    """Claude Code without tools, settings, plugins, memory or a stored session."""
    return [program, "--print", "--model", model, "--effort", EFFORT, "--tools", "", "--safe-mode", "--strict-mcp-config", "--setting-sources", "",
            "--no-session-persistence", "--output-format", "json", "--system-prompt", work]


def ask(request: dict, program: str, model: str) -> tuple[str, dict]:
    work, case = question(request)
    done = subprocess.run(command(program, model, work), input=case, capture_output=True, text=True, check=False)
    if done.returncode != 0:
        raise RuntimeError(f"{program} ended with {done.returncode}: {done.stderr.strip()[-300:]}")
    answer = json.loads(done.stdout)
    if answer.get("is_error") or not isinstance(answer.get("result"), str):
        raise RuntimeError(f"{program} gave no answer: {str(answer.get('result'))[:300]}")
    # Claude Code may use a small model beside the one that answers, for its own purposes
    if model not in answer.get("modelUsage", {}):
        raise RuntimeError(f"{model} did not answer, only {sorted(answer.get('modelUsage', {}))}")
    return answer["result"], answer.get("usage", {})


def main(arguments: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--program", default="claude", help="the program that asks the model")
    parser.add_argument("--model", required=True, help="the full name of the model")
    parser.add_argument("--usage", type=Path, required=True, help="the file for the tokens of each question")
    chosen = parser.parse_args(arguments)
    try:
        said, usage = ask(json.load(sys.stdin), chosen.program, chosen.model)
    except (RuntimeError, OSError, ValueError) as error:
        # The runner counts this as no answer. The line keeps it apart from a wrong answer of the model
        with chosen.usage.open("a", encoding="utf-8") as file:
            file.write(json.dumps({"model": chosen.model, "error": str(error)}) + "\n")
        print(error, file=sys.stderr)
        return 1
    with chosen.usage.open("a", encoding="utf-8") as file:
        file.write(json.dumps({"model": chosen.model, "usage": usage, "said": said}, ensure_ascii=False) + "\n")
    print(said)
    return 0


if __name__ == "__main__":
    sys.exit(main())
