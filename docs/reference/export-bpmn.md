---
id: 154779a8-caae-4711-95c7-a633f89992e6
type: semantic
created: '2026-12-30T16:00:00Z'
title: "What export-bpmn writes, and what BPMN cannot hold"
---

# What export-bpmn writes, and what BPMN cannot hold

`business-process export-bpmn` writes the records of one process as a file in BPMN 2.0.2 (Business Process Model and Notation), with a drawing. Tools that read BPMN can open it. BPMN cannot hold all that the records say, so the command also reports what was left out.

```text
business-process export-bpmn <FOLDER> --out <FILE> [--process <ID>]
```

| Option | Meaning |
|---|---|
| `<FOLDER>` | The folder with the records. Its subfolders are read too. The records have to pass `business-process check` |
| `--out <FILE>` | The new BPMN file. A file that is already there is never replaced |
| `--process <ID>` | The `entity_id` of the process definition. Needed only if the folder holds several |

The report goes to the standard output, as JSON. The same records give the same file, whatever the order of their files.

| Status | Meaning |
|---|---|
| 0 | The file was written. Look at the report: losses do not change the status |
| 2 | Wrong use |
| 3 | The file is already there |
| 4 | It is not clear which process is meant, or a record cannot be read |
| 5 | Writing failed. If only the report could not be written, the BPMN file is there |

## What becomes what

| Records | BPMN |
|---|---|
| The process definition | A pool and its process. The `purpose` is its documentation |
| A role or system that is the first `activity-performed-by` or `decided-by` of a step | A lane. Steps that name nobody, or `Not stated in the sources`, stand in a lane `Not stated`. If no step names anybody, there are no lanes |
| Everybody who does an activity, if there are several | A `performer` of the task for each. The first also has the lane |
| The `work_outputs` of an activity | Data outputs of the task. `done_when` and each of the `allowed_values` are texts of the data output |
| An activity: `user`, `manual`, `service`, `rule` | A user task, manual task, service task, business rule task |
| An activity: `agent`, `model-call` | A service task, as BPMN 2.0.2 has none for AI |
| An activity: `not-stated` | A task of no kind |
| An activity: `subprocess`, or any that is `decomposed-as` a process | A call of that process. If no process is named, the call has none either |
| A decision | A gateway of its `gateway_kind`. The `question` is its documentation. How BPMN calls its direction depends on the number of flows: `Mixed` if several lead to it and several leave it, and `Unspecified` if neither is so. If that is not what the record says, `mif:direction` has the `direction` of the record |
| An event | A start event, an end event, or one in between, with its `event_kind` if BPMN allows that kind there |
| An exception of an activity that a step of the process deals with | An event on the border of the activity, with a flow to the first such step |
| Any other exception | Documentation of its step, or of the process |
| `followed-by` | A flow |
| An outcome | The name of the flow. Its `condition` is documentation, and its `test` is an expression in FEEL, the language of DMN |

Only the steps that the definition names with `has-element`, or that belong to it through them, are drawn. The report lists the latter. If a link leads to a record that is not in the folder, the report names the record that has the link. An event or a decision for which nobody is named stands in the lane of a step next to it, and the report says so. If no flow leads to it or from it, it stands in the lane `Not stated`.

**To find the record of an element,** look at its `mif:record`, which holds the address of the record. `mif:entity` is its `entity_id`. The `id` of an element is the `entity_id` too, unless that is not made of plain letters, digits, `_`, `-` and `.`, or something else has it already. The `id` of a lane starts with `lane_`, and `mif:type` says whether the record is a role, a system or something else. The lane `Not stated` has the type `nobody`. BPMN allows such attributes of other namespaces, but a tool that saves the file again may drop them.

**An event with a condition** needs one in BPMN. If the records state none in `detected_when`, its name stands there, and the report says so. The attribute `mif:stands-for` marks it, so that an import does not take it for a condition.

**The results of a step** are in the file, but not in the drawing. BPMN draws data only as data objects, and the export writes none. BPMN also has no list for allowed values. The report says both. If several people make a decision, only the first is in the file, as a gateway has no performers.

**A retired step** is drawn like any other. Its documentation and the report say that its record is retired.

**An event-based decision** can lead in BPMN only to events that are awaited, and nothing else may lead to them. The schema does not check this. If the records say otherwise, the file follows the records, and the report says that a tool can refuse it.

**The flows of a decision.** The outcome with `is_default` becomes the default flow, which has no expression. Only exclusive and inclusive gateways can have expressions. An input whose name FEEL could read in another way, such as `Fee (USD)`, gives none either. The report names the decisions where a `test` was lost.

## The report

| Name | What it holds |
|---|---|
| `process` | The `entity_id` of the definition |
| `drawn` | How many activities, decisions, events, exceptions and flows the drawing has |
| `shown_otherwise` | What is in the file, but not as the records have it |
| `lost` | What is not in the file: fields, links, texts, and whole records such as evidence and rules |

Each entry says `what` it is and names the records in `elements`. To see one, look at [the report for the supplier invoice](../../fixtures/bpmn/supplier-invoice.losses.json). So keep the records: the BPMN file is a view of them, and does not replace them.

## The drawing

The process goes from left to right, with one row for each lane, or several where steps stand side by side. No step or name hides another, no flow goes through a step, and flows that have no end in common never share a line. Flows can cross. The tests hold invented processes to these rules, made by chance. The drawing does not wrap, so a process with 60 steps is very wide.

Names are fitted with an estimated width of the letters. A tool with a wide font can show them larger than their place.

## Check a file

```bash
uv run python scripts/official_schemas.py <FILE>
```

This holds a file to the official schema of the Object Management Group. The first run fetches the schemas and compares them with fixed checksums. The repository holds no copy of them.

The tests also let an independent open-source reader open each file: [bpmn-moddle](https://github.com/bpmn-io/bpmn-moddle), which is the reader inside the BPMN tool bpmn-js. It has to find everything that is drawn, without a warning.
