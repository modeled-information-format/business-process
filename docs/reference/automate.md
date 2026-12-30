---
id: d9229d56-c3b3-4a56-85ae-d72f25195997
type: semantic
created: '2026-12-30T22:00:00Z'
title: "How an activity is automated from its record"
---

# How an activity is automated from its record

Four commands take an activity from its record to a controlled automation. No model decides anything in them. The control sheet is the `automation-specification` record of the automation.

| Step | Command | What it gives |
|---|---|---|
| 1 | `assess` | Whether to automate the activity, with reasons |
| 2 | `generate` | Instructions, workflow and tests, from the approved control sheet |
| 3 | `check-action` | Whether the automation may do one action now |
| 4 | `replay`, then `compare` | What the automation did that was not approved, as records |

**None of them carries out the work.** A runner of this repository will do it, and it is not built yet. Until then, a program that does it reads `workflow.json`, asks `check-action` before each action, and keeps the log. Such a program has to do nothing if it gets any other status than 0. Nothing here can stop a program that does not ask. Give it only the access that the control sheet permits.

Each command takes the folder with the records. `generate`, `check-action` and `replay` also take `--automation <ID>`, the `entity_id` of the control sheet, and `--ontologies <FOLDER>`, which is `.mif/ontologies` if you leave it out.

## Assess an activity

```text
business-process assess <FOLDER> --activity <ID> [--out <NEW FILE>]
```

The answer is one of `keep-with-person`, `simplify-first`, `assist` and `automate`. The strongest advice wins, in this order, and `reasons` names what in the record led to it. `--out` writes it as an `automation-assessment` record. A person decides whether to follow it.

## Fill the control sheet

A control sheet with the status `approved` or `running` needs an assessment of the same work, an owner, a link to the work, test cases, and the first three of these fields. The other two are optional. The [ontology](../../ontologies/business-process.ontology.yaml) says how to write each one.

| Field | What it says |
|---|---|
| `tool_rules` | For each entry of `permitted_actions` and `forbidden_actions`, the exact tool and operation. A permitted one says in `effect` whether it changes nothing (`none`, `read`), makes a `draft`, or makes a change that counts (`commit`). Only `commit` needs an approval and the `duplicate_key`. Without `effect`, the operation counts as `commit` |
| `workflow_steps` | The operations in their order, with what each needs and gives |
| `approval` | Whether a role approves, which one, and above which limit |
| `stop_rules` | When to stop, or to give the case to a person: a value of the case, or a number of failures in some minutes. **Without them, only a person stops the automation** |
| `duplicate_key` | The inputs that show that the same work was done before. **Without it, nothing stops the same change from being made in two cases** |

## Generate the files

```text
business-process generate <FOLDER> --automation <ID> (--out <NEW FOLDER> | --check <FOLDER>)
```

| File | What it holds |
|---|---|
| `instructions.md` | What a person, a program or a model has to know to do the work |
| `workflow.json` | The steps, permissions, approvals and stop rules, for the program that carries them out |
| `tests.json` | In `controls`, a log and an action for each rule, with the answer that `check-action` has to give. In `whole_cases`, the test cases of the control sheet, which need the tools. In `not_tested`, the tests that could not be made, for example because two stop rules get in the way of each other. Look at these rules yourself |

[The files of the Tidepool example](../../fixtures/tidepool-release/expected/automation/instructions.md) show the form.

Each file names the process, its version, and `made_from`, a digest of the records behind it: the control sheet, its assessment, the work, and the definition with its elements, exceptions and rules. The same records always give the same bytes. If one of them changes, `--check` ends with status 1. Then a person looks at the change, and approves the control sheet again. A change of its status from `approved` to `running` does not count.

Nothing is written if the control sheet is not approved, the process has another version now, the work is not `confirmed`, the assessment advises against it, nothing in the process leads to the work, or `business-process check` finds a problem.

## Check an action

```text
business-process check-action <FOLDER> --automation <ID> --log <FILE> --action <FILE>
```

The action is a JSON object with `at`, `case`, `tool`, `operation` and `inputs`. The log has one such object in each line, the oldest first, with `event`. What is about an action, from `begun` to `denied` in this table, has its `tool`, `operation` and `inputs` too, except that `refused` can do without. If there are no inputs, write `{}`:

| Event | When to write it |
|---|---|
| `started` | A case begins. Also `after`, the `entity_id` of the step that it comes from; `outcome`, if that is a decision; `known`, what is known about the case; and `made_from`, from `workflow.json` |
| `begun` | Before each action that is allowed. If the program dies then, the log still shows that a change may have been made |
| `done`, `failed`, `timed-out` | After it. `done` has `outputs` |
| `refused` | An action was not allowed, and was not done. Also the `why` of the answer. A refusal without it counts for the stop rules about a value, even if the value was invented |
| `approved`, `denied` | Somebody decided on this action, with exactly these `inputs`. Also `role` |
| `stopped`, `resumed` | A person stopped the automation, or started it again: one case, or everything if there is no `case` |
| `handed-over`, `finished` | The case is over |

A refusal says `why`, and in `then` what to do:

| `why` | What is wrong | `then` |
|---|---|---|
| `not-approved`, `faulty-records` | The control sheet is not approved, its work is no longer confirmed, its assessment advises against it or is of other work, or the records have a problem | `stop` |
| `out-of-date` | The process has another version, or the records changed after the case began | `stop`, or `hand-over` for that case |
| `forbidden`, `not-permitted` | A rule forbids the operation, or none permits it | `leave-out` |
| `stopped` | A person stopped it | `stop` |
| `not-started` | The log does not have the start of the case | `leave-out` |
| `case-ended`, `wrong-start` | The case is over, or came from a place that does not lead here | `hand-over` |
| `half-finished` | A change began, and nobody knows whether it was made | `hand-over` |
| `out-of-order` | It is not the next step, or a change that is no step | `leave-out` |
| `missing-input`, `not-allowed-value` | An input is missing, or the process does not allow its value | `hand-over` |
| `unknown-input` | Nothing in the case gave this input, neither `known` nor the `outputs` of a step, and it is no result of the work. It may be invented. A result is one of the `work_outputs`. The result of a decision has the name of the decision, and its values are the labels of the outcomes | `hand-over` |
| `other-value` | The case has another value for this input. A result that a step used is a value of the case from then on | `leave-out` |
| `stop-rule` | A stop rule holds. One that says `stop` holds for all cases until the log has `resumed` without a `case`. Before a change, also a rule that cannot be tested, because nobody knows the value | As the rule says. `hand-over` if it cannot be tested |
| `duplicate` | The same work was done before | `hand-over` |
| `approval-needed` | The role has not approved exactly this | `ask` |

The check believes the log. So only the program that carries out the work may write it, never a model. If two programs run at the same time, they need one log, and only one may check and act at a time.

## Hold a run against the records

```text
business-process replay <FOLDER> --automation <ID> --log <FILE> [--case <CASE>] [--out <NEW FILE> --id <ID>]
```

Each action that the log shows as begun or done is held to the rules of `check-action`, at the point where it was done. An action that ended with other inputs than it began with is checked with those too. `departures` lists those that should have been refused, with the reason and the number of cases. The reason `unfinished` means that a case was finished without this step.

Cases without an end are counted in `open_case_count`. Cases that began with other records are only counted, in `other_records_count`, because these records are no longer there.

`--out` writes a `process-run` record. It names no case, because a case may identify a person. Move it into the folder and run [`compare`](compare.md): each departure becomes a `source-disagreement` record, which a person settles.

## Statuses

| Status | `assess` | `generate` | `check-action` | `replay` |
|---|---|---|---|---|
| 0 | Done | Done, or up to date | **Allowed** | All as approved |
| 1 | | Out of date | Refused | Something was not, or cannot be told |
| 2 | Wrong use | Wrong use | Wrong use | Wrong use |
| 3 | The file is already there | The folder is already there | | The file is already there |
| 4 | A record cannot be used | The automation is not ready, or a record cannot be used | Something cannot be read, so the action is not allowed | A record or the log cannot be used |
| 5 | Writing failed | Writing failed | Writing failed, so the action is not allowed | Writing failed |
