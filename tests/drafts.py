"""A small source and a draft of it without problems, for the tests of the extraction scripts."""
import copy
import json

SOURCE = """# Lending a boat

The harbor master owns this procedure.

A guest asks for a boat at the hut. The clerk checks the
guest's licence. If there is no licence, the clerk says no and the guest leaves.

Then two things happen at the same time: the clerk writes the contract,
and the pump empties the boat. When both are done, the clerk hands over the oars. The boat is lent.

- Nobody may row after dark.

In August the clerk sometimes skips the licence. The hut was painted in May.
"""


def quote(lines, text, source="S1"):
    return {"source": source, "lines": lines, "text": text}


def step(name, kind, title, quotes, **fields):
    return {"id": name, "type": kind, "name": title, "quotes": quotes, **fields}


DRAFT = {
    "process": {"key": "BOAT", "process_key": "boat-lending", "name": "Lend a boat", "purpose": "Guests can row", "owner": "Harbor master",
                "quotes": [quote("3", "The harbor master owns this procedure.")]},
    "sources": [{"id": "S1", "path": "boat.md", "kind": "document"}],
    "elements": [
        step("E1", "start", "A guest asks for a boat", [quote("5", "A guest asks for a boat at the hut.")], next="A1"),
        step("A1", "activity", "Check the licence", [quote("5-6", "The clerk checks the\nguest's licence.")],
             performer="clerk", done_by="person", next="D1"),
        step("D1", "choice", "Is there a licence?", [quote("6", "If there is no licence")], question="Is there a licence?",
             outcomes=[{"label": "No", "condition": "There is no licence", "next": "A2"},
                       {"label": "Yes", "condition": None, "next": "S1"}]),
        step("A2", "activity", "Refuse the boat", [quote("6", "the clerk says no")], performer="clerk", done_by="person",
             next="E2"),
        step("E2", "end", "Refused", [quote("6", "the guest leaves")]),
        step("S1", "split", "Two things at once", [quote("8", "two things happen at the same time")],
             outcomes=[{"label": "Contract", "next": "A3"}, {"label": "Pump", "next": "A4"}]),
        step("A3", "activity", "Write the contract", [quote("8", "the clerk writes the contract")], performer="clerk",
             done_by="person", next="J1"),
        step("A4", "activity", "Empty the boat", [quote("9", "the pump empties the boat")], performer="pump",
             done_by="system", next="J1"),
        step("J1", "join", "Both are done", [quote("9", "When both are done")], next="A5"),
        step("A5", "activity", "Hand over the oars", [quote("9", "the clerk hands over the oars")], performer=None,
             done_by=None, next="E3"),
        step("E3", "end", "Lent", [quote("9", "The boat is lent.")]),
        step("R1", "rule", "No rowing after dark", [quote("11", "Nobody may row after dark.")],
             statement="The guest shall not row after dark.", applies_to=[], rule_kind="organizational", strength="hard"),
        step("X1", "exception", "Licence skipped", [quote("13", "In August the clerk sometimes skips the licence.")],
             exception_kind="workaround", at="A1", handled_by=None, handling="The clerk skips the check"),
    ],
    "open_questions": ["Who paints the hut?"],
}


def fresh():
    """A copy of the draft that a test may change."""
    return copy.deepcopy(DRAFT)


def element(draft, name):
    return next(e for e in draft["elements"] if e["id"] == name)


def save(folder, draft, name="draft.json"):
    """Write the source and a draft of it, and return the path of the draft."""
    folder.mkdir(parents=True, exist_ok=True)
    (folder / "boat.md").write_text(SOURCE, encoding="utf-8")
    (folder / name).write_text(json.dumps(draft), encoding="utf-8")
    return folder / name
