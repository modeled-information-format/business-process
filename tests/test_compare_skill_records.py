"""Hold `business-process compare` to records as `skills/extract-process` writes them.

  python3 -m unittest tests.test_compare_skill_records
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
from drafts import element, fresh, quote, save, step

SKILL = ROOT / "skills" / "extract-process" / "scripts" / "process_draft.py"


def to(name, /, **fields):
    """A change of one element of a draft."""
    return lambda draft: element(draft, name).update(fields)


def outcome(place, **fields):
    return lambda draft: element(draft, "D1")["outcomes"][place].update(fields)


def other_way(draft):
    """Whoever has no licence leaves at once, and the others are refused first."""
    outcome(0, next="E2")(draft)
    outcome(1, next="A2")(draft)
    element(draft, "A2")["next"] = "S1"


def rule_more(draft):
    draft["elements"].append(step("R2", "rule", "Oars stay dry", [quote("11", "Nobody may row after dark.")],
                                  statement="The oars shall stay dry.", applies_to=["A5"],
                                  rule_kind="organizational", strength="soft"))


# Each change, and a part of what the result has to say about it
CHANGES = {
    "another rule": (to("R1", statement="The guest shall row by day."), "is in other words"),
    "no rule": (lambda draft: draft["elements"].remove(element(draft, "R1")), 'Is \\"No rowing after dark\\" part'),
    "one rule more": (rule_more, 'Is \\"Oars stay dry\\" part'),
    "rule about a step": (to("R1", applies_to=["A5"]), "what a rule is about"),
    "strength of a rule": (to("R1", strength="soft"), "`hardness` of a rule"),
    "kind of a rule": (to("R1", rule_kind="regulatory"), "`constraint_type` of a rule"),
    "handling": (to("X1", handling="The clerk asks the guest"), "`handling` of an exception"),
    "place of an exception": (to("X1", at="A5"), "`exception-of` of an exception"),
    "handled by": (to("X1", handled_by="A2"), "`handled-by-activity` of an exception"),
    "kind of an exception": (to("X1", exception_kind="rework"), "`exception_kind` of an exception"),
    "performer": (to("A1", performer="harbor master"), "Who does"),
    "nobody": (to("A1", performer=None), "only one side says who does it"),
    "by a person": (to("A4", done_by="person"), "`activity_type` of an activity"),
    "question": (to("D1", question="May the guest row?"), "`question` of a decision"),
    "condition": (outcome(0, condition="It is out of date"), "is in other words"),
    "one condition more": (outcome(1, condition="There is one"), "the two sides do not say in the same way when an outcome applies"),
    "label": (outcome(0, label="Refuse"), "has outcomes that may be the same"),
    "way": (other_way, "When does"),
    "name": (to("A5", name="Give the oars"), "Some may mean the same under other names"),
    "kind of event": (to("E2", type="wait", next="E3"), "`event_position` of an event"),
    "purpose": (lambda draft: draft["process"].update(purpose="Money comes in"), "`purpose` of the process"),
    "owner": (lambda draft: draft["process"].update(owner=None), "`process-owned-by` of the process"),
}


class SkillRecords(unittest.TestCase):
    maxDiff = None

    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.folder = Path(tmp.name)
        self.make(fresh(), "BOAT")

    def make(self, draft, key):
        """The records of one account, made by the script of the skill."""
        draft["process"]["key"] = key
        path = save(self.folder / key.lower(), draft)
        subprocess.run([sys.executable, SKILL, "records", path, self.folder / "records" / key,
                        "--made-by", "test 1", "--captured-on", "2026-12-29"], check=True, capture_output=True)

    def compare_with(self, draft):
        """The exit status and the result for the first account and this one."""
        shutil.rmtree(self.folder / "records" / "HUT", ignore_errors=True)
        self.make(draft, "HUT")
        done = subprocess.run([check.command(), "compare", self.folder / "records", "--process", "BOAT"],
                              capture_output=True, text=True, check=False)
        self.assertRegex(done.stderr, r"^\d+ new disagreements, .* \d+ not compared\. [^\n]*\n$")
        return done.returncode, json.loads(done.stdout)

    def test_two_equal_accounts_agree_in_all_that_they_say(self):
        status, found = self.compare_with(fresh())
        self.assertEqual((status, found["disagreements"], found["not_sure"]), (0, [], []))
        self.assertEqual(found["not_compared"], [
            {"why": "an outcome leads to a step that has no match or is not compared", "count": 1,
             "elements": ["BOAT-D1", "HUT-D1"]},
            {"why": "joins, and parallel and inclusive splits, count only for the order", "count": 4,
             "elements": ["BOAT-J1", "BOAT-S1", "HUT-J1", "HUT-S1"]}])

    def test_a_performer_that_no_source_names_is_no_disagreement(self):
        """The skill writes a role with a fixed name for it."""
        draft = fresh()
        element(draft, "A1")["performer"] = None
        status, found = self.compare_with(draft)
        self.assertEqual((status, found["disagreements"], found["not_sure"]), (0, [], []))
        self.assertIn({"why": "only one side says who does it", "count": 1, "elements": ["BOAT-A1", "HUT-A1"]},
                      found["not_compared"])

    def test_every_change_of_an_account_shows(self):
        same = json.dumps(self.compare_with(fresh())[1])
        for name, (change, says) in CHANGES.items():
            with self.subTest(name):
                draft = fresh()
                change(draft)
                found = json.dumps(self.compare_with(draft)[1])
                self.assertIn(says, found)
                self.assertNotIn(says, same)


if __name__ == "__main__":
    unittest.main()
