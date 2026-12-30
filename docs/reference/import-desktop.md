---
id: 591caca6-ff25-41d7-898e-a74e6be41056
type: semantic
created: '2026-12-30T13:26:29Z'
title: "What import-desktop reads, refuses and writes"
---

# What import-desktop reads, refuses and writes

`business-process import-desktop` turns a short recording of work on a desktop into evidence for a recorded process. It writes one `evidence-item` record for each recording: which known activities it shows, in the order seen.

The command never records anything. It reads a file that someone made on purpose, and whose start and end the worker marked.

> **Before you record anyone:** do an impact assessment and state a legal basis. The [evidence for this method is thin, and the legal limits are heavy](../../findings/f-06-desktop-capture-is-least-proven.md): European guidance calls screen capture disproportionate for remote work, and says that the consent of employees is highly unlikely to be valid. So far, the command was tested on invented recordings only.

```text
business-process import-desktop <RECORDING> --records <FOLDER> --out <NEW FOLDER> [options]
```

## Options

All are required, but for `--process`.

| Option | Meaning |
|---|---|
| `--records <FOLDER>` | The folder with the records of the process |
| `--process <ID>` | The `entity_id` of the process. Needed only if the folder holds several |
| `--out <NEW FOLDER>` | Where the new records go. The folder must not be there yet |
| `--id <ID>` | The `entity_id` of the new record. If the file holds several recordings, a number follows it, such as `EV-03-1`. No record may have it already. Capitals do not count, because the file is named after it. `index` and `log` are refused, because MIF uses these file names for other pages |
| `--source-ref <ADDRESS>` | The address of the recording. There is no default, because a path can hold the name of a user |
| `--informant-role <ROLE>` | The role of the worker, never a name |
| `--legal-basis <TEXT>` | The legal basis for handling the recording |
| `--participation-agreed <ANSWER>` | `yes`, `no` or `not-applicable`. With `no`, the command does not even open the file |
| `--sensitivity <TEXT>` | The classification under the scheme of your organization |
| `--delete-after <DAY>` | The day after which the recording has to be deleted, such as `2026-06-30`. After that day, in UTC, the command does not open the recording, but it never deletes one |

What you state goes into the record as you type it. The command cannot tell whether a role is really a person's name. If a file holds several recordings, the same statements go into the record of each, so put recordings with other statements into another file.

## The recording

The file is XES (eXtensible Event Stream) in a strict form, as UTF-8 text. Each trace is one recording:

```xml
<log xes.version="1849-2023" xes.features="" xmlns="http://www.xes-standard.org/">
  <trace>
    <event>
      <string key="concept:name" value="Recording started"/>
      <date key="time:timestamp" value="2026-03-02T09:00:00+01:00"/>
    </event>
    <event>
      <string key="concept:name" value="Match invoice to purchase order"/>
      <date key="time:timestamp" value="2026-03-02T09:01:00+01:00"/>
      <string key="application" value="Finance system"/>
    </event>
    <event>
      <string key="concept:name" value="Recording ended"/>
      <date key="time:timestamp" value="2026-03-02T09:13:00+01:00"/>
    </event>
  </trace>
</log>
```

| Attribute of an event | Kind | Meaning |
|---|---|---|
| `concept:name` | `string` | The name of the step, in the words of the worker. Required |
| `time:timestamp` | `date` | When it happened, with its zone. Required |
| `application` | `string` | Where the worker did it. Optional |

The first event is `Recording started`, and the last is `Recording ended`. The log may also declare the XES extensions Concept and Time, and the version 1.0, 2.0, 1849-2016 or 1849-2023. The last two may also have a dot instead of the hyphen. We have not checked which recorders can write this form, so you may have to convert the file.

## What is refused

One fault makes the whole file unusable, and no record is written:

- **It holds more than allowed:** any other attribute, such as typed text, the title of a window, the name of a user or a screenshot. The same is true for a name of the log or of a recording, default values, other XML namespaces, comments and other text.
- **The marks are not right:** a mark is missing or there twice, or an event is before the start or after the end. Such a file recorded more than was agreed.
- **An event is not right:** it has no step name, or no time with a zone, or an attribute twice.
- **The events are not in the order of their times,** or the file holds a recording twice.
- **The recording is longer than 30 minutes.** This number is our proposal, and has no source. Each recording counts alone: the command does not stop you if several short ones follow each other without a gap.
- **Its day is not right:** it ends in the future, or the day of `--delete-after` is over.
- **It shows nothing for the process:** it has no step between its marks, or no step that the process has.
- **The file is not a XES log:** it is not UTF-8 or not valid XML, has a `DOCTYPE` line, or holds no recording.

The message names the recording and the event, but never a value. It names an attribute only if XES itself defines it, such as `org:resource`. For any other it gives the line, because a recorder can use typed text as a name.

**What the command cannot see:** whether a step name or an application is personal data. It handles this by [showing only names that the records have](#what-reaches-the-record). The recording itself may still hold such names, so protect it and delete it in time.

## What reaches the record

- **Steps:** a step counts for an activity if its name is one of the `log_names` of the activity, or the name of the activity if it has no such list. Names are compared exactly. The activities of a process that describes a subprocess (`decomposed-as`) count too. An activity that is retired or replaced, or belongs to such a subprocess, counts only if no current one has the same name. The record shows the activity as the process calls it, not the words of the recording.
- **Unknown steps:** the record says only how many there were. The output gives the numbers of the events, so that you can look them up in the recording. If such a step belongs to the process, add its name to `log_names` or record the missing activity, and import again. First make sure that the name holds nothing personal, because `log_names` stays in the records. If it does, record again with other names.
- **Applications:** the record names one only if an activity of the process has it as a `tool` in `tool_bindings`, or links to a system of that name with `supported-by-system`. Otherwise it says only how many steps were in another one.
- **Shared names:** if several activities have the name of a step, the record names them all, with "or" between them.
- **Time:** only the day on which the recording started. It is the day of the time zone in the file, so a recorder that writes UTC gives the day in UTC.

The command calculates no durations, pace or breaks, and compares no people. It also writes no `process-run`, because one sample says nothing about how often something happens.

| Field of the record | Content |
|---|---|
| `source_kind` | `desktop-observation` |
| `source_ref` | What you stated |
| `source_digest` | The digest of the file, so that a later change shows |
| `locator` | The recording and its events, such as `Recording 1, events 1 to 6`. The marks count |
| `captured_on` | The day |
| `extraction_method`, `extractor_version` | `tool`, and the version of the command |
| `informant_role`, `legal_basis`, `participation_agreed`, `sensitivity`, `delete_after` | What you stated |

Nobody has compared the record with the recording yet. Whoever does adds `checked_by_role`.

## The output

The output is JSON:

| Name | What it holds |
|---|---|
| `source_digest` | The digest of the file |
| `recordings` | For each recording: the `id` of its record, the day as `captured_on`, and in `activities` the number of each event with its activity |
| `unknown_steps`, `unknown_applications`, `shared_names` | In each recording, the numbers of the events that this is true for. `unknown_applications` has only events of known activities, so look at the events of unknown steps too |
| `links` | The `evidenced-by` links to add: in which `record`, and to which `target` |

The command changes no other record. To use the evidence, move the new record into the folder of the process, and add the links under `relationships` of the activities. An activity with a shared name gets no link, because the recording does not say which one it shows. Then an activity can have the `evidence_level` `observed-in-practice`.

## Exit status

| Status | Meaning |
|---|---|
| 0 | Done |
| 1 | Done, but a step or an application is not known, or a name is shared |
| 2 | Wrong use, such as an option that is missing |
| 3 | The folder for the records is already there |
| 4 | The recording, a record or an option could not be used |
| 5 | Writing failed. If that was the output only, the records are there |

## An example

```bash
cargo run --quiet -- import-desktop fixtures/desktop-samples/good.xes \
  --records examples/supplier-invoice --out new-evidence \
  --id EV-03 --source-ref urn:example:desktop-sample-1 \
  --informant-role "Accounts clerk" --legal-basis "Invented for a test" \
  --participation-agreed yes --sensitivity Internal --delete-after 2099-12-31
```

The far day only keeps the example working. This writes [this record](../../fixtures/desktop-samples/ev-03.md), apart from the time of its making, and prints [this output](../../fixtures/desktop-samples/good.json). It ends with status 1, because the recording has a step and an application that the process does not know.
