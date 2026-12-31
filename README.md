<p align="center">
  <img src=".github/social-preview.png" width="860"
       alt="business-process: business processes as MIF records. The line Collected. Checked. Compared. above five commands: check, ask, compare, read-back, export-bpmn. Above them, the chevron-M mark.">
</p>

# Business process capture

Draft work on recording business processes as documents in
[MIF](https://mif-spec.dev), the Modeled Information Format, so that the records
can feed a knowledge graph and AI automation. Nothing here is published.

Start with the [report](<reports/Business process capture and modeling.md>).

| Folder | What it holds |
|---|---|
| `reports/` | The research report and its recommended design |
| `docs/plans/close-mif-gaps/` | The main [plan](docs/plans/close-mif-gaps/plan.md): capture processes in MIF, and close the tool gaps in the way. Phase 1 is finished, and Phase 2 goes on |
| `docs/plans/execution.md` | [How the plans are carried out](docs/plans/execution.md): forks, reports and reviews |
| `docs/plans/gap-tracing.md` | [Where each researched gap is closed](docs/plans/gap-tracing.md): every gap and its epic. A draft |
| `docs/plans/other-mif-gaps/` | The [plan](docs/plans/other-mif-gaps/plan.md) for the other MIF gaps the research found. A draft |
| `docs/reference/` | What each figure of [`import-log`](docs/reference/import-log.md) counts, what [`compare`](docs/reference/compare.md) finds, what [`read-back`](docs/reference/read-back.md) tells, what [`ask`](docs/reference/ask.md) answers, what [`graph`](docs/reference/graph.md) writes, what [`export-bpmn`](docs/reference/export-bpmn.md) draws, what [`export-dmn`](docs/reference/export-dmn.md) writes for decisions, what [`import-bpmn`](docs/reference/import-bpmn.md) reads, and what [`export-github`](docs/reference/export-github.md) writes, and how. What [`import-desktop`](docs/reference/import-desktop.md) reads, refuses and writes, and [how an activity is automated](docs/reference/automate.md). Also [where the two checkers differ](docs/reference/two-checkers.md) |
| `findings/` | The 15 main findings, one MIF document each |
| `ontologies/` | The draft `business-process` ontology, its mappings to outside vocabularies, and the JSON-LD contexts that give its names an address |
| `examples/supplier-invoice/` | An invented process that uses every new record type |
| `processes/mif-release/` | The first real process: [how MIF work gets released](processes/mif-release/README.md), taken from two sets of documents, with the counts of twelve releases. Drafts that nobody has confirmed |
| `fixtures/tidepool-release/` | An invented release process to build against: its [sources, records and expected answers](fixtures/tidepool-release/README.md) |
| `fixtures/event-logs/` | Small invented logs: two with gaps and [their counts made by hand](fixtures/event-logs/expected.yaml), and short cases for doubtful decisions and skipped activities |
| `fixtures/desktop-samples/` | [Invented recordings](fixtures/desktop-samples/README.md) of work on a desktop: two good ones, and one for each fault that has to be refused |
| `fixtures/comparison/` | Invented pairs of sources that agree or differ, each with the exact answer that `compare` has to give, one new record, and a second account of the supplier invoice with what `compare` has to find in it |
| `fixtures/readback/` | Two invented processes, one with odd cases and one with many steps, and the texts that `read-back` has to give for them and for the supplier invoice |
| `fixtures/dmn/` | The DMN and the lists of losses that `export-dmn` has to give for the supplier invoice, and for invented decisions with odd cases |
| `fixtures/bpmn/` | An invented file as another tool writes it, with the records that `import-bpmn` has to take from it. The BPMN and the lists of losses that `export-bpmn` has to give for the supplier invoice, and for an invented process with odd cases |
| `fixtures/automation/` | Cases for the assessment, for each control of an automation, and for what it did, each with the answer written by hand |
| `fixtures/queries/` | Questions about three invented processes, with the answers written by hand that `ask` has to give |
| `evals/extract-process/` | What [measures how well a process is taken from a text](evals/extract-process/README.md). The marked texts are in `skills/extract-process/evals/` |
| `evals/agent-runs/` | [How well an agent works from a record](evals/agent-runs/README.md): invented cases with simulated tools, and [the result of Claude Opus 5.6](evals/agent-runs/RESULTS.md) |
| `evals/process-search/` | [How well `mif-retrieval` finds what stands in process records](evals/process-search/README.md): 300 questions about some 4,100 invented records. A search never says that the records hold no answer |
| `fixtures/github-records/` | Invented answers of GitHub, which the tests of the export read instead of GitHub, and the log that they have to give |
| `demo/` | A page that shows the command at work, for people who do not know it. `just demo` starts it on this computer; each result on it comes from the command, run at that moment. See [how to give the demonstration](docs/how-to/give-the-demonstration.md) |
| `site/` | The documentation site, an Astro and Starlight site like the organization's others. Its pages are `docs/how-to` and `docs/reference`, and the demonstration as a capture. `just site` builds it |
| `crates/` | The `business-process` command, in Rust. It checks a set of records against their ontology, and as a process: owners, evidence, order, tests of outcomes, the counts of runs, names from logs, and splits that close. It also counts the sources behind each element, [counts an event log](#count-an-event-log), [makes such a log from GitHub records](#make-an-event-log-from-github-records), [turns short desktop samples into evidence](#use-a-desktop-sample-as-evidence), [compares sources](#compare-what-the-sources-say), [tells a process in plain sentences](#read-a-process-back-to-the-people-who-do-it), [answers questions about it](#ask-a-question-about-a-process), [turns it into a graph](#turn-the-records-into-a-graph), [writes it for BPMN and DMN tools](#open-a-process-in-a-bpmn-tool), [takes in BPMN files](#take-in-a-bpmn-file), and [controls automations](#automate-an-activity-from-its-record) |
| `skills/extract-process/` | A [skill](skills/extract-process/SKILL.md) for assistants: take a process out of documents and interviews, with an exact quote for every element |
| `scripts/`, `tests/` | A checker in Python for what the MIF validators leave out, and the tests. They hold it and the Rust command to the same answers, apart from [a list of differences](docs/reference/two-checkers.md), and both to the [shared cases of MIF](tests/shared_cases.yaml). Also the scripts that measure how well a process is taken from a text, and one that holds BPMN and DMN files to the official schemas |
| `research_notes/` | The notes behind the report, with sources and gaps |
| `.mif/ontologies/` | Copies of the parent ontologies, from commit `6ebbe4a` of [`ontologies`](https://github.com/modeled-information-format/ontologies/tree/6ebbe4a1fffcf4ddfcfead238feabd19d7ac1d23/ontologies), and a link to the draft |

## Check everything

You need [just](https://just.systems), [uv](https://docs.astral.sh/uv/), [Node.js](https://nodejs.org) 20.12 or newer, Rust 1.95 and a current Rust from [rustup](https://rustup.rs) with `cargo-llvm-cov` and `cargo-deny`, `mif-cli` 0.21.0 from the [releases of `mif-rs`](https://github.com/modeled-information-format/mif-rs/releases), `actionlint` and ShellCheck. The first run also needs the network, to fetch the official schemas of BPMN and DMN. To check one folder, uv and Rust are enough.

```bash
just check
```

CI runs the same command. The recipes in the `justfile` say what it checks.

To check one folder of records, run both commands from the root of the repository:

```bash
cargo run --quiet -- check examples/supplier-invoice
uv run python scripts/check_process_records.py examples/supplier-invoice
```

Both hold each record to the ontology that it names, strictly: what MIF only warns about is a problem here too. Then they check the folder as a process. This includes the structured `test` of an outcome, such as `Match result`, `equal`, `agrees`, with which a program can choose the branch. The [ontology](ontologies/business-process.ontology.yaml) says how to write one.

Both take the ontologies from `.mif/ontologies` in the folder where you start them, not from the folder that you check. Name another folder with `--ontologies`.

Both check each `process-run`: the version it states, and its counts, which have to fit together and name activities and outcomes of the process. Both also check that a name from a log belongs to one activity only. For a run of an older version, they check less, because the set no longer holds that version. The rules are in the [ontology](ontologies/business-process.ontology.yaml): `definition_version`, `activity_counts`, `decision_counts` and `skipped_counts` under `process-run`, and `log_names` under `process-activity`.

The two agree on the [shared cases of MIF](tests/shared_cases.yaml), and on the faults that the tests plant, apart from [a list of differences](docs/reference/two-checkers.md). They were written separately, so each can show a mistake in the other. The Rust command uses the check of [`mif-rs`](https://github.com/modeled-information-format/mif-rs). Only that command finds splits that do not close: after a process splits into branches, those that run at the same time have to meet again at a join, or end.

A problem is one line with its file, or with the ontology that it is in, and the last line has the counts. One cause can give several lines. Two kinds of line from the Rust command begin otherwise: with the entity that several files claim, or with `the check is not complete`, if it could not check something. Both count as problems. An example:

```text
examples/supplier-invoice/pay-a1.md: is past draft but has no evidence_level
24 documents checked, 1 problems
```

A Markdown file without front matter or without an `id` is not a record, and folders that are symbolic links are not opened. Neither is counted, so compare the count in the last line with the number of records you expect. A symbolic link whose name ends in `.md` has to lead to a file, or the check stops.

To see how strong the evidence of each element is:

```bash
cargo run --quiet -- evidence examples/supplier-invoice
```

Each line has the element, the level that its record states, and the number of separate sources behind it. The command lists process definitions, activities, decision points, events, exceptions and rules. A folder without any of these gives no output. It counts the sources from the evidence links: several passages from one source count once, and so does a run with the log that it was taken from.

Every element past draft has to state its `evidence_level`. From weak to strong:

| Level | Meaning |
|---|---|
| `extracted` | Taken from a source, and not yet compared with it |
| `quote-verified` | The exact quote was found at its place in the source |
| `confirmed-by-one-person` | Someone who knows the work said that the record is right |
| `confirmed-by-two-roles` | People in two roles said so |
| `observed-in-practice` | A log or an observation shows it |

State the last one that holds. The checks ask for an exact quote behind `quote-verified`, and for a run, a log or an observation behind `observed-in-practice`. For `confirmed-by-one-person` they ask for an entry in the `confirmations` of the record, and for `confirmed-by-two-roles` for entries of two different roles:

```yaml
  confirmations:
  - role_id: ROLE-AC
    confirmed_on: '2026-12-30'
```

`role_id` names a role in the folder, never a person. The checks cannot tell whether that person really said so, or whether the record changed since. So if you change what a record says, remove its confirmations. For `extracted`, there is nothing to check.

The command shows `nothing` where the record states no level. It ends with status 0, or as in the Rust column below if it cannot read the records or write the result.

The two checks end with one of these statuses:

| Status | Rust command | Python checker |
|---|---|---|
| 0 | No problems | No problems |
| 1 | Problems | Problems |
| 2 | Wrong use | Wrong use, or the check could not run |
| 4 | The check could not run | |
| 5 | Writing the result failed, for example to a closed pipe | The same |

The Python checker builds the Rust command and lets it read the records (`business-process read`), so both work with the same values.

A relationship names its target by address (`urn:mif:` and the `id`), by path, or as an entity (`urn:mif:entity:<type>:<id>`). A record has to be in the folder that you check, so that folder has to hold the whole process. A path is compared as it is written: capitals count, and symbolic links are not followed.

An entity is found in two ways: by the `entity_type` and `entity_id` of a record in the folder, or by a file in `.mif/entities/` of the bundle that holds the record. Such a file states an `id` and a `type`:

```yaml
id: accounts-clerk
type: role
```

It has no evidence and no attributes, so it can stand for a role or a system, but not for a step, evidence, or another part whose content the process rules read. If several files claim one entity, the checks report it.

## Take a process out of texts

[`skills/extract-process`](skills/extract-process/SKILL.md) is a skill in the open [Agent Skills](https://agentskills.io) form. Give your assistant the folder and the texts, and ask it to follow `SKILL.md`. It reads the texts and writes a draft. A script that needs only Python 3.12 does what has to be exact:

```bash
python3 skills/extract-process/scripts/process_draft.py check draft.json
python3 skills/extract-process/scripts/process_draft.py gaps draft.json
python3 skills/extract-process/scripts/process_draft.py records draft.json records/my-process --made-by "assistant and model"
```

- **`check`** finds each quote that is not in its source, character for character, at the lines given. It also finds steps that no way leads to.
- **`gaps`** lists the passages and the longer parts of sentences that no element quotes, and what the sources do not say.
- **`records`** writes MIF records with the status `draft`, or `proposed` for rules. If the draft has a problem, it writes nothing.

The script cannot tell whether a quote supports its element, or whether the text is true. If no source says why the process exists, the draft leaves it open, and `gaps` and the record say so. So have someone who does the work read the draft and answer its open questions. Each source has to be a text file in UTF-8, so convert a Word or PDF file first.

What the assistant sends to its provider is up to that assistant. Look at that before you give it texts that are not public.

In a test with four new, short texts and three changed versions of each, an earlier version of the skill [reached its target](evals/extract-process/RESULTS.md): in every run it found at least 90% of the marked elements, and at least 90% of what it wrote down was correct. **The same model reached these shares without the skill too.** With it, the drafts missed about a third as many elements, had about a third as many that are not marked, and kept every changed step. The records, the list of gaps and the comparison of drafts were not measured. Since then the skill has changed in two ways, the version number of the ontology and the namespaces without an underscore, and it has not been run again. [How it is measured](evals/extract-process/README.md) says more.

## Count an event log

`business-process import-log` counts what a log shows about a recorded process. The log stays outside MIF. For example:

```bash
cargo run --quiet -- import-log fixtures/tidepool-release/sources/release-log.ocel.json \
  --records fixtures/tidepool-release/records \
  --decision REL-D2 decision \
  --without "Push the tag" "Approve or refuse the release"
```

It reads OCEL 2.0 in JSON, and XES. It does not read OCEL 2.0 as XML or SQLite, OCEL 1.0, or compressed files, and says so. The result is JSON:

| Name | What it holds |
|---|---|
| `cases` | How many cases have an event |
| `started`, `ended` | The first and last time of an event in a case |
| `events_by_activity` | How many events have each name |
| `activity_counts` | How often each activity of the process ran |
| `decision_counts` | For each `--decision`: how often each outcome was taken, and how often the decision came up |
| `unclear_counts` | How many of these times the log does not tell what was decided |
| `skipped_counts` | For each activity that a later one needs: in how many cases it was left out or came too late, and in how many the log does not tell |
| `unmatched_activities` | Names of events that belong to no activity of the process. Capitals count |
| `without` | For each `--without`: the cases that have the first activity but not the second, in whatever order, and in `of` how many have the first |
| `log_digest` | The digest of the log file |
| `notes` | What was left out of the counts, or looks wrong in the log |

To keep the counts, add `--out <file> --id <entity_id>`. This writes a new `process-run` record, with the address and digest of the log. It names no case, because a case may identify a person; the JSON on the screen does. But it holds the names of events, so [do not use it for logs whose event names can hold personal data](docs/reference/import-log.md), such as desktop recordings. For a short desktop sample, there is [a command of its own](#use-a-desktop-sample-as-evidence). Give the address with `--log-ref` if the path that you typed is not the right one. Add a `run_outcome` yourself if you want one. If you know which version of the process the runs followed, state it with `--definition-version`.

**What an activity is called in the log.** If the log has other names than the records, list them in `log_names` of the activity, exactly as the log writes them.

**What a case is.** In XES, a trace. In OCEL, an object of one type: name it with `--case-type` if the events refer to several types.

**How the outcome of a decision is read.** `--decision REL-D2 decision` says that the attribute `decision` of an event holds the value that shows the outcome of the split `REL-D2`. The tests of the outcomes choose which one was taken, or their labels if they have no tests. A value counts if the split was reached with it, so one that was given again before the split counts only once. Only logged values are counted, not decisions that nobody wrote down: in the example, `notes` says that two releases went on without one.

The command ends with status 0, or with 1 if `notes` names something that was left out or looks wrong. [What import-log counts, and how](docs/reference/import-log.md) has the exact rule for each figure, every option, and the other statuses.

## Use a desktop sample as evidence

`business-process import-desktop` reads a short recording of work on a desktop, whose start and end the worker marked, and writes it as an `evidence-item` record: the activities of the process that it shows, in the order seen. The command never records anything itself. For example, with an invented recording:

```bash
cargo run --quiet -- import-desktop fixtures/desktop-samples/good.xes \
  --records examples/supplier-invoice --out new-evidence \
  --id EV-03 --source-ref urn:example:desktop-sample-1 \
  --informant-role "Accounts clerk" --legal-basis "Invented for a test" \
  --participation-agreed yes --sensitivity Internal --delete-after 2099-12-31
```

It refuses a file that holds more than the names of steps, their times and the applications, or anything outside the marks. Step names that the process does not have never reach the record. The output says which links to add. Do an impact assessment before you record anyone. [What import-desktop reads, refuses and writes](docs/reference/import-desktop.md) has the form of the file, every reason to refuse, and what a person has to state.

## Compare what the sources say

`business-process compare` holds the records of a process, as one source states it, against other definitions of the same process and against the summaries of its runs:

```bash
cargo run --quiet -- compare <folder> --process <entity_id> --out <new folder>
```

To see it on two accounts of one process, put the invented supplier invoice and what the finance manager says about it into one folder:

```bash
two=$(mktemp -d)
cp examples/supplier-invoice/*.md fixtures/comparison/second-account/*.md "$two"
cargo run --quiet -- compare "$two" --process PAY
```

Without `--with`, the other definitions are those with the same `process_key`. The runs are the `process-run` records with a `run-of` link to the first definition. The result is JSON with four lists:

| Name | What it holds |
|---|---|
| `disagreements` | Differences that are sure: a step that one source does not have or the log lacks, another order, another performer, another condition |
| `not_sure` | What may be a difference, and why that is open, such as two steps that may be the same under other names. Likely pairs are suggested, but only a person can confirm them |
| `already_recorded` | Differences that a record in the folder holds already. If one was settled, and newer runs still show it, they are named |
| `not_compared` | What the command passed over, with the reason and the number. Without it, empty lists would look like agreement. The last line on the screen has the numbers of all four |

With `--out`, each new disagreement is also written as a `source-disagreement` record, with what each source says and its evidence. Move these into the folder with the records, so that the next comparison knows them. The command does not say which source is right: [a person settles it](docs/reference/compare.md#keep-and-settle-the-new-records). What is not sure never becomes a record.

If two records are the same step, role or rule under different names, say so with `--same <entity_id> <entity_id>`. The new records then say that a person matched them. The command ends with status 0 if there is nothing to look at, and with 1 if there is. [What compare finds, and how](docs/reference/compare.md) has every rule and the other statuses.

## Read a process back to the people who do it

`business-process read-back` tells the records of a process in short plain sentences, as Markdown:

```bash
cargo run --quiet -- read-back <folder> --process <entity_id> --short
```

`--short` gives about one page: the way through the process, and the first ten questions. Leave it out for the full text.

`--process` is needed only if the folder holds several definitions. The text goes through the steps in order: who does each one, how, what comes next, and what can go wrong. It ends with questions about what the records leave open, and says who has confirmed what. No model writes any of it. Give it to the people who do the work, correct the records, and add an entry to `confirmations` for what they say is right. [What read-back writes, and what to do with the answers](docs/reference/read-back.md) has every part and question.

## Automate an activity from its record

Four commands go from the record of an activity to a controlled automation. This one refuses an action, because the control sheet of the example forbids it:

```bash
echo '{"at": "2026-12-30T10:00:00Z", "case": "2.4.0", "tool": "Repository", "operation": "Push tag"}' > action.json
touch log.jsonl
cargo run --quiet -- check-action fixtures/tidepool-release/records --automation AUTO-1 --log log.jsonl --action action.json
```

- **`assess`** says whether to automate an activity, assist it, simplify it first, or leave it with a person, and why.
- **`generate`** makes instructions, a workflow and tests from an approved control sheet, and says later whether they are out of date.
- **`check-action`** says before each action whether the automation may do it: permissions, order, approvals, stop rules, and repeated work.
- **`replay`** finds what an automation did that was not approved. `compare` makes a disagreement record of each.

A fifth, **`runner`**, carries out the workflow with simulated tools. It checks each action, waits for approvals, and goes on after a crash. No command uses a real tool. [How an activity is automated from its record](docs/reference/automate.md) has the control sheet, the form of the log, every reason for a refusal, and the statuses.

## Ask a question about a process

Use `ask`, below, for an exact answer. **A search with `mif-retrieval` never says that the records hold no answer.** It shows the nearest records, which can look like an answer. An agent that searches with the tool `mif_retrieval_search` can judge them by `untrusted.question` in the answer: it lists which relationships the records named in the question have. The command `mif-retrieval search` does not show this. Only the log and the evaluation of `mif-retrieval` recognize a question without an answer, and they miss most: of 100 in free wording, they recognized 15 in the best measurement so far. [What was measured](evals/process-search/README.md).

`business-process ask` answers questions from the records alone: what comes next and when, the paths between two steps, who does which step, the processes inside a process, what a change affects, and which evidence supports a step.

```bash
cargo run --quiet -- ask next examples/supplier-invoice --element PAY-D1 --format pretty
cargo run --quiet -- ask affects examples/supplier-invoice --element RULE-1 --format pretty
```

Each answer names the records that it comes from. It also says what they leave open, and what `check` finds wrong with them: the status is then 1. [What ask answers](docs/reference/ask.md) has every question, option and status.

## Turn the records into a graph

`business-process graph` writes the records as one RDF graph in N-Triples, for any program that reads RDF:

```bash
cargo run --quiet -- graph examples/supplier-invoice --mappings ontologies/business-process.mappings.ttl --out graph.nt
```

It checks the records first. Every attribute and link has an address, and the same records give the same bytes. [What graph and context write](docs/reference/graph.md) has the addresses, the options and the statuses.

## Open a process in a BPMN tool

`business-process export-bpmn` writes a process as a BPMN 2.0.2 file with a drawing:

```bash
cargo run --quiet -- export-bpmn examples/supplier-invoice --out supplier-invoice.bpmn
```

Open the file in a tool that reads BPMN. The result on the screen lists what BPMN cannot hold, such as the evidence, so keep the records. [What export-bpmn writes](docs/reference/export-bpmn.md) says what becomes what.

`business-process export-dmn` takes the same options and writes the decisions as DMN 1.6. A decision whose outcomes have a `test` becomes a table that an engine can run. [What export-dmn writes](docs/reference/export-dmn.md) has the details.

## Take in a BPMN file

```bash
cargo run -- import-bpmn fixtures/bpmn/other-tool.bpmn --out /tmp/returns --id FILE-1 --source-ref "fixtures/bpmn/other-tool.bpmn"
```

This makes draft records from a BPMN file of any tool, and reports what it left out and what a person still has to add. The records name the file as their evidence. [What import-bpmn reads](docs/reference/import-bpmn.md) says what becomes what.

## Make an event log from GitHub records

`business-process export-github` reads the pull requests, workflow runs and releases of GitHub repositories, and writes them as an event log that `import-log` can count:

```bash
cargo run --quiet -- export-github --repo OWNER/NAME --since 2026-12-01 --out <file>
```

It needs the [`gh` program](https://cli.github.com), and uses the account that `gh` is signed in with. It only reads from GitHub. Repeat `--repo` for more repositories.

`--since` is a day, from midnight UTC. The log holds the pull requests that changed since then, with all their events, and the workflow runs that were created and the releases that were published since then. To see everything that went into a release, choose a day before the work on it began. GitHub keeps workflow runs for a limited time only, so export the log before that time is over.

The events are: a pull request was opened, reviewed, merged, or closed without a merge; a workflow ran; a release was published. Each has the address of the page that shows it, so that evidence can point there. The objects are of the types `pull request`, `workflow run` and `release`. Use one of them as the case:

```bash
cargo run --quiet -- import-log <file> --records <folder> --case-type release
```

**Before you share a log:** it has no logins, titles, or names of branches. But it shows how a repository is worked on, also a private one, and it holds the name of the owner of the repository throughout. Its addresses lead to pages that show names.

The command names what it met and left out, and then ends with status 1, otherwise with 0. If GitHub refuses a request, it writes no log, except for two things that it names instead: the commits of a tag, and attempts of a run that it no longer has. [What export-github writes, and how](docs/reference/export-github.md) says where each event and link comes from, what the log cannot show, such as who approved a deployment, and what the other statuses mean.
