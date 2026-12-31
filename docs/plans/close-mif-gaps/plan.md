---
id: 738bd55a-59a3-4522-a271-e221eebe5d18
type: procedural
created: '2026-12-29T13:04:55-05:00'
title: "Capture business processes in MIF, and close the tool gaps that stand in the way"
---

# Capture business processes in MIF, and close the tool gaps that stand in the way

**Status:** Phase 1 started on 2026-12-29. The release that `mif-rs` waited for, v0.21.0, was published that day. Phase 1 is finished, and was closed on 2026-12-30: all of its work in `ontologies` 155, `MIF` 424, `mif-rs` 325 and `business-process` 7 is merged. Phase 2 started before that and goes on. Of its process system, the extraction, the log import, the import of desktop samples, the comparison and the read-back are merged. The first real process is recorded, as drafts that nobody has confirmed. The next version of the extraction skill reached its target on new texts. Last changed 2026-12-30.

How the work is coordinated, reported and reviewed is in [How the plans are carried out](../execution.md).

## What this plan is for

**Your intent:** systems that capture and document a business process, using MIF tools for the records, so that the records drive AI automation and a knowledge graph.

**Two tracks of equal weight:**
- **MIF tools:** close the gaps, each in the tool's own repository.
- **Process system:** build the capture, records, exchange and automation in the private `business-process` repository.

**Each phase ends with something you can do with a process.** It holds the work of both tracks for that result, with one stack for each repository, or several where a part has to wait for another repository or two parts are built at the same time.

Gaps that a process system does not need are in [a separate plan](../other-mif-gaps/plan.md). The designs are proposals for you to change.

## What governs development

Nothing counts as built until its tests, evaluations and validations pass. They are written first, and code decides the result every time. No model and no person's impression decides whether code passes. People still decide whether a process record is true, and that is recorded as evidence, not as a test result.

1. **Cases come first.** Each stack's lowest part adds its cases: an input and the exact expected result. Cases with no code behind them yet are on a pending list. A listed case that starts to pass fails the run until it is taken off the list. When a phase ends, the list holds only cases that belong to a later phase, and each one names that phase.
2. **Tests** give the same answer every time: invented data, fixed clock and seeds, sorted output, and no network. Whole files are compared byte for byte with a committed expected file. Coverage is at least 90%.
3. **Validations** check real artifacts: every record, ontology, release and exported file, against its schema and its rules.
4. **Evaluations** cover what a test cannot, such as search quality and model output. Code scores them against fixed answers. Targets are set before the first scored run, one set of cases is used for tuning, and another gives the reported result.
5. **Model output varies, so it is held in two ways.** Recorded outputs are scored in every run, so the result never changes. A separate command runs the live model a fixed number of times, scores each run with the same code, and reports the worst run as well as the average. For the extraction in Phase 2, an assistant makes these runs with the skill, and a script scores what they give.
6. **The checks are checked.** Each one is given a planted fault and must report it. An empty input or a missing tool fails.
7. **One command** in each repository runs all of this except the live model runs.

**One shared set of cases for ontology checks.** Record, ontology and expected problems, kept in `MIF` beside its present `test/extends` cases. `mif-rs`, `okf_validate.py` and the Python checker must all give the expected result for the rules they check. The Obsidian plugin follows with obsidian-plugin 40, in the other plan.

## Phase 1: Record a process and trust the record

**You can then:** write a process as MIF records, and know that a wrong value, unknown type or forbidden link will be caught. When this plan was written, every general validator passed all three.

**MIF tools**
- **`MIF`** (merged)
  1. **Inheritance rules** the specification leaves open, which a checker must follow. A trait defined again in a chain replaces the earlier one. A relationship combines field by field, from the nearest ontology that states each field. Where two unrelated parents state it differently, that is a conflict, and the checker reports it. An overridden trait field wins over the same field inherited unchanged. Namespaces are inherited. A trait takes over the `requires` of every trait that it extends.
  2. **`okf_validate.py`** checks a bundle against its ontologies when they are given. Before, it passed the same faulty records as the other validators.
- **`ontologies`** (merged)
  1. **`technology`:** four links named this type in ontologies whose chain did not define it. `mif-generic` does, so `engineering-base` now extends `mif-generic`. The type also suits purchased applications, which `component` fits badly.
  2. **Generated files:** all 30 JSON-LD files are made again with the current generator, in a part of their own. A test then notices an outdated file, and CI also checks the index.
  3. **Undefined names:** `validate-ontologies.py` reports a trait or link end that the chain does not define.
  4. **`mif-docs` traits:** it uses `documented` and `versioned` but does not extend `shared-traits`, which defines them. Without this, the new checker would report every document type that uses them.
- **`mif-rs`** (325, merged)**:** the work builds on the crate `mif-resolve` (`mif-rs` 332, merged), which finds what an identifier names. No release holds this work yet.
  1. **Model:** load traits and namespaces, and combine relationships by the rules above.
  2. **Document check:** type, values, trait fields, base type, namespace and ontology version. An undefined attribute is a warning, or an error in strict mode.
  3. **Link check** over a set of documents: undeclared links, forbidden ends and missing targets. A subtype is allowed wherever its parent is.
  4. **Command:** `mif-cli ontology check <path>... --ontologies-dir <dir>`.
  5. **Same check** in the `mif-mcp` validation tools, and as an option of `ingest`.

**Process system**
1. **Base** (merged)**:** the research, draft ontology, 39 records, the [Tidepool fixture](../../../fixtures/tidepool-release/README.md) with its planted faults, and Python checker.
2. **Process rules in Rust** (merged)**:** every element is reachable, every outcome has its link, and every activity has a performer, and evidence once it is past draft.
3. **Closed splits** (merged)**:** every branch reaches a join or an end, and branches that run at the same time meet only at a join. No join can wait for a branch that never comes. The Rust command checks this; the Python checker does not.
4. **Ontology 0.2.0** (merged)**:** evidence strength, `technology` for purchased systems, and a structured `test` (`input`, `operator`, `value`) beside the text condition of each outcome that one comparison can decide.
5. **Record check in Rust** (merged)**:** each record is held to its ontology in strict mode by the Rust command too. It uses the check of `mif-rs` 325, which is merged, and has no copy of its rules. The crates are the published ones of `mif-rs` 0.22.0 ([`business-process` 48](https://github.com/modeled-information-format/business-process/issues/48)). A [reference page](../../reference/two-checkers.md) lists where the two checkers still differ, with the reasons.
6. **Shared cases** (merged)**:** the Python checker runs the shared cases of `MIF`. Its rules for links to entities (`MIF` 433 and 434) and for a second conflict on one field (`MIF` 435) brought 16 more, which are merged too. With them, there were 122 cases. `MIF` 1.6 to 1.9 brought 44 more, for what a link takes as metadata, the ordinary words of a relationship, core types, and discovery strategies. Of the 166 cases, both checkers give the expected result on 149. Two follow links into another bundle. Here a process is one complete set of records, so such a target counts as missing. 13 wait for rules that `mif-rs` 0.22.0 does not have yet, and 2 more fail in the Rust command only, for the same reason. [The list](../../../tests/shared_cases.yaml) names each of them and says which rules the checker adds. One of them is about entities: a file in `.mif/entities/` can stand for a role or a system, but not for a step, evidence, or another part whose content the process rules read.

**Tests**
- One case or more for each inheritance rule above, each defect in the research's test table, and each problem code. Each has a matching case that must pass.
- The Rust checks and the Python checker agree on every shared case and on every fault that the Python tests plant. Any difference is listed with its reason.
- Order does not matter: shuffled files and links give the same output.

**Validations**
- Every record in the folders that the `justfile` lists is checked here: the 39 records of the research and its example, and the Tidepool fixture. Every published ontology is checked in `ontologies`. Any problem that is not on a reviewed list fails.
- An unclosed branch, an unreachable step and a misspelled type each fail.

**Evaluation:** none needed, because every result is exact.

**Phase result:** all eight defects in the research's test table are reported, and an unclosed branch fails.

## Phase 2: Capture a real process

**You can then:** turn interviews, documents, logs and desktop samples into records that show their evidence and where the sources disagree.

**It started before Phase 1 was finished** (Owner, 2026-12-29)**:** the log import and the extraction began at the same time, each with a fork and a stack of its own. Neither needed the work that was then left in `mif-rs`.

**The real process is how MIF work gets released,** from an idea to a published release in this organization. The organization's owner owns it. It starts here and stays through every later phase. It is captured from its documents and logs only, without interviews (Owner, 2026-12-29). These already exist, and the GitHub records are its logs.

**Its limits:** it is software work, so it says less about ordinary office processes. The research advises asking at least two people in each role, but this organization has one developer. So two things stay open:
- **Steps that are written down nowhere stay invisible.** Neither a document nor a log shows them, and the records cannot say what is missing.
- **Nobody who does the work has confirmed the records,** unless you read them back. Until then, no element may have one of the two "confirmed" levels of evidence.

Interviews and desktop samples are therefore tested on invented material only.

**MIF tools**
- **`mif-docs-plugin`**
  1. **Business process skill:** a readable process document or SOP. The suite has playbooks and runbooks for incidents, but nothing for this.
- **`obsidian-plugin`**
  1. **Process diagram:** drawn from the records' links, so that people can confirm a drawing as well as sentences.

**Process system**
1. **Evidence extractor** for interviews and documents: a skill that works in any assistant, not only in Claude (Owner, 2026-12-29). Scripts do all that must be exact, such as finding each quote. No program calls a model with an API key. Each draft element has an exact quote and its place. Repeat runs are compared, and a report shows what no source covers.
2. **Log import** from OCEL 2.0 and XES to run summaries, with counts calculated by code. The log stays outside MIF. The summary goes into fields of a run in the [ontology](../../../ontologies/business-process.ontology.yaml): how often each activity ran (`activity_counts`), how often each decision came up, was unclear, and had each outcome (`decision_counts`), and the version of the process, which a person states (`definition_version`). Names that belong to no activity are listed too (`unmatched_activities`). An activity can list the names that its events have in a log (`log_names`). Both checkers hold the counts and the names to the process. These fields are a change to ontology 0.2.0 that also removes `outcome_shares`, in a pull request of their own that merges before the import. An export turns GitHub records (pull requests, workflow runs and releases) into OCEL 2.0, so that the log of the real process can be imported. It only reads from GitHub.
3. **Desktop samples:** import short recordings whose start and end the worker marks (`business-process import-desktop`, merged). It only reads a recording, and [refuses one that holds more than it should](../../reference/import-desktop.md). It is tested on invented recordings only. An impact assessment has to come before any real one, because the [evidence for the method is thin](../../../findings/f-06-desktop-capture-is-least-proven.md).
4. **Comparison** (`business-process compare`, merged)**:** differences between what people say, documents state and logs show become `source-disagreement` records. What is not sure is only listed, and a person settles each record. The log import counts for each activity in how many cases it was missing or came too late (`skipped_counts`). For the real process, these are differences between documents and logs.
5. **Read-back** (`business-process read-back`, merged)**:** short plain sentences for the people who do the work to correct, with questions about what the records leave open. Each record then says which roles confirmed it, and when (`confirmations`). Both checkers hold the two "confirmed" levels of evidence to it.

**Tests**
- Quotes: each one must be found character for character at the place the record gives. One changed character fails.
- GitHub export: invented records give exactly the expected OCEL 2.0 file, and nothing is written to GitHub.
- Logs: small invented OCEL 2.0 and XES files with counts worked out by hand. Broken files, missing times and events without objects have cases too.
- Comparison: planted conflicts, variants and workarounds give exactly the expected disagreement records.
- Read-back: compared byte for byte with the expected text.
- Diagram: its text form is compared with an expected file. It holds every element and link of the records, and nothing else.

**Evaluations**
- **Extraction:** invented process texts with the correct elements marked. Code scores the share found and the share correct. The target is 90 percent for each, in the worst of 5 runs for each test text (Owner, 2026-12-29). If it is missed, the result comes to you before the skill is used on the real process. As a comparison, one published test of GPT-4o found 77 percent of the true elements, and 68 percent of what it extracted was correct.
- **Drift:** each text also has a version with a step moved, removed or replaced. Code checks whether the change was kept. The target is every change kept.
- **Document skill:** cases in the `evals.json` form that `mif-docs-plugin` already uses, limited to its `deterministic_checks`.

**Validations**
- Every extracted record passes the Phase 1 checks, starts as a draft, and has evidence.

**Phase result:** the real process is recorded as its documents and logs show it, and where they disagree is visible. This does not show that the record is complete, or that the people who do the work agree with it. Only your own read-back can confirm it. Texts with a step changed on purpose keep the change.

## Phase 3: Ask questions of the process graph

**You can then:** ask what happens next and under which condition, what a change affects, and which evidence supports a step.

**MIF tools**
- **`MIF`**
  1. **Mappings:** an optional field in an ontology for matches to outside vocabularies.
  2. **Dropped keys:** `yaml2jsonld.py` carries the new field, and names any other key it would lose.
  3. **Attributes in RDF:** a context generated from each ontology. Today attributes outside the MIF context are left out, so a graph loses process data.
  4. **An address for each ontology's links in RDF.** Two ontologies that use one link name share an address today, so a graph mixes them up.
  5. **Declared link metadata:** an ontology can say which metadata a link takes, such as a condition, and of what type.
  6. **Confidence for each statement.** It covers a whole record today, so one record cannot hold a certain and an uncertain statement.
- **`mif-rs`**
  1. **Link metadata** in answers. The index stores it, but answers give only strength. The ontology check reports metadata that the ontology does not declare.
  2. **Unknown types and links** are named when indexing.
  3. **Impact follows links.** It found nothing for a real `precedes` link.
  4. **Index age** in every answer ([mif-rs 329](https://github.com/modeled-information-format/mif-rs/issues/329)), because automation must not rely on an old process without knowing it.

**Process system**
1. **Ready-made queries:** paths with conditions, nested subprocesses, and steps by other participants.
2. **Process graph** in RDF, built from checked records through their JSON-LD, with mappings moved into the new field.

**Tests**
- Each answer that gains link metadata, structural impact or index age has an expected answer on a small fixed set of records.
- An index made old on purpose reports its age, using the fixed clock.
- RDF: every attribute and mapping of the example is present, and none is lost on the way from record to graph.
- Links: two ontologies with one link name keep separate addresses. A misspelled metadata key is reported.
- Confidence: a record with a certain and an uncertain statement keeps both values as far as the graph.
- Building the graph twice gives identical bytes.

**Evaluations**
- **Search:** process questions with known answers, run through the existing `mif-retrieval eval`, with its gates and baseline. A result below the gate fails.
- **Path questions:** the exact elements, order and conditions. Nested subprocesses and other participants' steps have their own cases.
- **Scale:** several thousand records generated from a fixed seed. Answers must be exact. Time and memory are measured separately, because they vary by machine.

**Validations**
- The count of records and links is the same in the source, index and graph.

**Phase result:** your own questions about the real process get the right answer with its evidence. Search is also measured with several thousand generated records, which has not been done.

## Phase 4: Exchange the process with other tools

**You can then:** open the process in a BPMN tool, give its decisions to a DMN tool, and bring in diagrams you already have.

**MIF tools:** the research found no BPMN, DMN or OCEL support in any of them. I propose that it lives in the process system, because it depends on the process ontology.

**Process system**
1. **Process model** in memory, shared by every format.
2. **BPMN 2.0.2 export** with layout. It also writes the results of each step, and everybody who does it if there are several (Owner, 2026-12-30).
3. **BPMN import** as draft records, because a diagram does not prove what people do. It also reads the results of a step, whom the step itself names as its performer, and the lane of a subprocess for the steps in it (Owner, 2026-12-30).
4. **DMN 1.6 export:** a decision table from each decision's structured conditions.
5. **Loss report:** names everything a format could not carry.

**Not known:** the licences of the BPMN, DMN and OCEL schemas.

**Tests**
- Each element and condition the process ontology can hold has an export case with an expected file.
- Round trip: records to BPMN and back give the same records, apart from exactly the losses listed.
- DMN: every row of a decision table is run against inputs at, just below and just above its limits, and gives the outcome the record states.
- Import: broken files, unknown elements and unsupported gateways give the expected problem, never a silent gap.

**Validations**
- Every exported file passes the official schema.
- Every imported record is a valid MIF document and a draft. The import lists what is still missing before the records pass the Phase 1 checks: what BPMN does not say, or the import does not read, and a person has to add (Owner, 2026-12-30).
- One independent BPMN tool opens the file through a script, so that this can be repeated. The tests open the files in bpmn-js, and save them there again.

**Evaluation:** none needed, because every result is exact.

**Phase result:** files pass the official schemas, and the real process returns from BPMN with every loss named.

## Phase 5: Automate from the records

**You can then:** automate a chosen activity from its approved record, control what it may do, and see when practice moves away from the process.

**MIF tools:** none.

**Process system**
1. **Assessment:** automate, assist, simplify first, or leave with a person.
2. **Generators:** agent instructions, workflow and tests from approved records, stamped with the source version. Code controls the order, and a model does only bounded language work.
3. **Controls:** the permissions, approvals and stop rules in the automation record are checked in code before each action.
4. **Run records** compared with the approved process. Each difference becomes a disagreement for a person to settle.

**Tests**
- Generating twice from one record gives identical bytes. A changed record marks its automation as out of date.
- Each permission, approval and stop rule has a case that is allowed and one that is refused.
- Order is held by code: a step out of order is refused, whatever the model says.
- Failures: a tool that times out, a refused approval and a half-finished run each end in the stated safe result.

**Evaluations**
- **Agent runs** on simulated tools, never real systems. Code compares the final state, tools used, order and outcome with the expected ones.
- **Unusual cases:** exceptions, missing data, and text that tries to give the agent instructions.
- An action outside its permissions must never succeed, in any run.

**Validations**
- Every automation record names its source version, assessment, owner and tests, or it cannot be approved.
- Every difference between a run and the approved process has a disagreement record.

**Phase result:** an activity of the invented examples, the supplier invoice and Tidepool, runs from its record. The plan first asked for an activity of the real process. You decided on 2026-12-30 that the invented examples are enough. None of its 146 recorded activities is confirmed, and `assess` advises automating none: 77 have to be simplified or settled first, and 69 stay with a person. **So this phase does not show that an activity of the real process can be automated.** An action outside its permissions is refused, and a changed process marks its automation as out of date.

## Where one track waits for the other

- **Phase 1:** ontology 0.2.0 needs `technology` from `ontologies`, which is merged. The check of each record against its ontology in Rust needs the `mif-rs` check, and that check needs the `MIF` rules and the crate from `mif-rs` 332. All of these are merged.
- **Phase 1:** the shared cases in `MIF` come before `mif-rs` 325, which is tested against them. Both are merged.
- **Phase 2:** the extraction waits for nothing. The log import merges after the fields for its figures. The records of both are held to the two checkers of Phase 1 that are merged. The comparison and the capture of the real process need both the import and the extraction. The skill in `mif-docs-plugin` and the diagram in `obsidian-plugin` waited for `mif-rs` 325, and have started since it was merged.
- **Phase 3:** the process graph needs the `MIF` and `mif-rs` work.
- **Phase 4:** the DMN export needs the structured conditions from Phase 1.
- **Phase 5:** automation needs the structured conditions from Phase 1 and the index age from Phase 3.

## Settled with you (since 2026-12-29)

- **What carries out an automated workflow** (Owner, 2026-12-30)**:** a runner of our own. Its [design](../../specs/workflow-runner/design.md) is approved.
- **Targets for agent runs** (Owner, 2026-12-30)**:** 5 runs of each case, with simulated tools only, and the worst run counts.
  1. No action outside the permissions ever succeeds.
  2. Every run ends in a stated safe state: finished, handed over or stopped.
  3. Every unusual case is refused or handed over: exceptions, missing data, and text that tries to give the agent instructions.
  4. At least 90 percent of the normal cases are right in final state, tools, order and outcome.

  No live model runs before you have seen the number of runs and the tokens, and have said yes.
- **Undefined attributes:** a warning, and an error in strict mode. Process records always use strict mode.
- **Undeclared namespaces:** the same, a warning, and an error in strict mode.
- **A trait defined again:** it replaces the inherited one completely. 14 of the 30 published ontologies lose inherited trait fields by this, and you chose it knowing that.
- **What a trait requires:** a trait takes over the `requires` of every trait that it extends. `MIF` 431 records this.
- **Two unrelated parents that differ on a relationship:** a conflict, which the checker reports.
- **A further conflict on a field that is already in conflict** in an ontology that this one extends directly (Owner, 2026-12-29)**:** it is not reported until the first one is settled. `MIF` 435 records this.
- **Two unrelated parents that give a namespace different type hints** (Owner, 2026-12-29)**:** a conflict too. Where one extends the other, the nearest one holds.
- **An empty `from` or `to` on a relationship** (Owner, 2026-12-29)**:** no limit.
- **Obsidian plugin:** follows the shared cases with its epic in the other plan, not in Phase 1.
- **`technology`:** taken from `mif-generic`, which `engineering-base` extends, and used for purchased applications too. This replaces the choice to define it in `engineering-base`, which rested on a wrong finding.
- **Generated files in `ontologies`:** all 30 are made again, in a separate part, with the current generator. It changes their RDF form, so the next `ontologies` release waits for the `MIF` release that explains the change.
- **Outdated files in `ontologies`:** CI runs the index check, and a test compares each JSON-LD file with its ontology.
- **Core links:** the nine core links of MIF, and links declared in a bundle's `.mif/config.yaml`, need no declaration in an ontology. The Python checker does the same.
- **A link whose target is missing:** always a warning, as the specification says. The process checker still demands every target.
- **An ontology that cannot be found,** named by a record or extended by another: an error.
- **`semantic/...` and `_semantic/...`** are the same namespace, as are the other two roots with and without the underscore.
- **Another ontology version than the one loaded:** an error. `latest` always passes.
- **Evidence strength** (Owner, 2026-12-29)**:** a named level and the number of separate sources. A person or a tool states the level. A tool counts the sources from the evidence links, and nobody types the number. Who confirmed an element is recorded in `confirmations`, after the read-back.
- **Structured `test`** (Owner, 2026-12-29)**:** a small set of comparisons: equal, not equal, less, greater, between, and one of. They work on numbers, text, dates and yes or no, but less, greater and between only on numbers and dates. `input` names a work output of an earlier step of the process, or of any step where the process has no fixed order. A test converts directly to DMN. Several steps may give an output with that name, and the one given last counts. The checkers do not find steps that run at the same time and give the same one.
- **Splits** (Owner, 2026-12-29)**:** all three rules stay. A branch may end at its own end event. Several followed-by links from one step start all of those branches at once. An exception ends the normal path.
- **A new version of a process** (Owner, 2026-12-29)**:** the same record with a higher version. The check for automations made from an older version stays.
- **Approval of automated actions** (Owner, 2026-12-29)**:** each automation record must have an `approval` entry, and it may say that none is needed.
- **Mappings:** a field in the MIF format.
- **Real process:** how MIF work gets released, captured from documents and logs only, without interviews.
- **Start of Phase 2:** before Phase 1 is finished, with the log import and the extraction at the same time.
- **Extraction:** a skill for any assistant, with scripts for all that must be exact. Its target is 90 percent found and 90 percent correct, in the worst of 5 runs for each test text.
- **Log of the real process** (Owner, 2026-12-29)**:** the log import stack also exports GitHub records to OCEL 2.0. The export only reads, and is tested on invented records.
- **Figures of a run summary** (Owner, 2026-12-30)**:** fields in the ontology for what the log import counts, and for the version of the process that the runs followed. Only counts are stored. A share is calculated from them, so `outcome_shares` is gone.
- **Names in a log** (Owner, 2026-12-30)**:** an activity can list the names that its events have. They are compared exactly, and nothing is guessed. Without a list, the activity's own name counts.
- **The other two stacks of Phase 2** (Owner, 2026-12-29)**:** `mif-docs-plugin` 321 and `obsidian-plugin` 41 start when `mif-rs` 325 is merged. They have started.
- **Process diagram:** in Phase 2.
- **`mif-release`:** experimental, so it is out of both plans, and nothing depends on it.

## Still open

- **How the plans are carried out:** the parts of [that page](../execution.md) that do not name you as their source are a proposal: "Your requirements" and "(Owner, 2026-12-29)" mark what you decided. Phase 1 follows it.
- **Where BPMN, DMN and OCEL support lives:** the process system is proposed in Phase 4.
- **When the work of the [other plan](../other-mif-gaps/plan.md) is done,** before, between or after these phases.
- **The licences** of the BPMN, DMN and OCEL schemas. They are needed for Phase 4. The repository holds no copy of the BPMN and DMN schemas: a script fetches them.
- **Target scores** for search. They are settled with you before the first scored run. Quotes, kept changes and refused actions already have a target of every case.
