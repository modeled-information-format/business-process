---
id: 0c0de0a4-5a5b-4f0e-9d1c-7b8f2f6c1e35
type: semantic
created: '2026-12-30T12:00:00Z'
title: "What compare finds, and how"
---

# What compare finds, and how

`business-process compare` holds the records of one process, as one source states it, against other definitions of the same process and against the summaries of its runs. Each difference that is sure becomes a `source-disagreement` record, for a person to settle. What is not sure is only listed. The command decides nothing: it does not say which source is right.

```text
business-process compare <FOLDER> [--process <ID>] [--with <ID>]... [--same <ID> <ID>]... [--rest-differs] [--out <NEW FOLDER>]
```

| Option | Meaning |
|---|---|
| `<FOLDER>` | The folder with the records. Its subfolders are read too. The records have to pass `business-process check` |
| `--process <ID>` | The `entity_id` of the definition that the others are held against. Needed only if the folder holds several definitions |
| `--with <ID>` | Another definition to compare. Repeat it for more. Without it, these are all definitions with the same `process_key`, but not those with the `model_state` `to-be` or the status `retired` |
| `--same <ID> <ID>` | A person says that these two records, one of each side, are the same step, decision, event, exception, rule, role or system. Repeat it for more |
| `--rest-differs` | A person says that what is still left on both sides is not the same under other names |
| `--out <NEW FOLDER>` | Also writes the new disagreements as records into this folder. It is made only if there are any |

The runs are all `process-run` records with a `run-of` link to the first definition. Every definition and run other than the first definition is called an **other source** below.

## The output

A difference is **sure** if the records alone show it. If it could also be the same thing in other words, or if the import of a log left it open, it is **not sure**.

The output is JSON with four lists:

| List | What one entry is |
|---|---|
| `disagreements` | A sure difference that no record holds yet: its `kind`, `name`, `elements`, `suspected_cause` and `claims`, as in the record |
| `not_sure` | Something that may be a difference: the `elements`, and `why` it is open. What a person has to decide comes first. Names that only lack a match come last, together in `lists`, sometimes with [`suggestions`](#suggested-pairs) |
| `already_recorded` | A sure difference that a record of the folder holds already. See [the same difference again](#the-same-difference-again) |
| `not_compared` | What the command passed over: `why`, the `count`, and the `elements`. See [what is not compared](#what-is-not-compared) |

After the JSON, one line on the standard error output gives the number of entries in the first three lists, and the sum of the counts in the last one. So the number of what was not compared is on the screen even if there is no disagreement.

`elements` has the `entity_id` of each record that the entry is about, on all sides. The order of the files changes nothing.

## Which records are the same

Two definitions are compared record by record. These belong to a definition: what it names with `has-element`, each `process-exception` with an `exception-of` link to the definition or one of its steps, and each `process-rule` that is about the definition, a step or an exception, by a `governs-work` link or in `applies_to_ids`. `read-back` takes the same ones. What no longer holds, so has the status `retired` or `superseded`, is not compared. Neither are joins, nor parallel and inclusive splits, because sources seldom state them as such. They count only for the order.

A record that both definitions name is the same on both sides. Two records are the same if a person says so with `--same`, or if both have the same type and the same name. Capitals and the number of blanks do not count. If one side has a name twice, that name matches nothing. The command never guesses from names that are only alike.

**What is left** is looked at in three groups: activities, decisions and exceptions together, then events, then rules.

- If only one side has something left in a group, each of these is a disagreement.
- If both sides do, all of it is one entry in `not_sure`, because it may be the same work under other names. `lists` has the names of each side. Look at both, and at the suggested pairs. Name each pair that is right with `--same`. If the rest is really different, add `--rest-differs`.

### Suggested pairs

Where both sides have something left, the entry can have `suggestions`: pairs that are probably the same, the most likely first. Each has the two `entity_id` in `same`, ready for `--same`, and says in `why` what speaks for it.

**A suggestion is only a hint. It is no result.** It changes nothing in the other lists or in the exit status, and it can be wrong: two names can have most words in common and still mean opposite things. Only a person can say that two records are the same.

A pair is suggested only if both have the same type. It counts

- the words that both names have, up to 1000. A word that many of the names left have counts less. Words count as the same if their first five letters are. The figure is the middle of two: how much of all words are in common, and how much of the shorter name. For a rule without a name, its `statements` count;
- 300 for a step that has a match and comes straight before both, and 300 for one that comes straight after both.

From 600 on, the pair is likely. So two names that share only small words, such as "Is it approved?" and "Is it paid?", are no pair by that alone. If both definitions are ordered, up to 200 more for a similar place in the process decide which of several pairs is the best. Within one entry, no record is in two suggestions. With several other definitions, there is an entry for each.

## What is compared with another definition

| `disagreement_kind` | What differs |
|---|---|
| `missing-element` | The other source does not have a record that the first definition has |
| `extra-element` | The other source has one that the first definition does not have |
| `order` | See [the order](#the-order) |
| `performer` | Who does an activity (`activity-performed-by`) or takes a decision (`decided-by`) |
| `condition` | The outcomes of a decision |

**Performer.** The names are compared as above. A role or system is the same if it is one record, has the same name, or was named with `--same`, also over several pairs: if A is B, and B is C, then A is C. If one side names nobody, or its name is `Not stated in the sources`, there is no difference, but an entry in `not_compared`. A difference is sure if one side knows both names, for any of its work, or if one side names only roles and the other only systems. Otherwise it is not sure, because one role can have two names.

**Condition.** Outcomes are the same if their labels are. Labels that only one side has are a disagreement. If both sides have labels left, that is not sure. For the same outcome:

- It is a disagreement if it leads to different steps, and each of the two steps has a match on the other side.
- It is a disagreement if both have a `test` with the same `input`, the tests do not mean the same, and all their values are numbers, dates, or true and false.
- Other tests that do not mean the same are not sure. So are conditions in different words, also if the two tests mean the same: the words can say more than the test, such as a limit. Whether two wordings mean the same is for a person to say.
- If only one side says when the outcome applies, there is no difference, but an entry in `not_compared`.

**Rules** with different `statements` are not sure, for the same reason.

### The order

It is compared if both definitions are ordered (`flow_style`), for each two records that both sides have, other than rules and exceptions. Only the `followed-by` links count, not the ways that an exception takes. Each side says one of these:

- One comes before the other: it leads there, and no way leads back.
- They run at the same time: they lie on two ways of a parallel or inclusive split, as [import-log](import-log.md#2-which-values-count) has it.
- Neither: a loop has both, or no way leads from one to the other.

If the two sides say different things, and neither says the last one, it is a disagreement. If one of them says the last one, or one has a loop and the other no way, it is not sure. Pairs that have a record in common are one entry. So a step that was moved past three others gives one disagreement, not three.

## What is compared with runs

A log shows neither who decides, nor why. So a run is only held to two things, from its `skipped_counts`:

| `disagreement_kind` | When |
|---|---|
| `missing-element` | `without_count` is above 0 |
| `order` | `late_count` is above 0 |

What the import left open stays open. These are in `not_sure`:

- an activity with an `unclear_count` above 0 in `skipped_counts`, or a decision with one in `decision_counts`;
- the activities with a count of 0, in one entry, because their events may have another name in the log;
- the names in `unmatched_activities` that are not the name of an event or a decision of the process, in one entry, because each may be another name of a known activity. If one is, add it to the `log_names` of that activity, and import the log again;
- a run without `skipped_counts`. Import the log again to get them;
- every difference of a run that followed another version than the definition has now.

**A run of an automation** has an `automation_id`, and [`replay`](automate.md#hold-a-run-against-the-records) writes it. Each of its `departures` is a disagreement about the work that the automation does:

| Reason of the departure | Kind |
|---|---|
| `forbidden`, `not-permitted` | `extra-element` |
| `out-of-order` | `order` |
| `unfinished` | `missing-element` |
| `approval-needed` | `performer` |
| Any other | `condition` |

Cases without an end, and cases that began with other records, are named in `not_sure`. Such a run says nothing about the other steps of the process, so these are in `not_compared`.

## What is not compared

Empty lists do not mean that the sources agree in everything. `not_compared` names what the command passed over. It does not change the exit status, because every process has some of it. So read it before you say that two sources agree.

| `why` | What it is about |
|---|---|
| `` `<name>` of <kind> is not the same, or only one side states it `` | A field or a link that no rule on this page covers, such as `handling` of an exception, or `purpose` of the process. The `count` is the number of pairs |
| what a rule is about is not the same | Two rules that match, but are about other steps |
| what a rule is about is not in the same order | The same steps, but turned around, in a rule whose `order_template` says which one comes first |
| only one of two rules says in which order it takes the steps | One lists them in `applies_to_ids`, the other names them only by links |
| only one side says who does it | The other side names nobody |
| one side leaves open who else does it | It names somebody, and also has `Not stated in the sources` |
| the two sides do not say in the same way when an outcome applies | One side has no condition, or has words where the other has a `test` or calls it the default |
| an outcome leads to a step that has no match or is not compared | Where it leads cannot be held against the other side |
| an outcome does not say where it leads | It has no `target_id` that a `followed-by` link of the decision leads to |
| at least one of the two has no fixed order … | See [the order](#the-order) |
| joins, and parallel and inclusive splits, count only for the order | These records themselves |
| they no longer hold, … | Records with the status `retired` or `superseded`, and rules that are only about a retired exception |
| records of the type … are not compared | Something else that a definition names with `has-element` |
| a log shows only whether and when an activity was done | The decisions, events, exceptions and rules of the first definition, if there is a run |
| the summary of a run has no row in `skipped_counts` for them | Activities that the import did not judge |
| a row in `skipped_counts` names an activity that is not compared | The run |
| these definitions were not named … | Other definitions in the folder |
| these runs follow another definition than the first one | Runs that were not looked at |
| they belong to no process definition | Exceptions and rules that no definition in the folder has |

The `name` of a record other than the process is never listed: it decides which records match, or a person matched them. These fields never count either, because they are about the record and not about the process: `entity_id`, `process_key`, `definition_version`, `model_state`, `display_order`, `evidence_level`, `status`, `confirmations` and `log_names`.

## What a disagreement needs

Each side needs evidence in the folder: for a definition, the `evidence-item` records that the element names with `evidenced-by`, and for a run, the run itself. If a source does not have the element, the evidence of its definition counts. If a side has none, the difference is not written, but is in `not_sure`.

If several sources differ from the first definition in the same way, they are one disagreement with several claims.

**The claims** are first those of the first definition, one for each source behind its evidence, then those of the others in the order of their `entity_id`. A claim about a record that a source has holds the exact quote, if there is one. A claim about the order, or that a source does not have something, stands once and has no quote. If it rests on `--same` or `--rest-differs`, it says what a person stated.

**The suspected cause** comes only from the records:

- `variant`, if all the other sources in it are definitions that a `variant-of` link joins with the first one, in either direction;
- otherwise `workaround`, if a `process-exception` with that `exception_kind` is one of the elements, or is an `exception-of` one of them;
- otherwise `unknown`.

## Keep and settle the new records

1. Move the new files into the folder with the records. Otherwise the next comparison reports the same differences as new.
2. Every new record is `open`. To settle one, set `resolution_state` to `resolved` or `accepted-as-variant`, write the answer in `resolution` and the day in `resolved_on`, and add a `decided-by` link to the role that decided. `business-process check` reports a settled record without that link.

## The same difference again

A difference that a `source-disagreement` record of the folder holds is not written again. Such a record is

- one that this command made for the same question. If the first definition was another one then, a missing element is an extra one now, and is written again. So always name the same first definition.
- one that a person made, of the same kind. It disputes all the elements of the first definition, or at least one of another source if the first one does not have it, and its evidence comes from one of the same runs or sources. If several differences fit one such record, an entry in `not_sure` says so, because it may hold only one of them.

If several records hold it, the one that this command made for the question counts, or else an open one, or else the one that was settled last. The entry has

- `record` and `state`, the `entity_id` and the `resolution_state` of that record;
- `new_evidence`, the evidence that the record does not name yet;
- `newer_runs`, the runs that still show the difference, although they ended after the day in `resolved_on`. If the record is settled without a day, these are the runs that it does not name. An open record has none.

So a settled disagreement that comes back is visible, but gives no second record. If another definition shows the difference too, and the record does not name that source, its evidence is in `new_evidence`, and the exit status is 1. Add it to the record.

## The new records

The `id` and the `entity_id` of a record are made from its kind, what it asks, and the addresses of the first definition and of the elements that this one has. So the same difference always has the same ones. The `entity_id` is `DIS-` and eight hexadecimal characters.

## Exit status

| Status | Meaning |
|---|---|
| 0 | No difference to look at: no new disagreement, nothing that is not sure, no settled disagreement with newer runs, and no other source that shows a recorded one. `not_compared` can still have entries |
| 1 | There is something to look at |
| 2 | Wrong use |
| 3 | The folder for the records is already there. Nothing is written into it |
| 4 | A record or an option could not be used. The message says why, and what to do |
| 5 | Writing failed. If that was only the output, for example to a closed pipe, the new records are there. Otherwise none is left |
