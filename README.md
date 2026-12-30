# Business process capture

Draft work on recording business processes as documents in
[MIF](https://mif-spec.dev), the Modeled Information Format, so that the records
can feed a knowledge graph and AI automation. Nothing here is published.

Start with the [report](<reports/Business process capture and modeling.md>).

| Folder | What it holds |
|---|---|
| `reports/` | The research report and its recommended design |
| `docs/plans/close-mif-gaps/` | The main [plan](docs/plans/close-mif-gaps/plan.md): capture processes in MIF, and close the tool gaps in the way. Phase 1 has started, and the first two parts of Phase 2 start beside it |
| `docs/plans/execution.md` | [How the plans are carried out](docs/plans/execution.md): forks, reports and reviews |
| `docs/plans/gap-tracing.md` | [Where each researched gap is closed](docs/plans/gap-tracing.md): every gap and its epic. A draft |
| `docs/plans/other-mif-gaps/` | The [plan](docs/plans/other-mif-gaps/plan.md) for the other MIF gaps the research found. A draft |
| `docs/reference/` | What each figure of [`import-log`](docs/reference/import-log.md) counts, and how |
| `findings/` | The 15 main findings, one MIF document each |
| `ontologies/` | The draft `business-process` ontology and its mappings to outside vocabularies |
| `examples/supplier-invoice/` | An invented process that uses every new record type |
| `fixtures/tidepool-release/` | An invented release process to build against: its [sources, records and expected answers](fixtures/tidepool-release/README.md) |
| `fixtures/event-logs/` | Two small invented logs with gaps, and [their counts made by hand](fixtures/event-logs/expected.yaml) |
| `evals/extract-process/` | What [measures how well a process is taken from a text](evals/extract-process/README.md). The marked texts are in `skills/extract-process/evals/` |
| `fixtures/github-records/` | Invented answers of GitHub, which the tests of the export read instead of GitHub |
| `crates/` | The `business-process` command, in Rust. It checks a set of records as a process: owners, evidence, order, tests of outcomes, the counts of runs, names from logs, and splits that close. It also counts the sources behind each element, [counts an event log](#count-an-event-log), and [makes such a log from GitHub records](#make-an-event-log-from-github-records) |
| `skills/extract-process/` | A [skill](skills/extract-process/SKILL.md) for assistants: take a process out of documents and interviews, with an exact quote for every element |
| `scripts/`, `tests/` | A checker in Python for what the MIF validators leave out, and the tests. They hold it and the Rust command to the same answers, apart from splits, and hold it to the [shared cases of MIF](tests/shared_cases.yaml). Also the scripts that measure how well a process is taken from a text |
| `research_notes/` | The notes behind the report, with sources and gaps |
| `.mif/ontologies/` | Copies of the parent ontologies, from commit `5577ad3` of [`ontologies`](https://github.com/modeled-information-format/ontologies/tree/5577ad3a174af9dc2fcefeb5d35a6f843c811972/ontologies), and a link to the draft |

## Check everything

You need [just](https://just.systems), [uv](https://docs.astral.sh/uv/), Rust 1.95 and a current Rust from [rustup](https://rustup.rs) with `cargo-llvm-cov` and `cargo-deny`, `mif-cli` 0.21.0 from the [releases of `mif-rs`](https://github.com/modeled-information-format/mif-rs/releases), `actionlint` and ShellCheck. To check one folder, uv and Rust are enough.

```bash
just check
```

CI runs the same command. The recipes in the `justfile` say what it checks.

To check one folder of records, run both commands from the root of the repository:

```bash
cargo run --quiet -- check examples/supplier-invoice
uv run python scripts/check_process_records.py examples/supplier-invoice
```

- **The Rust command** checks the folder as a process. This includes the structured `test` of an outcome, such as `Match result`, `equal`, `agrees`, with which a program can choose the branch. The [ontology](ontologies/business-process.ontology.yaml) says how to write one. Only this command finds splits that do not close: after a process splits into branches, those that run at the same time have to meet again at a join, or end.
- **The Python checker** checks each record against its ontology, and that ontology with all that it extends, and applies the other process rules as well. It takes the ontologies from `.mif/ontologies` in this repository, not from the folder that you check. Name another folder with `--ontologies`.

Both check each `process-run`: the version it states, and its counts, which have to fit together and name activities and outcomes of the process. Both also check that a name from a log belongs to one activity only. For a run of an older version, they check less, because the set no longer holds that version. Only the Python checker reports a count or a version that is of the wrong kind, or missing where the ontology requires it. The rules are in the [ontology](ontologies/business-process.ontology.yaml): `definition_version`, `activity_counts` and `decision_counts` under `process-run`, and `log_names` under `process-activity`.

A problem is one line with its file, or with the ontology that it is in, and the last line has the counts. One cause can give several lines:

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

State the last one that holds. The checks ask for an exact quote behind `quote-verified`, and for a run, a log or an observation behind `observed-in-practice`. They cannot tell whether somebody confirmed a record, so for the other levels no problem does not mean that the level is right.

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

The script cannot tell whether a quote supports its element, or whether the text is true. A draft also has to say why the process exists. If no source says it, that sentence is the assistant's own, and no command points it out. So have someone who does the work read the draft and answer its open questions. Each source has to be a text file in UTF-8, so convert a Word or PDF file first.

What the assistant sends to its provider is up to that assistant. Look at that before you give it texts that are not public.

In a test with four new, short texts, the skill [reached its target](evals/extract-process/RESULTS.md): in every run it found at least 90% of the marked elements, and at least 90% of what it wrote down was correct. **The same model reached these shares without the skill too.** With it, the drafts had almost no elements beyond the marked and optional ones, were nearly the same in each run, and kept every changed step. The records, the list of gaps and the comparison of drafts were not measured. [How it is measured](evals/extract-process/README.md) says more.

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
| `unmatched_activities` | Names of events that belong to no activity of the process. Capitals count |
| `without` | For each `--without`: the cases that have the first activity but not the second, in whatever order, and in `of` how many have the first |
| `log_digest` | The digest of the log file |
| `notes` | What was left out of the counts, or looks wrong in the log |

To keep the counts, add `--out <file> --id <entity_id>`. This writes a new `process-run` record, with the address and digest of the log. It names no case, because a case may identify a person; the JSON on the screen does. Give the address with `--log-ref` if the path that you typed is not the right one. Add a `run_outcome` yourself if you want one. If you know which version of the process the runs followed, state it with `--definition-version`.

**What an activity is called in the log.** If the log has other names than the records, list them in `log_names` of the activity, exactly as the log writes them.

**What a case is.** In XES, a trace. In OCEL, an object of one type: name it with `--case-type` if the events refer to several types.

**How the outcome of a decision is read.** `--decision REL-D2 decision` says that the attribute `decision` of an event holds the value that shows the outcome of the split `REL-D2`. The tests of the outcomes choose which one was taken, or their labels if they have no tests. A value counts if the split was reached with it, so one that was given again before the split counts only once. Only logged values are counted, not decisions that nobody wrote down: in the example, `notes` says that two releases went on without one.

The command ends with status 0, or with 1 if `notes` names something that was left out or looks wrong. [What import-log counts, and how](docs/reference/import-log.md) has the exact rule for each figure, every option, and the other statuses.

## Make an event log from GitHub records

`business-process export-github` reads the pull requests, workflow runs and releases of GitHub repositories, and writes them as an event log that `import-log` can count:

```bash
cargo run --quiet -- export-github --repo OWNER/NAME --since 2026-12-01 --out <file>
```

It needs the [`gh` program](https://cli.github.com), and uses the account that `gh` is signed in with. It only reads from GitHub. Repeat `--repo` for more repositories. Choose where the log goes with care: it shows how a private repository is worked on.

`--since` is a day, from midnight UTC. The log holds the pull requests that changed since then, with all their events, and the workflow runs that were created and the releases that were published since then. To see everything that went into a release, choose a day before the work on it began.

| Activity | Its time | What the event says besides |
|---|---|---|
| `Open the pull request` | When it was opened | `by` |
| `Review the pull request` | When the review was submitted | `result`, `by`, `by_author` |
| `Merge the pull request` | When it was merged | |
| `Close the pull request without a merge` | When it was closed | |
| `Run the workflow <name>`, or the name of its file if the workflow has no name or GitHub no longer has it | The last change of the run, which is when it ended. One event for each attempt | `result`, `trigger`, `attempt`, `started` |
| `Publish the release` | When it was published | `prerelease` |

Each event also has its `repository`, and in `source` the address of the page that shows it, so that evidence can point there.

The objects are pull requests, workflow runs and releases. Use one of them as the case, for example `import-log <file> --case-type release`. A pull request belongs to the first published release that holds its merge. A workflow run belongs to a pull request if it ran on its last commit or on its merge, and to a release if its publication started the run, or a push of its tag on the commit that the tag has now. Otherwise it belongs to the release of its pull request.

**Names stay out.** The log has no logins, names, titles, or names of branches. `by` says only `person`, `program` or `unknown`, and `by_author` whether the author reviewed their own pull request, or `unknown` if GitHub no longer has one of the accounts. An address still holds the name of the owner of the repository, which can be a person, and leads to a page that shows names.

**What the log leaves out.** The command names what it met and left out, and then the exit status is 1, otherwise 0: draft releases, reviews that are not submitted, runs that have not finished, earlier attempts that GitHub no longer has, events without a time, releases whose commits are not known, because the tag is gone or was moved after the release was published, and runs that a push to the name of a tag started on another commit, because the tag was moved or a branch has the same name. It does not name these, because it never reads them:

- Who merged or closed a pull request.
- Comments, single commits, issues and labels.
- That a pull request was closed and opened again, or that a review was dismissed later. Such a review has the result `dismissed`, at the time when it was submitted.
- Approvals of deployments, and the jobs inside a run.
- Runs that were created before `--since` and ran again later.
- Runs that GitHub has already deleted. It keeps them for a limited time, so export the log before that time is over.
- What changes while the command reads.

If GitHub refuses a request, for example because the account has used up its requests for the hour, the command stops with status 5 and writes no log, because its counts would be wrong. Each repository takes about one request for every 100 pull requests, runs and releases, one for each pull request and each earlier attempt, and at least one for each release. For each release, also those from before `--since`, the commits are read 100 at a time, from the newest back to the oldest one that no earlier release has. So a long history takes many requests. A request is sent up to three times if the connection or the server of GitHub fails. Status 5 also means that writing failed. If only the output could not be written, for example to a closed pipe, the log is there all the same. Status 2 means wrong use, 3 that the file is already there, and 4 that `gh` could not be started.
