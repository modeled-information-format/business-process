"""Plant one error at a time in the example and confirm that the check names it.

  python3 -m unittest discover tests
"""
import contextlib
import io
import json
import os
import re
import shutil
import socket
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path
from unittest import mock

import yaml

ROOT = Path(__file__).resolve().parent.parent
sys.path[:0] = [str(ROOT / "scripts"), str(ROOT / "tests")]
import check_process_records as check
import rust

EXAMPLE = ROOT / "examples" / "supplier-invoice"


class PlantedErrors(unittest.TestCase):
    def setUp(self):
        self.tmp = Path(tempfile.mkdtemp())
        self.addCleanup(shutil.rmtree, self.tmp)
        self.docs = self.tmp / "docs"
        shutil.copytree(EXAMPLE, self.docs)
        # Where the two differ about the ontology, as docs/reference/two-checkers.md says: what only one of them reports, and why Rust stops
        self.only_one_says, self.stops, self.left_out = set(), None, []

    def problems(self, ontologies=ROOT / ".mif" / "ontologies"):
        """What the Python checker finds. The Rust command must find the same in the process, and by the rules of MIF."""
        with mock.patch.object(check, "check_processes", wraps=check.check_processes) as whole, \
                mock.patch.object(check, "against_ontologies", wraps=check.against_ontologies) as alone:
            found = check.run(ontologies, self.docs)[0]
        in_process = check.check_processes(*whole.call_args.args)
        by_ontology = {problem[:3] for problem in check.against_ontologies(*alone.call_args.args) if problem[1]}
        if self.stops:
            with self.assertRaisesRegex(RuntimeError, self.stops):
                rust.problems(self.docs, ontologies)
        else:
            lines = rust.problems(self.docs, ontologies)
            differs = rust.coded(lines) ^ by_ontology
            texts = {f"{where}: {text}" for where, _, _, text in check.against_ontologies(*alone.call_args.args)}
            others = [line for line in found if line not in texts and line not in in_process]
            left_out = [line.removeprefix(rust.INCOMPLETE) for line in rust.uncoded(lines) if line.startswith(rust.INCOMPLETE)]
            self.assertCountEqual([line for line in rust.uncoded(lines) if not line.startswith(rust.INCOMPLETE)], others)
            self.assertEqual(left_out, self.left_out)
            self.assertEqual({(Path(where).name, code, place) for where, code, place in differs}, self.only_one_says)
        self.assertCountEqual(rust.without_splits(rust.process_problems(self.docs)), in_process)
        return found

    def edit(self, name, change):
        path = self.docs / f"{name}.md"
        _, front, body = path.read_text().split("---\n", 2)
        data = yaml.safe_load(front)
        change(data)
        path.write_text(f"---\n{yaml.safe_dump(data, sort_keys=False)}---\n{body}")

    def expect(self, pattern):
        found = self.problems()
        self.assertTrue(any(re.search(pattern, p) for p in found), f"{pattern!r} not in {found}")

    def link(self, name, kind):
        """The target of the first link of this kind."""
        links = rust.front(self.docs / f"{name}.md")["relationships"]
        return next(link["target"] for link in links if link["type"] == kind)

    def address(self, name):
        return f"urn:mif:{rust.front(self.docs / f'{name}.md')['id']}"

    def unlink(self, name, kind):
        self.edit(name, lambda d: d.update(relationships=[r for r in d["relationships"] if r["type"] != kind]))

    def test_example_is_clean(self):
        self.assertEqual(self.problems(), [])

    def entity(self, name, text):
        """A file in .mif/entities of the example."""
        path = self.docs / ".mif" / "entities" / name
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(text)
        return path

    def relink(self, name, kind, target):
        """Leads the links of this kind to another target."""
        self.edit(name, lambda d: [link.update(target=target) for link in d["relationships"] if link["type"] == kind])

    def test_performer_can_be_an_entity(self):
        self.entity("role/clerk.yaml", "id: clerk\ntype: Role\n")
        self.relink("pay-a1", "activity-performed-by", "urn:mif:entity:role:clerk")
        self.assertEqual(self.problems(), [])
        self.entity("role/clerk.yaml", "id: clerk\ntype: goal\n")
        self.expect("activity-performed-by: target urn:mif:entity:role:clerk is not in the set")
        self.relink("pay-a1", "activity-performed-by", "urn:mif:entity:goal:clerk")
        self.expect("activity-performed-by: to may not be goal")

    def test_link_by_the_entity_id_of_a_record(self):
        for target in ("urn:mif:entity:process-activity:PAY-A1", "urn:mif:entity:process-activity:pay-a1"):
            self.relink("pay-e1", "followed-by", target)
            found = self.problems()
            missing = [p for p in found if p.endswith(f"followed-by: target {target} is not in the set")]
            self.assertEqual((bool(found), len(missing)), (target.endswith("pay-a1"), int(target.endswith("pay-a1"))))

    def test_bare_entity_is_no_evidence_and_no_step(self):
        ontology = yaml.safe_load((ROOT / ".mif" / "ontologies" / "business-process.ontology.yaml").read_text())
        self.assertLessEqual({t["name"] for t in ontology["entity_types"]} - {"business-process"}, check.NEEDS_RECORD)
        for kind in sorted(check.NEEDS_RECORD):
            self.entity("one.yaml", f"id: one\ntype: {kind}\n")
            self.relink("pay-a1", "evidenced-by", f"urn:mif:entity:{kind}:one")
            with self.subTest(kind):
                self.expect(f"evidenced-by: target urn:mif:entity:{kind}:one is only an entity, but a {kind} needs a MIF record")

    def test_entity_that_several_files_claim(self):
        first, second = (self.entity(f"role/{name}.yaml", "id: clerk\ntype: role\n") for name in ("a", "b"))
        text = (f"urn:mif:entity:role:clerk: several files claim this entity, so a link to it leads to none of them: {first}, {second}")
        self.assertEqual(self.problems(), [text])
        self.relink("pay-a1", "activity-performed-by", "urn:mif:entity:role:clerk")
        self.assertEqual(self.problems(), [text])

    def test_file_that_is_no_record_of_an_entity(self):
        for text in ("", "a: [", "id: 5\ntype: role\n", "id: clerk\n", "id: ' '\ntype: role\n", "- clerk\n"):
            path = self.entity("role/clerk.yml", text)
            with self.subTest(text):
                self.assertEqual(self.problems(), [
                    f"{path}: is not used, because the record of an entity is YAML with an id and a type, both text"])

    def test_second_way_to_an_entity_file_is_no_second_claim(self):
        path = self.entity("role/clerk.yaml", "id: clerk\ntype: role\n")
        path.with_name("same.yaml").symlink_to(path)
        outside = self.tmp / "outside.yaml"
        outside.write_text("id: clerk\ntype: role\n")
        path.with_name("other.yaml").symlink_to(outside)
        self.assertEqual(self.problems(), [])

    def test_wrong_value(self):
        self.edit("pay-a1", lambda d: d["entity"].update(activity_type="robot"))
        self.expect("activity_type: 'robot' is not one of")

    def test_activity_whose_sources_do_not_say_how_it_is_done(self):
        self.edit("pay-a1", lambda d: d["entity"].update(activity_type="not-stated"))
        self.assertEqual(self.problems(), [])

    def test_removed_fields_of_a_confirmation(self):
        for name, value in (("confirmed_by_role", "Clerk"), ("last_confirmed", "2026-12-30")):
            with self.subTest(name):
                self.edit("pay", lambda d, name=name, value=value: d["entity"].update({name: value}))
                self.expect(f"attribute {name} is not defined")

    def test_missing_attribute(self):
        self.edit("ev-01", lambda d: d["entity"].pop("source_ref"))
        self.expect("'source_ref' is a required property")

    def test_unknown_attribute(self):
        self.edit("pay-a1", lambda d: d["entity"].update(perfomer="clerk"))
        self.expect("attribute perfomer is not defined")

    def test_unknown_type(self):
        self.edit("pay-a1", lambda d: d["entity"].update(entity_type="proces-activity"))
        self.expect("entity type proces-activity is not defined")

    def test_wrong_trait_value(self):
        self.edit("pay-a1", lambda d: d["entity"].update(status_history="none"))
        self.expect("status_history: 'none' is not of type 'array'")

    def test_purchased_system_may_support_or_perform_an_activity(self):
        system = self.link("pay-a1", "supported-by-system")
        self.edit("pay-a3", lambda d: d["relationships"].append({"type": "activity-performed-by", "target": system}))
        self.assertEqual(self.problems(), [])

    def test_purchased_system_has_no_responsibility(self):
        self.edit("sys-fin", lambda d: d["entity"].update(responsibility="Pay"))
        self.expect("attribute responsibility is not defined for technology")

    def test_role_is_no_system(self):
        role = self.link("pay-a1", "activity-performed-by")
        self.edit("pay-a1", lambda d: d["relationships"].append({"type": "supported-by-system", "target": role}))
        self.expect("supported-by-system: to may not be role; allowed: component, technology")

    def test_element_past_draft_states_how_strong_its_evidence_is(self):
        self.edit("pay-a1", lambda d: d["entity"].pop("evidence_level"))
        self.expect("pay-a1.md: is past draft but has no evidence_level")
        self.edit("pay-a1", lambda d: d["entity"].update(status="draft"))
        self.assertEqual(self.problems(), [])

    def test_unknown_evidence_level(self):
        self.edit("pay-a1", lambda d: d["entity"].update(evidence_level="certain"))
        self.expect("evidence_level: 'certain' is not one of")

    def test_number_of_sources_is_not_typed(self):
        self.edit("pay-a1", lambda d: d["entity"].update(source_count=3))
        self.expect("attribute source_count is not defined")

    def test_observed_in_practice_needs_an_observation(self):
        self.edit("pay-d1", lambda d: d["entity"].update(evidence_level="observed-in-practice"))
        self.expect("pay-d1.md: is observed-in-practice but links to no run, log or observation")
        for kind in ("event-log", "in-person-observation", "desktop-observation"):
            with self.subTest(kind):
                self.edit("ev-01", lambda d, kind=kind: d["entity"].update(source_kind=kind))
                self.assertEqual(self.problems(), [])

    def test_verified_quote_needs_a_quote(self):
        self.edit("pay-a3", lambda d: d["entity"].update(evidence_level="quote-verified"))
        self.expect("pay-a3.md: is quote-verified but links to no evidence with an exact_quote")
        for name in ("ev-01", "ev-02"):
            self.edit(name, lambda d: d["entity"].update(exact_quote=""))
        self.expect("pay-d1.md: is quote-verified but links to no evidence with an exact_quote")

    def test_quote_of_nothing_but_spaces_is_no_quote(self):
        self.edit("ev-01", lambda d: d["entity"].update(exact_quote=" \n\u00a0\u001c"))
        self.expect("pay-e1.md: is quote-verified but links to no evidence with an exact_quote")

    def test_evidence_without_a_type_still_holds_its_quote(self):
        self.edit("ev-01", lambda d: d["entity"].pop("entity_type"))
        self.expect("entity type nothing is not defined")
        self.assertFalse([p for p in self.problems() if "exact_quote" in p])

    def test_levels_that_the_links_cannot_show(self):
        self.edit("pay-d1", lambda d: d["entity"].update(evidence_level="extracted"))
        self.assertEqual(self.problems(), [])

    def test_confirmed_levels_need_confirmations(self):
        self.entity("role/auditor.yaml", "id: auditor\ntype: role\n")
        self.entity("goal/aim.yaml", "id: aim\ntype: goal\n")
        one = "is confirmed-by-one-person but has no confirmation by a role of the set"
        two = "is confirmed-by-two-roles but has no confirmations by two different roles of the set"
        clerk, manager, auditor, goal = "ROLE-AC", "ROLE-FM", "auditor", "GOAL-1"
        for roles, wrong, enough in (([], [], 0), ([clerk], [], 1), ([clerk, clerk], [], 1), ([clerk, manager], [], 2),
                                     ([clerk, auditor], [], 2), ([auditor], [], 1),
                                     ([goal], ["is confirmed by GOAL-1, which is no role"], 0),
                                     ([clerk, "gone"], ["is confirmed by role gone, which is not in the set"], 1),
                                     (["aim"], ["is confirmed by role aim, which is not in the set"], 0)):
            for level, line, needed in (("confirmed-by-one-person", one, 1), ("confirmed-by-two-roles", two, 2),
                                        ("extracted", "", 0)):
                with self.subTest(level, roles=roles):
                    listed = [{"role_id": role, "confirmed_on": f"2026-12-{day}"} for day, role in enumerate(roles, 10)]
                    self.edit("pay-d1", lambda d, level=level, listed=listed: d["entity"].update(
                        evidence_level=level, confirmations=listed))
                    if not listed:
                        self.edit("pay-d1", lambda d: d["entity"].pop("confirmations"))
                    expected = wrong + ([line] if enough < needed else [])
                    self.assertEqual(self.problems(), [f"{self.docs / 'pay-d1.md'}: {text}" for text in expected])

    def test_role_that_several_files_claim_confirms_nothing(self):
        for name in ("a", "b"):
            self.entity(f"role/{name}.yaml", "id: auditor\ntype: role\n")
        self.edit("pay-d1", lambda d: d["entity"].update(confirmations=[{"role_id": "auditor", "confirmed_on": "2026-12-30"}]))
        self.expect("pay-d1.md: is confirmed by role auditor, which is not in the set")

    def test_confirmation_of_the_wrong_shape(self):
        for wrong, text in (({"role_id": "ROLE-AC"}, "'confirmed_on' is a required property"),
                            ({"role_id": "ROLE-AC", "confirmed_on": "yesterday"}, "'yesterday' is not a 'date'"),
                            ({"role_id": "ROLE-AC", "confirmed_on": "2026-12-30", "name": "Kim"}, "'name' was unexpected")):
            with self.subTest(text):
                self.edit("pay-d1", lambda d, wrong=wrong: d["entity"].update(confirmations=[wrong]))
                self.expect(text)

    def test_skipped_counts_fit_the_process_and_the_run(self):
        def row(ref, *counts):
            names = ("case_count", "without_count", "late_count", "unclear_count")
            return {"activity_id": ref, **dict(zip(names, counts, strict=True))}

        cases = rust.front(self.docs / "run-01.md")["entity"]["case_count"]
        sums = "the skipped, late and unclear cases of PAY-A1 add up to 4, more than its case_count 3"
        for listed, expected in (([row("PAY-A1", 3, 1, 1, 1)], []), ([row("PAY-A1", 0, 0, 0, 0)], []),
                                 ([row("PAY-A1", 3, 2, 1, 1)], [sums]),
                                 ([row("PAY-A1", cases + 1, 0, 0, 0)],
                                  [f"the skips of PAY-A1 have the case_count {cases + 1}, more than the {cases} of the run"]),
                                 ([row("PAY-A1", 1, 0, 0, 0)] * 2, ["counts the skips of activity PAY-A1 more than once"]),
                                 ([row("PAY-D1", 1, 0, 0, 0)],
                                  ["counts the skips of activity PAY-D1, which is no activity of the process"])):
            with self.subTest(listed):
                self.assertEqual(self.count(skipped_counts=listed), expected)
        self.edit("run-01", lambda d: d["entity"].update(skipped_counts=[{"activity_id": "PAY-A1", "case_count": 1}]))
        self.expect("'without_count' is a required property")

    def plan_test(self, operator, value, name="Match result", keep_allowed=False):
        """Gives the first outcome of the decision this test. Any value is allowed, unless `keep_allowed`."""
        self.edit("pay-d1", lambda d: d["entity"]["outcomes"][0].update(
            test={"input": name, "operator": operator, "value": value}))
        if not keep_allowed:
            self.edit("pay-a1", lambda d: d["entity"]["work_outputs"][0].pop("allowed_values", None))

    def test_every_comparison_with_every_kind_of_value(self):
        fine = {"equal": [3, 2.5, "text", "2026-12-29", True], "not-equal": [3, "text", "2026-12-29", False],
                "less": [3, -2.5, "2026-12-29"], "greater": [10000, "2026-12-29"],
                "between": [[0, 2], [2, 2], [-1.5, 3], ["2026-01-01", "2026-12-31"]],
                "one-of": [[1], [1, 2.5], ["a", "b"], ["2026-01-01", "2026-12-31"], [True, False]]}
        wrong = {"equal": [None, [1], {"a": 1}, "", "2026-13-45"], "not-equal": [[1]],
                 "less": ["text", True, [1], "2026-13-45"], "greater": ["text", False, [1]],
                 "between": [5, [1], [1, 2, 3], ["a", "b"], [1, "2026-01-01"], [True, False]],
                 "one-of": [1, [], [1, 1], [1, "a"], [[1]], [True, 1], ["2026-13-45"], ["2026-12-29", "unknown"]],
                 "at-least": [3]}
        for cases, clean in ((fine, True), (wrong, False)):
            for operator, value in [(o, v) for o, values in cases.items() for v in values]:
                with self.subTest(operator, value=value):
                    self.plan_test(operator, value)
                    found = self.problems()
                    self.assertEqual(found == [], clean, found)

    def test_test_with_a_part_missing_or_misspelled(self):
        for change in (lambda t: t.pop("input"), lambda t: t.pop("operator"), lambda t: t.pop("value"),
                       lambda t: t.update(vaule=1)):
            self.plan_test("greater", 10000)
            self.edit("pay-d1", lambda d, change=change: change(d["entity"]["outcomes"][0]["test"]))
            self.expect("outcomes.0.test: ")

    def test_one_mistake_in_a_test_is_reported_once(self):
        for part in ("operator", "value"):
            with self.subTest(part):
                self.plan_test("equal", "agrees", keep_allowed=True)
                self.edit("pay-d1", lambda d, part=part: d["entity"]["outcomes"][0]["test"].pop(part))
                self.assertEqual([p.split(": ", 1)[1] for p in self.problems()],
                                 [f"outcomes.0.test: '{part}' is a required property"])

    def test_large_numbers_are_compared_as_the_command_compares_them(self):
        self.plan_test("between", [9007199254740993, 9007199254740992])
        self.assertEqual(self.problems(), [])

    def test_input_is_a_work_output_of_the_process(self):
        self.plan_test("greater", 10000, name="Invoice amount")
        self.expect("pay-d1.md: outcome Agree tests Invoice amount, which no earlier step of the process gives")
        self.edit("pay-a1", lambda d: d["entity"]["work_outputs"].append({"label": "Invoice amount"}))
        self.assertEqual(self.problems(), [])

    def test_work_output_of_another_process_is_no_input(self):
        self.edit("pay", lambda d: d.update(relationships=[
            r for r in d["relationships"] if r["target"] != f"urn:mif:{rust.front(self.docs / 'pay-a1.md')['id']}"]))
        self.expect("outcome Agree tests Match result, which no earlier step of the process gives")

    def test_value_is_one_that_the_work_output_can_have(self):
        for operator, value in (("equal", "agree"), ("not-equal", 5), ("equal", True), ("one-of", ["agrees", "agree"])):
            with self.subTest(operator):
                self.plan_test(operator, value, keep_allowed=True)
                self.expect("outcome Agree tests for (agree, which Match result cannot be|(5|true), but the allowed values of Match result are texts)")
        self.plan_test("one-of", ["agrees", "differs"], keep_allowed=True)
        self.assertEqual(self.problems(), [])

    def test_limit_need_not_be_an_allowed_value(self):
        self.edit("pay-a1", lambda d: d["entity"]["work_outputs"].append(
            {"label": "Due", "allowed_values": ["2026-01-01", "2026-06-01"]}))
        for operator, value in (("less", "2026-03-01"), ("between", ["2026-01-02", "2026-12-31"])):
            with self.subTest(operator):
                self.plan_test(operator, value, name="Due", keep_allowed=True)
                self.assertEqual(self.problems(), [])
        for operator, value, text in (("less", "2026-01-01", "less than 2026-01-01"),
                                      ("greater", "2026-06-01", "greater than 2026-06-01"),
                                      ("between", ["2026-01-02", "2026-05-31"], "between 2026-01-02 and 2026-05-31")):
            with self.subTest(operator, value=value):
                self.plan_test(operator, value, name="Due", keep_allowed=True)
                self.expect(f"outcome Agree tests {text}, which no allowed value of Due meets")
                self.plan_test(operator, value, keep_allowed=True)  # its allowed values are no dates
                self.expect(f"outcome Agree tests {text}, which no allowed value of Match result meets")
        for date in ("2026-13-45", "2026-02-29", "2026-04-31", "0000-01-01"):
            with self.subTest(date):
                # There is a year 0 for the JSON Schema library of Rust, and none for that of Python
                self.only_one_says = {("pay-d1.md", "wrong-value", "entity.outcomes")} if date.startswith("0000") else set()
                self.plan_test("greater", date, name="Due", keep_allowed=True)
                self.assertFalse([p for p in self.problems() if "tests" in p])  # only the schema check reports it
        self.only_one_says = set()
        self.plan_test("greater", "2028-02-29", name="Due", keep_allowed=True)
        self.expect("greater than 2028-02-29, which no allowed value of Due meets")
        self.plan_test("one-of", ["2026-01-01", "2026-13-45"])
        self.expect("test.value.1: '2026-13-45' is not a 'date'")
        self.plan_test("less", 5, name="Due", keep_allowed=True)
        self.expect("tests for 5, but the allowed values of Due are texts")

    def test_two_outcomes_with_the_same_test(self):
        self.plan_test("equal", "differs", keep_allowed=True)
        self.expect("pay-d1.md: outcomes Agree and Differ have the same test")
        self.edit("pay-d1", lambda d: d["entity"].update(gateway_kind="inclusive"))
        self.assertFalse([p for p in self.problems() if "same test" in p])

    def test_equal_tests_of_the_wrong_shape_are_left_to_the_schema_check(self):
        for wrong in ({"operator": ["equal"]}, {"input": 5}, {"input": ""}, {"operator": ""}):
            with self.subTest(wrong):
                test = {"input": "Match result", "operator": "equal", "value": "agrees", **wrong}
                for one in (0, 1):
                    self.edit("pay-d1", lambda d, one=one, test=test: d["entity"]["outcomes"][one].update(test=test))
                self.assertFalse([p for p in self.problems() if "same test" in p])

    def test_tests_that_mean_the_same(self):
        for operator, one, other, same in (("equal", 1, 1.0, True), ("equal", 1, "1", False), ("equal", True, 1, False),
                                           ("equal", 0, -0.0, True), ("equal", 2 ** 53, 2 ** 53 + 1, False), ("equal", 2.5, 2.5, True), ("equal", 1e16, 10 ** 16, True), ("one-of", ["a", "b"], ["b", "a"], True),
                                           ("one-of", ["a", "b"], ["a"], False), ("equal", None, None, False)):
            with self.subTest(operator, one=one, other=other):
                self.plan_test(operator, one)
                test = {"input": "Match result", "operator": operator, "value": other}
                self.edit("pay-d1", lambda d, test=test: d["entity"]["outcomes"][1].update(test=test))
                self.assertEqual(any("have the same test" in p for p in self.problems()), same)

    def test_work_output_that_comes_too_late(self):
        self.edit("pay-a2", lambda d: d["entity"].update(work_outputs=[{"label": "Later"}]))
        self.plan_test("equal", "yes", name="Later")
        self.expect("outcome Agree tests Later, which no earlier step of the process gives")
        self.edit("pay", lambda d: d["entity"].update(flow_style="constrained"))
        self.assertEqual(self.problems(), [])

    def lead(self, name, kind, to):
        address = f"urn:mif:{rust.front(self.docs / f'{to}.md')['id']}"
        self.edit(name, lambda d: next(r for r in d["relationships"] if r["type"] == kind).update(target=address))

    def test_work_output_that_comes_back_to_the_split(self):
        self.edit("pay-a3", lambda d: d["entity"].update(work_outputs=[{"label": "Payment state"}]))
        self.plan_test("equal", "stopped", name="Payment state")
        self.lead("pay-a3", "followed-by", "pay-d1")
        self.assertFalse([p for p in self.problems() if "tests" in p])  # a loop back to the decision

    def test_work_output_that_comes_by_way_of_an_exception(self):
        self.lead("pay-a1", "followed-by", "pay-a2")
        self.expect("tests Match result, which no earlier step of the process gives")
        self.lead("pay-x1", "handled-by-activity", "pay-a3")
        self.lead("pay-a3", "followed-by", "pay-d1")
        self.assertFalse([p for p in self.problems() if "tests" in p])

    def test_value_that_only_a_step_in_a_loop_gives(self):
        self.edit("pay-a3", lambda d: d["entity"].update(work_outputs=[{"label": "Match result", "allowed_values": ["waived"]}]))
        self.plan_test("equal", "waived", keep_allowed=True)
        self.expect("outcome Agree tests for waived, which Match result cannot be")
        self.lead("pay-a3", "followed-by", "pay-d1")
        self.assertFalse([p for p in self.problems() if "tests" in p])

    def test_break_before_a_split_is_not_reported_for_its_tests(self):
        self.lead("pay-e1", "followed-by", "pay-a2")
        self.expect("PAY-A1 cannot be reached from a start event")
        self.assertFalse([p for p in self.problems() if "tests" in p])

    def test_work_output_that_several_steps_give(self):
        self.edit("pay", lambda d: d["entity"].update(flow_style="constrained"))
        self.edit("pay-a3", lambda d: d["entity"].update(work_outputs=[{"label": "Match result", "allowed_values": ["unclear"]}]))
        for value in ("agrees", "unclear"):
            with self.subTest(value):
                self.plan_test("equal", value, keep_allowed=True)
                self.assertEqual(self.problems(), [])
        self.plan_test("equal", "agree", keep_allowed=True)
        self.expect("outcome Agree tests for agree, which Match result cannot be")
        self.edit("pay-a3", lambda d: d["entity"].update(work_outputs=[{"label": "Match result"}]))
        self.assertEqual(self.problems(), [])  # this one can have any value

    def test_work_output_that_one_step_gives_twice(self):
        self.edit("pay-a1", lambda d: d["entity"]["work_outputs"].append({"label": "Match result"}))
        self.expect("outcome Agree tests Match result, which one step gives more than once")

    def test_split_of_two_processes_names_the_one_that_is_meant(self):
        other = rust.front(self.docs / "pay.md")
        match = f"urn:mif:{rust.front(self.docs / 'pay-a1.md')['id']}"
        shutil.copy(self.docs / "pay.md", self.docs / "pay-2.md")
        self.edit("pay-2", lambda d: (d.update(id="pay-2", relationships=[
            r for r in other["relationships"] if r["target"] != match]), d["entity"].update(entity_id="PAY-2")))
        self.expect("outcome Agree tests Match result, which no earlier step of the process PAY-2 gives")
        self.assertFalse([p for p in self.problems() if "of the process PAY gives" in p])

    def test_split_that_a_process_names_twice_is_reported_once(self):
        self.edit("pay", lambda d: d["relationships"].append({"type": "has-element", "target": self.address("pay-d1")}))
        self.lead("pay-a1", "followed-by", "pay-a2")
        found = [p for p in self.problems() if "tests Match result" in p]
        self.assertEqual([p.split(" outcome ")[1].split()[0] for p in found], ["Agree", "Differ"])

    def test_range_that_holds_nothing(self):
        for low, high in ((3, 2), (0, -0.5), ("2026-12-31", "2026-01-01")):
            with self.subTest(low):
                self.plan_test("between", [low, high])
                self.expect(f"outcome Agree tests between {low} and {high}, which holds nothing")

    def test_test_of_the_wrong_shape_is_named_and_the_check_goes_on(self):
        for test in ("greater than 5", {"input": ["Match result"], "operator": "equal", "value": "agrees"},
                     {"input": "Match result", "operator": ["equal"], "value": "agrees"}):
            with self.subTest(test):
                self.edit("pay-d1", lambda d, test=test: d["entity"]["outcomes"][0].update(test=test))
                self.expect("outcomes.0.test")

    def test_wrong_base_type(self):
        self.edit("pay-a1", lambda d: d.update(type="semantic"))
        self.expect("type is semantic, but process-activity is procedural")

    def test_unknown_namespace(self):
        self.edit("pay-a1", lambda d: d.update(namespace="_procedural/procesess"))
        self.expect("namespace _procedural/procesess is not declared")

    def test_wrong_ontology_version(self):
        self.edit("pay-a1", lambda d: d["ontology"].update(version="9.9.9"))
        self.expect("names ontology version 9.9.9")

    def test_link_to_a_type_not_allowed(self):
        role = yaml.safe_load((self.docs / "role-ac.md").read_text().split("---\n")[1])["id"]
        self.edit("pay-a1", lambda d: d["relationships"].append({"type": "followed-by", "target": f"urn:mif:{role}"}))
        self.expect("followed-by: to may not be role")

    def test_subtype_stands_for_its_parent(self):
        """governs-work and process-owned-by name business-process; the example uses its subtype."""
        self.assertFalse([p for p in self.problems() if "process-owned-by" in p])

    def test_undeclared_link(self):
        self.edit("pay-a1", lambda d: d["relationships"][0].update(type="goes-to"))
        self.expect("relationship goes-to is not declared")

    def test_target_not_in_the_set(self):
        (self.docs / "ev-02.md").unlink()
        self.expect("evidenced-by: target .* is not in the set")

    def test_outcome_without_a_link(self):
        self.edit("pay-d1", lambda d: d["entity"]["outcomes"][1].update(target_id="PAY-A3"))
        self.expect("outcome target PAY-A3 has no followed-by link")
        self.expect("followed-by link to PAY-E3 has no outcome")

    def test_element_that_cannot_be_reached(self):
        self.unlink("pay-a2", "followed-by")
        self.expect("PAY-A2 leads nowhere")
        self.expect("PAY-A3 cannot be reached")

    def test_no_owner(self):
        self.unlink("pay", "process-owned-by")
        self.expect("has no process-owned-by link")

    def test_no_evidence(self):
        self.unlink("pay-e3", "evidenced-by")
        self.expect("pay-e3.md: is past draft but has no evidenced-by link")

    def count(self, **fields):
        """Sets fields of the run, and returns what both checkers say of it."""
        self.edit("run-01", lambda d: d["entity"].update(fields))
        return [p.partition("run-01.md: ")[2] for p in self.problems() if "run-01.md: " in p]

    def decide(self, count, *taken, **more):
        """The run with these counts for the outcomes of the decision."""
        outcomes = [{"outcome_label": label, "count": number} for label, number in taken]
        return self.count(decision_counts=[{"decision_id": "PAY-D1", "count": count, "outcome_counts": outcomes, **more}])

    def test_counts_of_a_decision_fit_together(self):
        clear = "the times that its outcome is clear"
        over = f"outcome Agree of PAY-D1 has the count 9, more than 8, {clear}"
        for kind, count, agree, differ, more, found in (
                ("exclusive", 0, 0, 0, {}, []),
                ("exclusive", 10, 6, 2, {"unclear_count": 2}, []),
                ("exclusive", 10, 6, 2, {"unclear_count": 0}, [f"the outcomes of PAY-D1 add up to 8, not to 10, {clear}"]),
                ("exclusive", 8, 6, 3, {}, [f"the outcomes of PAY-D1 add up to 9, not to 8, {clear}"]),
                ("event-based", 8, 6, 3, {}, [f"the outcomes of PAY-D1 add up to 9, not to 8, {clear}"]),
                ("exclusive", 1, 0, 0, {"unclear_count": 2}, ["PAY-D1 has the count 1, but the higher unclear_count 2"]),
                ("parallel", 8, 8, 8, {}, []),
                ("parallel", 8, 8, 7, {}, [f"outcome Differ of PAY-D1 has the count 7, less than 8, {clear}"]),
                ("parallel", 8, 9, 8, {}, [over]),
                ("inclusive", 8, 8, 5, {}, []),
                ("inclusive", 8, 9, 5, {}, [over]),
                ("inclusive", 8, 4, 3, {}, [f"the outcomes of PAY-D1 add up to 7, less than 8, {clear}"])):
            self.edit("pay-d1", lambda d, kind=kind: d["entity"].update(gateway_kind=kind))
            with self.subTest(kind=kind, count=count, agree=agree, differ=differ, **more):
                self.assertEqual(self.decide(count, ("Agree", agree), ("Differ", differ), **more), found)

    def test_each_outcome_of_a_decision_is_counted_once(self):
        self.assertEqual(self.decide(1, ("Agree", 1), ("Maybe", 0)), [
            "counts outcome Maybe of PAY-D1, which it does not have", "has no count for outcome Differ of PAY-D1"])
        self.assertEqual(self.decide(1, ("Agree", 1), ("Agree", 0), ("Differ", 0)), ["counts outcome Agree of PAY-D1 more than once"])

    def test_counts_name_elements_of_the_process(self):
        one = {"activity_id": "PAY-A1", "count": 0}
        self.assertEqual(self.count(activity_counts=[one]), [])
        self.assertEqual(self.count(activity_counts=[one, one, {"activity_id": "PAY-D1", "count": 1}]), [
            "counts activity PAY-A1 more than once", "counts activity PAY-D1, which is no activity of the process"])
        # An activity of the set, but of no process
        self.edit("pay", lambda d: d.update(relationships=[r for r in d["relationships"] if r["target"] != self.address("pay-a1")]))
        self.edit("run-01", lambda d: d["entity"].update(activity_counts=[one]))
        self.expect("counts activity PAY-A1, which is no activity of the process")

    def test_counts_of_what_is_no_split(self):
        decision = {"decision_id": "PAY-A1", "count": 0, "outcome_counts": []}
        self.assertEqual(self.count(decision_counts=[decision]), ["counts decision PAY-A1, which is no split of the process"])
        self.assertEqual(self.count(decision_counts=[decision, decision])[0], "counts decision PAY-A1 more than once")

    def test_misspelled_name_in_a_count(self):
        self.decide(1, ("Agree", 1), ("Differ", 0), unclear=1)
        self.expect(r"decision_counts.0: Additional properties are not allowed \('unclear' was unexpected\)")

    def test_run_of_an_older_version(self):
        removed = {"activity_id": "PAY-A0", "count": 3}
        for run, record, is_right in (("1", "1", True), ("v1.9", "v1.10", True), ("2026-01-31", "2026-02-01", True), ("1", "1.1", True),
                                      ("9" * 5000, "1" + "0" * 5000, True), ("01", "2", True), ("2", "1", False), ("1.10", "1.9", False),
                                      ("1.0", "1", False), ("spring", "summer", False), ("1.", "2", False), ("1", None, False)):
            self.edit("pay", lambda d, record=record: d["entity"].update(definition_version=record))
            self.edit("auto-1", lambda d, record=record: d["entity"].update(source_definition_version=record))
            with self.subTest(run=run, record=record):
                text = f"followed version {run}, which is not the version in the set and no older one; the set holds {record or 'nothing'}"
                found = self.count(definition_version=run, activity_counts=[])
                self.assertEqual(text in found, not is_right)
                unknown = "counts activity PAY-A0, which is no activity of the process"
                # Nobody can tell whether an older version had this activity
                self.assertEqual(unknown in self.count(activity_counts=[removed]), not is_right or run == record)

    def test_counts_of_an_older_version_still_fit_together(self):
        self.edit("pay", lambda d: d["entity"].update(definition_version="2"))
        self.edit("auto-1", lambda d: d["entity"].update(source_definition_version="2"))
        self.count(definition_version="1")
        self.assertEqual(self.decide(2, ("Yes", 1), ("No", 0)), [])
        self.assertEqual(self.decide(2, ("Yes", 3), ("Yes", 0)), ["counts outcome Yes of PAY-D1 more than once"])
        self.assertEqual(self.decide(2, ("Yes", 3)), ["outcome Yes of PAY-D1 has the count 3, more than 2, the times that its outcome is clear"])

    def test_counts_are_written_alike_by_both_checkers(self):
        for number, text in ((2**60, "1152921504606847000"), (1e30, "1" + "0" * 30), (1e308, "1" + "0" * 308), (1e-7, "0.0000001"), (0.00001, "0.00001"), (2.5, "2.5")):
            with self.subTest(number):
                self.assertIn(f"the outcomes of PAY-D1 add up to {text}, not to 0, the times that its outcome is clear",
                              self.decide(0, ("Agree", number), ("Differ", 0)))

    def test_counts_are_added_alike_by_both_checkers(self):
        # Above 2^53, neither adds every whole number exactly. No log has so many events
        self.edit("pay-d1", lambda d: d["entity"]["outcomes"].append({"label": "Later", "target_id": "PAY-A2"}))
        for count, numbers, total in ((0.6, (0.1, 0.2, 0.3), "0.6000000000000001"), (2**53 + 2, (2**53, 1, 1), "9007199254740992"),
                                      (1, (1e308, 1e308, 0), "inf")):
            with self.subTest(count):
                found = self.decide(count, *zip(("Agree", "Differ", "Later"), numbers, strict=True))
                self.assertTrue([line for line in found if line.startswith(f"the outcomes of PAY-D1 add up to {total}, not to ")], found)

    def test_decision_without_outcomes_yet(self):
        self.edit("pay-d1", lambda d: d["entity"].update(outcomes=[]))
        self.assertEqual(self.decide(0), [])
        self.assertEqual(self.decide(-0.0), [])
        self.assertEqual(self.decide(5), ["the outcomes of PAY-D1 add up to 0, not to 5, the times that its outcome is clear"])

    def test_run_of_two_processes(self):
        """PAY and PAY2 share the activity PAY-A1 and the split PAY-D1. Only PAY has PAY-A2, and only PAY2 has PAY-A3."""
        other = rust.front(self.docs / "pay.md")
        elements = {name: {"type": "has-element", "target": self.address(name)} for name in ("pay-a1", "pay-d1", "pay-a3")}
        other.update(id="5d0c2a52-6f0e-4b7e-9d58-0c1f3e0a1b2c", relationships=list(elements.values()))
        other["entity"].update(entity_id="PAY2", flow_style="mixed")
        (self.docs / "other.md").write_text(f"---\n{yaml.safe_dump(other)}---\nOther.\n")
        self.edit("pay", lambda d: d["relationships"].remove(elements["pay-a3"]))
        both, shared = [self.address("pay"), self.address("other")], [self.address("pay-a1")]

        def unknown(*names):
            return [f"counts activity {name}, which is no activity of the process" for name in names]

        now = [{"outcome_label": label, "count": 1} for label in ("Agree", "Differ")]
        once = [{"outcome_label": label, "count": 1} for label in ("Yes", "No")]
        other_outcomes = [f"counts outcome {label} of PAY-D1, which it does not have" for label in ("No", "Yes")] + [
            f"has no count for outcome {label} of PAY-D1" for label in ("Agree", "Differ")]
        for pay, pay2, run, of, counted, outcomes, found in (
                ("2", "1", "2", both, ("PAY-A2", "PAY-A3"), now, []),  # it names both, so it counts both
                ("2", "1", "2", both, ("PAY-A0",), now, unknown("PAY-A0")),
                ("2", "1", "2", shared, ("PAY-A2",), now, []),
                ("2", "1", "2", shared, ("PAY-A3",), now, unknown("PAY-A3")),  # the version says that it was PAY
                ("2", "2", "2", shared, ("PAY-A2", "PAY-A3"), now, []),
                ("2", "2", "2", shared, (), once, other_outcomes),
                ("2", "1", "1", shared, ("PAY-A0", "PAY-A2"), once, []),  # an older PAY can have had these
                ("2", "draft", "1", shared, ("PAY-A0",), once, []),
                ("2", "0.9", "1", both, ("PAY-A0",), once, []),
                ("2", "2", "1", both, ("PAY-A0",), once, [])):
            for name, version in (("pay", pay), ("other", pay2)):
                self.edit(name, lambda d, version=version: d["entity"].update(definition_version=version))
            self.edit("run-01", lambda d, of=of: d.update(relationships=[{"type": "run-of", "target": to} for to in of]))
            decision = {"decision_id": "PAY-D1", "count": 2, "outcome_counts": outcomes}
            with self.subTest(pay=pay, pay2=pay2, run=run, direct=of is both, counted=counted, outcomes=outcomes):
                self.assertEqual(self.count(definition_version=run, decision_counts=[decision], activity_counts=[
                    {"activity_id": name, "count": 1} for name in counted]), found)

    def test_run_of_an_activity_or_of_nothing(self):
        self.edit("run-01", lambda d: d["relationships"][0].update(target=self.address("pay-a1")))
        self.assertEqual(self.count(definition_version="1"), [])
        self.edit("run-01", lambda d: d.update(relationships=[]))
        self.assertEqual(self.count(), ["has counts or a version, but no run-of link that leads to a process"])

    def test_log_name_belongs_to_one_activity(self):
        def name(record, **fields):
            self.edit(record, lambda d: (d["entity"].pop("log_names", None), d["entity"].update(fields)))

        def shared(text):
            return [f"{self.docs / 'pay.md'}: log name {text} belongs to more than one activity: PAY-A1, PAY-A2"]

        name("pay-a1", name="Match", log_names=["Match it", "Compare"])
        name("pay-a2", name="Match", log_names=["Approve"])
        self.assertEqual(self.problems(), [])
        name("pay-a2", name="Approve", log_names=["Compare", "Match it"])
        self.assertEqual(self.problems(), shared("Compare") + shared("Match it"))
        name("pay-a2", name="Compare")  # its own name counts, because it has no list
        self.assertEqual(self.problems(), shared("Compare"))
        name("pay-a1", name="Compare")  # two steps with one name say nothing about a log
        self.assertEqual(self.problems(), [])

    def test_claim_without_evidence(self):
        self.edit("dis-1", lambda d: d["entity"]["claims"][0].update(evidence_id="EV-99"))
        self.expect("claim names evidence EV-99")

    def test_claim_that_names_a_role(self):
        self.edit("dis-1", lambda d: d["entity"]["claims"][0].update(evidence_id="ROLE-FM"))
        self.expect("claim names ROLE-FM, which is no evidence or run")

    def test_automation_from_an_older_version(self):
        self.edit("pay", lambda d: d["entity"].update(definition_version="2"))
        self.expect("was made from PAY version 1; the set holds 2")

    def test_approved_automation_without_assessment(self):
        self.edit("auto-1", lambda d: d["entity"].update(status="approved"))
        self.unlink("auto-1", "based-on-assessment")
        self.expect("is approved but has no based-on-assessment link")

    def test_repeated_entity_id(self):
        self.edit("pay-e2", lambda d: d["entity"].update(entity_id="PAY-E3"))
        self.expect("entity_id PAY-E3 is also in")

    def test_ontology_naming_what_does_not_exist(self):
        folder = self.tmp / "ontologies"
        shutil.copytree(ROOT / ".mif" / "ontologies", folder)
        path = folder / "business-process.ontology.yaml"
        data = yaml.safe_load(path.read_text())
        data["entity_types"][0]["traits"].append("no-such-trait")
        data["relationships"]["run-of"]["to"].append("no-such-type")
        path.write_text(yaml.safe_dump(data, sort_keys=False))
        self.left_out = ["no ontology of the chain of 'business-process' defines the trait 'no-such-trait'"]
        found = "\n".join(self.problems(folder))
        self.assertIn("trait no-such-trait is not defined", found)
        self.assertIn("to names no-such-type, which is not defined", found)

    def test_empty_folder_is_an_error_not_a_pass(self):
        shutil.rmtree(self.docs)
        self.docs.mkdir()
        with self.assertRaises(check.Unreadable):
            self.problems()


    def test_ontology_that_is_not_there(self):
        self.edit("pay-a1", lambda d: d["ontology"].update(id="no-such-ontology"))
        self.expect("ontology no-such-ontology is not loaded")

    def test_trait_that_needs_citations(self):
        folder = self.changed_ontology(lambda d: d["entity_types"][1]["traits"].append("cited"))
        self.assertTrue(any("trait cited needs citations" in p for p in self.problems(folder)))

    def changed_ontology(self, change):
        folder = self.tmp / "ontologies"
        shutil.copytree(ROOT / ".mif" / "ontologies", folder)
        path = folder / "business-process.ontology.yaml"
        data = yaml.safe_load(path.read_text())
        change(data)
        path.write_text(yaml.safe_dump(data, sort_keys=False))
        return folder

    def test_what_is_no_text_or_spelled_otherwise(self):
        """MIF passes over these, so the Rust command reports them itself."""
        for change, text in ((lambda d: d["ontology"].update(version=2), "names ontology version 2, but"),
                             (lambda d: d["ontology"].update(version=[1]), r"names ontology version \[1\], but"),
                             (lambda d: d.pop("type"), "type is None, but role is semantic"),
                             (lambda d: d.update(type=["x"]), r"type is \['x'\], but role"),
                             (lambda d: d.update({"@id": "urn:mif:x", "type": "episodic"}), "type is episodic, but role")):
            with self.subTest(text):
                before = (self.docs / "role-ac.md").read_text()
                self.edit("role-ac", change)
                self.expect(text)
                (self.docs / "role-ac.md").write_text(before)
        path = self.docs / "pay-a1.md"
        before = path.read_text()
        for name, other in (("supported-by-system", "SupportedBySystem"), ("followed-by", "FollowedBy"),
                            ("evidenced-by", "evidenced_by")):
            with self.subTest(other):
                self.assertIn(name, before)
                path.write_text(before.replace(name, other))
                self.expect(f"relationship {other}, which is not in lowercase with hyphens, is not declared")

    def test_ontology_with_a_broken_type(self):
        def change(data):
            kinds = {t["name"]: t for t in data["entity_types"]}
            kinds["process-definition"]["subtype_of"].append("no-such-parent")
            kinds["process-rule"]["schema"]["required"].remove("statements")
            kinds["process-measure"]["schema"]["properties"]["unit"]["type"] = "no-such-kind"

        self.stops = "failed ontology schema validation"
        found = "\n".join(self.problems(self.changed_ontology(change)))
        for text in ("parent type no-such-parent is not defined",
                     "type process-rule: must require statements, as constraint does",
                     "type process-measure: schema is not valid",
                     "meas-1.md: the schema of process-measure cannot be used, so not every value is checked: it is not valid"):
            self.assertIn(text, found)

    def test_nothing_is_called_undefined_while_an_extended_ontology_is_missing(self):
        def change(data):
            data["ontology"]["extends"].append("no-such-ontology")
            data["entity_types"][0]["subtype_of"] = ["no-such-parent"]

        self.assertEqual(self.problems(self.changed_ontology(change)), [
            "ontology business-process: extends no-such-ontology, which is not in the folder"])

    def test_process_without_a_start_or_an_end(self):
        self.edit("pay-e1", lambda d: d["entity"].update(event_position="intermediate"))
        for name in ("pay-e2", "pay-e3"):
            self.edit(name, lambda d: d["entity"].update(event_position="intermediate"))
        self.expect("has no start event")
        self.expect("has no end event")

    def test_flow_that_leaves_the_process(self):
        target = rust.front(self.docs / "pay-a3.md")["id"]
        self.edit("pay", lambda d: d.update(
            relationships=[r for r in d["relationships"] if r["target"] != f"urn:mif:{target}"]))
        self.expect("PAY-A3 is in the flow but is not an element")

    def test_activity_that_only_handles_an_exception(self):
        self.edit("pay-a3", lambda d: (d.update(id="aaaaaaaa-0000-4000-8000-000000000001"),
                                       d["entity"].update(entity_id="PAY-A9")))
        shutil.move(self.docs / "pay-a3.md", self.docs / "pay-a9.md")
        shutil.copy(EXAMPLE / "pay-a3.md", self.docs)
        handler = "urn:mif:aaaaaaaa-0000-4000-8000-000000000001"
        self.edit("pay", lambda d: d["relationships"].append({"type": "has-element", "target": handler}))
        self.expect("PAY-A9 cannot be reached")
        self.edit("pay-x1", lambda d: d["relationships"].append({"type": "handled-by-activity", "target": handler}))
        self.assertEqual(self.problems(), [])

    def test_only_an_event_can_start_a_process(self):
        self.edit("pay-e1", lambda d: d["entity"].update(entity_type="process-activity"))
        self.expect("has no start event")

    def test_end_event_that_leads_on(self):
        target = rust.front(self.docs / "pay-a3.md")["id"]
        self.edit("pay-e2", lambda d: d["relationships"].append({"type": "followed-by", "target": f"urn:mif:{target}"}))
        self.expect("PAY-E2 is an end event but leads on")

    def test_records_of_the_wrong_shape_are_reported_and_the_check_goes_on(self):
        self.edit("pay-d1", lambda d: d["entity"].update(outcomes=["Yes", 5]))
        self.edit("dis-1", lambda d: d["entity"].update(claims="none"))
        self.edit("rule-1", lambda d: d["entity"].update(applies_to_ids=[["PAY-A1"]]))
        self.edit("run-01", lambda d: d["entity"].update(decision_counts=[{"decision_id": ["PAY-D1"]}]))
        self.edit("auto-1", lambda d: d["entity"].update(source_definition_id=7))
        self.edit("pay-a1", lambda d: d["relationships"].extend([{"target": "urn:mif:x"}, "pay-a2", {"type": "", "target": "q"}, {"type": "x"}]))
        self.edit("pay-e3", lambda d: d.update(entity="an event", ontology=["business-process"]))
        self.edit("role-fm", lambda d: d.update(relationships="none"))
        self.edit("role-ac", lambda d: d.update(relationships={}))
        self.edit("goal-1", lambda d: d.update(entity=False))
        for text in ("outcomes.0: 'Yes' is not of type 'object'", "claims: 'none' is not of type 'array'",
                     r'applies to \["PAY-A1"\], which is not in the set', r'counts decision \["PAY-D1"\], which is no split',
                     "was made from nothing version", "pay-a1.md: has a relationship without a type and a target",
                     "pay-e3.md: entity is not a set of fields", "pay-e3.md: ontology is not a set of fields",
                     "role-fm.md: has a relationship without a type and a target", "goal-1.md: entity is not a set of fields",
                     "role-ac.md: has a relationship without a type and a target"):
            self.expect(text)

    def test_kinds_of_names_and_keys_that_are_no_text(self):
        self.edit("role-ac", lambda d: d["entity"].update(entity_type=["role"]))
        self.edit("pay-a1", lambda d: d["entity"].update({5: "x", "zz": "y"}))
        self.expect(r'entity type \["role"\] is not defined')
        self.expect("attribute 5 is not defined for process-activity")

    def test_link_to_a_record_that_is_not_there(self):
        self.edit("pay-a1", lambda d: d["relationships"].append({"type": "followed-by", "target": "urn:mif:ghost"}))
        self.expect("pay-a1.md: followed-by: target urn:mif:ghost is not in the set")

    def test_empty_flow_style_means_ordered(self):
        self.edit("pay", lambda d: d["entity"].update(flow_style=None))
        self.edit("pay-e1", lambda d: d["entity"].update(event_position="intermediate"))
        self.expect("has no start event")

    def test_folder_that_cannot_be_listed_stops_the_check(self):
        hidden = self.docs / "hidden"
        hidden.mkdir()
        hidden.chmod(0)
        self.addCleanup(hidden.chmod, 0o700)
        with self.assertRaisesRegex(check.Unreadable, "hidden"):
            check.run(ROOT / ".mif" / "ontologies", self.docs)

    def test_link_with_an_ending_that_looks_like_a_record_stops_the_check(self):
        (self.docs / "l.md").symlink_to(self.tmp, target_is_directory=True)
        with self.assertRaisesRegex(check.Unreadable, "l.md"):
            check.run(ROOT / ".mif" / "ontologies", self.docs)

    def test_yes_and_no_are_text(self):
        text = (self.docs / "pay-d1.md").read_text()
        label = rust.front(self.docs / "pay-d1.md")["entity"]["outcomes"][0]["label"]
        for name in ("pay-d1", "run-01"):
            path = self.docs / f"{name}.md"
            path.write_text(re.sub(rf"(label: )'?{re.escape(label)}'?\n", r"\1Yes\n", path.read_text()))
        self.assertNotEqual(text, (self.docs / "pay-d1.md").read_text())
        self.assertIn("label: Yes\n", (self.docs / "run-01.md").read_text())
        self.assertEqual(self.problems(), [])

    def test_value_that_does_not_fit_its_format(self):
        def change(data):
            kinds = {t["name"]: t for t in data["entity_types"]}
            kinds["process-activity"]["schema"]["properties"]["name"]["format"] = "date"

        self.assertTrue(any("is not a 'date'" in p for p in self.problems(self.changed_ontology(change))))

    def test_mark_at_the_start_and_no_line_break_at_the_end(self):
        path = self.docs / "pay-a2.md"
        front = path.read_text().split("\n---\n")[0]
        path.write_text(f"\ufeff{front}\n---")
        self.assertEqual(self.problems(), [])

    def test_split_with_one_outcome(self):
        self.edit("pay-d1", lambda d: d["entity"]["outcomes"].pop())
        self.expect("is a split with fewer than two outcomes")

    def test_branches_that_run_at_once_lead_to_different_steps(self):
        def both_to_one(data):
            for outcome in data["entity"]["outcomes"]:
                outcome["target_id"] = "PAY-A2"
            links = [link for link in data["relationships"] if link["type"] != "followed-by"]
            data["relationships"] = links + [{"type": "followed-by", "target": "/pay-a2.md"}]

        self.edit("pay-d1", both_to_one)
        self.assertFalse([p for p in self.problems() if "more than one outcome" in p])
        self.edit("pay-d1", lambda d: d["entity"].update(gateway_kind="parallel"))
        self.expect("pay-d1.md: more than one outcome leads to PAY-A2, so it can run more than once")

    def test_target_can_be_a_path_or_an_address_in_capitals(self):
        (self.docs / "steps").mkdir()
        shutil.move(self.docs / "pay-a1.md", self.docs / "steps" / "pay-a1.md")
        own = {name: f"urn:mif:{rust.front(EXAMPLE / name)['id']}" for name in ("pay-a1.md", "pay-d1.md", "ev-01.md")}

        def write(data, **targets):
            for link in data["relationships"]:
                for name, target in targets.items():
                    if link["target"] == own[f"{name.replace('_', '-')}.md"]:
                        link["target"] = target

        self.edit("pay", lambda d: write(d, pay_a1="//steps/pay-a1.md", pay_d1="./steps/../pay-d1.md"))
        self.edit("steps/pay-a1", lambda d: write(d, pay_d1="../pay-d1.md", ev_01=own["ev-01.md"].upper()))
        self.assertEqual(self.problems(), [])
        (self.docs / ".mif").mkdir()
        self.assertEqual(self.problems(), [])
        (self.docs / "steps" / ".mif").mkdir()
        self.edit("steps/pay-a1", lambda d: d["relationships"].append({"type": "uses", "target": "/pay-d1.md"}))
        self.expect("pay-a1.md: uses: target /pay-d1.md is not in the set")
        self.edit("pay", lambda d: write(d, ev_01="/steps"))
        self.expect("pay.md: evidenced-by: target /steps is not in the set")

    def test_files_that_share_an_id_are_each_checked(self):
        for name in ("aa", "zz"):
            with self.subTest(name):
                shutil.copy(self.docs / "pay-a1.md", self.docs / f"{name}.md")
                self.unlink(name, "activity-performed-by")
                self.expect(f"{name}.md: has no activity-performed-by link")
                (self.docs / f"{name}.md").unlink()
        shutil.copy(self.docs / "pay-a1.md", self.docs / "aa.md")
        self.unlink("pay-a1", "followed-by")
        self.expect("PAY-A1 leads nowhere")

    def test_file_whose_name_is_only_the_ending(self):
        (self.docs / ".md").write_text("---\nid: a\n---\n")
        self.expect(r"/\.md: has no entity_id")

    def test_unusual_front_matter(self):
        """The Rust command reads the records for both checkers, as every MIF tool does."""
        read = ("---\r\r\nid: a\r\n---\r\n", "---\nid: a\nx: !foo y\n---\n", "---\nid: a\nx:\tb\tc\n---\n")
        no_record = ("----------\nNote: a rule.\n", "---\n\n---\n", "---\nx: a\n---\n", "Text\n---\n")
        refused = ("---\n---\n", "--- # c\nid: a\n---\n", "---\nA note.\n---\n", "---\n[]\n---\n", "---\n0\n---\n",
                   "---\rid: a\r---\r", "---\nid: a\nid: b\n---\n", "---\nid: a\n1: a\n'1': b\n---\n", "---\nid: !foo a\n---\n", "---\nid: a\nextensions: &x {b: c}\nd: [{<<: *x}]\n---\n")
        for texts, count in ((read, 25), (no_record, 24), (refused, None)):
            for text in texts:
                with self.subTest(text):
                    (self.docs / "extra.md").write_bytes(text.encode())
                    if count:
                        self.assertEqual(len(check.read_records(self.docs)), count)
                    else:
                        with self.assertRaisesRegex(check.Unreadable, "extra.md"):
                            check.read_records(self.docs)

    def test_link_from_a_file_that_is_itself_a_link(self):
        """A path starts at the folder where the record stands, not where its text is kept."""
        kept = self.tmp / "kept"
        kept.mkdir()
        shutil.move(self.docs / "pay-a1.md", kept / "pay-a1.md")
        (self.docs / "pay-a1.md").symlink_to(kept / "pay-a1.md")
        self.edit("pay-a1", lambda d: d["relationships"].append({"type": "uses", "target": "pay-d1.md"}))
        self.assertTrue((self.docs / "pay-a1.md").is_symlink())
        self.assertEqual(self.problems(), [])
        (self.docs / "linked").symlink_to(self.docs)
        for target in ("PAY-D1.md", "linked/pay-d1.md"):
            self.edit("pay-a1", lambda d, target=target: d["relationships"].append({"type": "uses", "target": target}))
            self.expect(f"uses: target {target} is not in the set")

    def test_step_that_is_named_by_its_address(self):
        """An id with capitals keeps them in every name."""
        step = "7B0C2A52-6F0E-4B7E-9D58-0C1F3E0A1B2C"
        old = f"urn:mif:{rust.front(self.docs / 'pay-a2.md')['id']}"
        self.edit("pay-a2", lambda d: (d.update(id=step), d["entity"].pop("entity_id")))
        for path in self.docs.glob("*.md"):
            path.write_text(path.read_text().replace(old, f"urn:mif:{step}"))
        self.edit("pay-d1", lambda d: d["entity"]["outcomes"][0].update(target_id=f"urn:mif:{step.lower()}"))
        found = self.problems()
        self.assertFalse([p for p in found if "outcome" in p], found)
        self.edit("pay-d1", lambda d: d["entity"]["outcomes"].pop(0))
        self.expect(f"followed-by link to urn:mif:{step} has no outcome")
        self.edit("pay-d1", lambda d: d["entity"]["outcomes"][0].update(target_id="URN:mif:Gone"))
        self.expect("outcome target URN:mif:Gone has no followed-by link")

    def test_outcomes_without_a_target(self):
        self.edit("pay-d1", lambda d: d["entity"].update(gateway_kind="parallel", outcomes=[{"label": "a"}, {"label": "b"}]))
        self.expect("outcome target nothing has no followed-by link")
        self.assertFalse([p for p in self.problems() if "more than one outcome" in p])

    def test_labels_and_names_are_compared_as_they_are_written(self):
        self.edit("pay-d1", lambda d: d["entity"]["outcomes"][0].update(label=1))
        self.edit("run-01", lambda d: d["entity"]["decision_counts"][0]["outcome_counts"][0].update(outcome_label=1.0))
        self.expect("counts outcome 1.0 of PAY-D1, which it does not have")
        self.edit("auto-1", lambda d: (d["entity"].pop("source_definition_id"),
                                       d["entity"]["test_cases"][0].update(expected_path=[[0.00001, 1e-7, {"a": None}]])))
        self.edit("role-ac", lambda d: d["entity"].update(entity_id="nothing", definition_version="1"))
        self.expect("was made from nothing version 1; the set holds nothing")
        self.expect(r'passes through \[0.00001,1e-7,{"a":null}\], which')

    def test_subprocess_that_is_not_described(self):
        self.edit("pay-a1", lambda d: d["entity"].update(activity_type="subprocess"))
        self.expect("is a subprocess with no decomposed-as link")

    def test_activity_that_nobody_performs(self):
        self.unlink("pay-a1", "activity-performed-by")
        self.expect("has no activity-performed-by link")

    def test_settled_disagreement_that_nobody_decided(self):
        self.edit("dis-1", lambda d: d["entity"].update(resolution_state="resolved"))
        self.expect("is settled but has no decided-by link")

    def test_rule_for_an_element_that_is_not_there(self):
        self.edit("rule-1", lambda d: d["entity"].update(applies_to_ids=["PAY-A9"]))
        self.expect("applies to PAY-A9, which is not in the set")

    def test_test_case_with_a_step_that_is_not_there(self):
        self.edit("auto-1", lambda d: d["entity"]["test_cases"][0].update(expected_path=["PAY-A1", "PAY-A9"]))
        self.expect("a test case passes through PAY-A9, which is not in the set")
        self.edit("auto-1", lambda d: d["entity"].update(test_cases=["none", {"expected_path": "PAY-A1"}]))
        self.expect("test_cases.0: 'none' is not of type 'object'")

    def test_running_automation_without_tests(self):
        self.edit("auto-1", lambda d: (d["entity"].update(status="running"), d["entity"].pop("test_cases")))
        self.expect("is running but has no test cases")
        self.edit("auto-1", lambda d: d["entity"].update(test_cases="none yet"))
        self.expect("is running but has no test cases")

    def test_repeated_or_missing_identifier(self):
        shutil.copy(self.docs / "pay-e2.md", self.docs / "copy.md")
        self.edit("pay-e1", lambda d: d["entity"].pop("entity_id"))
        self.expect("copy.md: id .* is also in|pay-e2.md: id .* is also in .*copy.md")
        self.expect("pay-e1.md: has no entity_id")
        self.edit("role-ac", lambda d: d.update(id=""))
        self.expect("role-ac.md: has no id")

    def test_command_says_what_it_found(self):
        def command(*folders):
            out, err = io.StringIO(), io.StringIO()
            with (mock.patch.object(sys, "argv", ["check", "--ontologies", str(ROOT / ".mif" / "ontologies"), *folders]),
                  contextlib.redirect_stdout(out), contextlib.redirect_stderr(err)):
                return check.main(), out.getvalue(), err.getvalue()

        self.assertEqual(command(str(self.docs)), (0, "24 documents checked, 0 problems\n", ""))
        self.unlink("pay", "process-owned-by")
        status, out, _ = command(str(self.docs))
        self.assertEqual(status, 1)
        self.assertTrue(out.endswith("pay.md: has no process-owned-by link\n24 documents checked, 1 problems\n"), out)
        (self.docs / "note.md").write_text("Not a MIF document\n")
        self.assertEqual(command(str(self.docs))[0], 1)
        status, _, err = command(str(self.tmp / "no-such-folder"))
        self.assertEqual(status, 2)
        self.assertRegex(err, "cannot read .*no-such-folder")
        with contextlib.chdir(self.tmp):
            shutil.copytree(self.docs, "-x")
            self.assertEqual(command("--", "-x")[0], 1)
        for stream, folder in (("stdout", self.docs), ("stderr", self.tmp / "no-such-folder")):
            with (self.subTest(stream), open("/dev/null") as unwritable, mock.patch.object(check.os, "dup2") as reset,
                  mock.patch.object(sys, "argv", ["check", "--ontologies", str(ROOT / ".mif" / "ontologies"), str(folder)]),
                  mock.patch.object(sys, stream, unwritable)):
                self.assertEqual(check.main(), 5)
                reset.assert_called_once()
        (self.tmp / "empty").mkdir()
        self.assertIn("no MIF documents in", command(str(self.tmp / "empty"))[2])
        for content, message in ((b"---\nid: \xe9\n---\n", "UTF-8"), (b"---\nid: [\n---\n", "while parsing"),
                                 (b"---\nid: a\n", "no YAML frontmatter block"), (b"---\nid: 5\n---\n", "is not text")):
            (self.docs / "note.md").write_bytes(content)
            status, _, err = command(str(self.docs))
            self.assertEqual(status, 2)
            self.assertIn("note.md", err)
            self.assertIn(message, err)

    def test_output_that_is_closed_or_not_in_utf_8(self):
        arguments = [sys.executable, str(ROOT / "scripts" / "check_process_records.py"), str(self.docs)]
        self.edit("pay-d1", lambda d: d["entity"]["outcomes"][0].update(target_id="Pr\u00fcfung"))
        done = subprocess.run(arguments, cwd=ROOT, capture_output=True, env={**os.environ, "PYTHONIOENCODING": "ascii"}, check=False)
        self.assertEqual(done.returncode, 1, done.stderr)
        self.assertIn("outcome target Pr\u00fcfung has", done.stdout.decode("utf-8"))
        self.assertTrue(check.say("not wanted", None))

    def test_command_that_cannot_be_built(self):
        check.command.cache_clear()
        self.addCleanup(check.command.cache_clear)
        with mock.patch.dict("os.environ", PATH=str(self.tmp)), self.assertRaisesRegex(check.Unreadable, "could not be built"):
            check.read_records(self.docs)


class PlainValues(unittest.TestCase):
    def test_an_ontology_is_read_without_guesses(self):
        with tempfile.TemporaryDirectory() as folder:
            path = Path(folder) / "values.yaml"
            words = ("yes", "off", "010", "12:30", "2026-02-30", "1_000")
            values = {**{word: word for word in words}, "5": 5, "-5": -5, "0.5": 0.5, "+5": 5, "0x1F": 31, "-0o7": -7, "0b11": 3,
                      ".5": 0.5, "5.": 5.0, "1e3": 1000.0, "+1.5E-1": 0.15, ".inf": None, "-.INF": None, ".NaN": None, "0X1": "0X1", "1e": "1e", "~": None, "Null": None, "": None, "true": True, "False": False}
            for word, value in values.items():
                with self.subTest(word):
                    path.write_text(f"v: {word}")
                    found = check.load(path)["v"]
                    self.assertEqual((type(found), found), (type(value), value))
            path.write_text("5: &x {1: a}\nb: *x")
            self.assertEqual(check.load(path), {"5": {"1": "a"}, "b": {"1": "a"}})
            front = Path(folder) / "record.md"
            front.write_text("---\nid: a\nv:\n" + "".join(f"- {word}\n" for word in values) + "---\n")
            read = check.read_records(front.parent)[0]["data"]["v"]
            self.assertEqual([(type(v), v) for v in read], [(type(v), v) for v in values.values()])
            for text in ("a: 1\na: 2", "a: &x {b: c}\nd: {<<: *x}", "a: " + "[" * 2000 + "]" * 2000, "[a]: b", "a: !!timestamp x", "a: &x !!pairs [b: *x]", "a: !foo x", "a: !!bool maybe", "a: !!int ''"):
                with self.subTest(text), self.assertRaisesRegex(check.Unreadable, "values.yaml"):
                    path.write_text(text)
                    check.load(path)

    def test_values_are_written_as_the_command_writes_them(self):
        values = {"1e-7": "1e-7", "0.00001": "0.00001", "1e16": "1e+16", "0.5": "0.5", "true": "true", "null": "nothing"}
        for word, text in values.items():
            self.assertEqual(check.shown(json.loads(word)), text)


class HarborRecords(unittest.TestCase):
    """Small invented ontologies, for rules that the example does not reach."""

    def setUp(self):
        self.tmp = Path(tempfile.mkdtemp())
        self.addCleanup(shutil.rmtree, self.tmp)
        self.records = self.tmp / "records"
        self.records.mkdir()
        (self.tmp / "ontologies").mkdir()
        types = [{"name": n, "base": "semantic", "schema": {"required": ["name"]}} for n in ("ferry", "berth", "light")]
        self.ontology("coast", namespaces={"semantic": {"children": {"harbors": {}}}}, entity_types=types)

    def ontology(self, oid, extends=(), **parts):
        data = {"ontology": {"id": oid, "version": "1.0.0", "extends": list(extends)}, **parts}
        (self.tmp / "ontologies" / f"{oid}.ontology.yaml").write_text(yaml.safe_dump(data, sort_keys=False))

    def record(self, name, kind, *links, version="1.0.0", oid="harbor", namespace="_semantic/harbors", **more):
        front = {"id": name, "type": "semantic", "namespace": namespace, "ontology": {"id": oid, "version": version},
                 "entity": {"name": name, "entity_type": kind, "entity_id": name},
                 "relationships": [{"type": t, "target": f"urn:mif:{to}"} for t, to in links], **more}
        (self.records / f"{name}.md").write_text(f"---\n{yaml.safe_dump(front, sort_keys=False)}\n---\n\n{name}\n")

    def problems(self):
        return [p.removeprefix(f"{self.records}/") for p in check.run(self.tmp / "ontologies", self.records)[0]]

    def expect_unusable(self, name, reason, others=()):
        self.assertEqual(self.problems(), [
            *others, f"bell.md: the schema of {name} cannot be used, so not every value is checked: it {reason}"])

    def test_files_of_the_wrong_shape_stop_the_check(self):
        self.record("quay", "berth")
        about = "ontology: {id: harbor, version: 1.0.0}\n"
        for text, message in (("", "is not of type 'object'"), ("ontology: {id: harbor}", "'version' is a required property"),
                              ("ontology: {id: harbor, version: 1.0.0, extends: coast}", "ontology.extends: 'coast' is not"),
                              (about + "relationships: [a]", "relationships: .* is not of type"),
                              (about + "relationships: {moors-at: {from: ferry}}", "relationships.moors-at.from: 'ferry'"),
                              (about + "relationships: {moors-at: {symmetric: 'no'}}", "symmetric: 'no' is not"),
                              (about + "namespaces: &x {a: {children: *x}}", "a part of it holds itself"),
                              (about + "entity_types: [{name: a, base: b, schema: {properties: &x {a: {properties: *x}}}}]", "holds itself"),
                              (about + "a0: &a0 [1]\n" + "".join(f"a{n}: &a{n} [*a{n - 1}, *a{n - 1}]\n" for n in range(1, 31)), "too large"),
                              (about + "entity_types: {a: b}", "entity_types: .* is not of type"),
                              (about + "entity_types: [{base: semantic}]", "entity_types.0: 'name' is a required"),
                              (about + "entity_types: [{name: a}]", "entity_types.0: 'base' is a required"),
                              (about + "entity_types: [{name: a, base: b, schema: [1]}]", "entity_types.0.schema: "),
                              (about + "traits: {a: {requires: b}}", "traits.a.requires: 'b' is not"),
                              (about + "namespaces: {a: {children: [b]}}", r"namespaces.a.children: \['b'\] is not"),
                              ("ontology: {id: coast, version: 1.0.0}", "another file in the folder also holds the ontology coast")):
            (self.tmp / "ontologies" / "harbor.ontology.yaml").write_text(text)
            with self.subTest(text), self.assertRaisesRegex(check.Unreadable, message):
                self.problems()
        self.ontology("harbor", ["coast"], relationships={"moors-at": None})
        self.assertEqual(self.problems(), [])
        (self.records / ".mif").mkdir()
        for text in ("[{name: a}]", "relationship_types: moors-at", "relationship_types: [{namespace: tide}]",
                     "relationship_types: [{name: a, inverse: true}]", "relationship_types: [{name: a, namespace: 5}]"):
            (self.records / ".mif" / "config.yaml").write_text(text)
            with self.subTest(text), self.assertRaisesRegex(check.Unreadable, "config.yaml: .* is "):
                self.problems()

    def test_schema_that_refers_to_nothing(self):
        kind = {"name": "buoy", "base": "semantic", "schema": {"properties": {"name": {"$ref": "#/$defs/none"}}}}
        self.ontology("harbor", ["coast"], entity_types=[kind])
        self.record("bell", "buoy")
        self.expect_unusable("buoy", "has a reference that does not lead to a schema, or something is nested too deep")

    def test_schema_that_refers_to_itself(self):
        kind = {"name": "buoy", "base": "semantic", "schema": {"allOf": [{"$ref": "#"}]}}
        self.ontology("harbor", ["coast"], entity_types=[kind])
        self.record("bell", "buoy")
        self.expect_unusable("buoy", "has a reference that does not lead to a schema, or something is nested too deep")

    def test_core_links_need_no_declaration(self):
        self.ontology("harbor", ["coast"])
        self.record("quay", "berth")
        self.record("heron", "ferry", *((link, "quay") for link in sorted(check.CORE_LINKS)))
        self.assertEqual(self.problems(), [])
        self.record("heron", "ferry", ("belongs-to", "quay"))
        self.assertEqual(self.problems(), ["heron.md: relationship belongs-to is not declared"])

    def test_links_that_the_bundle_declares_need_no_declaration_in_the_ontology(self):
        self.ontology("harbor", ["coast"])
        self.record("quay", "berth", ("tide:passed-by", "heron"))
        self.record("heron", "ferry", ("tide:sails-past", "quay"))
        self.assertEqual(len(self.problems()), 2)
        (self.records / ".mif").mkdir()
        (self.records / ".mif" / "config.yaml").write_text(
            "relationship_types:\n- {name: SailsPast, namespace: tide, inverse: PassedBy}\n")
        self.assertEqual(self.problems(), [])
        (self.records / "inner" / ".mif").mkdir(parents=True)  # a bundle of its own, which declares nothing
        shutil.move(self.records / "heron.md", self.records / "inner" / "heron.md")
        self.assertEqual(self.problems(), ["inner/heron.md: relationship tide:sails-past is not declared"])

    def test_links_that_one_bundle_declares_are_not_declared_in_another(self):
        self.ontology("harbor", ["coast"])
        self.record("quay", "berth", ("tide:sails-past", "quay"))
        other = self.tmp / "other"
        shutil.copytree(self.records, other)
        (other / ".mif").mkdir()
        (other / ".mif" / "config.yaml").write_text("relationship_types: [{name: sails-past, namespace: tide}]\n")
        shutil.move(other, self.records / "other")
        found = check.run(self.tmp / "ontologies", self.records)[0]
        self.assertEqual([p for p in found if "not declared" in p],
                         [f"{self.records}/quay.md: relationship tide:sails-past is not declared"])

    def test_version_latest_is_always_right(self):
        self.ontology("harbor", ["coast"])
        self.record("quay", "berth", version="latest")
        self.assertEqual(self.problems(), [])
        self.record("quay", "berth", version="0.9.0")
        self.assertEqual(self.problems(), ["quay.md: names ontology version 0.9.0, but 1.0.0 is loaded"])

    def test_only_a_base_type_root_may_lose_its_underscore(self):
        self.ontology("harbor", ["coast"], namespaces={"_episodic": {"children": {"tides": {}}}})
        for namespace, count in (("_semantic/harbors", 0), ("semantic/harbors", 0), ("episodic/tides", 0),
                                 ("semantic/_harbors", 1), ("semantic/harbors/north", 1)):
            with self.subTest(namespace):
                self.record("quay", "berth", namespace=namespace)
                self.assertEqual(len(self.problems()), count)

    def moors(self, **fields):
        return {"relationships": {"moors-at": fields}}

    def test_relationship_combines_field_by_field(self):
        self.ontology("bay", ["coast"], **self.moors(**{"from": ["ferry"], "to": ["berth"]}))
        self.ontology("harbor", ["bay"], **self.moors(to=["light"]))
        self.record("quay", "berth")
        self.record("lamp", "light", ("moors-at", "lamp"))
        self.record("heron", "ferry", ("moors-at", "lamp"), ("moors-at", "quay"))
        self.assertEqual(self.problems(), ["heron.md: moors-at: to may not be berth; allowed: light",
                                           "lamp.md: moors-at: from may not be light; allowed: ferry"])

    def test_unrelated_parents_that_differ_are_a_conflict(self):
        self.ontology("east", ["coast"], **self.moors(to=["berth", "light"]))
        self.ontology("west", ["coast"], **self.moors(to=["light", "berth"]))
        self.ontology("harbor", ["east", "west"])
        self.record("quay", "berth")
        self.assertEqual(self.problems(), [])
        self.ontology("west", ["coast"], **self.moors(to=["light"]))
        self.assertEqual(self.problems(), [
            "ontology harbor: relationship moors-at: to differs between east and west; state it here"])
        self.ontology("harbor", ["east", "west"], **self.moors(to=["berth"]))
        self.assertEqual(self.problems(), [])

    def test_nearer_parent_wins_where_one_extends_the_other(self):
        self.ontology("east", ["coast"], **self.moors(to=["berth"]))
        self.ontology("west", ["east"], **self.moors(to=["light"]))
        self.ontology("harbor", ["east", "west"])
        self.record("quay", "berth")
        self.record("heron", "ferry", ("moors-at", "quay"))
        self.assertEqual(self.problems(), ["heron.md: moors-at: to may not be berth; allowed: light"])

    def test_symmetric_link_may_run_either_way(self):
        ends = {"from": ["ferry"], "to": ["berth"]}
        self.ontology("harbor", ["coast"], **self.moors(**ends, symmetric=True))
        self.record("heron", "ferry")
        self.record("quay", "berth", ("moors-at", "heron"))
        self.assertEqual(self.problems(), [])
        self.ontology("harbor", ["coast"], **self.moors(**ends))
        self.assertEqual(len(self.problems()), 2)

    def test_field_that_a_trait_requires(self):
        kind = {"name": "buoy", "base": "semantic", "traits": ["described"], "schema": {"required": ["name"]}}
        self.ontology("harbor", ["coast"], traits={"described": {"requires": ["summary"]}}, entity_types=[kind])
        self.record("bell", "buoy")
        self.assertEqual(self.problems(), ["bell.md: trait described needs summary"])
        self.record("bell", "buoy", summary="An invented buoy")
        self.assertEqual(self.problems(), [])

    def buoy(self, *traits):
        return [{"name": "buoy", "base": "semantic", "traits": list(traits), "schema": {"required": ["name"]}}]

    def test_empty_list_is_a_value_and_null_is_none(self):
        self.ontology("harbor", ["coast"], traits={"cited": {"requires": ["citations"]}}, entity_types=self.buoy("cited"))
        self.record("bell", "buoy", citations=[])
        self.assertEqual(self.problems(), [])
        self.record("bell", "buoy", citations=None)
        self.assertEqual(self.problems(), ["bell.md: trait cited needs citations"])

    def test_field_that_two_traits_require_is_reported_once(self):
        self.ontology("harbor", ["coast"], entity_types=self.buoy("cited", "sourced"), traits={
            "cited": {"requires": ["citations"]}, "sourced": {"requires": ["citations"]}})
        self.record("bell", "buoy")
        self.assertEqual(self.problems(), ["bell.md: trait cited needs citations"])

    def test_each_record_names_its_ontology_namespace_and_entity_type(self):
        self.ontology("harbor", ["coast"])
        self.record("quay", None, oid=None, namespace=None)
        self.assertEqual(self.problems(), [
            "quay.md: ontology nothing is not loaded", "quay.md: namespace nothing is not declared",
            "quay.md: entity type nothing is not defined"])

    def test_record_names_the_version_of_its_ontology(self):
        self.ontology("harbor", ["coast"])
        self.record("quay", "berth", ontology={"id": "harbor"})
        self.assertEqual(self.problems(), ["quay.md: names no version of its ontology"])

    def test_required_links_may_not_be_left_out(self):
        self.ontology("harbor", ["coast"], traits={"linked": {"requires": ["relationships"]}}, entity_types=self.buoy("linked"))
        for links, found in ((None, ["bell.md: trait linked needs relationships"]), ([], [])):
            self.record("bell", "buoy", relationships=links)
            self.assertEqual(self.problems(), found)

    def test_missing_attribute_with_a_quote_in_its_name(self):
        kind = {"name": "buoy", "base": "semantic", "schema": {"required": ["name", "owner's role", "depth"]}}
        self.ontology("harbor", ["coast"], entity_types=[kind])
        self.record("bell", "buoy")
        self.assertEqual(self.problems(), ["bell.md: entity: \"owner's role\" is a required property",
                                           "bell.md: entity: 'depth' is a required property"])

    def test_a_definition_never_differs_from_itself(self):
        self.assertTrue(check.same(odd := {"enum": [float("nan")]}, odd))
        self.assertFalse(check.same({"enum": [1]}, {"enum": [True]}))

    def test_true_is_not_the_number_one(self):
        self.ontology("harbor", ["coast"], entity_types=self.buoy("lit", "marked"), traits={
            "lit": {"fields": {"side": {"enum": [0, 1]}}}, "marked": {"fields": {"side": {"enum": [False, True]}}}})
        self.record("bell", "buoy")
        self.assertEqual(self.problems(), [
            "ontology harbor: type buoy: the traits lit and marked define side differently; define it in the type"])

    def test_broken_field_of_a_trait_does_not_hide_the_others(self):
        self.ontology("harbor", ["coast"], entity_types=self.buoy("lit", "counted"), traits={
            "lit": {"fields": {"side": {"type": "no-such-kind"}}}, "counted": {"fields": {"count": {"type": "integer"}}}})
        self.record("bell", "buoy", entity={"name": "bell", "entity_type": "buoy", "entity_id": "bell", "count": "many"})
        broken = "ontology harbor: trait lit: the schema of side is not valid: "
        self.assertEqual([p.split(broken)[0] for p in self.problems()], ["", "bell.md: count: 'many' is not of type 'integer'"])
        self.record("bell", "buoy", entity={"name": "bell", "entity_type": "buoy", "entity_id": "bell", "side": "left"})
        self.expect_unusable("side, from a trait of buoy,", "is not valid", self.problems()[:1])

    def test_field_of_a_trait_may_refer_to_a_part_of_itself(self):
        field = {"$defs": {"side": {"type": "string"}}, "type": "array", "items": {"$ref": "#/$defs/side"}}
        self.ontology("harbor", ["coast"], traits={"lit": {"fields": {"sides": field}}}, entity_types=self.buoy("lit"))
        for sides, found in ((["left"], []), (["left", 5], [("wrong-value", "entity.sides", "sides.1: 5 is not of type 'string'")])):
            self.record("bell", "buoy", entity={"name": "bell", "entity_type": "buoy", "entity_id": "bell", "sides": sides})
            onts, docs = check.Ontologies(self.tmp / "ontologies"), check.read_set(self.records)[1]
            self.assertEqual([problem[1:] for problem in check.against_ontologies(onts, docs)], found)

    def test_definition_that_cannot_be_used(self):
        reference, pattern = "has a reference that does not lead to a schema, or something is nested too deep", "has a pattern that Python does not know"
        definitions = (({"type": "string", "pattern": r"^\p{L}+$"}, "left", pattern),
                       ({"pattern": "[\ud83d\ude00-\ud83d\ude4f]"}, "left", pattern),
                       ({"$ref": "#/$defs/a/minimum", "$defs": {"a": {"minimum": 1}}}, "left", reference))
        self.assertEqual(check.value_errors({"multipleOf": 0.5}, float("inf")),
                         (None, "it has a limit or a pattern that is too large to use"))
        for field, value, reason in definitions:
            self.ontology("harbor", ["coast"], traits={"lit": {"fields": {"side": field}}}, entity_types=self.buoy("lit"))
            self.record("bell", "buoy")
            with self.subTest(field):
                self.assertEqual(self.problems(), [])
                self.record("bell", "buoy", entity={"name": "bell", "entity_type": "buoy", "entity_id": "bell", "side": value})
                self.expect_unusable("side, from a trait of buoy,", reason)

    def test_attribute_that_cannot_be_checked_does_not_hide_the_others(self):
        schema = {"required": ["name", "depth"], "properties": {"mark": {"pattern": r"^\p{L}+$"}, "count": {"type": "integer"}}}
        self.ontology("harbor", ["coast"], entity_types=[{"name": "buoy", "base": "semantic", "schema": schema}])
        self.record("bell", "buoy", entity={"name": "bell", "entity_type": "buoy", "entity_id": "bell", "mark": "k", "count": "many"})
        unusable, *others = self.problems()
        self.assertIn("cannot be used, so not every value is checked: it has a pattern that Python does not know", unusable)
        self.assertEqual(others, ["bell.md: entity: 'depth' is a required property", "bell.md: count: 'many' is not of type 'integer'"])

    def test_attribute_with_a_wrong_schema_does_not_hide_the_others(self):
        schema = {"required": ["name", "depth"], "properties": {"mark": {"type": "no-such-kind"}, "count": {"type": "integer"}}}
        self.ontology("harbor", ["coast"], entity_types=[{"name": "buoy", "base": "semantic", "schema": schema}])
        self.record("bell", "buoy", entity={"name": "bell", "entity_type": "buoy", "entity_id": "bell", "mark": "k", "count": "many"})
        invalid, unusable, *others = self.problems()
        self.assertIn("ontology harbor: type buoy: schema is not valid", invalid)
        self.assertIn("cannot be used, so not every value is checked: it is not valid", unusable)
        self.assertEqual(others, ["bell.md: entity: 'depth' is a required property", "bell.md: count: 'many' is not of type 'integer'"])

    def test_nothing_is_fetched(self):
        self.addCleanup(socket.setdefaulttimeout, socket.getdefaulttimeout())
        socket.setdefaulttimeout(0.2)  # so that a request fails the test, and does not wait without end
        with socket.create_server(("127.0.0.1", 0)) as server:
            schema = {"$ref": f"http://127.0.0.1:{server.getsockname()[1]}/schema.json"}
            self.ontology("harbor", ["coast"], traits={"lit": {"fields": {"side": schema}}}, entity_types=self.buoy("lit"))
            self.record("bell", "buoy", entity={"name": "bell", "entity_type": "buoy", "entity_id": "bell", "side": "left"})
            self.expect_unusable("side, from a trait of buoy,", "has a reference that does not lead to a schema, or something is nested too deep")
            self.assertRaises(TimeoutError, server.accept)

    def test_empty_text_is_a_value_too(self):
        self.ontology("harbor", ["coast"], traits={"told": {"requires": ["summary"]}}, entity_types=self.buoy("told"))
        self.record("bell", "buoy", summary="")
        self.assertEqual(self.problems(), [])

    def test_place_of_a_problem_with_the_whole_entity(self):
        kind = {"name": "buoy", "base": "semantic", "schema": {"anyOf": [{"required": ["depth"]}]}}
        self.ontology("harbor", ["coast"], entity_types=[kind])
        self.record("bell", "buoy")
        found = check.against_ontologies(check.Ontologies(self.tmp / "ontologies"), check.read_set(self.tmp / "records")[1])
        self.assertEqual([(code, place) for _, code, place, _ in found], [("wrong-value", "entity")])

    def test_traits_that_differ_are_a_conflict(self):
        traits = {"lit": {"fields": {"side": {"type": "string"}}}, "marked": {"fields": {"side": {"type": "integer"}}}}
        self.ontology("harbor", ["coast"], traits=traits, entity_types=self.buoy("marked", "lit"))
        self.record("bell", "buoy")
        self.assertEqual(self.problems(), [
            "ontology harbor: type buoy: the traits lit and marked define side differently; define it in the type"])

    def test_second_conflict_on_one_field(self):
        def moors(to):
            return {"moors-at": {"to": [to]}}

        for name, to in (("east", "berth"), ("west", "light"), ("south", "ferry")):
            self.ontology(name, ["coast"], relationships=moors(to))
        self.ontology("harbor", ["east", "west"])
        self.ontology("bay", ["harbor"], relationships=moors("berth"))
        text = "ontology {}: relationship moors-at: to differs between {}; state it here"
        first = text.format("harbor", "east and west")
        for parent, found in (("harbor", [first]), ("bay", [first, text.format("pier", "bay and south")])):
            self.ontology("pier", [parent, "south"])
            self.record("quay", "berth", oid="pier")
            with self.subTest(parent):
                self.assertEqual(self.problems(), found)

    def test_type_hints_of_unrelated_parents_that_differ_are_a_conflict(self):
        for name, hint in (("east", "semantic"), ("west", "episodic")):
            self.ontology(name, ["coast"], namespaces={"semantic": {"children": {"tides": {"type_hint": hint}}}})
        self.ontology("harbor", ["east", "west"])
        self.record("quay", "berth")
        self.assertEqual(self.problems(), [
            "ontology harbor: namespace _semantic/tides: type_hint differs between east and west; state it here"])

    def test_problem_of_an_extended_ontology_is_reported_there(self):
        self.ontology("bay", ["coast"], **self.moors(to=["pier"]))
        self.ontology("harbor", ["bay"])
        self.record("quay", "berth")
        self.assertEqual(self.problems(), ["ontology bay: relationship moors-at: to names pier, which is not defined"])

    def test_what_extends_itself_is_reported_once(self):
        traits = {"lit": {"extends": ["marked"], "fields": {"side": {"type": "string"}}},
                  "marked": {"extends": ["lit"], "fields": {"side": {"type": "integer"}}}}
        self.ontology("bay", ["coast"], traits=traits, entity_types=self.buoy("lit"))
        self.ontology("harbor", ["bay"])
        self.record("bell", "buoy")
        self.assertEqual(self.problems(), ["ontology bay: trait lit: extends itself", "ontology bay: trait marked: extends itself"])
        self.ontology("bay", ["harbor", "coast"])
        self.record("bell", "berth")
        self.assertEqual(self.problems(), ["ontology bay: extends itself", "ontology harbor: extends itself"])

    def test_trait_that_extends_an_unknown_one(self):
        self.ontology("harbor", ["coast"], traits={"lit": {"extends": ["seen"]}})
        self.record("quay", "berth")
        self.assertEqual(self.problems(), ["ontology harbor: trait lit: extends seen, which is not defined"])

    def test_source_of_a_link_is_judged_without_its_target(self):
        self.ontology("harbor", ["coast"], **self.moors(**{"from": ["ferry"]}))
        self.record("quay", "berth", ("moors-at", "gone"))
        self.assertEqual(self.problems(), ["quay.md: moors-at: from may not be berth; allowed: ferry",
                                           "quay.md: moors-at: target urn:mif:gone is not in the set"])


if __name__ == "__main__":
    unittest.main()
