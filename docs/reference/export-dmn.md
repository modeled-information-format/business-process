---
id: 2c80006e-2d7f-4a59-8499-fb38e3920c25
type: semantic
created: '2026-12-30T17:00:00Z'
title: "What export-dmn writes, and what DMN cannot hold"
---

# What export-dmn writes, and what DMN cannot hold

`business-process export-dmn` writes the decisions of one process as a file in DMN 1.6 (Decision Model and Notation). A decision whose outcomes have a `test` becomes a table that a DMN engine can run. The command also reports what DMN cannot hold.

```text
business-process export-dmn <FOLDER> --out <FILE> [--process <ID>]
```

The options, the exit statuses and the form of the report are [those of `export-bpmn`](export-bpmn.md). `drawn` counts the decisions, the tables and their rows, the inputs, the rules and the roles. The same records give the same file, whatever the order of their files.

## Which decisions are in the file

Each decision that is a split of the kind `exclusive` or `inclusive`. At a `parallel` or `event-based` split and at a join, nobody chooses. The report names them. The `id` of a decision is its `entity_id`, as in the BPMN file of the same process.

## What becomes what

| Records | DMN |
|---|---|
| A decision | A decision with its `question`. The labels of its outcomes are the allowed answers |
| The `input` of a test | Input data, and a column of the table. If every step that gives this output has `allowed_values`, these are the values of the column |
| An outcome with a `test` | A row. The label is the answer, and the `condition` is the description. A note in the row says which step comes next |
| The outcome with `is_default` | The answer if no row fits, unless that could be wrong. The description of the decision has it too |
| Any other outcome | The description of the decision, with the `condition` and the next step. The table then cannot decide alone, and the report says so |
| `decided-by` | The role as an organization unit that makes the decision. All of them, not only the first |
| A rule that names the decision in `governs-work` or `applies_to_ids` | A knowledge source, with the statements of the rule. The report says if it governs something else too |

**A table gives no answer rather than a wrong one.** So the default is only in the description, and not in the table, if:

- another outcome has no row, because its condition is only in words. It may be the one that applies.
- `judgment_needed` is true. The description then says that a person has to judge.
- the table compares several inputs. If one of them is missing, no row may fit, although the default is not right.

For some values such a table gives no answer, and a person has to read the description. The report names these decisions. If a table with one input gives the default, it has one more row: a missing value gives `null`, which is no answer.

A decision without any `test` has no table. An outcome that is the default needs no `test`. If it has one, that is lost, and the report says so.

**The hit policy** is `UNIQUE` for an `exclusive` decision, because only one outcome can be right, and `COLLECT` for an `inclusive` one. If two tests of an `exclusive` decision hold for one value, an engine gives an error or no answer. `business-process check` finds equal tests, but not every overlap.

## How a test is written

| `operator` | Cell |
|---|---|
| `equal` | `"agrees"` |
| `not-equal` | `not(null, "agrees")`. A missing value is not a different one |
| `less`, `greater` | `< 12`, `> 12` |
| `between` | `[1..5]`, with both ends |
| `one-of` | `"a", "b"` |

A text of the form `2026-12-29` is a date, and is written `date("2026-12-29")`. The [mappings of the ontology](../../ontologies/business-process.mappings.ttl) give the same rules. In the BPMN file, a flow with `not-equal` has the condition `Match result != "agrees"`, which a missing value meets.

**The names of inputs.** FEEL, the language of DMN, could read a name such as `Fee (EUR)` in another way. So it is written `Fee__EUR_`, and the label of the column has the name from the records. Whoever runs the table has to give the value under the changed name. The report lists these decisions. A column has no type if the allowed values of the input are of several types.

**The names of decisions** may have fewer signs in DMN than in the records. Each sign that FEEL does not allow is written `_`. If an input or another decision has the same name, a `_` is added. The `label` of the decision then has the name from the records. The report says so, and also if two outcomes of a decision have the same label.

## Is it right?

The tests hold every file to the official schema. They run each row of every table in [feelin](https://github.com/nikku/feelin), an independent open-source engine for FEEL. The values are those of the test itself, those just below and just above it, and a missing one. No whole table was run in a DMN tool: none was found that reads version 1.6.
