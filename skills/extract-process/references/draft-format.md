# The format of a draft

A draft is one JSON file. This source is `sources/bread.md`:

```text
 1  We bake so that nobody in the street has to go without bread. The shop manager is responsible.
 2  
 3  Baking starts at four. The baker weighs the flour and the
 4  machine kneads the dough. If the dough is too dry, the baker
 5  adds water and the machine kneads it again.
 6  
 7  Then the baker bakes the loaves, and the work is over.
 8  Nobody may leave a lit oven alone.
 9  On market days the baker sometimes buys in rolls.
```

This is its draft:

```json
{
  "process": {
    "key": "BREAD",
    "process_key": "bake-bread",
    "name": "Bake the bread",
    "purpose": "Nobody in the street has to go without bread",
    "owner": "Shop manager",
    "quotes": [{"source": "S1", "lines": "1", "text": "We bake so that nobody in the street has to go without bread."},
               {"source": "S1", "lines": "1", "text": "The shop manager is responsible."}]
  },
  "sources": [{"id": "S1", "path": "sources/bread.md", "kind": "document"}],
  "elements": [
    {"id": "E1", "type": "start", "name": "It is four o'clock", "next": "A1",
     "quotes": [{"source": "S1", "lines": "3", "text": "Baking starts at four."}]},
    {"id": "A1", "type": "activity", "name": "Weigh the flour", "performer": "Baker", "done_by": "person", "next": "A2",
     "quotes": [{"source": "S1", "lines": "3", "text": "The baker weighs the flour"}]},
    {"id": "A2", "type": "activity", "name": "Knead the dough", "performer": "Machine", "done_by": "system", "next": "D1",
     "quotes": [{"source": "S1", "lines": "3-4", "text": "the\nmachine kneads the dough"}]},
    {"id": "D1", "type": "choice", "name": "Is the dough too dry?", "question": "Is the dough too dry?",
     "outcomes": [{"label": "Yes", "condition": "The dough is too dry", "next": "A3"},
                  {"label": "No", "condition": null, "next": "A4"}],
     "quotes": [{"source": "S1", "lines": "4", "text": "If the dough is too dry"}]},
    {"id": "A3", "type": "activity", "name": "Add water", "performer": "Baker", "done_by": "person", "next": "A2",
     "quotes": [{"source": "S1", "lines": "4-5", "text": "the baker\nadds water"}]},
    {"id": "A4", "type": "activity", "name": "Bake the loaves", "performer": "Baker", "done_by": "person", "next": "E2",
     "quotes": [{"source": "S1", "lines": "7", "text": "Then the baker bakes the loaves"}]},
    {"id": "E2", "type": "end", "name": "The work is over",
     "quotes": [{"source": "S1", "lines": "7", "text": "the work is over"}]},
    {"id": "R1", "type": "rule", "name": "Oven never alone", "statement": "Nobody shall leave a lit oven alone.",
     "applies_to": ["A4"], "rule_kind": "organizational", "strength": "hard",
     "quotes": [{"source": "S1", "lines": "8", "text": "Nobody may leave a lit oven alone."}]},
    {"id": "X1", "type": "exception", "name": "Rolls bought in", "exception_kind": "workaround", "at": "A4",
     "handled_by": null, "handling": "The baker buys in rolls",
     "quotes": [{"source": "S1", "lines": "9", "text": "On market days the baker sometimes buys in rolls."}]},
    {"id": "X2", "type": "exception", "name": "Dough too dry", "exception_kind": "rework", "at": "D1",
     "handled_by": "A3", "handling": "The baker adds water, and the machine kneads the dough again",
     "quotes": [{"source": "S1", "lines": "4-5", "text": "If the dough is too dry, the baker\nadds water and the machine kneads it again."}]}
  ],
  "open_questions": ["Who may decide to buy in rolls?"]
}
```

## Quotes

- `text` is copied from the source, character for character. A line break inside it is `\n`, and the spaces at the start of the next line belong to it.
- `lines` is one line, `"12"`, or a range, `"12-14"`. The whole quote has to be within it. The record gets the exact lines.
- A quote has two words or more, because one word does not show an element. `check` does not test this.
- An element can have several quotes.
- In an interview or a workshop, each quote also has `said_by`: the role of the person who says these words, such as `"Clerk"`, never the name. Write `"interviewer"` for a question. Write `null` if the source does not tell.

## Process and sources

| Field | Value |
|---|---|
| `key` | A short name in letters, digits, `-` and `_`. It starts the name of every record. If you make separate accounts of one process (see "Several sources" in `references/elements.md`), each needs its own key: `BREAD-DOC` and `BREAD-INT` |
| `process_key` | The name that all accounts of this process share, in the same signs: `bake-bread`. If there are records of the process already, take theirs |
| `name` | A verb and an object: `Bake the bread` |
| `purpose` | Why the process exists, or `null` if no source says it. Never your own guess |
| `owner` | The role that is responsible for the process, or `null` if no source names it. Never a person's name |
| `quotes` | One or more, as for an element: from each source what names the process, and what gives its purpose and its owner |
| `path` of a source | Starts at the folder of the draft, so it is never a full path of your computer. Two sources cannot have the same path |
| `kind` of a source | `document`, `interview`, `workshop` or `in-person-observation` |

## Elements

Every element has an `id` of letters, digits, `-` and `_`, a `type`, a `name` and `quotes`. A name, an owner or a performer has no line break. Write an owner or performer without an article, and always the same way: `clerk`, not `the clerk`. A performer that is a system in one activity is a system in all of them. The outcomes of one element have different labels. Each type needs all of its own fields too:

| Type | Fields |
|---|---|
| `start`, `join`, `merge`, `wait` | `next`: the id of the step that follows |
| `activity` | `performer`: a role or system, or `null`. `done_by`: `person`, `system` or `null`. `next` |
| `choice` | `question`, and `outcomes`: two or more, each with `label`, `condition` and `next`. A single `null` condition means "in every other case". With two or more `null`, the record says that the choice takes judgment, so use them only if the source does not say what decides |
| `split` | `outcomes`: two or more, each with `label` and `next` |
| `end` | None |
| `rule` | `statement`: a sentence with "shall". `applies_to`: ids of steps, or `[]` for the whole process. `rule_kind`: `organizational`, `security`, `financial`, `temporal`, `data`, `regulatory`, `contractual`, `technical-platform`, `architectural`, `accessibility` or `interoperability`. `strength`: `hard` for "must" and "never", `firm` if exceptions need a yes, `soft` for "should" |
| `exception` | `exception_kind`: `exception`, `workaround` or `rework`. `at`: the id of the step it departs from, or of the choice that sends the work to its handling. `handled_by`: the id of an activity, or `null`. `handling`: what is done about it, or `null` |
