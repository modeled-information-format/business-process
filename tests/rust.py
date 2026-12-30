"""Run the Rust command, so that the tests can compare it with the Python checker."""
import subprocess

import check_process_records as check
import yaml

# What only the Rust command reports: splits that do not close
SPLITS = ("without a join", "without end", "can start again while", "no way leads to an end", "too many to check")


def front(path):
    """The front matter of one record."""
    return yaml.safe_load(path.read_text().split("---\n")[1])


def process_problems(folder):
    """What `business-process check` reports for a folder."""
    done = subprocess.run([check.command(), "check", str(folder)], capture_output=True, text=True, check=False)
    *problems, summary = done.stdout.splitlines() or [""]
    if done.returncode != (1 if problems else 0) or not summary.endswith(f"{len(problems)} problems"):
        raise RuntimeError(f"business-process ended with {done.returncode}: {done.stderr}")
    return problems


def evidence_strength(folder):
    """What `business-process evidence` says: the level and the number of separate sources, by element."""
    done = subprocess.run([check.command(), "evidence", str(folder)], capture_output=True, text=True, check=True)
    lines = [line.split("\t") for line in done.stdout.splitlines()]
    return {name: [level, int(sources)] for name, level, sources in lines}


def without_splits(problems):
    return [p for p in problems if not any(text in p for text in SPLITS)]
