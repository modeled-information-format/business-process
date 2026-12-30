"""Run the Rust command, so that the tests can compare it with the Python checker."""
import re
import subprocess

import check_process_records as check
import yaml

# What only the Rust command reports: splits that do not close
SPLITS = ("without a join", "without end", "can start again while", "no way leads to an end", "too many to check")


def front(path):
    """The front matter of one record."""
    return yaml.safe_load(path.read_text().split("---\n")[1])


ONTOLOGIES = check.ROOT / ".mif" / "ontologies"
# A problem that a record or an ontology has by the rules of MIF: whose it is, its code and its place
CODED = re.compile(r"(?:(.+?): )?([a-z]+(?:-[a-z]+)+) at ([^ ]+): .+")
# What a record of a process has to name, and MIF does not ask for
DEMANDS = re.compile(r".+: (ontology .* is not loaded|names no version of its ontology|namespace nothing is not declared|"
                     r"entity type .* is not defined|.+ is not a set of fields|the @id .+ is not that of its id)")


INCOMPLETE = "the check is not complete: "


def problems(folder, ontologies=ONTOLOGIES):
    """What `business-process check` reports for a folder."""
    done = subprocess.run([check.command(), "check", "--ontologies", str(ontologies), str(folder)], capture_output=True, text=True,
                          check=False)
    *problems, summary = done.stdout.splitlines() or [""]
    if done.returncode != (1 if problems else 0) or not summary.endswith(f"{len(problems)} problems"):
        raise RuntimeError(f"business-process ended with {done.returncode}: {done.stderr}")
    return problems


def coded(lines):
    """The problems by the rules of MIF, as (record or ontology, code, place). Two of one value count once."""
    return {match.groups(default="") for match in map(CODED.fullmatch, lines) if match}


def uncoded(lines):
    """What the records have to name, and what was left out of the check. Neither has a code."""
    return [line for line in lines if DEMANDS.fullmatch(line) or line.startswith(INCOMPLETE)]


def process_problems(folder):
    """What `business-process check` reports for a folder by the rules for a process."""
    lines = problems(folder)
    return [line for line in lines if not CODED.fullmatch(line) and line not in uncoded(lines)]


def evidence_strength(folder):
    """What `business-process evidence` says: the level and the number of separate sources, by element."""
    done = subprocess.run([check.command(), "evidence", str(folder)], capture_output=True, text=True, check=True)
    lines = [line.split("\t") for line in done.stdout.splitlines()]
    return {name: [level, int(sources)] for name, level, sources in lines}


def without_splits(problems):
    return [p for p in problems if not any(text in p for text in SPLITS)]
