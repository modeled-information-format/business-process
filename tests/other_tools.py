"""Ask independent open-source tools what they find in our files."""
import json
import subprocess
from pathlib import Path

FOLDER = Path(__file__).resolve().parent / "other-tools"


def ask(**questions):
    """The answers of `other-tools/run.mjs`, which says what can be asked."""
    if not (FOLDER / "node_modules").is_dir():
        raise RuntimeError("the other tools are not installed\nFix: run `just other-tools`, which needs Node.js 20.12 or newer")
    done = subprocess.run(["node", str(FOLDER / "run.mjs")], input=json.dumps(questions), capture_output=True, text=True, check=False)
    if done.returncode:
        raise RuntimeError(done.stderr)
    return json.loads(done.stdout)
