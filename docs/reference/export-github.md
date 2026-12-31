---
id: eaa2ffdf-363b-4a24-939a-a96938a85fc9
type: semantic
created: '2026-12-30T05:33:06Z'
title: "What export-github writes, and how"
---

# What export-github writes, and how

`business-process export-github` reads the pull requests, workflow runs and releases of GitHub repositories, and writes them as an event log in the JSON form of OCEL 2.0 (Object-Centric Event Log). [`import-log`](import-log.md) can count that log. It finds an activity of the process only by the exact names in this page: put them in the `log_names` of the activity, if its own name is another one. This page says for each event and each link where it comes from, so that you can make the log again by other means. The [README](../../README.md#make-an-event-log-from-github-records) shows the first use.

```text
business-process export-github --repo <OWNER/NAME> --since <DATE> --out <FILE>
```

| Option | Meaning |
|---|---|
| `--repo <OWNER/NAME>` | A repository to read. Repeat it for more. The log uses the name that GitHub gives (`full_name`), so a former name, or one with other capitals, finds the same repository, and each one is read once |
| `--since <DATE>` | The first day, such as `2026-12-01`, from midnight UTC. It cannot be in the future |
| `--out <FILE>` | The new file for the log |

Field names in this page, such as `merged_at`, are those of GitHub's REST API. Each repository is read by itself, and nothing is linked from one to another.

## What is in the log

| Object | Its id | It is in the log if |
|---|---|---|
| `pull request` | `OWNER/NAME#12` | `updated_at` is on the first day or later. Then all its events are in the log, also older ones |
| `workflow run` | `OWNER/NAME/actions/runs/345` | `created_at` is on the first day or later |
| `release` | `OWNER/NAME@v1.0.0` | It is no draft, and `published_at` is on the first day or later |

An object can be there without an event, for example a run that has not finished. `import-log` then names it, and does not count it as a case.

An object has no attributes. A pull request has one link to another object in one case: its release was looked for at the pull request into whose branch it was merged. See [a pull request that was merged into the branch of another one](#a-pull-request-that-was-merged-into-the-branch-of-another-one).

## The events

| Activity | One for each | Its time | Its attributes, besides `repository` and `source` |
|---|---|---|---|
| `Open the pull request` | Pull request | `created_at` | `by` |
| `Review the pull request` | Submitted review | `submitted_at` | `result`, `by`, `by_author` |
| `Merge the pull request` | Merged pull request | `merged_at` | |
| `Close the pull request without a merge` | Pull request that is closed now and was not merged | `closed_at` | |
| `Run the workflow <name>` | Attempt of a run whose `status` is `completed` | The end of the attempt, see [the time of a workflow run](#the-time-of-a-workflow-run) | `result`, `trigger`, `attempt`, `started` |
| `Publish the release` | Release | `published_at` | `prerelease` |

`<name>` is the name of the workflow. If it has none (`null`, blank, or the path of its file), or GitHub no longer has the workflow, it is the name of its file, without the folder. The name of the single run is not used, because it can hold titles and logins.

The `id` of an event begins with the id of the pull request, run or release that it is about:

| Event | The end of its `id` | Example |
|---|---|---|
| Opened, merged, closed | `/opened`, `/merged`, `/closed` | `OWNER/NAME#12/merged` |
| Review | `/review/` and the `id` that GitHub gives the review | `OWNER/NAME#12/review/678` |
| Attempt of a run | `/attempts/` and its number | `OWNER/NAME/actions/runs/345/attempts/1` |
| Release | `/published` | `OWNER/NAME@v1.0.0/published` |

All attributes are text:

| Attribute | What it holds |
|---|---|
| `repository` | `OWNER/NAME` |
| `source` | The address of the page that shows it, so that evidence can point there: the `html_url` of the pull request, the review or the release. For an attempt it is the `html_url` of the run with `/attempts/` and the number after it, also if there is only one |
| `by` | `person` for an account of the type `User`, `program` for `Bot`, otherwise `unknown`. Also `unknown` if GitHub no longer has the account: it gives none then, or the account `ghost` |
| `by_author` | `true` if the reviewer opened the pull request, `false` if not, and `unknown` if GitHub no longer has one of the two accounts |
| `result` | Of a review, its `state` in small letters, such as `approved`. Of an attempt, its `conclusion`, such as `success` |
| `trigger` | What started the run: its `event`, such as `push` |
| `attempt` | The number of the attempt, from 1 |
| `started` | `run_started_at` of the attempt. It is left out if GitHub gives none |
| `prerelease` | `true` or `false` |

Times are in UTC. The events stand in the order of their times. Events of the same moment stand in the order of the work: open, run, review, merge or close, publish. After that, the `id` of the event decides. The numbers in it are compared as numbers, so review `9` comes before review `10`. `import-log` keeps this order for events of the same moment.

### The time of a workflow run

GitHub gives no field for the end of an attempt. The nearest one is `updated_at`, its last change. GitHub gives it in two places:

- **In the list of runs**, for the last attempt of each run. GitHub sometimes changes a run again months after it ended. Then this time is far too late.
- **In the answer about a single attempt.** This time stayed right for the runs that were compared with the end of their jobs.

So the command believes the list only if the run last changed at most one hour after its start (`run_started_at`). If the change was later, it asks for the attempt and takes the time from there. A run that really took over an hour costs one more request too. If GitHub no longer has that attempt, the event is left out and counted as an `event without a time`.

## Which objects an event belongs to

An event of a pull request, also of a review, belongs to the pull request and to its release. An event of a release belongs to that release only. Each attempt of a run belongs to the run and to what the run is linked to. Only objects in the log are linked. The `qualifier` of each link is the type of its object, such as `pull request`. One kind of link says more: a release that was found through another pull request has a qualifier such as `release by way of OWNER/NAME#244`.

### The release of a pull request

A merged pull request belongs to the first published release that holds its merge commit (`merge_commit_sha`). If that release was published before the first day, it is not in the log, and the pull request has no release there. A pull request that was not merged has none. If no release holds the merge commit, the pull request can still get a release [through the one into whose branch it was merged](#a-pull-request-that-was-merged-into-the-branch-of-another-one).

Which release is the first is found so:

1. All releases that are no drafts are taken in the order of `published_at`, also those from before the first day. Releases of the same moment are taken in the order of their GitHub `id`.
2. A release holds the commit of its tag, and all commits before it, by way of every parent.
3. Each commit belongs to the first release in this order that holds it.

The commits of a release are not known in two cases. Then it holds none in step 2, so a later release may get its commits:

- **The tag was moved.** This is taken to be so if the commit that the tag has now is younger than the release: the date of its committer is later than `published_at`. If the tag was moved to a commit that is not younger than the release, that is not noticed. The release then holds what that commit holds.
- **GitHub does not give the commits of the tag**, for example because the tag is gone.

`export-github` names each such release in the log. One from before the first day is not in the log. It is named only if it may change a link, because a pull request belongs to a release in the log, but was merged before the older release was published, or at the same moment.

### A pull request that was merged into the branch of another one

If a pull request is merged into the branch of another one, and that one is squashed into the main branch, no release holds its merge commit, although its work was released. So this rule follows the rule above:

1. It applies only to a merged pull request whose merge commit no release is known to hold, also none from before the first day. A release whose commits are not known does not count here, because nobody can say what it holds.
2. **The outer pull request** is the one in the log
   - whose branch (`head.ref`) is the branch that the inner one was merged into (`base.ref`),
   - whose branch is in this repository and not in a fork (`head.repo.full_name`), and
   - that was merged at the same moment as the inner one, or later.

   If there are several, it is the one that was merged first, and of those of one moment, the one with the lowest number.
3. The inner pull request belongs to the release that holds the merge commit of the outer one. If no release holds that commit, the search goes on from the outer one in the same way, over any number of steps. It ends without a release if a pull request has no outer one, or if a step leads back to a pull request that it has passed. If the release that it finds was published before the first day, the inner pull request has no release in the log, as in the rule above.

A pull request that was closed without a merge, or is still open, is never the outer one. So a pull request has no release if the only one from that branch was not merged.

**The log says how the release was found:**

- Each event of the inner pull request has the link to the release with the qualifier `release by way of`, and then the id of the pull request whose merge commit the release holds, such as `release by way of OWNER/NAME#244`. This is the last pull request of the search, not always the one that the inner one was merged into. A link to a release that holds the merge commit itself has the qualifier `release`.
- The object of each pull request from which a step was taken has one link, to the pull request that the step led to, with the qualifier `merged into the branch of`. So the whole way can be read from the objects. The step is also there if the search ended without a release in the log.

For example, `OWNER/NAME#246` was merged into the branch of `#245`, `#245` into the branch of `#244`, and `#244` was squashed into the main branch and is in `v0.9.0`. Then the events of `#246` and of `#245` belong to `OWNER/NAME@v0.9.0` with the qualifier `release by way of OWNER/NAME#244`. The object `#246` is linked to `#245`, and `#245` to `#244`.

This rule can be wrong or give nothing in these cases:

- **The outer pull request is not in the log**, because it last changed before the first day. Then the inner one has no release.
- **A branch name was used again.** The rule goes by the name of the branch and the time. If the branch was deleted after the inner pull request was merged, and a new branch with the same name was merged later, the inner one gets the release of that later pull request, although its work was not in it.
- **The branch reached the main branch without a pull request of its own.** Then there is no outer one. If the branch was merged with a merge commit, the release holds the merge commit of the inner one, and the rule above finds it.

### What a workflow run is linked to

1. **Pull requests:** each one in the log that has the commit of the run (`head_sha`)
   - among its commits, as GitHub lists them for the pull request now,
   - as its last commit (`head.sha`), or
   - as its merge commit, if it was merged.
2. **The release of its tag:** the release in the log whose tag is the `head_branch` of the run, if
   - the publication of the release started the run (`event` is `release`), or
   - a push started it (`event` is `push`), and the commit of the run is the one that the tag has now.
3. **The releases of the pull requests** in 1, but only if 2 gives no release. If a pull request has its release [through another pull request](#a-pull-request-that-was-merged-into-the-branch-of-another-one), the link of the run has the same qualifier, `release by way of …`. If the run also belongs to a pull request whose merge commit that release holds, the qualifier is `release`. If it belongs to several pull requests that have the release through different ones, the qualifier names the one whose id comes first as text.

So a check that failed on an early commit of a pull request, and passed on a later one, is there twice. Rule 1 has two effects:

- Several pull requests can have one commit, for example if one builds on the other. Then the run belongs to each of them.
- What started the run plays no part. A nightly run, or one that a person started, belongs to a pull request too if it ran on one of its commits, for example on its merge commit. The attribute `trigger` tells them apart: it is `pull_request` for a run that the pull request itself started.

If a push started the run, but on another commit than the tag has now, there is no link by 2. The tag was moved after the run then, or a branch has the same name, and the command says how many such runs there are. Rule 3 still holds, so the run can belong to a release by way of a pull request that has its commit. If the commit of the tag is not known, there is no link either, and the line about the release says why.

## What the log leaves out

The command prints how many events and objects it wrote, and how many requests it sent. Then it has one line for each of these that it met:

| The line says | What it is |
|---|---|
| `left out: … x draft release` | Releases that are not published |
| `left out: … x review that is not submitted` | Reviews with the `state` `PENDING` |
| `left out: … x workflow run that has not finished` | Attempts whose `status` is not `completed` |
| `left out: … x earlier attempt that GitHub no longer has` | Attempts before the last one that GitHub does not find |
| `left out: … x event without a time` | Events whose time GitHub does not give, or gives only in a way that cannot be trusted. See [the time of a workflow run](#the-time-of-a-workflow-run) |
| `left out: … x link to a release, of a run that a push to the name of its tag started on another commit` | See [what a workflow run is linked to](#what-a-workflow-run-is-linked-to) |
| `…: GitHub gives no more than 250 commits of a pull request, so runs on its other commits may lack their link to it` | A pull request for which GitHub lists 250 commits or more |
| `…: GitHub counts … workflow runs, but gave only … of them` | The list of runs ended before the first day was reached, and has fewer runs than its `total_count` says |
| `…, so its pull requests are not known, and a later release may have them` | See [the release of a pull request](#the-release-of-a-pull-request) |

The log also lacks the following, and the command does not say so:

- Pull requests that last changed before the first day, also if a release in the log holds them. So a release can seem to have fewer pull requests and reviews than it had.
- The link of a run to a pull request, if it ran on a commit that the pull request no longer has, because its branch was pushed again by force. GitHub does not list such commits. The run is in the log, but does not belong to the pull request. So a pull request without a failed check in the log may still have had one. This can be common: in the first nine real repositories, it held for 21 percent of the runs that a pull request started.
- That a release failed before it was published. Without a release there is no object for it. Its run is in the log, and belongs to the release that later got the pull requests of its commit. For example, the run of the tag `v1.4.1` failed, the tag was deleted, and `v1.4.2` followed. Then the failed run belongs to `v1.4.2`, and nothing in the log names `v1.4.1`.
- The version in which a pull request first came out, if old versions were published later and not in their order. The rule goes by the time of publication. For example, `v0.6.0` was published a few seconds after `v0.6.1`. Then the pull requests of both belong to `v0.6.1`.
- Who merged or closed a pull request.
- Comments, single commits, issues and labels.
- That a pull request was closed and opened again, or that a review was dismissed later. Such a review has the result `dismissed`, at the time when it was submitted.
- Approvals of deployments, and the jobs inside a run. So the log shows no approval of a release by a person.
- Runs that were created before the first day and ran again later.
- Runs that GitHub has already deleted. It keeps them for a limited time, so export the log before that time is over.
- What changes while the command reads.

**Names stay out.** The log has no logins, names of people, titles, or names of branches. But every id, address and `repository` holds the name of the owner of the repository, which can be a person, and an address leads to a page that shows names. The names of workflows and tags are in the log as they are.

## How much it asks of GitHub

The command uses the [`gh` program](https://cli.github.com) and the account that it is signed in with, and only reads. For each repository it sends:

- one request for the repository, and one for each 100 of its releases, pull requests, runs and workflows. Pull requests and runs are read from the newest back to the first day;
- at least two for each pull request in the log, for its reviews and its commits, one for each earlier attempt of a run, and one for each run that last changed over an hour after its start. If GitHub has changed the old runs, that is one for each of them;
- at least one for each release, also those from before the first day. The commits are read 100 at a time, from the newest back, until only commits that an earlier release holds are left. So a long history takes many requests.

A request is sent up to three times if the connection or the server of GitHub fails. After every 50 requests, the command says on standard error how many it has sent. GitHub allows an account a limited number for an hour. If they are used up, the command stops and writes no log.

## Exit status

| Status | Meaning |
|---|---|
| 0 | The log is written, and nothing that the command met was left out |
| 1 | The log is written, and the lines after the first say what was left out or is not known |
| 2 | Wrong use, for example a day that has not come yet |
| 3 | The file is already there. It is not replaced |
| 4 | `gh` could not be started |
| 5 | GitHub refused or failed, for example because the account has used up its requests for the hour. No log is written, because its counts would be wrong. Two things do not stop the command, but are named: commits of a tag that GitHub does not give, and attempts that it no longer has. Or writing failed. If that was only the output, for example to a closed pipe, the log is there |
