"""A page in the browser that runs the `business-process` command on request and shows what it answers.

It listens on this computer only. It runs nothing but the commands in ACTIONS, on the folders in SETS, and changes no
record: what it writes goes to a temporary folder. Start it with `just demo`."""
import hashlib
import json
import os
import re
import shutil
import subprocess
import sys
import tempfile
import time
from http import HTTPStatus
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path
from urllib.parse import parse_qs, urlparse

ROOT = Path(__file__).resolve().parent.parent
PAGE = Path(__file__).resolve().parent / "index.html"
VIEWER = ROOT / "tests" / "other-tools" / "node_modules" / "bpmn-js" / "dist" / "bpmn-navigated-viewer.production.min.js"
PROGRAM = Path(os.environ.get("BUSINESS_PROCESS_BIN") or ROOT / "target" / "debug" / "business-process")
NAME = re.compile(r"[A-Za-z0-9][A-Za-z0-9._:-]{0,99}")
# `sources` is the folder that the `source_ref` of a piece of evidence starts at, if the sources are in this repository.
# `log` is a log of the process that is in this repository
SETS = {
    "invoice": {"folder": "examples/supplier-invoice", "title": "Pay a supplier invoice",
                "kind": "Invented: one of each kind of source", "log": ["demo/invoices.xes", "--decision", "PAY-D1", "match"]},
    "tidepool": {"folder": "fixtures/tidepool-release/records", "title": "Release Tidepool",
                 "kind": "Invented: a procedure, two interviews, a log", "sources": "fixtures/tidepool-release",
                 "log": ["fixtures/tidepool-release/sources/release-log.ocel.json"]},
    "release": {"folder": "processes/mif-release/mif-rs", "title": "Release mif-rs",
                "kind": "Real: two documents, five readers"},
    "organization": {"folder": "processes/mif-release/organization", "title": "Release in the organization",
                     "kind": "Real: one runbook, five readers"},
}
DESKTOP = ["fixtures/desktop-samples/good.xes", "--records", "examples/supplier-invoice", "--id", "EV-03",
           "--source-ref", "urn:example:desktop-sample-1", "--informant-role", "Accounts clerk",
           "--legal-basis", "Invented for a test", "--participation-agreed", "yes", "--sensitivity", "Internal",
           "--delete-after", "2099-12-31"]
DIAGRAM = ["fixtures/bpmn/other-tool.bpmn", "--id", "RETURNS", "--source-ref", "urn:example:other-tool"]
# The invented log of the demonstration, and the run record of the example that its count replaces in a copy
LOG = {"set": "invoice", "file": "demo/invoices.xes", "decision": ["--decision", "PAY-D1", "match"], "run": "run-01.md",
       "id": "RUN-01", "version": "1", "ref": "urn:example:finance-log-2026-q1"}
RUN_FIELDS = ("name", "entity_id", "run_scope", "case_count", "started", "ended", "run_outcome", "log_format", "log_ref")
# What is taken out of one record of the invented example, to show that the check notices it
FAULTS = [
    ("pay-d1.md", "  evidence_level: quote-verified\n", "", "The decision no longer says how strong its evidence is."),
    ("pay-d1.md", "target_id: PAY-A2", "target_id: PAY-A9", "One outcome of the decision now leads to a step that does not exist."),
]


class Refused(Exception):
    """A request that names something this page does not offer."""


def name_of(query, key):
    value = query.get(key, "")
    if not NAME.fullmatch(value):
        raise Refused(f"'{key}' has to be the name of a record")
    return value


def ask(folder, query):
    kind = query.get("kind")
    if kind in ("next", "affects", "evidence"):
        return ["ask", kind, folder, "--element", name_of(query, "element"), "--format", "json"]
    if kind == "paths":
        return ["ask", "paths", folder, "--from", name_of(query, "from"), "--to", name_of(query, "to"), "--limit", "3",
                "--format", "json"]
    if kind in ("steps", "nested"):
        return ["ask", kind, folder, "--format", "json"]
    raise Refused("no such question")


# Each action: the arguments of the command, by the folder of the records and the query of the request
ACTIONS = {
    "check": lambda folder, query: ["check", folder],
    "evidence": lambda folder, query: ["evidence", folder],
    "ask": ask,
    "read-back": lambda folder, query: ["read-back", folder],
    "assess": lambda folder, query: ["assess", folder, "--activity", name_of(query, "activity")],
}


def run(arguments, shown=None):
    """Runs the command, and returns what the page shows of it."""
    started = time.monotonic()
    done = subprocess.run([str(PROGRAM), *arguments], cwd=ROOT, capture_output=True, text=True, check=False)
    return {"command": " ".join(["business-process", *(shown or arguments)]), "status": done.returncode,
            "seconds": round(time.monotonic() - started, 2), "output": done.stdout, "errors": done.stderr}


def collected(records, base=None):
    """How the records of a set were collected, by what they say themselves: their sources with the quotes taken from
    each, their runs, and where the sources disagree. With `base`, each source that is a file there is read too: whether
    it still has the digest that the records state, and how many of the quotes stand in it, character for character."""
    entities = [record["data"].get("entity") or {} for record in records]
    of_type = lambda kind: [entity for entity in entities if entity.get("entity_type") == kind]
    sources = {}
    for item in of_type("evidence-item"):
        key = (str(item.get("source_kind")), str(item.get("source_ref")))
        one = sources.setdefault(key, {"kind": key[0], "ref": key[1], "quotes": [], "digest": item.get("source_digest"),
                                       "method": item.get("extraction_method"), "by": item.get("extractor_version")})
        if isinstance(item.get("exact_quote"), str):
            one["quotes"].append({"quote": item["exact_quote"], "at": item.get("locator"), "name": item.get("name")})
    out = []
    for one in sources.values():
        file = (ROOT / base / one["ref"]) if base else None
        found = {}
        if file is not None and file.is_file() and file.resolve().is_relative_to(ROOT):
            data = file.read_bytes()
            text = data.decode("utf-8", "replace")
            found = {"read": True, "same_digest": one["digest"] == f"sha256:{hashlib.sha256(data).hexdigest()}",
                     "quotes_found": sum(quote["quote"] in text for quote in one["quotes"])}
        out.append({**one, **found, "count": len(one["quotes"]), "quotes": one["quotes"][:3]})
    levels, types = {}, {}
    for entity in entities:
        types[str(entity.get("entity_type"))] = types.get(str(entity.get("entity_type")), 0) + 1
        if entity.get("evidence_level"):
            levels[entity["evidence_level"]] = levels.get(entity["evidence_level"], 0) + 1
    return {"records": len(records), "types": types, "levels": levels,
            "sources": sorted(out, key=lambda one: (-one["count"], one["ref"])),
            "confirmed": sum(bool(entity.get("confirmations")) for entity in entities),
            "runs": [{key: run.get(key) for key in RUN_FIELDS if run.get(key) is not None} for run in of_type("process-run")],
            "disagreements": [{"name": one.get("name"), "state": one.get("resolution_state"),
                               "claims": [claim.get("claim") for claim in one.get("claims") or [] if isinstance(claim, dict)]}
                              for one in of_type("source-disagreement")]}


def into_new_folder(command, arguments, shown):
    """Runs a command that writes records into a new folder, and returns its result with the names of what it wrote."""
    with tempfile.TemporaryDirectory() as temporary:
        folder = Path(temporary) / "new-records"
        result = run([command, *arguments, "--out", str(folder)], [command, *shown, "--out", folder.name])
        files = sorted(folder.glob("*.md")) if folder.is_dir() else []
        result["written"] = [file.name for file in files]
        result["first"] = files[0].read_text() if files else ""
    return result


def answer(action, query):
    """What one request gives. Raises Refused for one that is not offered."""
    chosen = SETS.get(query.get("set", "invoice"))
    if chosen is None:
        raise Refused("no such set of records")
    folder = chosen["folder"]
    if action in ACTIONS:
        return run(ACTIONS[action](folder, query))
    if action == "collected":
        result = run(["read", folder])
        try:
            result["collected"] = collected(json.loads(result["output"])["records"], chosen.get("sources"))
        except (ValueError, KeyError, TypeError):
            result["collected"] = None
        result["output"] = f"{len(result['output']):,} characters of JSON: every record of the folder, with its front matter"
        return result
    if action == "import-log":
        with_log = chosen if "log" in chosen else SETS[LOG["set"]]
        return run(["import-log", "--records", with_log["folder"], *with_log["log"]])
    if action == "import-desktop":
        return into_new_folder("import-desktop", DESKTOP, DESKTOP)
    if action == "import-bpmn":
        return into_new_folder("import-bpmn", DIAGRAM, DIAGRAM)
    if action == "compare":  # a set with a log of its own already has the run record of that log
        return run(["compare", folder]) if "log" in chosen and query.get("set") != LOG["set"] else compare_with_log()
    if action in ("export-bpmn", "export-dmn"):
        with tempfile.TemporaryDirectory() as temporary:
            file = Path(temporary) / ("process.bpmn" if action == "export-bpmn" else "decisions.dmn")
            result = run([action, folder, "--out", str(file)], [action, folder, "--out", file.name])
            result["file"] = file.read_text() if file.is_file() else ""
        return result
    if action == "check-with-faults":
        if query.get("set", "invoice") != "invoice":
            raise Refused("faults are planted in the invented example only")
        with tempfile.TemporaryDirectory() as temporary:
            copy = Path(shutil.copytree(ROOT / folder, Path(temporary) / "copy"))
            for file, old, new, _ in FAULTS:
                text = (copy / file).read_text()
                if old not in text:
                    raise Refused(f"{file} no longer has the text that the fault replaces")
                (copy / file).write_text(text.replace(old, new, 1))
            result = run(["check", str(copy)], ["check", "copy-with-faults"])
            for key in ("output", "errors"):
                result[key] = result[key].replace(f"{copy}/", "").replace(str(copy.resolve()) + "/", "")
        result["faults"] = [what for *_, what in FAULTS]
        return result
    raise Refused("no such action")


def compare_with_log():
    """Counts the log into a run record, in a copy of the example, and compares the records with it."""
    with tempfile.TemporaryDirectory() as temporary:
        copy = Path(shutil.copytree(ROOT / SETS[LOG["set"]]["folder"], Path(temporary) / "copy"))
        old = copy / LOG["run"]
        identifier = re.search(r"^id: .*$", old.read_text(), re.MULTILINE)
        if identifier is None:
            raise Refused(f"{LOG['run']} has no id")
        old.unlink()
        made = run(["import-log", "--records", str(copy), LOG["file"], *LOG["decision"], "--out", str(old), "--id", LOG["id"],
                    "--definition-version", LOG["version"], "--log-ref", LOG["ref"]])
        if made["status"] != 0 or not old.is_file():
            return made
        # The other records link to the run by its id, so the new record takes the place of the old one
        old.write_text(re.sub(r"^id: .*$", identifier[0], old.read_text(), count=1, flags=re.MULTILINE))
        return run(["compare", str(copy)], ["compare", "copy-with-the-run-of-this-log"])


class Handler(BaseHTTPRequestHandler):
    def send(self, status, kind, body):
        self.send_response(status)
        self.send_header("Content-Type", kind)
        self.send_header("Content-Length", str(len(body)))
        self.send_header("Cache-Control", "no-store")
        self.end_headers()
        self.wfile.write(body)

    def do_GET(self):  # the name that http.server calls
        url = urlparse(self.path)
        query = {key: values[0] for key, values in parse_qs(url.query).items()}
        if url.path == "/":
            self.send(HTTPStatus.OK, "text/html; charset=utf-8", PAGE.read_bytes())
        elif url.path == "/viewer.js" and VIEWER.is_file():
            self.send(HTTPStatus.OK, "text/javascript; charset=utf-8", VIEWER.read_bytes())
        elif url.path == "/api/sets":
            sets = {key: {"title": one["title"], "kind": one["kind"], "folder": one["folder"], "has_log": "log" in one,
                          "compares": key == LOG["set"], "sources_here": "sources" in one} for key, one in SETS.items()}
            self.send(HTTPStatus.OK, "application/json", json.dumps({"sets": sets, "viewer": VIEWER.is_file()}).encode())
        elif url.path.startswith("/api/run/"):
            try:
                body, status = answer(url.path.removeprefix("/api/run/"), query), HTTPStatus.OK
            except Refused as error:
                body, status = {"refused": str(error)}, HTTPStatus.BAD_REQUEST
            self.send(status, "application/json", json.dumps(body).encode())
        else:
            self.send(HTTPStatus.NOT_FOUND, "text/plain; charset=utf-8", b"There is no such page.\n")

    def log_message(self, *arguments):  # the terminal stays quiet
        pass


def main(port=8765):
    if not PROGRAM.is_file():
        print(f"{PROGRAM} is not there. Build it with `cargo build`, or start the page with `just demo`.", file=sys.stderr)
        return 2
    server = ThreadingHTTPServer(("127.0.0.1", port), Handler)
    print(f"The demonstration is at http://127.0.0.1:{port}/ . Stop it with Ctrl-C.", flush=True)
    try:
        server.serve_forever()
    except KeyboardInterrupt:
        pass
    return 0


if __name__ == "__main__":
    sys.exit(main(*(int(value) for value in sys.argv[1:2])))
