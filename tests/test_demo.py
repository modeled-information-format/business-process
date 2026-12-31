"""The page of the demonstration (demo/server.py): what it runs, and what it refuses."""
import sys
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
sys.path.insert(0, str(ROOT / "demo"))

import server


class Demo(unittest.TestCase):
    def test_each_action_names_one_command_on_the_folder(self):
        query = {"element": "PAY-D1", "activity": "PAY-A1", "kind": "next"}
        for action, arguments in server.ACTIONS.items():
            with self.subTest(action):
                made = arguments("examples/supplier-invoice", query)
                self.assertEqual(made[0], action)
                self.assertIn("examples/supplier-invoice", made)

    def test_a_question_takes_only_the_name_of_a_record(self):
        self.assertEqual(server.ask("f", {"kind": "paths", "from": "PAY-E1", "to": "PAY-E2"}),
                         ["ask", "paths", "f", "--from", "PAY-E1", "--to", "PAY-E2", "--limit", "3", "--format", "json"])
        for query in ({"kind": "next"}, {"kind": "next", "element": "--out"}, {"kind": "next", "element": "a b"},
                      {"kind": "next", "element": "x;rm"}, {"kind": "delete", "element": "PAY-D1"}, {}):
            with self.subTest(query), self.assertRaises(server.Refused):
                server.ask("f", query)

    def test_what_is_not_offered_is_refused_before_anything_runs(self):
        for action, query in (("rm", {}), ("check", {"set": "elsewhere"}), ("check-with-faults", {"set": "release"}),
                              ("assess", {"activity": "../x"})):
            with self.subTest(action), self.assertRaises(server.Refused):
                server.answer(action, query)

    def test_each_set_and_each_fault_is_there(self):
        for one in server.SETS.values():
            self.assertTrue((ROOT / one["folder"]).is_dir())
        self.assertTrue((ROOT / server.LOG["file"]).is_file())
        self.assertTrue((ROOT / server.SETS[server.LOG["set"]]["folder"] / server.LOG["run"]).is_file())
        for file, old, new, what in server.FAULTS:
            self.assertIn(old, (ROOT / server.SETS["invoice"]["folder"] / file).read_text())
            self.assertTrue(what and old != new)

    def test_the_page_asks_only_for_actions_that_the_server_has(self):
        page = server.PAGE.read_text()
        offered = {*server.ACTIONS, "import-log", "compare", "export-bpmn", "export-dmn", "check-with-faults"}
        asked = {text.split('"')[0] for text in page.split('run("')[1:]}
        self.assertEqual(asked - offered, set())
        self.assertEqual(offered - asked, set())


if __name__ == "__main__":
    unittest.main()
