---
id: 7576edc3-7f8d-4de0-a27b-c4ebc5fa1558
type: procedural
created: '2026-12-29T13:04:55-05:00'
title: "How the plans are carried out"
---

# How the plans are carried out

**Status:** Phase 1 started on 2026-12-29, in all four repositories. The release that `mif-rs` waited for, v0.21.0, was published that day. `ontologies` 155, `MIF` 424, the first parts of `business-process` 7, ontology 0.2.0, the shared cases, and `mif-rs` 325 are merged. The record check in Rust is built, as the last part of `business-process` 7. Phase 2 started before Phase 1 is finished: its extraction, log import, import of desktop samples, comparison and read-back in `business-process` 8 are built. Last changed 2026-12-30.

This covers the [main plan](close-mif-gaps/plan.md) and the [plan for the other gaps](other-mif-gaps/plan.md). They say what is built, and [the tracing table](gap-tracing.md) shows where each gap is closed. This page says how the work is coordinated.

## Your requirements (2026-12-29)

- The orchestrating session coordinates each repository's work through forks.
- All work is examined, planned from the issues and plans, and understood before it begins.
- Questions and gaps are settled by asking you, at every stage.
- All work in `mif-rs` is based on v0.21.0 or newer, never on anything before it. You lifted the hold on 2026-12-29, and the work has started.
- All work passes the `health-review` and `project-docs` reviews. Since 2026-12-30, each has [at most two passes for each change](#reviews).
- All work is delivered with the `stacked-prs` skill. All three skills are in the `project-standards` plugin of the organization's plugin marketplace.
- Every pull request carries the label `project: business-process`, and all of them are in one GitHub Project.
- Forks report to the orchestrating session often, so that the work stays aligned.

The rest of this page is my proposal for meeting them.

## Who does what

- **You** decide what the plans leave open, when an epic closes, and each release.
- **The orchestrating session** holds the intent, the plans and the order of work. It starts the forks, checks their reports, clears what blocks them, merges the stacks in the right order, and brings you every decision. It does not build, and it does not repeat a fork's work.
- **A fork** is a copy of the orchestrating session, so it starts with the same intent and plans. It owns one stack, in one repository, for one phase, in a worktree of its own: it plans, builds, tests and reviews it, then opens its pull requests and manages them until they are merged. That repository's own instructions apply.

One fork works in a repository at a time. The exception is `business-process` now: the log import and the extraction of Phase 2 run at the same time, beside the rest of Phase 1 (Owner, 2026-12-29). Each has a stack of its own that starts from `main`, and stays out of the files of the others. Forks run together only where "Where one track waits for the other" in the main plan allows it. A later phase gets new forks, so that they start from what is merged by then.

## Understand first, then build

Before any code in a stack, the fork reads its epic, the parent epic, the plan, this page, the repository's own instructions, and the current source and tests that the work touches. It then gives the orchestrating session a short work plan:

- the purpose, in its own words, and what a user can do afterwards
- each gap, with where it is in the current source, or that it is no longer there
- the parts of the stack, and the cases for each with their expected results
- what other repositories rely on, and what this work relies on
- **every question, assumption and gap,** including any difference between the epic, the plan and the source

The orchestrating session compares it with your intent and the plans. The work plan is written into the epic, in the same public or private terms as the epic itself. **Work starts when no question that blocks it is open.** The other questions are collected, and work goes on.

**Questions at any time:**
- A fork first looks for the answer in the source. What cannot be found out is a question, never a guess or a default.
- Forks cannot ask you directly. They stop the affected work and report, and the orchestrating session asks you with the question tool: one decision for each question, with its consequences and a recommendation.
- Your answer goes into the plan and the epic before the work goes on. If an answer changes other work, that work is planned again.
- Work that does not depend on the question may go on.

## Stacks

All work goes through the `stacked-prs` skill, in both plans: one stack for each repository in each phase, or several where a part has to wait for another repository or two parts are built at the same time. `business-process` 7 is a case of the first, and 8 of the second.

- **The parts are those the epic lists, lowest first.** For `business-process` 7, the main plan is newer than the epic and decides. The merge order below says which of them wait for another repository. The cases are the lowest part and the code builds on them, so even work with one item in the plan is a stack of at least two parts.
- **Each part passes the repository's full check by itself.** Cases still waiting for code are on the pending list, so the lowest part passes too.
- **Review fixes go into the part that holds the cause,** not on top. This includes corrections to documents.
- **The skill's own script** checks the stack before each risky step, and before and after a merge.
- **One label on every pull request,** in every repository and both plans: `project: business-process`. All six repositories of the plans have it since 2026-12-29. Each part gets it when its draft is opened, and a stack is not reported as opened until every part has it.
- **The forks open and manage the pull requests** (Owner, 2026-12-29). They need no approval from you. This replaces the earlier choice of two approvals for each stack.
- **The orchestrating session merges** when all checks, reviews and criteria are met (Owner, 2026-12-29), and then tells you: both reviews are finished as described under Reviews, CI is green on every part, no thread is open, and the stack is up to date with `main`. You said yes in advance to merging the pull requests with this label. Later work starts from the merged result.

## Reports

A fork reports at these points:

1. **When its study is done,** with its work plan. It waits only if a decision of yours blocks the work. Otherwise it goes on.
2. **When its draft pull requests are open,** with both reviews passed, **and when all of them are ready,** with their checks finished.
3. **At once** when a check fails for a reason it cannot explain, a review runs out of passes with an important defect that is not fixed, the plan does not fit the code, or an interface that another repository uses has to change.

Questions that block nothing are collected and asked together.

Each report gives:
- the part, its commit, and what a user can now do
- the command that was run, and its real result
- how many cases are still pending
- anything that differs from the plan, and why
- what is not known, and what comes next

**A report is a claim until it is checked.** The orchestrating session checks a finished stack once, before the merge: it runs the full check and compares the result with the plan and your intent. It then answers with one of three: go on, correct this, or stop for your decision.

**You get a short summary** when a phase starts, when each stack is merged, and at the end of the phase. You hear at once about anything that changes the plan. No fork changes what is planned: that goes into the plan files with your decision. A fork does bring the status in them up to date.

## Merging and timing

The orchestrating session runs this. Each stack moves through these states, and they are never mixed up: built here, reviewed, pull requests open, merged, released. Done means merged.

**Merge order in Phase 1:**

1. **`ontologies` 155.** Merged. The published copies change only with the next release.
2. **`MIF` 424.** Merged. Each merge there makes `mif-spec.dev` build again, with all that is merged in `.github` and `doc-site`.
3. **`business-process` 7, first parts,** with the process rules in Rust. Merged, and so is ontology 0.2.0.
4. **`mif-rs` 325.** It starts from v0.21.0 or newer, and takes the shared cases from `main` of `MIF`. They include those of `MIF` 431 to 435, which came after 424. It builds on the crate `mif-resolve` from `mif-rs` 332, which is merged. This work is merged too.
5. **`business-process` 7, the check of each record against its ontology in Rust,** in one pull request. It uses the crates of `mif-rs` 325 from one pinned commit, until a release holds them. The shared cases for the Python checker are merged, in a stack of their own. So are the 16 cases of `MIF` 433 to 435, which followed in one pull request.

**The first two stacks of Phase 2,** the log import and the extraction, wait for none of these. The log import merges after the pull request that gives the ontology its fields for the figures of a run summary. The Phase 2 stacks in `mif-docs-plugin` and `obsidian-plugin` waited for `mif-rs` 325, and have started since it was merged.

A stack that is ready does not wait for one it does not need. Before each merge, the stack is brought up to date with `main` and its checks run again. After it, the forks that depend on it are told to go on.

**Who does what with an open stack:** the fork that built it opens the drafts, adds the label and the project, corrects what fails in CI, and marks the parts as ready when CI is green. The orchestrating session merges.

**One step or several:** in `business-process`, a whole stack merges in one step. In a repository that asks for an approval, GitHub's admin bypass merges one part at a time.

**After the last merge of a stack,** the orchestrating session ticks off what is done in the epic, and asks you before it closes the epic. The next stack that merges in `business-process` brings the status of the plans and the [tracing table](gap-tracing.md) up to date, after it has been brought up to date with `main`. Stacks that run at the same time leave these pages alone until then.

**Releases are separate and later.** `MIF` is released before `ontologies`. In this work, neither the orchestrating session nor its forks cut or tag a release, or start a release workflow, without your explicit involvement, each time.

## Reviews

Each stack goes through these in order, before its pull requests are opened:

1. **The repository's full check,** with no pending cases except those of a later phase.
2. **`health-review` of the change, at most two passes in total, both at `medium`** (Owner, 2026-12-30). The limit is for the whole change, not for each slice of it. The second pass is only done if the first one found an important defect. Every defect that came with the change is fixed, and so is every important older one.
3. **`project-docs` review of the change, with the same limit** (Owner, 2026-12-30). A new, separate reader does each pass, and each reader counts as one. It comes second, so that the pages describe the reviewed code.
4. **The full check again,** because both reviews change files.

**These limits come before what a skill says** (Owner, 2026-12-30). No review is raised above `medium`, even if the skill or its status asks for it. There are no extra rounds.

**A review passes when it reaches its stopping point** (Owner, 2026-12-29). Either it ended healthy, or its passes are used and every important defect is fixed. Your workspace rules treat such a review as finished. Minor defects are fixed in both cases. In the second case, the pull requests say plainly that it did not end healthy. In both, they say what no reviewer read. Only a review that runs out of passes with an important defect that is not fixed comes to you.

**When a review ends:** at its stopping point, as above. Your workspace rules say so for `health-review`, and here it holds for `project-docs` too. Both skills also ask the owner to agree the plan and to close the review. That is answered by this, so nobody asks you again. The fork records it as a choice made by the rules, and never as your words.

**Between repositories:** at the end of each phase, the shared cases and the phase's example run through all the changed tools together. Separate reviews cannot see faults between repositories.

**Who runs the reviews:** the fork that owns the stack runs both skills, and each skill starts its own separate readers. If a skill cannot run in a fork, the fork reports it at once.

## Epics

Each phase has an epic in the private repository, with one sub-issue for each repository. Epics in the tool repositories are public, so they describe only the tool's gap. Pull requests name the epic they belong to.

- **[Phase 1: Record a process and trust the record](https://github.com/modeled-information-format/business-process/issues/1):** [business-process 7](https://github.com/modeled-information-format/business-process/issues/7), [MIF 424](https://github.com/modeled-information-format/MIF/issues/424), [ontologies 155](https://github.com/modeled-information-format/ontologies/issues/155), [mif-rs 325](https://github.com/modeled-information-format/mif-rs/issues/325)
- **[Phase 2: Capture a real process](https://github.com/modeled-information-format/business-process/issues/2):** [business-process 8](https://github.com/modeled-information-format/business-process/issues/8), [mif-docs-plugin 321](https://github.com/modeled-information-format/mif-docs-plugin/issues/321), [obsidian-plugin 41](https://github.com/modeled-information-format/obsidian-plugin/issues/41)
- **[Phase 3: Ask questions of the process graph](https://github.com/modeled-information-format/business-process/issues/3):** [business-process 9](https://github.com/modeled-information-format/business-process/issues/9), [MIF 425](https://github.com/modeled-information-format/MIF/issues/425), [mif-rs 326](https://github.com/modeled-information-format/mif-rs/issues/326)
- **[Phase 4: Exchange the process with other tools](https://github.com/modeled-information-format/business-process/issues/4):** [business-process 10](https://github.com/modeled-information-format/business-process/issues/10)
- **[Phase 5: Automate from the records](https://github.com/modeled-information-format/business-process/issues/5):** [business-process 11](https://github.com/modeled-information-format/business-process/issues/11)
- **[Other MIF gaps](https://github.com/modeled-information-format/business-process/issues/6):** [MIF 426](https://github.com/modeled-information-format/MIF/issues/426), [ontologies 156](https://github.com/modeled-information-format/ontologies/issues/156), [mif-rs 327](https://github.com/modeled-information-format/mif-rs/issues/327), [mif-docs-plugin 322](https://github.com/modeled-information-format/mif-docs-plugin/issues/322), [obsidian-plugin 40](https://github.com/modeled-information-format/obsidian-plugin/issues/40)

## Finding all of the work

```bash
gh search prs --owner modeled-information-format --label "project: business-process" --limit 200
```

This lists every pull request of both plans, open and merged. **GitHub Project:** [Business process](https://github.com/orgs/modeled-information-format/projects/16), number 16, is private. Each pull request is added to it when its draft is opened:

```bash
gh project item-add 16 --owner modeled-information-format --url <pull request address>
```

The orchestrating session compares the list and the project with the plans at the end of each phase.

## What it costs

- The main plan has at least 16 stacks: six in Phase 1, five in Phase 2, three in Phase 3, one in Phase 4 and one in Phase 5. Phase 1 has six because `business-process` 7 needs three: the first parts, ontology 0.2.0 and the shared cases. Phase 2 has five because `business-process` 8 needs three: the log import, the extraction and the rest. The other plan has five groups of work, one for each repository.
- Each of these 21 gets both reviews. Until 2026-12-30, the limits for these were six code passes for each slice and three documentation rounds. Since then, they are two passes for each change in either review, both at `medium` (Owner, 2026-12-30). A review ends sooner when a pass finds nothing important. Seven small additions are single pull requests with code reviews only: `MIF` 431, 433 and 435 with one at `low` each, `MIF` 432 and 434 with two at `low` each, `ontologies` 164 with one at `low` and one at `medium`, and the links to entities in `business-process` with one at `low`. The fields for the figures of a run summary and the record check in Rust are single pull requests too, but each with both reviews. Those two were done under the older limits: at most three passes of the code review, and a documentation review that read only the changed pages.
- You are asked when a plan leaves something open, when a review runs out of passes with an important defect that is not fixed, when a check of a finished stack needs your decision, before an epic closes, and before each release. No stack needs an approval.
