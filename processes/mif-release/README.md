# How MIF work gets released

Two accounts of the same process, taken from documents, and what the releases of `mif-rs` from 2026-10-01 to 2026-12-25 show about each of them. Every record is a draft. No person who does the work has confirmed one yet.

| Folder | The account | Elements | Records |
|---|---|---|---|
| `mif-rs/` | How `mif-rs` is released, by its runbook and its release skill | 213 | 518, and one run |
| `organization/` | How any repository of the organization is released, by the organization's runbook | 83 | 198, and one run |

Both have the `process_key` `mif-release`.

## The sources

| Source | Commit | SHA-256 |
|---|---|---|
| `mif-rs`, `docs/runbooks/RELEASING.md` | `5fa392c29bdf4dde348ab3aab84fef58629d885c` | `5e20565472691792bd0cdc5029c3ffd521bb889956dd0cad9b818a070114967b` |
| `mif-rs`, `.github/skills/release/SKILL.md` | `3c7a94a2394b04f173f407b76fc4161e009f582e` | `43c247e2738990beedf0e1fdca0b44b200d6145bb24d30a636498ce8d7addfe7` |
| `.github`, `docs/runbooks/release-runbook.md` | `b05e28bc3015b7649f9f3108c6071a26638dc511` | `c7f4e153b3b0f6dd241ad30355375af62fa75a7b0b8b3490ad05f32809e59e61` |

The tags of all twelve releases, v0.10.0 to v0.19.1, hold exactly these texts of `mif-rs`. The organization's runbook did not change in that time. The `source_ref` of each piece of evidence is the address of the text on GitHub, without `https://github.com/`.

## How the drafts were made

Five separate readers wrote a draft of each account with the skill [extract-process](../../skills/extract-process/SKILL.md). All ten were the same model, Claude Opus 5.6, so they can share a mistake. The drafts were compared with the script of the skill. Each difference was settled with the text, not by the majority. Where the text leaves it open, it is an open question.

The script found every quote at its place. That does not show that a quote supports its record.

Two things were added to the records after the script had made them, because it does not write them: the open questions, which stand in the record of each process, and `log_names`. Each step whose performer rests on one general sentence says so in `known_ambiguities`.

## Settled differences: `mif-rs`

R is `RELEASING.md`, S is `SKILL.md`. The numbers are lines.

| The drafts differed on | Settled as | Because |
|---|---|---|
| One flow, or a choice at the start between the skill and work by hand (reader 1) | One flow, as in the skill. What the runbook does otherwise is an exception | R 50 prefers the skill, and R 52-54 calls the manual procedure the same process |
| The performer of the skill's steps: the skill, or nobody | The skill, marked as doubtful at 52 steps | R 50-51 says that the skill orchestrates releases end to end. No step names it |
| The performer of the steps that only the runbook gives | Not stated | R 132-176, 248-314, 318-407 name nobody |
| The names of the workflows | `Release workflow` and so on | R 200-206 |
| What follows if a crate is not publishable: stop, or go on (reader 3 made it a choice) | Goes on after the question. What a "no" leads to is an open question | S 109-112 |
| After a question about the argument or an empty changelog: the end, or a way back | The end | S 121 and 124 say stop, and give no way back |
| The semver gut-check: a step and a choice, or a choice only | A choice only | S 132-133 is one "if" |
| `just check` and `just msrv` as steps of the flow | An exception, with both quotes | R 153-156 against S 148-152 |
| When `Cargo.lock` is renewed: after the version bump, or before the commit | After the version bump | S 143 says after the edit |
| The place of the four steps that only the checklist has | Between the local validation and the commit, with an open question | R 153-170 gives this order. No source brings the two lists together |
| Version bump and pull request | The flow has the branch and the pull request | S 137 and 154. R 170-175 is the exception |
| A failed required check: only a rule, or a choice to fix or stop | A choice, with a way back to the checks | S 26: fix it, or stop and report |
| The failures of the playbook: exceptions, or choices with steps | Exceptions | S 246-257 is a table of symptoms and actions, and gives no way on in the flow |
| "Do not attest" after a mismatch: in the exception only, or also a rule | Both | S 253 forbids it |
| Whether the container chain runs: a rule or a choice | A choice | S 99-101 says that the gate controls whether the chain runs at all |
| Whether a crate version is already live: a choice or a rule | A rule | S 207-208: such versions are skipped, which is no error |
| A missing attestation: a choice or a rule | A rule | R 240 states it as a gate |
| The report on the publish run: part of the monitoring, or a step | A step | S 211-212 asks for it by itself |
| The place of the Trivy scan | Last in the chain, with an open question | S 217-223 gives no order |
| The order of the checks after the release: images or crates first | Crates first | S 287-308. R 278-294 has the other order, and says nothing about its meaning |
| Rollback: a start of its own, or a choice after the report | A start of its own | R 42 "if needed", and R 318 is a section of its own |
| When a hotfix yanks the bad version: before or after the workflows | After the tag push and before the workflows, with an open question | R 400 stands after R 397 |
| The checklist "before every release", and "all version locations": rules or not | Rules | R 134, S 137-138 |
| How strict a rule is | `hard` for must, never and shall, `soft` for should and best practices | The words of each line |

### Where the runbook and the skill contradict each other

Each is an exception in the records, with both quotes. None is smoothed out.

| Record | Runbook | Skill, or another place in the runbook |
|---|---|---|
| X2 | Version bump in two places (R 86) | One line arms every crate (S 142) |
| X3 | Full local suite before every release (R 153-156) | Do not repeat it here (S 150-151) |
| X4 | Version bump is pushed, no pull request (R 174-175) | Branch and pull request (S 154) |
| X16 | A commit of its own, `chore: bump version to X.Y.Z` (R 170, 173-174) | One commit, `chore(release): v<X.Y.Z>` (S 154) |
| X17 | All CI checks pass on main (R 136) | The latest pipeline run is green (S 130-131) |
| X15 | Verify the linux-amd64 binaries (R 269-271) | Verify five platforms (S 278) |
| X1 | A breaking change needs a MAJOR bump (R 168) | Before 1.0 a MINOR bump may hold it (R 68-69). The skill objects only to a patch (S 132-133) |
| X18 | Commit messages drive the changelog (R 166-167) | It is maintained by hand (R 414) |
| X19 | `latest` is restored by re-pushing a known-good tag (R 353-354) | A tag push starts everything (R 194), and `release.yml` may never run again on a tag (R 212) |
| X20 | A hotfix is merged and pushed to main (R 393-394) | Main has required status checks (S 159-160) |
| X21 | The version stands in two places, both in the root `Cargo.toml` (R 87) | Five files hold it, and a missing one ships inconsistent metadata (S 137-138) |
| X22 | The tag has one line (R 185) | It has a summary from the changelog, and names the merge commit (S 181) |
| X23 | A release is done when every checkbox passes (R 496-497), also the test installation (R 304) | The check of the attestations is the acceptance test (S 261) |
| X24 | | Inside the skill: after a failed audit start over at Phase 0 (S 254), which stops if the tag exists (S 126) |
| X25 | Images cannot change under a tag (R 342) | `latest` is set to another version (R 353) |
| X26 | The version bump is a commit of its own (R 170) | A hotfix commits it with the fix (R 385-386) |
| X27 | The organization's runbook verifies an artifact with `--signer-workflow` (its line 137) | Not for binaries and crates (S 313) |

X21 to X27, and the third quote of X1, come from a second search by one reader, also Claude Opus 5.6. Nobody else has read these records.

Looked at and left out: the skill never hardcodes the names of crates (S 33), but the commands of the runbook list them (R 288). The skill states a rule for itself, and the runbook does not contradict it.

## Settled differences: the organization

The numbers are lines of `release-runbook.md`.

| The drafts differed on | Settled as | Because |
|---|---|---|
| The performer of the steps | The release driver, marked as doubtful at 30 steps | Line 29 says in one sentence that this role executes the phases. All five readers relied on it |
| Whether the release driver is a person (all five said so) | Not stated | No line says it |
| Who merges the pull request of an epic (reader 1: the release driver) | Not stated | Lines 46 and 107 use the passive |
| The integration branch: a choice, an exception, or both | Both | Line 107 calls it an exception. Lines 108, 122 and 139 give it steps of its own |
| Whether the maintainer's choice, and the go for the cutover, are steps | Steps of the maintainer | Lines 28, 87 and 115 |
| A bad artifact: a choice with an end, or an exception | An exception | Line 146 stands under "Rollback", beside the two other exceptions |
| A red check that is not required: a choice with two steps, or a rule | A rule | Lines 36-37 stand under "Invariants" |
| "Reviews converged": a wait or a rule | A rule | Line 110 states a condition |
| The size of an epic, and choices before building on them: rules or not | Rules | Lines 73 and 87 |
| The workplan as the single source of truth: a rule or not (reader 2) | A rule | Line 96 |
| "Verify before trusting": also a rule (reader 2) or the step only | The step only | Line 59 is the third step of the phase |

## The log

The log holds what GitHub recorded about `mif-rs`, made with [`export-github`](../../docs/reference/export-github.md) and cut to the twelve releases. A case is one release, with the pull requests and workflow runs that belong to it. The log is not in this repository. The run record of each account has its address and its SHA-256 digest.

A release that failed at first is not a case of its own. Its failed attempts count as repeated steps of the release that came out.

### What was counted

The cut log has 2,992 events and 12 cases. Its SHA-256 is `bd12c138a271980751b8da791829dd6a88320076cf428836f74ac202157f9208`. A second count without the import gave the same figures.

| Step | Count | |
|---|---|---|
| `mif-rs` B4 "Build every binary crate across 5 platforms" | 18 | 12 succeeded and 6 failed. The repeats belong to v0.18.0 (2), v0.18.1 (1), v0.19.0 (1) and v0.19.1 (2) |
| `mif-rs` B9 "Create the GitHub Release with auto-generated notes" | 12 | One for each release |
| `mif-rs` C4 "Publish the crates to crates.io" | 12 | One for each release |
| `mif-rs` H6 "Regenerate the tap formulae" | 0 | The workflow never ran |
| Organization A32 "Deploy the site" | 100 | One for each merged pull request. 8 were cancelled |
| Organization A36 "Create the GitHub Release" | 12 | One for each release |
| Organization A37 "Run the attested pipeline" | 18 | As for B4 |

The other 102 steps of `mif-rs` and 37 of the organization have no name in the log. Nothing here says whether they ran. The documents and the log have not been compared yet.

### Names in the log and steps in the process

Each match is a judgment. A step that has no name here has no count, which does not mean that it did not run.

| Event in the log | Step | Why |
|---|---|---|
| `Publish the release` | `mif-rs` B9 "Create the GitHub Release with auto-generated notes"; organization A36 "Create the GitHub Release" | GitHub records this event when the release comes out. In the first account the workflow does it, in the second the release driver |
| `Run the workflow Release` | `mif-rs` B4 "Build every binary crate across 5 platforms" | The workflow holds nine steps, and a name can belong to one only. All 18 attempts ran builds. In the attempts that were made again, the jobs before the builds were carried over and only builds ran again, as the start times of the jobs show |
| `Run the workflow Release` | Organization A37 "Run the attested pipeline" | The runbook names `release.yml` for this step as a whole |
| `Run the workflow Publish to crates.io` | `mif-rs` C4 "Publish the crates to crates.io" | The names agree. All 12 runs succeeded, so each one did publish |
| `Run the workflow Homebrew Package` | `mif-rs` H6 "Regenerate the tap formulae" | It is the name of `package-homebrew.yml`. The log has no such event, so its 0 says that the workflow never ran for these releases |
| `Run the workflow Deploy to GitHub Pages` | Organization A32 "Deploy the site" | It is the name of `deploy.yml`, which the runbook names. It runs at each push to main, so it counts far more than one for each release |

These stay unmatched on purpose:

| Event in the log | Why it has no step |
|---|---|
| `Open the pull request`, `Merge the pull request` | The log has all pull requests of a release, also those of Dependabot. The process of `mif-rs` has one release pull request, and that of the organization one for each epic. The log does not say which is which |
| `Review the pull request` | `mif-rs` names no review. In the organization's account the release driver drives the reviews, which is not the same as giving one |
| `Run the workflow Pipeline` | The same workflow checks pull requests, checks main, and builds the images of a release. The name does not tell them apart |
| `Run the workflow Docker` | Started three times on request (`workflow_dispatch`). No source names such a run |
| `Run the workflow Deploy to GitHub Pages` for `mif-rs`, `Run the workflow Publish to crates.io` for the organization | The account does not name it |
| All other workflows, such as `Security Audit`, `Secrets Scan`, `quality-gates` and `Spell Check` | They check code all the time, and no source names them as a step of a release. `Security Audit` is not the audit inside the workflow `Release` |
