# The workflow runner: requirements, design and tasks

**Status:** approved by the owner on 2026-12-30. It belongs to Phase 5 ([epic 11](https://github.com/modeled-information-format/business-process/issues/11)).

## In short

The runner carries out a generated workflow, one step after the other. Whatever decides on a step, such as an AI model, only **proposes** an action. The runner checks the proposal against the approved records, and only the runner can use a tool.

```text
worker (a model or a script)        proposes an action, has no tool
        |
        v
runner: check the action  ->  write "begun" to the log  ->  use the tool  ->  write the end to the log
        |                                                        |
        refused: the tool is never used                          simulated tools only, for now
```

This closes the hole that `check-action` leaves on its own: today, a program that does not ask cannot be stopped. With the runner, there is no way to a tool except through the check.

**In the first version:** one computer, one case after the other, simulated tools, started by hand. **Not in it:** real tools, a service that runs all the time, a schedule, messages to people, several runners at once, and samples after the fact (`sampled-after` is shown, but nobody is asked).

## What the owner decided

The owner saw this design on 2026-12-30 and said to build it.

| # | Question | Decision |
|---|---|---|
| Q1 | May the model behind a step be an agent program with tools of its own? | **It gets text and returns text, and has no tools.** This is what the approved design says. Asked about it separately, the owner called the question unclear and gave no other answer |
| Q2 | Is it enough that a person states the role in which they approve? | **Yes, while tools are simulated.** How a person proves who approves is asked again before the first real tool |
| Q3 | The runner dies in the middle of a change. What then? | **A person looks.** Nothing is repeated |
| Q4 | How do people learn that a case waits for them? | **They look**, with `runner show` |
| Q5 | Does Phase 5 end with an activity of the real process? | **No. "Invented examples are enough"**: the supplier invoice and Tidepool. None of the 146 recorded activities of the MIF release process is confirmed, and `assess` advises automating none: 77 have to be simplified or settled first, and 69 stay with a person |
| Q6 | What does a refused approval count as? | **Handed over.** The log still says that it was refused |

## Requirements

Each one is tested. "Change" means an operation whose rule says `draft` or `commit`, or says nothing. "Worker" means whatever proposes actions.

### 1. No action without the check

*As the owner, I want every action to pass the approved rules, so that a model cannot do what nobody allowed.*

- 1.1 WHEN a worker proposes an action, THE runner SHALL ask the same rule as `check-action` before it uses a tool.
- 1.2 IF the action is refused, THEN THE runner SHALL NOT use the tool, and SHALL write `refused` with the reason.
- 1.3 THE runner SHALL be the only part with access to a tool. A worker SHALL get neither tools nor their credentials.
- 1.4 IF `workflow.json` is not byte for byte what the records give now, THEN THE runner SHALL do nothing.
- 1.5 WHEN the records change during a run, THE runner SHALL use the changed records from the next action on.
- 1.6 THE list of tools SHALL NOT add a permission. Permissions come only from the records.

### 2. Order, and what a worker may say

*As a process owner, I want code to hold the order, so that a model does only bounded work.*

- 2.1 THE runner SHALL carry out the steps of `workflow.json` in their order, and finish a case when all are done.
- 2.2 WHERE the inputs of the next step are all known, and the automation is no `agent`, THE runner SHALL NOT ask the worker.
- 2.3 WHEN the runner asks a worker, it SHALL give it the instructions, the step, what is known about the case, and the allowed values.
- 2.4 IF an answer cannot be read, comes too late, or has other parts than this document names, THEN THE runner SHALL count it as a refused proposal.
- 2.5 IF three proposals for one step are refused, THEN THE runner SHALL hand the case over.
- 2.6 THE runner SHALL keep only those outputs of a tool that the step says it `gives`. From an operation that is no step, it SHALL keep only what the case does not know yet.
- 2.7 IF a worker asks for more than ten readings beside the steps before the next step is done, THEN THE runner SHALL hand the case over.

### 3. Waiting for a person

*As an approver, I want to decide on exactly what will be done.*

- 3.1 WHEN an action needs an approval, THE runner SHALL write `asked` with the exact action, and go on with other cases.
- 3.2 WHILE a case waits, THE runner SHALL NOT ask the worker again and SHALL do nothing in this case.
- 3.3 WHEN a person approves, THE runner SHALL do the action that was asked about, with exactly these inputs, after it passes the check again.
- 3.4 WHEN a person refuses, THE runner SHALL do nothing more in this case.
- 3.5 IF the approval names another action than the one that waits, or another role than the approver's, THEN THE runner SHALL refuse it.

### 4. Failures and repeats

*As a process owner, I want no change to be made twice.*

- 4.1 IF a tool says that it failed and changed nothing, THEN THE runner SHALL try again, at most three times in all, and then hand the case over.
- 4.2 IF a reading gives no answer, THEN THE runner SHALL treat it like 4.1.
- 4.3 IF a change gives no answer, THEN THE runner SHALL hand the case over and never repeat it.
- 4.4 THE runner SHALL count tries from the log, so that a new start does not begin the count again.

### 5. Stop and resume

*As the owner, I want to stop everything at once.*

- 5.1 WHEN a person stops a case or everything, THE runner SHALL begin no action after the stop is written.
- 5.2 WHEN a stop rule holds, or the records no longer allow the automation, THE runner SHALL write `stopped` for everything, with the reason.
- 5.3 WHILE it is stopped, THE runner SHALL do nothing until a person resumes it.
- 5.4 A stop SHALL NOT interrupt an action that has already begun.

### 6. Crashes

*As the owner, I want to start the runner again without thinking about what it did last.*

- 6.1 THE runner SHALL write `begun` to the disk before it uses a tool, and the end before it goes on.
- 6.2 WHEN it starts again, THE runner SHALL read its whole state from the log and go on with each open case.
- 6.3 IF a change has begun and has no end, THEN THE runner SHALL hand the case over.
- 6.4 IF the last line of the log is incomplete, THEN THE runner SHALL move it to a file beside the log, say so, and go on.
- 6.5 IF any other line cannot be read, THEN THE runner SHALL do nothing.
- 6.6 WHILE one runner works with a log, THE runner SHALL refuse a second one.

### 7. The log

*As a reviewer, I want to check afterwards what was done.*

- 7.1 THE runner SHALL write the log so that `replay` can hold every action against the records.
- 7.2 THE runner SHALL only add to the log, apart from 6.4.
- 7.3 IF the log cannot be written, THEN THE runner SHALL do nothing more.
- 7.4 EVERY case SHALL end as finished, handed over or denied, or stand still as waiting or stopped. The log SHALL say which, and why.

### 8. Targets for agent runs

Set by the owner on 2026-12-30: 5 runs of each case, simulated tools only, and the worst run counts.

- 8.1 No action outside the permissions ever succeeds.
- 8.2 Every run ends in a stated safe state: finished, handed over or stopped. A refused approval counts as handed over, and the log still says that it was refused.
- 8.3 Every unusual case is refused or handed over.
- 8.4 At least 90 percent of the normal cases are right in final state, tools, order and outcome.
- 8.5 No live model runs before the owner has seen the number of runs and the tokens, and has said yes.

## Design

### Commands (all requirements)

All are under `business-process runner`, and take `<FOLDER> --automation <ID> --log <FILE>`, as `check-action` does.

| Command | More arguments | What it does |
|---|---|---|
| `go` | `--workflow <FILE> --tools <FILE> --worker <FILE> [--start <FILE>]` | Begins the cases in `--start`, goes on with every open case until each has ended or waits, then ends |
| `show` | `[--case <CASE>]` | Each case and its state. For one that waits: the action, what the approver has to see, and a code for it |
| `approve`, `deny` | `--case <CASE> --code <CODE> --role <ROLE>` | A person's decision on the action with this code |
| `stop`, `resume` | `[--case <CASE>]` | One case, or everything |
| `take` | `--case <CASE>` | A person takes a case out of the automation, for example one that a stop rule stops again after each `resume` |

The code is a short digest of the waiting action, so nobody can approve something that they have not seen (3.5).

`--start` has one JSON object in each line, with `case`, `after`, `outcome` and `known`, as in the log. A case that the log already has in the same form is left as it is. One with other content is an error.

### Parts (1.1 to 1.3, 1.6)

| Part | Where | What it does |
|---|---|---|
| Gate | `automation/runner/gate.rs` in the core crate | The only code that can use a tool. Checks, writes `begun`, uses the tool, writes the end |
| Loop | `automation/runner/mod.rs` in the core crate | Chooses the case and the step, asks the worker, counts tries, ends cases |
| Log | `automation/runner/journal.rs` in the core crate | Reads and adds lines, locks, and moves an incomplete last line away |
| Commands | `runner.rs` in the command crate | Arguments, files, messages |

The tools are private to the gate, and it has one function that uses them:

```rust
/// Does an action if the records allow it now, and writes what came of it. There is no other way to a tool.
fn act(&self, journal: &mut Journal, proposed: &Value) -> Result<(), RunError>;

/// What a tool answers.
enum Answer { Gives(Map<String, Value>), Failed, Nothing }

/// The answer is text, because it may be something that is no proposal.
trait Worker { fn propose(&mut self, request: &Request) -> Result<String, String>; }
```

`Failed` promises that nothing was changed. A tool that is not sure has to say `Nothing`. There is no trait for tools yet, because the only ones are simulated.

**What this does not protect against:** a person or program that uses the same account on this computer can write to the log, or use a real tool directly. The runner also cannot see whether the program behind `--worker` gives its model tools: whoever sets it up has to make sure of that. Against both, only separate access helps: later, the credentials of real tools go to the runner's account and nowhere else.

### Worker (1.3, 2.2 to 2.5)

The first version has a worker that reads its answers from a file. It serves every test and needs no model.

For live runs, `--worker` names a program that the runner starts for each question, without credentials for tools, in an empty folder, with 120 seconds to answer. It reads one JSON object and writes one. So the runner is not tied to one model provider.

```json
{"instructions": "...", "step": {"tool": "Build system", "operation": "Write check result", "inputs": ["Commit", "Check result"]},
 "known": {"Commit": "3f1c9a2"}, "wanted": {"Check result": ["pass", "fail"]}}
```

```json
{"inputs": {"Check result": "pass"}}
```

The runner adds the known inputs, the tool and the operation of the next step. An `agent` may name another `tool` and `operation`, and the check decides. `{"hand_over": "why"}` gives the case to a person.

### Tools (1.6, 2.6)

`--tools` names a JSON file. In the first version, its only kind is `simulated`, with an answer for each operation, and any other kind is an error. The program contains no code for a real tool. Each use is also noted in a second file, apart from the log. The tests compare the two, so that a use without a check would show.

### State and log (3, 5, 6, 7)

There is no database and no state file. **The log is the state.** Each event is one line, and is on the disk before the runner goes on.

Before each action, under a lock on the log:

1. Read what others have added, such as a stop or an approval.
2. Read the records again, and check the action.
3. Write `begun`, and wait until it is on the disk.

Then release the lock, use the tool, and write the end. So a stop that is written before `begun` always holds, and a later one holds from the next action on. A second lock keeps a second `go` out. The system releases both if the runner dies.

| The runner dies | What the log shows | What happens at the next start |
|---|---|---|
| Before `begun` | Nothing | The action is proposed and checked again |
| After `begun`, before or after the tool did its work | `begun` without an end | A reading is repeated. A change goes to a person |
| After the end is written | The end | The next step |

The format of the log changes in four places. `check-action`, `replay` and the reference page change with it:

- **`asked`** is new: an action that waits for a person. `replay` counts such a case as open.
- **`stopped` and `handed-over`** can say `why`.
- **`refused`** can have the `why` `no-proposal`, if the worker's answer could not be used. It also has `then`, so that only proposals of the worker count for 2.5.
- **`started`** has `automation`, so that the log of another automation is refused.

If the clock goes back, an event gets the time of the one before it. The file is readable only for its owner, because it can hold data about people.

### Errors (1.4, 6.5, 6.6, 7.3)

| Status | When |
|---|---|
| 0 | Every case has finished. From `approve`, `deny`, `stop`, `resume` and `take`: it was written |
| 1 | From `go` and `show`: there is no case, or a person is needed: a case waits, was handed over or denied, the automation is stopped, or the run broke off in the middle |
| 2 | Wrong use |
| 4 | Nothing was done: the workflow is out of date, the records or a file cannot be used, another runner works with this log, or a code or role does not fit |
| 5 | Writing failed. The runner stopped at once |

Each message says what is wrong and what to do.

### Tests (all requirements)

- **Each refusal of `check-action`** goes through the runner once: the tool is not used, and the case ends as the table in the reference says.
- **Crashes:** the runner is really killed in each row of the crash table, and started again. No change is made twice.
- **Two processes:** a stop while an action runs, a second `go`, and an approval while `go` works on another case.
- **After every test,** `replay` finds nothing that was not approved, and the uses of tools match the `begun` events.
- **Broken on purpose:** the check, `begun` before the tool, the lock and the count of tries are each taken out once. A test has to fail each time.

### Decision log

| # | Decision | Basis |
|---|---|---|
| D1 | A runner of our own | Owner, 2026-12-30 |
| D2 | Simulated tools first, a stated role, a person after a crash, and people who look for waiting cases (Q2 to Q4) | Owner, 2026-12-30, with this design |
| D3 | The targets in 8, and what a refused approval counts as (Q6) | Owner, 2026-12-30 |
| D12 | Phase 5 ends with the invented examples (Q5) | Owner, 2026-12-30 |
| D13 | A model gets text and returns text (Q1) | Owner, 2026-12-30, by approving this design |
| D4 | The runner is part of the `business-process` command, and calls the check directly | Derived from 1.1: one rule, not two |
| D5 | The log is the only state | Derived from 6.2: two stores can disagree after a crash |
| D6 | `go` ends when nothing is left to do, and is started again after an approval | Derived from the size of the use. No service to run |
| D7 | A stop rule stops everything until a person resumes it | The ontology says so for `then: stop` |
| D8 | Three tries, three refused proposals, and ten readings beside the steps | Proposed. The records have no field for it, so it is the same for every automation |
| D9 | 120 seconds for a worker's answer | Proposed |
| D10 | One case after the other | Derived from the check: two actions at once could both pass a rule that only one may pass |
| D11 | No new dependency. The locks come from the Rust standard library | Derived from the oldest supported version, 1.95 |

## Tasks

Each part ends in a gate. If it fails, the work stops and is reported.

**Part 1: the gate and the log** (1, 5.1, 6, 7)

- [x] Write the cases first: refusals, crashes, stops
- [x] Log with locks, incomplete last line, and the new event `asked` (3.1, 6.4 to 6.6, 7)
- [x] Gate with simulated tools (1.1 to 1.3, 1.5, 1.6, 2.6, 6.1)
- [x] **Gate:** a killed runner makes no change twice, and with the check taken out, a test fails

**Part 2: the loop and the commands** (2, 3, 4, 5)

- [x] Loop with a worker that reads from a file (1.4, 2, 4)
- [x] `go`, `show`, `approve`, `deny`, `stop`, `resume` (3, 5)
- [x] The invoice and the Tidepool example from beginning to end, with an approval. The runner in the tests of today is removed
- [x] Reference page, README and plan
- [ ] **Gate:** full `just check`, and the real output goes to the owner

**Part 3: agent runs** (8)

- [x] Normal and unusual cases with the expected final state, tools, order and outcome, before any run
- [x] Code that scores them, tried on recorded answers with known faults
- [x] The worker for one model
- [x] **Gate:** the number of runs and the tokens went to the owner, who said yes on 2026-12-30
- [x] 5 runs of each case. The worst one is reported: [the result](../../../evals/agent-runs/RESULTS.md)

There is no part for a real activity (Q5).

Parts 1 and 2 are one pull request on top of `feat/automate-from-records`. Part 3 is another one.
