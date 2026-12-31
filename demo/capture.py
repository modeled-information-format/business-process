"""Writes the demonstration as a static page: every result that the page can show, asked from the command once.

    python demo/capture.py <new folder> [day]

The folder then holds `index.html` and, if bpmn-js is installed, `viewer.js`. The page in it runs nothing: each button
shows the result that was captured here. The lists of records to choose from are short, so that the page stays small.
"""
import datetime
import json
import sys
from pathlib import Path

import server

FIXED = ("check", "collected", "evidence", "read-back", "import-log", "compare", "export-bpmn", "export-dmn",
         "import-desktop", "import-bpmn")
ASKED = ("next", "affects", "evidence")
ABOUT = ("process-activity", "decision-point", "process-event", "role", "technology")  # as the list on the page
MARK = '<script>\n"use strict";'


def key(action, query):
    """The name of one result. The page builds the same name from what it asks for."""
    return "|".join([action, query["set"], *(f"{name}={query[name]}" for name in sorted(query) if name != "set")])


def picks(steps):
    """A short selection of the records of a set: which ones the page offers for a question, and for an assessment."""
    elements = steps.get("elements") or {}
    order = [step["element"] for step in steps.get("answer") or [] if step.get("element") in elements]
    of_type = lambda kind: [name for name in order if elements[name].get("type") == kind]
    ends = of_type("process-event")
    chosen = [*of_type("decision-point")[:3], *of_type("process-activity")[:4], *ends[:2]]
    return {"ask": [name for name in dict.fromkeys(chosen) if elements[name].get("type") in ABOUT],
            "assess": of_type("process-activity")[:6], "ends": ends[:2] if len(ends) > 1 else []}


def requests(name, chosen):
    """Every request that the page can make for one set, with these records to choose from."""
    made = [(action, {"set": name}) for action in FIXED]
    if name == "invoice":
        made.append(("check-with-faults", {"set": name}))
    made += [("ask", {"set": name, "kind": kind, "element": element}) for element in chosen["ask"] for kind in ASKED]
    if chosen["ends"]:
        made.append(("ask", {"set": name, "kind": "paths", "from": chosen["ends"][0], "to": chosen["ends"][1]}))
    return made + [("assess", {"set": name, "activity": activity}) for activity in chosen["assess"]]


def capture(day, answer=None):
    """Asks for everything, and returns what the page needs in place of the server."""
    answer = answer or server.answer
    sets = {name: {"title": one["title"], "kind": one["kind"], "folder": one["folder"], "has_log": "log" in one,
                   "compares": name == server.LOG["set"], "sources_here": "sources" in one}
            for name, one in server.SETS.items()}
    results, chosen = {}, {}
    for name in sets:
        first = ("ask", {"set": name, "kind": "steps"})
        results[key(*first)] = answer(*first)
        output = results[key(*first)]["output"]
        try:
            steps = json.loads(output[:output.rindex("}") + 1])
        except ValueError:
            steps = {}
        chosen[name] = picks(steps)
        for action, query in requests(name, chosen[name]):
            results[key(action, query)] = answer(action, query)
    return {"day": day, "sets": sets, "viewer": server.VIEWER.is_file(), "picks": chosen, "results": results}


def page(captured):
    """The page of the demonstration, with the captured results in it."""
    text = server.PAGE.read_text()
    if text.count(MARK) != 1:
        raise ValueError("the page has no single place for the capture")
    data = json.dumps(captured, ensure_ascii=False).replace("</", "<\\/").replace("\u2028", "\\u2028").replace("\u2029", "\\u2029")
    return text.replace(MARK, f"<script>window.CAPTURE = {data};</script>\n{MARK}")


def main(arguments):
    if not 1 <= len(arguments) <= 2:
        print("Usage: python demo/capture.py <new folder> [day]", file=sys.stderr)
        return 2
    folder = Path(arguments[0])
    if folder.exists():
        print(f"Error: '{folder}' is already there\n  Fix: name a new folder, or remove the old one first", file=sys.stderr)
        return 3
    if not server.PROGRAM.is_file():
        print(f"Error: '{server.PROGRAM}' is not built\n  Fix: run `cargo build --locked` first", file=sys.stderr)
        return 3
    day = arguments[1] if len(arguments) == 2 else datetime.datetime.now(datetime.UTC).date().isoformat()
    captured = capture(day)
    folder.mkdir(parents=True)
    (folder / "index.html").write_text(page(captured))
    if captured["viewer"]:
        (folder / "viewer.js").write_bytes(server.VIEWER.read_bytes())
    print(f"{len(captured['results'])} results of {len(captured['sets'])} sets are in {folder / 'index.html'}")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
