"""Writes one page of the documentation site for each record of the demonstration.

    python demo/record_pages.py <new folder>

Each page shows what the record states, which records it depends on, and which records depend on it. All of it is read
from the records with `business-process read`. The folder is made new each time, so no old page stays.
"""
import json
import re
import shutil
import subprocess
import sys
from pathlib import Path

import server

REPOSITORY = "https://github.com/modeled-information-format/business-process/blob/main"
URN = "urn:mif:"
FRONT = re.compile(r"\A---\n.*?\n---\n", re.DOTALL)


def plain(value):
    """A value as text that Markdown shows as it is, also in a table."""
    text = value if isinstance(value, str) else json.dumps(value, ensure_ascii=False)
    return re.sub(r"([\\`*_\[\]<>|~#{}])", r"\\\1", text).replace("\n", " ")


def front(title, description):
    return f"---\ntitle: {json.dumps(title, ensure_ascii=False)}\ndescription: {json.dumps(description, ensure_ascii=False)}\n---\n"


def slug(path):
    return Path(path).stem.lower()


def stated(value, depth=0):
    """The lines of a list that shows a value of a record with its parts."""
    pad = "  " * depth
    if isinstance(value, dict):
        lines = []
        for name, part in value.items():
            if isinstance(part, dict | list) and part:
                lines += [f"{pad}- **{plain(name)}:**", *stated(part, depth + 1)]
            else:
                lines.append(f"{pad}- **{plain(name)}:** {plain(part)}")
        return lines
    if isinstance(value, list):
        lines = []
        for part in value:
            if isinstance(part, dict | list) and part:
                inner = stated(part, depth + 1)
                lines += [f"{pad}-" + inner[0][len(pad) + 3:], *inner[1:]] if inner else []
            else:
                lines.append(f"{pad}- {plain(part)}")
        return lines
    return [f"{pad}- {plain(value)}"]


def record_page(record, by_id, used_by, root):
    """The page of one record. `by_id` has each record of the set under its MIF id, `used_by` those that link to it."""
    data = record["data"]
    entity = data.get("entity") or {}
    title = str(data.get("title") or entity.get("name") or slug(record["path"]))

    def link(other):
        found = (other["data"].get("entity") or {})
        name = other["data"].get("title") or found.get("name") or slug(other["path"])
        return f"[{plain(str(name))}](../{slug(other['path'])}/)", plain(found.get("entity_type") or other["data"].get("type") or "")

    lines = [front(title, str(data.get("summary") or title)),
             "| | |", "|---|---|",
             f"| Kind of record | {plain(entity.get('entity_type') or 'not stated')} |",
             f"| Name in the process | {plain(entity.get('entity_id') or 'not stated')} |",
             f"| MIF type and namespace | {plain(data.get('type') or '')}, {plain(data.get('namespace') or 'not stated')} |",
             f"| Ontology | {plain((data.get('ontology') or {}).get('id') or 'not stated')} {plain((data.get('ontology') or {}).get('version') or '')} |",
             f"| The file | [{plain(record['path'])}]({REPOSITORY}/{record['path']}) |", ""]
    if isinstance(entity.get("exact_quote"), str):
        lines += ["## The words of the source", "", f"> {plain(entity['exact_quote'])}", "",
                  f"From {plain(entity.get('source_kind') or 'a source')}: {plain(entity.get('source_ref') or 'not stated')}"
                  + f"{', at ' + plain(entity['locator']) if entity.get('locator') else ''}.", ""]
    rest = {name: value for name, value in entity.items() if name not in ("name", "entity_type", "entity_id", "exact_quote")}
    if rest:
        lines += ["## What it states", "", *stated(rest), ""]
    lines += ["## What it depends on", ""]
    links = [one for one in data.get("relationships") or [] if isinstance(one, dict)]
    if links:
        lines += ["| Link | To | Kind of record |", "|---|---|---|"]
        for one in links:
            other = by_id.get(str(one.get("target", "")).removeprefix(URN))
            to, kind = link(other) if other else (f"{plain(str(one.get('target')))} (not in this set)", "")
            lines.append(f"| {plain(one.get('type') or '')} | {to} | {kind} |")
    else:
        lines.append("This record links to no other record.")
    lines += ["", "## What depends on it", ""]
    if used_by:
        lines += ["| Record | Kind of record | Its link to this one |", "|---|---|---|"]
        lines += [f"| {link(other)[0]} | {link(other)[1]} | {plain(kind)} |" for other, kind in used_by]
    else:
        lines.append("No record of this set links to this one.")
    file = root / record["path"]
    body = FRONT.sub("", file.read_text(), count=1).strip() if file.is_file() else ""
    body = re.sub(r"\A# .*\n+", "", body)
    body = re.sub(r"\]\(urn:mif:([^)]+)\)", lambda found: f"](../{slug(by_id[found[1]]['path'])}/)" if found[1] in by_id else found[0], body)
    if body:
        lines += ["", "## The text of the record", "", re.sub(r"^(#+) ", r"#\1 ", body, flags=re.MULTILINE)]
    return "\n".join(lines) + "\n"


def set_pages(name, one, records, root):
    """Every page of one set, as a path under the folder of the set and its text."""
    by_id = {str(record["data"].get("id")): record for record in records}
    used_by = {}
    for record in records:
        for link in record["data"].get("relationships") or []:
            target = str((link or {}).get("target", "")).removeprefix(URN)
            if target in by_id:
                used_by.setdefault(target, []).append((record, str(link.get("type") or "")))
    groups = {}
    for record in records:
        groups.setdefault(str((record["data"].get("entity") or {}).get("entity_type") or "other"), []).append(record)
    lines = [front(one["title"], f"The {len(records)} records of this process: {one['kind']}"),
             f"{plain(one['kind'])}. These are the {len(records)} MIF records of the folder "
             + f"[{one['folder']}]({REPOSITORY.replace('/blob/', '/tree/')}/{one['folder']}), as the demonstration reads them. "
             + "Each page shows what the record states, what it depends on, and what depends on it.", ""]
    for kind in sorted(groups, key=lambda kind: (-len(groups[kind]), kind)):
        lines += [f"## {plain(kind)} ({len(groups[kind])})", "", "| Record | Name in the process | Evidence | Links out | Links in |", "|---|---|---|---|---|"]
        for record in sorted(groups[kind], key=lambda record: record["path"]):
            data = record["data"]
            entity = data.get("entity") or {}
            lines.append(f"| [{plain(str(data.get('title') or entity.get('name') or slug(record['path'])))}]({slug(record['path'])}/) "
                         f"| {plain(entity.get('entity_id') or '')} | {plain(entity.get('evidence_level') or '')} "
                         f"| {len(data.get('relationships') or [])} | {len(used_by.get(str(data.get('id')), []))} |")
        lines.append("")
    pages = {"index.md": "\n".join(lines)}
    for record in records:
        file = f"{slug(record['path'])}.md"
        if file in pages:
            raise ValueError(f"two records of '{name}' would have the page '{file}'")
        pages[file] = record_page(record, by_id, used_by.get(str(record["data"].get("id")), []), root)
    return pages


def overview(counts):
    lines = [front("The records behind the demonstration", "Every MIF record that the demonstration reads, with what it states and what it depends on."),
             f"The demonstration reads four sets of MIF records under the [business-process ontology]({REPOSITORY}/ontologies/"
             + "business-process.ontology.yaml). Each record is one text file. Here you can open each one and follow its links.", "",
             "| Process | How it was collected | Records |", "|---|---|---|"]
    lines += [f"| [{plain(server.SETS[name]['title'])}]({name}/) | {plain(server.SETS[name]['kind'])} | {count} |" for name, count in counts.items()]
    return "\n".join(lines) + "\n"


def read(folder):
    done = subprocess.run([str(server.PROGRAM), "read", folder], cwd=server.ROOT, capture_output=True, text=True, check=False)
    if done.returncode != 0:
        raise ValueError(f"`business-process read {folder}` ended with {done.returncode}: {done.stderr.strip()[:300]}")
    return json.loads(done.stdout)["records"]


def main(arguments):
    if len(arguments) != 1:
        print("Usage: python demo/record_pages.py <new folder>", file=sys.stderr)
        return 2
    folder = Path(arguments[0])
    if folder.exists() and not (folder / "index.md").is_file():
        print(f"Error: '{folder}' is there, and it is no folder of record pages\n  Fix: name a new folder", file=sys.stderr)
        return 3
    if not server.PROGRAM.is_file():
        print(f"Error: '{server.PROGRAM}' is not built\n  Fix: run `cargo build --locked` first", file=sys.stderr)
        return 3
    made = {name: set_pages(name, one, read(one["folder"]), server.ROOT) for name, one in server.SETS.items()}
    shutil.rmtree(folder, ignore_errors=True)
    for name, pages in made.items():
        (folder / name).mkdir(parents=True)
        for file, text in pages.items():
            (folder / name / file).write_text(text)
    (folder / "index.md").write_text(overview({name: len(pages) - 1 for name, pages in made.items()}))
    print(f"{sum(len(pages) for pages in made.values()) + 1} pages are in {folder}")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
