"""The official schemas are fetched once, only as the files that were checked, and hold our files.

  python3 -m unittest tests.test_official_schemas
"""
import contextlib
import hashlib
import http.client
import io
import sys
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
sys.path.insert(0, str(ROOT / "scripts"))
import official_schemas as official

PATH = "BPMN/20100501/DC.xsd"


class Schemas(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.folder = Path(tmp.name)
        self.asked = []

    def load(self, address):
        self.asked.append(address)
        return b"a schema"

    def fail(self, address):
        raise OSError("no network")

    def test_a_schema_is_fetched_once_and_again_if_the_kept_one_was_changed(self):
        checksum = hashlib.sha256(b"a schema").hexdigest()
        for _ in range(2):
            file = official.schema_file(self.folder / "new", PATH, checksum, self.load)
        self.assertEqual(self.asked, ["https://www.omg.org/spec/" + PATH])
        file.write_bytes(b"changed")
        official.schema_file(self.folder / "new", PATH, checksum, self.load)
        self.assertEqual((len(self.asked), file.read_bytes()), (2, b"a schema"))
        self.assertEqual([one.name for one in file.parent.iterdir()], ["DC.xsd"])

    def test_another_file_is_refused_and_not_kept(self):
        with self.assertRaisesRegex(official.Unreadable, "is not the file that was checked\nFix: "):
            official.schema_file(self.folder, PATH, "0" * 64, self.load)
        self.assertEqual(list(self.folder.iterdir()), [])

    def test_without_a_network_the_error_says_what_to_do(self):
        with self.assertRaisesRegex(official.Unreadable, "no network\nFix: connect"):
            official.schema_file(self.folder, PATH, "0" * 64, self.fail)

    def test_a_broken_connection_and_a_closed_folder_are_said_too(self):
        def broken(address):
            raise http.client.IncompleteRead(b"")
        with self.assertRaisesRegex(official.Unreadable, "cannot fetch"):
            official.schema_file(self.folder, PATH, "0" * 64, broken)
        (self.folder / "file").write_text("")
        with self.assertRaisesRegex(official.Unreadable, "cannot keep .*\nFix: allow"):
            official.schema_file(self.folder / "file", PATH, hashlib.sha256(b"a schema").hexdigest(), self.load)

    def result(self, text):
        file = self.folder / "file.xml"
        file.write_text(text)
        out, error = io.StringIO(), io.StringIO()
        with contextlib.redirect_stdout(out), contextlib.redirect_stderr(error):
            status = official.main([str(file)])
        return status, out.getvalue() + error.getvalue()

    def test_what_a_file_may_hold(self):
        start = '<definitions xmlns="http://www.omg.org/spec/BPMN/20100524/MODEL" targetNamespace="urn:x"'
        self.assertEqual(self.result(start + "/>"), (0, "0 problems\n"))
        status, text = self.result(start + "><step/></definitions>")
        self.assertEqual((status, text.splitlines()[-1]), (1, "1 problems"))
        self.assertIn("file.xml:1: ", text)
        decisions = '<definitions xmlns="https://www.omg.org/spec/DMN/20240513/MODEL/" namespace="urn:x"'
        self.assertEqual(self.result(decisions + ' name="x"/>'), (0, "0 problems\n"))
        self.assertEqual(self.result(decisions + "/>")[0], 1)
        for other in ("<other/>", "no xml"):
            status, text = self.result(other)
            self.assertEqual(status, 4)
            self.assertIn("\nFix: ", text)
        files = [self.folder / "wrong.xml", self.folder / "missing.xml"]
        files[0].write_text(start + "><step/></definitions>")
        out = io.StringIO()
        with contextlib.redirect_stdout(out), contextlib.redirect_stderr(io.StringIO()):
            self.assertEqual(official.main(list(map(str, files))), 4)
        self.assertIn("wrong.xml:1: ", out.getvalue())


if __name__ == "__main__":
    unittest.main()
