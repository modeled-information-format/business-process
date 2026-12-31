"""The page of the demonstration (demo/server.py): what it runs, and what it refuses."""
import contextlib
import io
import json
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
            for file in (one.get("log", [])[:1], [one["sources"]] if "sources" in one else []):
                self.assertTrue(all((ROOT / name).exists() for name in file))
        self.assertTrue((ROOT / server.DESKTOP[0]).is_file() and (ROOT / server.DIAGRAM[0]).is_file())
        self.assertTrue((ROOT / server.LOG["file"]).is_file())
        self.assertTrue((ROOT / server.SETS[server.LOG["set"]]["folder"] / server.LOG["run"]).is_file())
        for file, old, new, what in server.FAULTS:
            self.assertIn(old, (ROOT / server.SETS["invoice"]["folder"] / file).read_text())
            self.assertTrue(what and old != new)

    def test_the_page_asks_only_for_actions_that_the_server_has(self):
        page = server.PAGE.read_text()
        offered = {*server.ACTIONS, "import-log", "compare", "export-bpmn", "export-dmn", "check-with-faults", "collected",
                   "import-desktop", "import-bpmn"}
        asked = {text.split('"')[0] for call in ('run("', 'way("') for text in page.split(call)[1:]}
        self.assertEqual(asked - offered, set())
        self.assertEqual(offered - asked, set())

    def test_what_the_records_say_about_their_collection(self):
        quote = {"entity_type": "evidence-item", "source_kind": "document", "source_ref": "demo/invoices.xes",
                 "exact_quote": "inv-001", "locator": "1", "extraction_method": "person", "source_digest": "sha256:0"}
        absent = {**quote, "source_ref": "https://example.org/x", "exact_quote": "y"}
        run = {"entity_type": "process-run", "name": "r", "case_count": 3, "secret": 1}
        told = {"entity_type": "source-disagreement", "name": "d", "resolution_state": "open", "claims": [{"claim": "c"}]}
        step = {"entity_type": "process-activity", "evidence_level": "extracted", "confirmations": [{"role": "x"}]}
        records = [{"data": {"entity": one}} for one in (quote, quote, absent, run, told, step)] + [{"data": {}}]
        made = server.collected(records, ".")
        here, away = made["sources"]
        self.assertEqual((here["count"], here["read"], here["same_digest"], here["quotes_found"]), (2, True, False, 2))
        self.assertNotIn("read", away)
        self.assertEqual(made["runs"], [{"name": "r", "case_count": 3}])
        self.assertEqual(made["disagreements"], [{"name": "d", "state": "open", "claims": ["c"]}])
        self.assertEqual((made["records"], made["confirmed"], made["levels"]), (7, 1, {"extracted": 1}))
        self.assertNotIn("read", server.collected(records)["sources"][0])

    def test_a_capture_holds_every_result_that_the_page_can_ask_for(self):
        import capture
        steps = {"elements": {"D": {"type": "decision-point"}, "A": {"type": "process-activity"}, "S": {"type": "process-event"},
                              "E": {"type": "process-event"}, "G": {"type": "goal"}},
                 "answer": [{"element": name} for name in ("S", "A", "D", "G", "E", "gone")]}
        asked = []

        def answer(action, query):
            asked.append((action, dict(query)))
            return {"command": action, "status": 0, "seconds": 0, "errors": "", "output": json.dumps(steps) + "</script>"}

        made = capture.capture("2026-12-31", answer)
        self.assertEqual(set(made["sets"]), set(server.SETS))
        self.assertEqual(made["picks"]["invoice"], {"ask": ["D", "A", "S", "E"], "assess": ["A"], "ends": ["S", "E"]})
        self.assertEqual(len(made["results"]), len(asked))
        self.assertEqual(sum(action == "check-with-faults" for action, _ in asked), 1)
        for name in ("ask|invoice|kind=steps", "ask|release|element=D|kind=next", "ask|tidepool|from=S|kind=paths|to=E",
                     "assess|organization|activity=A", "compare|invoice", "import-desktop|release"):
            self.assertIn(name, made["results"])
        page = capture.page(made)
        self.assertIn("window.CAPTURE = {", page)
        self.assertEqual(page.count("</script>"), server.PAGE.read_text().count("</script>") + 1)
        # The page builds the name of a result in the same way
        self.assertIn('[action, state.set, ...Object.keys(asked).sort().map(name => `${name}=${asked[name]}`)].join("|")', page)

    def test_a_capture_does_not_write_over_a_folder(self):
        import capture
        with contextlib.redirect_stderr(io.StringIO()) as said:
            self.assertEqual(capture.main([str(ROOT / "demo")]), 3)
            self.assertEqual(capture.main([]), 2)
        self.assertIn("already there", said.getvalue())

    def test_a_record_page_shows_what_it_depends_on_and_what_depends_on_it(self):
        import record_pages
        step = {"path": "examples/supplier-invoice/pay-a1.md", "data": {
            "id": "1", "title": "Match | it", "summary": "s", "type": "procedural", "namespace": "n",
            "ontology": {"id": "business-process", "version": "0.5.0"},
            "entity": {"name": "Match", "entity_type": "process-activity", "entity_id": "PAY-A1", "evidence_level": "extracted",
                       "outcomes": [{"label": "a_b", "test": {"input": "x"}}, "plain"], "empty": []},
            "relationships": [{"type": "evidenced-by", "target": "urn:mif:2"}, {"type": "followed-by", "target": "urn:mif:gone"}]}}
        proof = {"path": "examples/supplier-invoice/EV-01.md", "data": {"id": "2", "entity": {
            "name": "Proof", "entity_type": "evidence-item", "exact_quote": "said <so>", "source_kind": "interview", "locator": "00:01"}}}
        pages = record_pages.set_pages("invoice", server.SETS["invoice"], [step, proof], ROOT)
        self.assertEqual(set(pages), {"index.md", "pay-a1.md", "ev-01.md"})
        page = pages["pay-a1.md"]
        self.assertTrue(page.startswith('---\ntitle: "Match | it"\n'))
        self.assertIn("| evidenced-by | [Proof](../ev-01/) | evidence-item |", page)
        self.assertIn("urn:mif:gone (not in this set)", page)
        self.assertIn("No record of this set links to this one.", page)
        self.assertIn("- **outcomes:**\n  - **label:** a\\_b\n    - **test:**\n      - **input:** x\n  - plain", page)
        self.assertIn("## The text of the record", page)
        self.assertIn("> said \\<so\\>", pages["ev-01.md"])
        self.assertIn("| [Match \\| it](../pay-a1/) | process-activity | evidenced-by |", pages["ev-01.md"])
        self.assertIn("| [Match \\| it](pay-a1/) | PAY-A1 | extracted | 2 | 0 |", pages["index.md"])
        with self.assertRaises(ValueError):
            record_pages.set_pages("invoice", server.SETS["invoice"], [step, {**proof, "path": "x/PAY-A1.md"}], ROOT)
        self.assertIn("| [Release Tidepool](tidepool/) |", record_pages.overview({"tidepool": 49}))
        with contextlib.redirect_stderr(io.StringIO()):
            self.assertEqual(record_pages.main([]), 2)
            self.assertEqual(record_pages.main([str(ROOT / "demo")]), 3)


if __name__ == "__main__":
    unittest.main()
