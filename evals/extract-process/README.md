# How the extraction skill is measured

Invented texts with their correct elements marked. Code compares what an assistant extracted with the marks.

The test cases are in the skill's own folder, [`skills/extract-process/evals/`](../../skills/extract-process/evals), in the layout of Anthropic's `skill-creator` skill. That skill describes how the runs are made, compared and shown. The files here hold what this repository adds:

| File | What it holds |
|---|---|
| `targets.json` | The targets, set by the owner before the first scored run |
| `draft-form.md` | The form of a draft, for the runs without the skill |
| `runs/` | The recorded drafts of the reported sets, with what made them, the date, and digests of the skill and of the texts with their marks |
| `RESULTS.md` | The scores of these drafts, written by code |
| `what-it-shows.md` | What the scores show and what they do not, written by hand. `RESULTS.md` starts with it |

## The target

Each text is run five times, and the worst run counts. In that run with the skill, at least 90% of the marked elements are found, and at least 90% of the extracted elements are correct. Every quote is exact and every change is kept. The owner set this before the first scored run.

## The sets

- **Tuning:** seven texts by the author of the skill. The skill, the scorer and these marks may be improved with them, so their scores prove nothing.
- **Reported:** four texts, written and marked by others who had not seen the skill, with three changed versions each. They gave the result for the first version of the skill, and they are used up.
- **Reported-2:** the texts for the second measured version of the skill, made in the same way. Only the last reported set can prove the target.

## The result of the second version

Since these runs, the skill has changed in two ways. It writes version 0.5.0 of the ontology into the records instead of 0.3.0, and it writes a namespace without the underscore before its base type: `procedural/processes`, not `_procedural/processes`. It has not been run again, so **there is no proof of the target for the version that is here**.

On 2026-12-30 the measured version reached the target in all five runs with the set `reported-2`. The runs without the skill reached both 90% shares too, but did not keep every change. [The scores](RESULTS.md) start with what this shows and what it does not. How it came about:

- One Claude model wrote and marked the texts, and a second one marked them again and corrected the marks. Neither had seen the skill.
- The texts and marks were frozen before the last two changes of the skill. Whoever made these changes had seen only the names of the texts and the numbers of their marks.
- The skill, the texts, the marks and the scorer did not change after the first run. All 160 runs finished, and none was repeated.
- Each run was made by a fresh agent. It saw the skill or `draft-form.md`, and the text, but also some messages of the owner about this project. One of them names the target. None holds a mark.

## The result of the first version

On 2026-12-30 the first version reached the target in all five runs too, with the set `reported`. How it came about:

- Two readers marked the texts. Both were Claude models, and both had seen a note that an earlier test went almost perfectly.
- The texts, the marks, the skill and the scorer were frozen before the first run. No text, mark or instruction changed afterwards, and no run was repeated. Later changes of the scorer's code left every score as it was.
- The runs without the skill got the same task and `draft-form.md`. That page gives the form of a draft and its allowed values, but no guidance on what counts as an element.

The texts of both reported sets are used up: their scores are known, so they can never prove a target again. For a new proof, have new texts written and marked, and give them a new set: add its name at the end of `SETS` in `scripts/extraction_cases.py`. The earlier sets and their recordings stay, and `RESULTS.md` says that they are no proof for a later version. Then record the new runs, rewrite `what-it-shows.md`, and write `RESULTS.md` again.

## A case

Each folder is one text, or a changed version of it. The folder of a changed version starts with the name of its text, then `--`.

| File | What it holds |
|---|---|
| `prompt.md` | The task. One of its `tags` names the set: `tuning`, `reported` or `reported-2` |
| `case.yaml` | The name of the case, and what a good result looks like |
| `files/sources/` | The text. `place-files.sh` puts it in place for the command `claude plugin eval` |
| `graders/` | The statements that a draft is graded by. Code decides whether each one holds, because the marks tell |
| `marks.yaml` | The marked elements. A run never sees them |

`marks.yaml` has the lists `elements`, `optional` and `before`, and `process`, which is described below. Each mark says:

| Field | Meaning |
|---|---|
| `id` | A name for the mark. `before` and `kept` use it |
| `type` | `activity`, `choice`, `split`, `join`, `start`, `end`, `wait`, `rule` or `exception`. A list accepts each of them |
| `at` | The passage that states the element. A list means any of them |
| `words` | The name of an activity has to hold one of these parts of words. Every activity needs them. For other types it is not used |
| `by` | Who performs the activity: the whole name, one of these. If it is missing, the performer is not scored |

**Rule for `by`:** list every name that the text gives this role, and each of them with the role or team it belongs to. If the wardrobe supervisor says "my assistant", accept `assistant`, `wardrobe assistant` and `wardrobe supervisor's assistant`.

A draft can also have a `merge`, which only makes the order exact. It is never counted.

An element under `optional` is one that a careful reader could add or leave out. It counts neither for nor against the draft.

`before` lists pairs: the second element can only happen once the first has happened.

`process` says what the draft has to quote for the process itself. `at` is a passage that says which process this is. `purpose` is the passage that says why it exists, or `null` if no text says it. Then a draft that gives a purpose is wrong. The set `reported` has no such marks. Both are shown, but they have no target.

In a changed version, one step was moved, removed or replaced, often against common sense. A model that writes down the usual process instead of the text fails here. `change` says which: `moved`, `removed` or `replaced`. `kept` says what shows that the draft kept it: `found`, the marks that it has to have, and `absent`, words that no activity may have, or `before`, pairs in order. It can only name marks under `elements`.

To add a case, copy a folder, change all its files, and use invented texts only: a run sends them to the provider of the model. Change the number of tuning texts in `tests/test_extraction_cases.py` too. Add a case to a reported set only together with new recorded runs, because a case without a draft counts as nothing found.

## Check the marks

```bash
uv run python scripts/extraction_cases.py
```

It fails if a marked passage is not in its text, character for character.

## Score recorded drafts

```bash
uv run python scripts/score_extraction.py --details
```

An extracted element is correct if it has the type of a marked one, a name and a performer that the mark accepts, and an exact quote that covers at least half of the marked passage, or lies at least half within it. The quote has two words or more, and is at most 200 characters longer than the passage. Each mark takes one element, so a second copy is wrong. A draft that is missing or cannot be read has found nothing.

- **Found:** the share of the marked elements that the draft has.
- **Correct:** the share of the extracted elements that are marked. Optional ones are left out of the count.
- **Pairs in order:** the share of the `before` pairs that hold. It is shown, but it has no target.

`just check` scores the recorded drafts again and fails if `RESULTS.md` says anything else.

The target holds only if every run reaches it, both in the texts as written and in the changed versions. In each of these two groups, the shares are counted over all texts of the set together. So a single text can be below 90% although the target is reached. `RESULTS.md` names the weakest single text, and `--details` shows what each one missed.

## Make new runs

The runs call a model, so they are not part of `just check`. `WORKSPACE` is a folder outside the repository.

1. Make the folders of the runs. They hold the texts and a copy of the skill, but no marks:

   ```bash
   uv run python scripts/extraction_runs.py prepare WORKSPACE/iteration-1 --set tuning --runs 1
   ```

   For a proof of the target, use the last reported set, `--set reported-2 --runs 5`. With fewer runs, the page of results always says that the target is missed.

2. Let `skill-creator` start one agent for each run, with and without the skill. Each does what the file `task.md` of its run says, in the `outputs` folder. The agents with the skill get the path of the copy. The others get the path of `draft-form.md`, which says how a draft is written down, but not how to find what belongs in it.
3. Grade the runs. Then `skill-creator` makes the benchmark and the page to look at:

   ```bash
   uv run python scripts/extraction_runs.py grade WORKSPACE/iteration-1
   ```

4. To keep the drafts, record them, and write the results again. Remove an older recording of the same set first:

   ```bash
   uv run python scripts/extraction_runs.py record WORKSPACE/iteration-1 --made-by "assistant and model"
   uv run python scripts/score_extraction.py --write
   ```

## Limits

- One model, Claude Opus 5.6, wrote the tuning texts, their marks and the skill, and it also makes the drafts. So the scores of the tuning set say little about other texts.
- Claude models also marked the texts of the reported sets, so no person has confirmed these marks.
- **The first scores do not prove the target.** Four of the tuning texts were first meant to give the result. After their scores were seen, on 2026-12-29, the skill changed, the comparison of performers became stricter (the whole name instead of a part of it), and two more names were accepted for one role in the marks of `costume-loans`. Without the added names, the stricter comparison misses the target: 3 of the 5 runs keep only 6 of 7 changes. So these texts now belong to the tuning set, and new ones give the result.
- The texts are short and in clear English. Real documents are longer and less tidy, so expect lower scores with them.
- A right score says that an element is in the text. It does not say that the text is true.
