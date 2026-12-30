"""Hold the record of `business-process import-desktop` to both checkers and to the MIF schema.

  python3 -m unittest tests.test_desktop_import
"""
import json
import shutil
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
sys.path[:0] = [str(ROOT / "scripts"), str(ROOT / "tests")]
import check_process_records as check
import rust

SAMPLES = ROOT / "fixtures" / "desktop-samples"
STATED = {"--id": "EV-03", "--source-ref": "urn:example:desktop-sample-1", "--informant-role": "Accounts clerk",
          "--legal-basis": "Invented for a test", "--participation-agreed": "yes", "--sensitivity": "Internal",
          "--delete-after": "2026-06-30"}


class DesktopImport(unittest.TestCase):
    def test_the_record_passes_every_check_once_its_links_are_added(self):
        with tempfile.TemporaryDirectory() as made:
            folder = Path(made) / "records"
            shutil.copytree(ROOT / "examples" / "supplier-invoice", folder)
            before = {file.name: file.read_bytes() for file in folder.iterdir()}
            strength = rust.evidence_strength(folder)
            options = [part for option in STATED.items() for part in option]
            done = subprocess.run([check.command(), "import-desktop", str(SAMPLES / "good.xes"), "--records", str(folder),
                                   "--out", str(Path(made) / "new"), *options], capture_output=True, text=True, check=False)
            self.assertEqual((done.returncode, done.stderr), (1, ""))
            self.assertEqual({file.name: file.read_bytes() for file in folder.iterdir()}, before)  # it changes no record

            record = shutil.copy(Path(made) / "new" / "ev-03.md", folder)
            valid = subprocess.run(["mif-cli", "validate", record, "--level", "3"], capture_output=True, text=True, check=False)
            self.assertEqual(valid.returncode, 0, valid.stdout + valid.stderr)
            links = json.loads(done.stdout)["links"]
            self.assertEqual([Path(link["record"]).name for link in links], ["pay-a1.md", "pay-a2.md"])
            for link in links:
                file = Path(link["record"])
                line = f"relationships:\n- type: {link['type']}\n  target: {link['target']}\n"
                file.write_text(file.read_text().replace("relationships:\n", line, 1))
            self.assertEqual(rust.problems(folder), [])
            self.assertEqual(check.run(rust.ONTOLOGIES, folder)[0], [])
            after = rust.evidence_strength(folder)
            grown = {name: after[name][1] - strength[name][1] for name in after if after[name] != strength[name]}
            self.assertEqual(grown, {"PAY-A1": 1, "PAY-A2": 1})


if __name__ == "__main__":
    unittest.main()
