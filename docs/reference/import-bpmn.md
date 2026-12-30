---
id: 1cf044a7-08b9-4ab7-ab54-51592c7e6183
type: semantic
created: '2026-12-30T18:00:00Z'
title: "What import-bpmn reads, and what the records have no place for"
---

# What import-bpmn reads, and what the records have no place for

`business-process import-bpmn` takes the processes of a file in BPMN 2.0 (Business Process Model and Notation) into draft records. The file can come from any tool, or from [`export-bpmn`](export-bpmn.md). The command also reports what it read in another way than the file has it, and what it left out.

```text
business-process import-bpmn <FILE> --out <NEW FOLDER> --id <ID> --source-ref <ADDRESS> [--ontologies <FOLDER>]
```

| Option | Meaning |
|---|---|
| `<FILE>` | The BPMN file. It is only read |
| `--out <NEW FOLDER>` | The folder for the records. One that is already there is never touched |
| `--id <ID>` | The `entity_id` of the new `evidence-item` that stands for the file |
| `--source-ref <ADDRESS>` | Where the file is kept. A path can hold the name of a user, so there is no default |
| `--ontologies <FOLDER>` | The ontologies for the check of the new records. Without it, `.mif/ontologies` |

| Status | Meaning |
|---|---|
| 0 | The records were written. Look at the report: neither what was left out nor what is still missing changes the status |
| 2 | Wrong use |
| 3 | The folder is already there |
| 4 | The file, the ontologies or an option cannot be used. No record was written, unless the message says that the records are there |
| 5 | Writing failed. If only the report could not be written, the records are there |

## They are drafts

A BPMN file is a document about the work. Nobody has compared it with the work yet. So every process, step and exception has the `status` `draft`, the `evidence_level` `extracted`, and a link `evidenced-by` to the evidence item. That item has the address and the digest of the file. A definition has the `model_state` `as-documented`. Correct it if the file shows something else, such as a future process.

The import then runs [the same check](../../README.md#check-everything) as `business-process check`, and lists every problem in `still_missing`. A person has to add this before the records pass. It has several causes:

- **BPMN has no place for it:** who owns the process, or the responsibility of a system.
- **The file does not say it:** a step in no lane, or a subprocess without steps.
- **The import does not read it:** for example a performer that is an expression, or a result without a name. The report names it in `left_out`.
- **The process itself has a gap:** a step that no start event leads to, or branches that meet without a join. Correct this together with those who do the work.

After you have changed the records, run `business-process check` again.

## What becomes what

| BPMN | Records |
|---|---|
| A process | A process definition. Its documentation is the `purpose`. If it has no name, the name of its pool counts |
| A lane | A role. In a file of ours, `mif:type` can say that it is a system or an organization unit. The lane `Not stated` is nobody, unless somebody gave it another name |
| A `performer`, `humanPerformer` or `potentialOwner` of a task | A role that does the activity, beside the lane. It has to be a `resource` or a lane of the file. A `resource` with the name of the lane around the step is the same role. So is one whose name only one other role or system of the file has |
| A data output of a task, or a data object that it writes | One of the `work_outputs` of the activity. The name of the data object counts first. Results of a step with the same name become one, and the report says so. In a file of ours, the `done_when` and the `allowed_values` return too |
| User task, manual task, business rule task | An activity: `user`, `manual`, `rule` |
| Service task, script task | An activity: `service` |
| Any other task | An activity: `not-stated` |
| Subprocess | An activity: `subprocess`, and a definition of its own for the steps in it |
| Call activity | An activity: `subprocess`, with a link to the process if the file has it. In a file of ours, `mif:called` names a process that is elsewhere |
| Exclusive, parallel, inclusive, event-based gateway | A decision of that kind. It is a split if several flows leave it, and else a join. If the file states another direction, the report says so |
| Complex gateway | An `inclusive` decision |
| Start, end, and intermediate events | An event with its `event_kind`: message, timer, condition, signal or error |
| An event on the border of an activity | An exception of that activity. The activity that its flow leads to deals with it |
| A flow | `followed-by`. If it leaves a split, also an outcome |
| The name of such a flow | The `label` of the outcome. Without a name, it is the name of the next step |
| The condition of such a flow | The `test`, if it is one comparison in FEEL as `export-bpmn` writes it, and the ontology allows it. Else its text is the `condition` |
| Documentation | The `instructions` of an activity, the `question` of a decision, the `handling` of an exception |

**A step in a subprocess** that has no lane and no performer of its own gets the lane of the subprocess. It gets none if a subprocess that is nearer names its own performer. BPMN does not state this rule, so the report names each such step.

**Not read:** what a task needs, a data store, the state of a data object, and a `resourceRole`, as it does not say which part somebody has.

The `entity_id` of a record is the `id` of its element. If the element names its record, as in our own files, that record returns with its `id` and its `entity_id`. If somebody copied such a step in a BPMN tool, the copy names the same record. Then the step that still has the `id` from the export keeps the record, or else the first one. Each other one becomes a new record, and the report says so. An exception at the border of two activities stays one record, as the export draws it at both, unless somebody changed one of them.

The file can come from a stranger. So the address of a record may only have letters, digits, `.`, `_`, `:` and `-`, and no text of the file is read as Markdown. No name and no other attribute may have more than 2000 bytes.

The drawing is not read. A new export makes a new one.

## The report

| Name | What it holds |
|---|---|
| `processes` | The `entity_id` of each definition |
| `read` | How many activities, decisions, events, exceptions, flows, lanes and results were read, and how many performers have no lane |
| `read_otherwise` | What the records say in another way than the file, or what had to be assumed |
| `left_out` | What is in the file and not in the records. Every element and every attribute that was not read is named |
| `still_missing` | Every problem that `check` finds in the new records. The error output ends with their number |

Each entry says `what` it is and names the `id` of the elements. In `still_missing`, it is the `entity_id` of the record.

## Records on their way out and back

If you export records and import the file, the records return unchanged, apart from what the report of `export-bpmn` lists, and what every new record has to state. The tests hold the examples of this repository to that, and invented processes made by chance. So do not replace your records with those that return: they have lost their evidence, for example. Use them to see what somebody changed in a BPMN tool. `business-process compare` does not do that yet, as it needs two definitions with an `id` of their own.

## Is it right?

- An invented file, written as another tool would, has to give the records that were written by hand.
- The tests open our own files in [bpmn-js](https://github.com/bpmn-io/bpmn-js), an independent open-source editor, and save them there. The saved files have to give the same records.
- On 2026-12-30, the command also read the 1,010 BPMN files of the [test suite of the BPMN Model Interchange Working Group](https://github.com/bpmn-miwg/bpmn-miwg-test-suite) at commit `4d7d9ff`. Many different tools wrote them. This was done once and is no test in this repository.
  - It took in 1,000. The numbers of steps and lanes agreed with a separate count in each.
  - The numbers of flows agreed too, apart from 26 flows in 10 files, which the report lists as left out. Of these, 22 name a step that is not in the file, and 4 lead into an event at the border of an activity, which BPMN forbids.
  - It refused 10: four say that they are in UTF-8 and are not, four have no process, and two use an `id` twice.
