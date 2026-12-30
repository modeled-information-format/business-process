# How the extraction skill is measured

Invented texts with their correct elements marked. Code compares what an assistant extracted with the marks.

The test cases are in the skill's own folder, [`skills/extract-process/evals/`](../../skills/extract-process/evals), in the layout of Anthropic's `skill-creator` skill. That skill describes how the runs are made, compared and shown. The files here hold what this repository adds:

| File | What it holds |
|---|---|
| `targets.json` | The targets, set by the owner before the first scored run |

## The target

Each text is run five times, and the worst run counts. In that run with the skill, at least 90% of the marked elements are found, and at least 90% of the extracted elements are correct. Every quote is exact and every change is kept. The owner set this before the first scored run.

## Two sets

- **Tuning:** seven texts by the author of the skill. The skill, the scorer and these marks may be improved with them, so their scores prove nothing.
- **Reported:** four texts, written and marked by others who had not seen the skill, with three changed versions each. Only they give the result.

## A case

Each folder is one text, or a changed version of it. The folder of a changed version starts with the name of its text, then `--`.

| File | What it holds |
|---|---|
| `prompt.md` | The task. One of its `tags` names the set: `tuning` or `reported` |
| `case.yaml` | The name of the case, and what a good result looks like |
| `files/sources/` | The text. `place-files.sh` puts it in place for the command `claude plugin eval` |
| `graders/` | The statements that a draft is graded by. Code decides whether each one holds, because the marks tell |
| `marks.yaml` | The marked elements. A run never sees them |

`marks.yaml` has the lists `elements`, `optional` and `before`. Each mark says:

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

In a changed version, one step was moved, removed or replaced, often against common sense. A model that writes down the usual process instead of the text fails here. `change` says which: `moved`, `removed` or `replaced`. `kept` says what shows that the draft kept it: `found`, the marks that it has to have, and `absent`, words that no activity may have, or `before`, pairs in order. It can only name marks under `elements`.

To add a case, copy a folder, change all its files, and use invented texts only: a run sends them to the provider of the model. Change the number of tuning texts in `tests/test_extraction_cases.py` too. Add a case to the reported set only together with new recorded runs, because a case without a draft counts as nothing found.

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

The target holds only if every run reaches it, both in the texts as written and in the changed versions. In each of these two groups, the shares are counted over all texts of the set together. So a single text can be below 90% although the target is reached. `--details` shows what each text missed.
