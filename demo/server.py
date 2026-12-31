"""A page in the browser that runs the `business-process` command on request and shows what it answers.

It listens on this computer only. It runs nothing but the commands in ACTIONS, on the folders in SETS, and changes no
record: what it writes goes to a temporary folder. Start it with `just demo`."""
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
SETS = {
    "invoice": {"folder": "examples/supplier-invoice", "title": "Pay a supplier invoice", "kind": "An invented example",
                "log": "fixtures/event-logs/invoices.xes"},
    "release": {"folder": "processes/mif-release/mif-rs", "title": "Release mif-rs", "kind": "A real process, as drafts"},
}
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
    "compare": lambda folder, query: ["compare", folder],
    "assess": lambda folder, query: ["assess", folder, "--activity", name_of(query, "activity")],
}


def run(arguments, shown=None):
    """Runs the command, and returns what the page shows of it."""
    started = time.monotonic()
    done = subprocess.run([str(PROGRAM), *arguments], cwd=ROOT, capture_output=True, text=True, check=False)
    return {"command": " ".join(["business-process", *(shown or arguments)]), "status": done.returncode,
            "seconds": round(time.monotonic() - started, 2), "output": done.stdout, "errors": done.stderr}


def answer(action, query):
    """What one request gives. Raises Refused for one that is not offered."""
    chosen = SETS.get(query.get("set", "invoice"))
    if chosen is None:
        raise Refused("no such set of records")
    folder = chosen["folder"]
    if action in ACTIONS:
        return run(ACTIONS[action](folder, query))
    if action == "import-log":
        if "log" not in chosen:
            raise Refused("this set has no event log")
        return run(["import-log", "--records", folder, chosen["log"]])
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
            sets = {key: {**one, "has_log": "log" in one} for key, one in SETS.items()}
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
