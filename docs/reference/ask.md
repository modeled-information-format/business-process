---
id: caddf0ab-2317-40d5-9673-be854a971fd6
type: semantic
created: '2026-12-30T14:45:24Z'
title: "What ask answers about the records of a process"
---

# What `ask` answers about the records of a process

`business-process ask` answers six kinds of question from the records alone. It needs no index, no model and no other program. The same records give the same answer, whatever the order of the files.

```text
business-process ask next <FOLDER> --element <NAME> [--outcome <LABEL>] [--steps <NUMBER>]
business-process ask paths <FOLDER> --from <NAME> --to <NAME> [--limit <NUMBER>]
business-process ask steps <FOLDER> [--process <NAME>] [--by <NAME> | --not-by <NAME>]
business-process ask nested <FOLDER> [--process <NAME>]
business-process ask affects <FOLDER> --element <NAME>
business-process ask evidence <FOLDER> --element <NAME>
```

| Question | Answer |
|---|---|
| `next` | What comes after a step and under which condition, also into a subprocess and out of it, and which exceptions can happen there. `--outcome` keeps only the ways of one outcome of a decision. `--steps` goes on for more than 1 step |
| `paths` | Every path between two steps with its conditions, the shortest first, 20 at most without `--limit`. A path that goes into a subprocess comes out at the activity where it went in. If several activities have the same subprocess, a path can pass it once for each |
| `steps` | The steps in their order, with those of all subprocesses, and who does or decides each. `--not-by` keeps the steps of others, and those whose performer the records do not state |
| `nested` | The activities that a process of their own describes, at every level, with where that process starts and ends |
| `affects` | What a change to a step, a rule, a role, a system or any other record affects. Each entry says by which link or attribute, and how many links away it is. A change to a step also affects what that step produces, and the steps that use it, but not what these produce in turn. It does not go along the flow |
| `evidence` | Which evidence supports a record, how many separate sources that is, what was counted in real runs, and who disagrees |

`<NAME>` is the `entity_id`, the address or the whole name of a record. `--process` is needed only if the folder holds several processes that are not inside another one.

For example, `business-process ask next examples/supplier-invoice --element PAY-D1 --outcome Differ --format pretty` answers:

```text
After PAY-D1 "Do the invoice and the purchase order agree?":
1. PAY-E3 "Invoice rejected", if "Differ": The supplier or an item does not match, or the amounts differ by more than 2 percent [Match result equal differs]
```

The evidence for the decision stands below it, with the exact words of each source.

## The answer in JSON

`--format json` writes one document, and is the default when the output is not a terminal. `--format pretty` writes lines for a person, which can change with each version.

| Field | What it holds |
|---|---|
| `asked` | The question, with the `entity_id` of each record that it names |
| `answer` | The result, a list in its order |
| `elements` | More about each record that the answer names |
| `evidence` | The sources behind these records, with their exact words. Only for `next`, `paths` and `evidence` |
| `notes` | What the records leave open, such as a step without a performer or an outcome without a condition. That entry of the answer has `is_not_stated` |
| `problems` | What `business-process check` reports about the process. The answer can be wrong because of it |

Each way in the answers of `next` and `paths` has a `kind`: `flow`, `into` (the first step of a subprocess), `return` (out of a subprocess) or `exception`. If `to` is `null`, no recorded activity handles the exception.

## The exit status

| Status | Meaning |
|---|---|
| 0 | There is an answer, and nothing stands beside it |
| 1 | There is no answer, or `notes` or `problems` say something about it |
| 2 | The command was called wrongly |
| 4 | The name is unknown or not clear, or a record cannot be read |
| 5 | The answer could not be written |
