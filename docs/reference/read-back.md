---
id: 5d0f6f0b-2f0a-4c55-8a37-3c1b9f0de7a4
type: semantic
created: '2026-12-30T18:00:00Z'
title: "What read-back writes, and what to do with the answers"
---

# What read-back writes, and what to do with the answers

`business-process read-back` tells the records of one process in short plain sentences. The people who do the work read them and say what is wrong. The command only reads. No model writes a word of the text: every sentence is fixed, or stands in a record.

```text
business-process read-back <FOLDER> [--process <ID>]
```

| Option | Meaning |
|---|---|
| `<FOLDER>` | The folder with the records. Its subfolders are read too. The records have to pass `business-process check` |
| `--process <ID>` | The `entity_id` of the process definition. Needed only if the folder holds several |

The text goes to the standard output. The same records give the same text, whatever the order of the files. Two texts to look at are [that of the Tidepool release](../../fixtures/tidepool-release/expected/readback.md) and [that of the supplier invoice](../../fixtures/readback/supplier-invoice.md). The command ends with status 0, with 2 if it was called wrongly, with 4 if the process is not clear or a record cannot be read, and with 5 if the text cannot be written.

## The parts of the text

A part without content is left out. A sign in a record that Markdown would read as a style or a list has a `\` before it, so the reader sees the text as it is in the record. The `entity_id` in brackets, such as (REL-A1), says which record a line comes from.

| Part | What it says |
|---|---|
| The start | What kind of source the records follow (`model_state`), the purpose, what shows that it went well, what starts the process, what has to be true before, what comes out, how it can end, and who answers for it |
| The steps | Each activity, decision and event, with a number |
| What else can happen | Exceptions that belong to no step: those of the whole process, and of ends |
| The rules | Each rule that names the process or a part of it, in `governs-work` or `applies_to_ids`, or that the process names with `has-element`. Not one that is superseded or retired, or that is only about a retired exception |
| What we need to know | One question for each thing that the records leave open |
| Who said that it is right | Each record with `confirmations`: the role and the day. If there is none, that is said |

**A step** says who does it, how it is done, what it needs and gives, whether it can be undone, what can go wrong there, and what comes next. It leaves out the exact tool calls (`tool_bindings`), and measures and goals. A step with the status `retired` is told too, with a line that says so. An end is not a step of its own: the step before it says how the process ends.

**The order of the steps** follows the `followed-by` links. A step comes after all that always lie before it. Where a decision has several ways, the text follows one to its end, in the order of its `outcomes`, and then the next. If the links leave the order open, `display_order` decides, and then the `entity_id`. Without links, a start event comes first. If the process has no fixed order (`flow_style`), the text says so.

## What we need to know

| The records | The question |
|---|---|
| An activity without `activity-performed-by`, or whose only performer has the name `Not stated in the sources`. Any other name, such as `Unknown`, is told as a name | Who does it? |
| `activity_type` is `not-stated` | How is it done? |
| An entry in `known_ambiguities` | What does it mean? |
| `judgment_needed`, without `decided-by`, or only with that name | Who decides it? |
| An outcome without a condition, unless somebody has to judge, all ways are taken, or it is the default | When is this the answer? |
| A step that nothing follows, and that is no end, if the process has a fixed order | What comes after it? |
| An end that nothing leads to, if the process has a fixed order | What leads to it? |
| A step other than a decision with several next steps | Do all of them come, or only one? |
| An exception with neither `handling` nor `handled-by-activity` | What do you do then? |
| An exception whose `sanctioned` is `unknown` | Does the owner of the process accept it? |
| An open `source-disagreement` about the process, a part of it or one of its rules | Its name, with what each source says |

The text cannot ask for a step that no source names. So ask the reader for that too.

## After the answers

1. Correct the records where the reader says that they are wrong. Keep the answer as an `evidence-item`, as for any other source.
2. For each record that the reader says is right, add an entry to `confirmations`: the `entity_id` of the role in which the person answered, and the day. Never write the name of the person. If the `status` of the record is `draft`, set it to `confirmed`: one person who does the work is enough. The status does not say how strong the confirmation is. That is in `evidence_level`, see the next step.
3. Raise `evidence_level` if it now holds: `confirmed-by-one-person` needs one entry, and `confirmed-by-two-roles` needs entries of two roles.
4. If an answer settles a disagreement, [settle its record](compare.md#keep-and-settle-the-new-records).
5. Run `business-process check`. It says where a level has too few entries.

If a record changes in its meaning later, remove its `confirmations`: they were for the old one.
