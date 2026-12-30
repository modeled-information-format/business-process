# The form of draft.json

One JSON object with four fields.

- `process`: `key` and `process_key` (short names in letters, digits, `-` and `_`), `name`, `purpose` (or `null`), `owner` (or `null`), `quotes` (they show the name, the purpose and the owner)
- `sources`: a list of `id`, `path` (such as `sources/procedure.md`), and `kind` (`document`, `interview` or `workshop`)
- `elements`: a list. Each has `id`, `type`, `name`, `quotes`, and the fields of its type
- `open_questions`: a list of sentences

| Type | Further fields |
|---|---|
| `start`, `join`, `merge`, `wait` | `next`: the `id` of the element that follows |
| `activity` | `performer` (or `null`), `done_by` (`person`, `system` or `null`), `next` |
| `choice` | `question`, and `outcomes`: two or more, each with `label`, `condition` (or `null`) and `next` |
| `split` | `outcomes`: two or more, each with `label` and `next` |
| `end` | None |
| `rule` | `statement`: a sentence with the word "shall", `applies_to`: a list of ids, `rule_kind`: `organizational`, `security`, `financial`, `temporal`, `data`, `regulatory`, `contractual`, `technical-platform`, `architectural`, `accessibility` or `interoperability`, and `strength`: `hard`, `firm` or `soft` |
| `exception` | `exception_kind`: `exception`, `workaround` or `rework`, `at`: the `id` of a step, `handled_by`: the `id` of an activity or `null`, and `handling`: a sentence or `null` |

Ids hold letters, digits, `-` and `_`. An owner or performer is a role without an article: `clerk`, not `the clerk`.

A quote is `{"source": "S1", "lines": "4-5", "text": "words copied from the source"}`. A line break in the source is `\n` in `text`. For an interview or a workshop it also has `said_by`: a role, `"interviewer"`, or `null`.
