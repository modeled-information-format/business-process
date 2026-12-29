"""Run the Rust command, so that the tests can compare it with the Python checker."""
import functools
import json
import subprocess
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
# What only the Rust command reports: splits that do not close
SPLITS = ("without a join", "without end", "can start again while", "no way leads to an end", "too many to check")


@functools.cache
def command():
    """Builds the command once and returns its path."""
    built = subprocess.run(["cargo", "build", "--quiet", "--locked", "--message-format", "json-render-diagnostics"],
                           cwd=ROOT, check=True, stdout=subprocess.PIPE, text=True).stdout
    made = [json.loads(line).get("executable") for line in built.splitlines() if line.startswith("{")]
    return next(path for path in made if path)


def refuses(folder):
    """Whether the command stops because it cannot read a record."""
    return subprocess.run([command(), "check", str(folder)], capture_output=True, check=False).returncode == 4


def process_problems(folder):
    """What `business-process check` reports for a folder."""
    done = subprocess.run([command(), "check", str(folder)], capture_output=True, text=True, check=False)
    *problems, summary = done.stdout.splitlines() or [""]
    if done.returncode != (1 if problems else 0) or not summary.endswith(f"{len(problems)} problems"):
        raise RuntimeError(f"business-process ended with {done.returncode}: {done.stderr}")
    return problems


def without_splits(problems):
    return [p for p in problems if not any(text in p for text in SPLITS)]
