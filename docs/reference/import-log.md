---
id: d19b7075-9b36-48cb-8a7a-797dca43d5c4
type: semantic
created: '2026-12-30T05:31:13Z'
title: "What import-log counts, and how"
---

# What import-log counts, and how

`business-process import-log` reads an event log and the records of a process, and counts what the log shows about that process. This page says for each figure what is counted and how, so that you can make the counts again by other means. The [README](../../README.md#count-an-event-log) shows the first use.

> **Warning: do not use it for desktop recordings, or for any other log whose event names can hold personal data.** With `--out`, the names of events that match no activity go into the record, and the output on the screen names them too. The same is true for the values of an attribute that `--decision` names, if [the notes](#the-notes) list them. A recorder may use the title of a window as the name, and a title can hold a person's name. The command also knows no marks for the start and the end of a recording. In an invented sample, it counted the event `Mail from Jane Doe - Outlook` from before `Recording started`, and wrote that name into the record. For a short desktop sample whose start and end the worker marked, use [`import-desktop`](import-desktop.md): it refuses such a file, and shows no name that the process does not have.

```text
business-process import-log <LOG> --records <FOLDER> [options]
```

| Option | Meaning |
|---|---|
| `--records <FOLDER>` | The folder with the records of the process |
| `--process <ID>` | The `entity_id` of the process. Needed only if the folder holds several |
| `--case-type <TYPE>` | The type of object that is a case. Only for OCEL, and needed only if the events refer to objects of several types |
| `--decision <ID> <ATTRIBUTE>` | Count the outcomes of the split with this `entity_id`. The attribute of the events holds the value that shows the outcome. Repeat it for more decisions |
| `--without <ACTIVITY> <MISSING>` | List the cases that have the first activity but not the second. Repeat it for more pairs |
| `--out <FILE> --id <ID>` | Also write the counts to this new file, as a `process-run` record with this `entity_id` |
| `--definition-version <VERSION>` | Also write into the record which version of the process the runs followed. Only a person can know this, so without the option the record does not say it. See [the record](#the-record) |
| `--log-ref <ADDRESS>` | The address of the log in the new record. Without it, the path of the log as you typed it |

## What is read

The log is OCEL 2.0 (Object-Centric Event Log) in JSON, or XES (eXtensible Event Stream), as UTF-8 text. OCEL 2.0 as XML or SQLite, OCEL 1.0, compressed files, and XML with a `DOCTYPE` line are refused.

**The order of the log** is the order in which the events stand in the file. In XES, events outside a trace come before those of all traces.

| | OCEL 2.0 in JSON | XES |
|---|---|---|
| A case | An object of the case type that at least one event links to | A trace. Traces with the same `concept:name` are one case. A trace without one is a case of its own, `trace number 3` for the third, with ` (no name)` after it if another trace has that name |
| The cases of an event | All objects of the case type in its `relationships`, each once | Its trace. An event outside a trace has no case |
| Its activity | `type` | `concept:name`. An event without one is left out of everything |
| Its time | `time` | `time:timestamp` |
| Its attributes | `attributes`, by `name` and `value`. A `null` value is no attribute | The elements in it that have a `key` and a `value`. Not read: elements inside those, and values that the log gives for all events (`global`). A `boolean` of 1 or 0 is `true` or `false` |
| Is it complete? | Always | If `lifecycle:transition` is missing or is `complete`, whatever its capitals |

An attribute or name of blanks only counts as missing. If a XES event or trace has a name, time or `lifecycle:transition` twice, the first one is read. Names of activities, cases and attributes are compared exactly, capitals included.

A value of an OCEL attribute that is no text is read first and then written in its shortest form: `1.50` becomes `1.5`, and `1e3` becomes `1000.0`.

**A time** has a form such as `2026-01-05T09:00:00+01:00`:

- A space can stand for the `T`, and blanks around the whole do not count. The marks can be left out in the whole date, the whole time, or both, as in `20260105T090000Z`.
- The time, or its minutes and seconds, can be missing: `2026-01-05` is midnight. A second can have up to nine decimals, after a point or a comma. Second 60 is read as 59.
- The zone is `Z` or a difference from UTC, and it needs a time before it. Without a zone, the time is read as UTC. The name of a zone can follow the difference, but not stand alone, as in `2026-01-05T09:00:00[Europe/Berlin]`.

No other form is read, such as the number of a week or of a day in the year, or hour 24. A time after `9999-12-30T22:00:00Z` is not read either, such as `9999-12-31`, which some systems write for "no end". A year can also be written with a sign and six digits, as in `+002026-01-05`. The event then counts as one without a time.

**The process** comes from the records, which the [ontology](../../ontologies/business-process.ontology.yaml) describes. Its activities are the `process-activity` records that it names with `has-element`. The README says [how a link names its target](../../README.md#check-everything).

**The names of an activity** in the log are those in its `log_names`. If it has no such list, its own `name` is its only one. If it has a list, its own `name` counts only if the list has it. In this page, an event is an event *of* an activity if its name is one of these, and "the name of an activity" means each of them.

An OCEL log is refused if an event or object has no `id` or `type`, or if two events or two objects have the same `id`. A log in which no event belongs to a case is refused too.

## The figures

Two sets of events are used below:

- **Events of a case**: those that belong to at least one case.
- **Counted events**: the events of a case that are complete.

| Name | What it is |
|---|---|
| `cases` | The number of different cases that have an event, complete or not |
| `started`, `ended` | The earliest and the latest time among the events of a case, complete or not, in UTC. `null` if none has a time |
| `events_by_activity` | For each name of an event, the number of counted events. An event of several cases counts once. The names come in the order of their first counted event in the log |
| `activity_counts` | For each activity, by its `entity_id`, the number of counted events with one of its names. They come in the order in which the process names them. 0 means that no event has such a name, not that the activity did not run. If two activities have a name in common, both are left out, and `notes` says so. An activity without an `entity_id` is left out as well, and `notes` names it |
| `unmatched_activities` | The names among the events of a case, complete or not, that are the name of no activity of the process, in the order of their first event in the log |
| `without` | One entry for each `--without`, from the counted events. `of` is the number of cases that have the activity, and `cases` lists those of them that have no event of the missing one, before or after. They come in the order of their first event of the named activity in the log. The cases of one event are sorted by their id. An event of several cases counts for each of them |
| `decision_counts`, `unclear_counts` | See [the outcomes of a decision](#the-outcomes-of-a-decision) |
| `skipped_counts` | See [skipped activities](#skipped-activities) |
| `log_digest` | `sha256:` and the SHA-256 digest of the file, byte for byte |
| `notes` | See [the notes](#the-notes) |

A name after `--without` can be the `name` of an activity in the records. Then it stands for all names that the activity has in the log. Otherwise it stands for the events with exactly this name. If neither the records nor the log have it, the command stops.

## The outcomes of a decision

For each `--decision`, `decision_counts` has every outcome of the split with two numbers, such as `"Approved": [7, 8]`: how often it was taken, and how often the decision came up. `unclear_counts` says how many of these times the value does not tell what was decided. So the first numbers of all outcomes and the unclear times add up to the second number. To get the share of an outcome, divide its first number by the second one without the unclear times.

**How a value leads to an outcome.** Say an event `Run the release check` has the attribute `result` with the value `pass`, and the record of the split `REL-D1` has an outcome `Pass` with the test `Check result`, `equal`, `pass`. Three things bring them together. All names are compared exactly, like those of events:

1. `--decision REL-D1 result` says that the attribute `result` holds the value that the tests of `REL-D1` compare. The log and the records can have different names for it, as here, because you name both.
2. `Check result` is the `label` of a work output of the activity `Run the release check`. So the events of this activity show the decision, and `result` of any other activity is not read for it.
3. The value `pass` meets the test, so the outcome `Pass` was taken.

One decision can be read from one attribute only.

The numbers are found in four steps, always from the counted events.

### 1. Which events show the decision

- **If an outcome has a `test`**, the events of the activities that have the tested `input` as the `label` of one of their `work_outputs`. In an ordered process, only the activities from which the flow leads to the split, also by way of a loop.
- **If none has a test**, the events of the activities with a `followed-by` link straight to the split.

The value of an event is its attribute that `--decision` names. Only these events have a value: the same attribute of another activity, for example, is not read. An event of these activities without a value is left out of these counts, and `notes` counts it. It never takes the place of a value.

**The flow** is made of the `followed-by` links of all records in the folder, also of those that the process does not name. A step also leads to each activity that handles one of its exceptions (`exception-of` and `handled-by-activity`). A process is ordered if its `flow_style` is `ordered` or missing.

### 2. Which values count

A value counts if the split was reached with it. If a case has several values, each one is compared with the next one in the same case. The last value of a case always counts. An earlier one is **replaced**, so that it does not count, if the case did not pass the split before the next value.

**The order of the events in a case:**

1. If an event with a value has no time, all events of the case stay in the order of the log.
2. Otherwise they are put in the order of their times. Events of the same moment stay in the order of the log.
3. In the second case, an event without a time keeps its place if the events of the case that have one already stand in the order of time in the log, and it stands between two of them. Otherwise it is passed over: steps 2 and 3 do not see it.

**What an event after a value shows.** "Leads to" means by way of the flow, without passing the split on the way. Two activities **run beside each other** if they lie on two different ways of one parallel or inclusive split. A way ends before the first step that all ways of that split have to pass, whatever turn they take, before the process ends or comes back to the split. To find this step, only the `followed-by` links count, not the ways that an exception takes. It is usually the join. The way itself still includes the steps to which an exception leads. A way also ends where it comes back to the split, whether there is such a step or not. What several of its ways lead to before that lies on none of them. Two events run beside each other if this is so for an activity with the name of the one and an activity with the name of the other.

- An event between the two values shows that the case **passed the split** if the split leads to its activity, and the activity of the first value neither leads to it nor runs beside it. If several activities share the name of the event, each is judged by itself: all of them have to show it. If only some do, it is open. It is open as well if several activities share the name of the first value, and only some of them lead there or run beside it.
- Otherwise the activity of the next value decides. If the activity of the first value leads to it or runs beside it, the first value is replaced. It is replaced as well if that holds only for some of the activities with these names. If not, the first value counts, because only the split can have come between.
- An event whose name is no activity of the process shows nothing. It counts for no rule of steps 2 and 3, not even when it has the same moment as another event.

For example, a check runs before the split, and the split leads to a repair, which leads back to the check. Then `check, repair, check` in one case gives two decisions, and so does `check, check`, because the way back goes only by the split. If an exception of the check also leads straight back to the check, `check, check` gives one decision and one replaced value that is not sure, and `check, repair, check` still gives two. If two checks run beside each other and both give a value, the last value counts.

**Where the log does not show it,** the rule above still decides, but `notes` counts the first of the two values as not sure. Here "the split leads to a name" means that it leads to at least one activity with that name.

The first value is always not sure if

- the process is not ordered. Then the flow says nothing, and every value but the last one of a case is replaced; or
- one of the two values has no time, or the time of the first is not before that of the next.

If an event between the two shows the split, the first value is not sure if no such event lies between the two for certain. An event does so if its time is after the first value and before the next one. An event without a time does so if the events of the case that have one stand in the order of time in the log.

If no event between the two shows the split, the first value is not sure if

- it counts, and the split does not lead to the name of the next value;
- it is replaced, and the split leads to the name of the next value;
- it is replaced, and the activity of the first value leads to, or runs beside, only some of the activities with the name of the next;
- it is replaced, and it is open whether an event between the two shows the split;
- it is replaced, and another event of the case at the very moment of one of the two shows the split, or leaves it open. The two values themselves are no such events; or
- it is replaced, and the split leads to the name of an event that was passed over anywhere in the case.

**An event of several cases** is judged in each case. It counts if it counts in one of them, and it counts once. It is replaced only if it is replaced in all of them. It is not sure if it is not sure in one of them.

### 3. What else looks wrong in a case

The counts never change by this step. Each of these is only a line in `notes`, for a process that is ordered.

**The case went on another way.** This is a value that counts, where no event before the next value, or before the end of the case, shows the split, and at least one shows another way. That is an event of an activity

- to which the activity of the value leads,
- which does not lead to the split, and
- which does not run beside the decision. It does if the activity of the value leads to a parallel or inclusive split, one way of that split has the event, and another way leads to the decision and, without passing it, not to the event. So this ends where the ways meet. The ways are the `followed-by` links of that split.

If several activities share the name of the event, this has to be so for each of them, and each activity with the name of the value has to lead there. For the last point it is enough that one of those leads to the parallel or inclusive split.

**The case did not come to the decision.** This is the last value of a case, where no event after it shows the split or leaves it open, none shows another way, and an activity between the value and the split is missing. To see that, follow the flow from the activity of the value: through each activity that has an event which is not before the value, and through everything that is no activity. If both have a time, the times say whether it is before. If one has none, the order of the events in the case does, but only if the events of the case that have a time stand in the order of time in the log. An event that was passed over is never before the value. A parallel join lets through only if each step before it was reached to which the activity of the value leads. If several activities share the name of the value, follow the flow from each of them alone: it is enough if one comes to the split. If none does, `notes` counts the value. It does not if the split leads to the name of an event that was passed over.

If the event of a value belongs to several cases, `notes` counts it only if one of these two is so in every case where the value counts. If the first one is so in at least one of them, it is counted there, and otherwise as the second.

**The case passed the split more often than it has values.** The count is of logged values, not of decisions: `check, repair, check, go on` with a value at the first check only is one decision in `decision_counts`, though the case decided twice. `notes` counts the cases where the events show more passes than there are values that count. A case without any value can be one of them.

To count the passes, go through the events of the case in their order. Names that are no activity of the process are left out. An event shows a new pass if the split leads to every activity with its name, and

- if there are events since the last pass, that one included: one of them leads there only by way of the split. This means that it does not run beside this event, that each activity with its name leads to the split, and that none leads to an activity with the name of this event. Each event between the two has to run beside one of them.
- if there is none, so at the first event of the case: no activity with its name can be reached from the start of the process without passing the split. The start is each activity, event and decision point that the process names and that no step leads to. If the start does not lead to the split, there is no new pass.

For this note, a pass counts only if the order of the events is certain. The event has to be later than the one that leads there by way of the split. If several do, the last one is taken. If one of the two has no time, the events of the case that have one have to stand in the order of time in the log. At the first event of the case, no event with another name of an activity may have the same moment.

**The value says one way, and the case went another.** The way of an outcome begins at the step that its `target_id` names: by its `entity_id`, or by its address if the step has no `entity_id`. It leads on without passing the split again. `notes` counts the cases where an event after a value shows the split, lies on the way of at least one outcome, and not on that of the outcome that the value stands for. If several activities share the name of the event, one of them on the way is enough.

- The next value of the case is such an event too, if its time is after that of the value. Any other event has to lie between the two for certain, as in step 2.
- Only the first pass after the value is looked at: the events from that pass to the one before the next pass. The passes are counted as above, beginning at the value, but also where the order of the events is not certain.
- If the split has no `followed-by` link to the step of one of its outcomes, no case is counted here.

**Known limits.** In some kinds of process, a case that went as planned still gets a note. In the first kind the counts are right. In the other two, the count can also be too low. The first value is then counted as replaced, and as not sure.

- **Two decisions, one after the other, whose ways lead to the same step.** Say a check gives the value for both. The first split leads to the second one or to a repair, and both the second split and the repair lead to `Send`. Then `check, send` gets the note that the case went on another way, for the second decision: its flow alone also allows the way by the repair. The import does not compare the two decisions.
- **Two checks that run beside each other in a loop.** Both give a value, and the way back from the split leads to both. The second value can belong to the same round or to the next one. The import takes the same round. If the values of a round are missing in the log, two decisions can count as one.
- **A check that an exception repeats, and that a loop repeats too.** Say `check, review, check, review` stands in the log, and an exception of the check leads back to the check. Then the import takes the second check for a repetition by the exception, and counts one decision, though the review shows that there were two.

### 4. Which outcome the value stands for

If the outcomes have tests, and the `work_outputs` of the activity name the `allowed_values` of the tested output, the value has to be the same as one of them. Otherwise it stands for no outcome, whatever the tests say. Nothing is guessed: `Agrees` is not `agrees`. If activities with the same name both give the output, a value that one of them allows is enough, and if one of them names no allowed values, any value is.

Then each outcome of the split is held against the value. The default outcome is the one with `is_default: true`.

- An outcome with a `test` is met if the test holds.
- An outcome without a `test`, also the default one, is met if the value is its label. Blanks at the ends and capitals do not count.

If exactly one outcome is met, it was taken. If none is met, the default outcome was taken, but only if every other outcome has a test, and the value can be compared in every test. In all other cases the value stands for no single outcome. The same is true if the event has the attribute more than once with a value. An event with a value that is not allowed, or that stands for no single outcome, is counted in `unclear_counts`, and `notes` says which of the two it is. In step 2 it is a value like any other, so it can replace an earlier one.

| Operator | When the test holds |
|---|---|
| `equal` | The value is the same |
| `not-equal` | The value can be compared, and is not the same |
| `one-of` | The value is the same as one of the list. If it is not, it can be compared only if it can be compared with all of them |
| `less`, `greater` | The value is less or greater than the limit |
| `between` | The value is from the first limit to the second, both included |

How a logged value is compared depends on what the test holds. Blanks at its ends count only for a text:

| The test holds | The logged value |
|---|---|
| A number | Has to be a number, such as `12`, `-3.5` or `1e3`. Two whole numbers are compared exactly, others as floating-point numbers of 64 bits. The words `inf` and `nan` are no numbers |
| `true` or `false` | Has to be one of the two words, whatever its capitals. `less`, `greater` and `between` cannot be used |
| A date, such as `2026-12-29` | Has to begin with a date in this form. A time that follows has to be one that can be read, but its zone is not looked at: the date counts as it is written |
| Any other text | Has to be the same text, capitals and blanks included. A number or `true` in the log is compared as it is written. `less`, `greater` and `between` cannot be used |

Otherwise the two cannot be compared, and the test does not hold.

### When a decision is refused

The command stops with status 4 if:

- the process has no decision point with this `entity_id`, or `--decision` names it twice;
- it is not a split (`direction`), or not an exclusive one (`gateway_kind`);
- two outcomes have the same label. Capitals and blanks at the ends make them different only if both outcomes have a `test`;
- its tests compare more than one input;
- no activity shows the decision, or, in a process that is not ordered, several give the tested value;
- an activity that does not show the decision has a name in common with one that does.

## Skipped activities

`skipped_counts` says in how many cases an activity was left out, or came too late, although the process requires it. Nobody has to ask for it. It has one row for each activity that some later activity needs, by its `entity_id`, in the order in which the process names them:

| Name | What it counts |
|---|---|
| `case_count` | Cases that reached a later activity |
| `without_count` | Those of them that have no event of the activity |
| `late_count` | Those of them that have the activity only after a later one |
| `unclear_count` | Those of them where the log leaves a doubt |

Each case is in one of the last three at most. In all others the activity was done in time. A case goes into `without_count` or `late_count` only if nothing speaks against it. So these two can be too low, but `unclear_count` then shows it.

- **The first activity is never counted as skipped or late.** Line 6 below says why.
- **The records have to pass the Rust command `business-process check` first.** Wrong links, or splits that do not close, can make an activity look required that is not.
- **The list of `log_names` has to be complete.** The import trusts it: if a name is missing in it, cases with that name are counted as skipped. The only exception is the `name` of the activity itself.
- **Give the activities `log_names` if the log names other things in its own way.** If it names the start event in another way than its record, for example, each case has an unknown name. Without `log_names`, line 5 below then makes every case unclear.
- A process that is not ordered has no rows. An activity without an `entity_id` has none either.

### Which activities need another one

A later activity **needs** an activity if the flow leads from the start of the process to the later one, but no longer does when the activity is taken out. No activity needs itself. These steps are a start:

- each start event;
- each other step of the process that no step leads to;
- each step of the process that a step outside the process leads to.

Three rules say where the flow leads:

- It follows the `followed-by` links, and goes from a step to each activity that handles one of its exceptions.
- It passes a parallel join only if it reaches every step before the join to which links lead from the start with nothing taken out. At every other join, one step is enough.
- If the activity that is taken out has exceptions, the flow still goes on to the activities that handle them. The activity may have failed there, and left no event.

So an activity that is only on one way of an exclusive or inclusive split is needed by nothing after the ways meet. An activity on one way of a parallel split is needed by what follows the parallel join.

### Which cases reached a later activity

A case did if it has a counted event whose name belongs to an activity that needs the one in question. If several activities share the name, each of them has to need it. The first of these events, by its time, is called the **later event** below. Of several at the same moment, it is the one that stands first in the log.

**Shared names.** In this section, a name is shared if it belongs to several activities. The activities of a process that an activity is `decomposed-as` count here too, and so do those of a process inside that one. So if a step of a subprocess has the name of a later activity, its events do not show that the case reached the later activity. The activities outside the process from which the flow leads into it count as well, because a case can have begun there.

### Where the case belongs

The first line that fits decides:

1. **In time:** a counted event of the activity is before the later event for certain, and its name is not shared.
2. **Unclear:** the case has an event with a name of the activity, or with its own `name` even if its `log_names` lack that. The event can be complete or not. And one of these is true:
   - one of these events has a shared name, or the own `name` that the `log_names` lack;
   - one of them is not after the later event for certain;
   - none of them is complete.
3. **Unclear:** the records leave open whether the activity was needed. This is so if
   - the activity is a `subprocess`, or has a `decomposed-as` link, because its own steps may be in the log instead;
   - `--definition-version` names an older version than the records have;
   - the activity, or a step that the flow reaches without it, has an exception that no activity handles. This can also be a step that runs beside the activity;
   - the process itself has an exception, handled or not. In the last two cases, the records do not say how the case went on.
4. **Unclear:** the log has an event of no case, complete or not, with a name of the activity or with its own `name`. It may belong to this case. It does not count if one of these is true:
   - It is after the later event for certain.
   - It is before every event of the case for certain, and the case has a counted event of an activity that this activity needs, before the later event for certain. If the name of that event is shared, this activity has to need each activity that has it. Without such an event, the case may have begun with the event of no case.
5. **Unclear:** the case has an event, complete or not, with an unknown name, and the activity has no `log_names`. The event may be the activity under another name. With `log_names`, a person has said which names it has. A name is unknown if it is no name of an activity of the process in the log, and not the `name` of one of its events or decisions. So the own `name` of another activity is unknown too, if the `log_names` of that activity lack it.
6. **Unclear:** the log may not show this activity for the time of the case. It does show it only if both of these are true. Here only events of the activity count whose name is not shared:
   - The log has a counted event of the activity in any case, and after it for certain, but before the later event for certain, this case has a counted event of an **earlier activity**. That is one which the flow reaches without the activity in question, and which leads to it. If the name is shared, each activity that has it has to be one.
   - The log has a counted event of the activity, in any case, that is after the later event for certain. It can be one of this case.
7. **Late:** the case has an event of the activity.
8. **Skipped:** the case has none.

Line 6 is there because a log can begin in the middle of a case, lack older events of one kind, or lose a name when someone renames it. So the first activity of a process is never counted as late or skipped, and neither is one that the log no longer shows after the case.

The last cases of every log are often unclear for this reason, because the activity has not come again yet. To settle them, export a longer period and count again: once a later case shows the activity, the earlier ones are clear. The same holds for the first cases, if the log can begin earlier. If the activity really is no longer done, no log settles it, and a person has to say so.

### What is certain about the times

One event is before another **for certain** if both have a time, the times differ, and both have a zone or neither has one. A time can also be too short to tell: a date alone is certain only against another day, a time without minutes only against another hour, and a time without seconds only against another minute.

In line 1 there is a second way, for events without a time. If one of the two events has no time, or neither has one, it is enough that the event of the activity stands before the later event in the log, and that the events of the case that have a time stand in the order of time in the log.

Two things can leave open which of the events of later activities is the first:

- **One of them has no time.** Then the later event is the one that stands first in the log. Only the second way of line 1 can make the case in time, also if both events have a time. Otherwise the case is unclear.
- **Some of their times have a zone, and others have none.** Then the case is unclear.

**Known limits:**

- Without a zone, the hour that comes twice when the clocks are set back cannot be told apart. An activity that was done in this hour can be counted as late.
- An event of no case can be the activity of a case, done after the later event. That case is then counted as skipped, though the activity came late.
- Only the first later event counts. If a loop brings a case back to the activity, nobody looks whether it was done again.

## The notes

`notes` has one line for each of these that the log has. A line that names values names the ten most frequent ones, and then how many others there are. The record holds these lines too, so look at the values before you share it. Each line has the number and what is counted, such as `2 events of no case, left out`. A line about a decision begins with its `entity_id`.

| The line says | What is counted |
|---|---|
| `event without an activity name, left out` | XES events without a `concept:name`, also outside a trace |
| `trace without a name, each counted as a case` | XES traces without a `concept:name` that have an event with a name |
| `trace with the name of an earlier one, counted as the same case` | XES traces, without the first one of each name. Traces without an event that has a name are not among them |
| `trace without an event that has a name` | XES traces that are no case for this reason |
| `link from an event to an object that the log does not hold` | OCEL links, of whatever type |
| `object of type … without an event` | OCEL objects of the case type that no event links to |
| `event of no case, left out` | Events that belong to no case |
| `event of a step on the way, such as a start, left out of the counts` | Events of a case that are not complete |
| `event without a time that can be read, so not seen in started and ended` | Events of a case, complete or not |
| `event with a time without its zone, read as UTC` | Events of a case, complete or not |
| `event of several cases, counted once` | Counted events of more than one case |
| `event where … has no value, left out of its counts` | Counted events of step 1 without a value |
| `event where … has a value that stands for no single outcome, counted as unclear` | Values that count by step 2, but stand for no single outcome by step 4 |
| `event where … has a value that the records do not allow, counted as unclear: …` | Values that count by step 2, but are not allowed by step 4. Each value is named, with how often it came |
| `case where only the default outcome is left, because no test names the value: …` | Cases where a value led to the default outcome only because no test was met. Each value is named, with how often it came. If the records name the allowed values, there is no such line |
| `event whose value was given again before the decision, so only the last one counts` | Replaced values |
| `event where the log does not show whether the decision was made before the value was given again` | Values that are not sure, replaced or not |
| `event after which the case went on another way, so perhaps no decision was made` | Values of step 3 |
| `event after which the log does not show that the case came to the decision, so perhaps none was made` | Values of step 3 |
| `case that went on the way of another outcome than the value stands for` | Cases of step 3 |
| `case that passed the decision more often than it has values, and only the values are counted` | Cases of step 3 |
| `no event shows an outcome` | Without a number: the decision never came up, or was unclear each time |
| `the name '…' belongs to several activities, so these are not counted: …` | Without a number: the activities are left out of `activity_counts` |
| `activities without an entity_id, which are not counted: …` | Without a number: the names of the activities. They are left out of `activity_counts` |
| `the runs followed version …, but were counted against a newer one` | Without a number: `--definition-version` names an older version than the records have. Its activities and its flow may have been others |

## The record

With `--out`, the command writes a new `process-run` record. It holds the figures that the ontology has fields for: `case_count`, `started`, `ended`, `log_format`, `log_ref`, `log_digest`, `definition_version`, `activity_counts`, `decision_counts`, `skipped_counts`, and `unmatched_activities`.

- `decision_counts` has the times that a decision came up as `count`, the unclear ones as `unclear_count`, which is left out if there are none, and the times that each outcome was taken as `count` in `outcome_counts`. A decision that you did not ask for is not in it.
- `definition_version` is there only if you give `--definition-version`. It has to be the version that the record of the process has, written in the same way, or an older one. An older one can be told only if both are numbers divided by dots or hyphens, perhaps after a `v`. Otherwise the command stops, because the checks would refuse the record.
- The text of the record has tables: the events by name, how often each outcome was taken, the skipped activities, and the cases without an activity. `discovery_settings` says how the counts were made, and holds the notes.
- The record names no case, because a case may identify a person. The output on the screen does.
- The `id` is made from the digest of the log, the process and the `entity_id`, so the same three always give the same `id`.
- It has no `run_outcome`. Add one yourself if you want it.

## Exit status

| Status | Meaning |
|---|---|
| 0 | Counted, and `notes` is empty |
| 1 | Counted, and `notes` names something that was left out or looks wrong |
| 2 | Wrong use |
| 3 | The file for the record is already there. It is not replaced |
| 4 | The log, a record or an option could not be used. The message says why, and what to do |
| 5 | Writing failed. If that was only the output, for example to a closed pipe, the record is there |
