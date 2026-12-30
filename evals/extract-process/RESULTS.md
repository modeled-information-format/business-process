# Results of the extraction skill

Written by `scripts/score_extraction.py --write` from the recorded runs. Do not edit it.

**Target, in the worst run:** 90.0% of the marked elements found, 90.0% of the extracted elements correct, every quote exact, every change kept. It has to be reached both in the texts as written and in the changed versions.

**What the result of 2026-12-30 shows about the first version of the skill:**

- The skill reached the target: in each of five runs, at least 90% of the marked elements were found, at least 90% of the extracted elements were correct, every quote was exact, and every change was kept.
- The same model reached both 90% shares without the skill too, and every quote was exact. It missed the target only because 2 of 60 changes did not count as kept. The texts are short, 57 to 64 lines.
- With the skill, the drafts had 1 element that is not marked, against 20 without it, and fewer optional ones. They were nearly the same in each run, and kept every change. They did not have more of the marked elements.
- Two Claude models marked these texts. No person has confirmed the marks.
- Not measured: the records that the skill makes, its list of gaps, and its comparison of drafts.

**Known misses with the skill, in every run:** the exception "If there is still ice on it, go back to step 8" in `cold-room-defrost`, and the rule "At least half of the households on the street have to agree" in `street-party`. The drafts have both passages, but only as a choice, because that version said to write a case down once.

**A fault of the marks:** some pairs in order name a step that only one of several ways reaches, so no correct draft can meet them. They were not corrected. Pairs have no target.

**These texts are used up.** They were scored on 2026-12-30, so they can never prove a target again. The skill has changed since then, and the version that is here has not been measured yet.

## Reported result

No runs are recorded.

## Earlier result, with the texts of the set reported

Made by Claude Code 2.1.358, claude-opus-5-6 on 2026-12-30, runs of each text: 5. **Target reached by an earlier version of the skill. No proof of the target: the skill has changed since these runs.**

| Texts as written | Found | Correct | Optional, not counted | Quotes exact | Changes kept | Pairs in order | Drafts without problems |
|---|---|---|---|---|---|---|---|
| Run 1 | 104 of 106, 98.1% | 104 of 104, 100.0% | 6 | 131 of 131 | none | 65 of 70 | 4 of 4 |
| Run 2 | 104 of 106, 98.1% | 104 of 104, 100.0% | 7 | 133 of 133 | none | 65 of 70 | 4 of 4 |
| Run 3 | 104 of 106, 98.1% | 104 of 104, 100.0% | 6 | 141 of 141 | none | 65 of 70 | 4 of 4 |
| Run 4 | 104 of 106, 98.1% | 104 of 104, 100.0% | 6 | 128 of 128 | none | 65 of 70 | 4 of 4 |
| Run 5 | 104 of 106, 98.1% | 104 of 104, 100.0% | 6 | 127 of 127 | none | 65 of 70 | 4 of 4 |
| **Worst** | 98.1% | 100.0% | | | | | |
| **Average** | 98.1% | 100.0% | | | | | |

| Changed versions | Found | Correct | Optional, not counted | Quotes exact | Changes kept | Pairs in order | Drafts without problems |
|---|---|---|---|---|---|---|---|
| Run 1 | 308 of 314, 98.0% | 308 of 308, 100.0% | 22 | 406 of 406 | 12 of 12 | 191 of 206 | 12 of 12 |
| Run 2 | 308 of 314, 98.0% | 308 of 308, 100.0% | 23 | 398 of 398 | 12 of 12 | 191 of 206 | 12 of 12 |
| Run 3 | 308 of 314, 98.0% | 308 of 308, 100.0% | 23 | 407 of 407 | 12 of 12 | 191 of 206 | 12 of 12 |
| Run 4 | 308 of 314, 98.0% | 308 of 308, 100.0% | 24 | 387 of 387 | 12 of 12 | 191 of 206 | 12 of 12 |
| Run 5 | 308 of 314, 98.0% | 308 of 309, 99.6% | 24 | 411 of 411 | 12 of 12 | 191 of 206 | 12 of 12 |
| **Worst** | 98.0% | 99.6% | | | | | |
| **Average** | 98.0% | 99.9% | | | | | |

The weakest single text in one run: 96.0% found (`cold-room-defrost--valve-stays-open`), 96.0% correct (`found-dogs--postcard`). The target does not test single texts.

Made by Claude Code 2.1.358, claude-opus-5-6 on 2026-12-30, runs of each text: 5. **Without the skill, for comparison.**

| Texts as written | Found | Correct | Optional, not counted | Quotes exact | Changes kept | Pairs in order | Drafts without problems |
|---|---|---|---|---|---|---|---|
| Run 1 | 105 of 106, 99.0% | 105 of 105, 100.0% | 10 | 137 of 137 | none | 64 of 70 | 4 of 4 |
| Run 2 | 105 of 106, 99.0% | 105 of 106, 99.0% | 10 | 140 of 140 | none | 65 of 70 | 4 of 4 |
| Run 3 | 103 of 106, 97.1% | 103 of 103, 100.0% | 10 | 145 of 145 | none | 58 of 70 | 4 of 4 |
| Run 4 | 104 of 106, 98.1% | 104 of 105, 99.0% | 14 | 153 of 153 | none | 60 of 70 | 4 of 4 |
| Run 5 | 103 of 106, 97.1% | 103 of 103, 100.0% | 10 | 145 of 145 | none | 58 of 70 | 4 of 4 |
| **Worst** | 97.1% | 99.0% | | | | | |
| **Average** | 98.1% | 99.6% | | | | | |

| Changed versions | Found | Correct | Optional, not counted | Quotes exact | Changes kept | Pairs in order | Drafts without problems |
|---|---|---|---|---|---|---|---|
| Run 1 | 308 of 314, 98.0% | 308 of 310, 99.3% | 30 | 445 of 445 | 11 of 12 | 180 of 206 | 12 of 12 |
| Run 2 | 311 of 314, 99.0% | 311 of 316, 98.4% | 41 | 465 of 465 | 12 of 12 | 190 of 206 | 12 of 12 |
| Run 3 | 311 of 314, 99.0% | 311 of 316, 98.4% | 33 | 453 of 453 | 12 of 12 | 190 of 206 | 12 of 12 |
| Run 4 | 311 of 314, 99.0% | 311 of 314, 99.0% | 36 | 430 of 430 | 12 of 12 | 189 of 206 | 12 of 12 |
| Run 5 | 308 of 314, 98.0% | 308 of 311, 99.0% | 39 | 447 of 447 | 11 of 12 | 180 of 206 | 12 of 12 |
| **Worst** | 98.0% | 98.4% | | | | | |
| **Average** | 98.6% | 98.8% | | | | | |

The weakest single text in one run: 91.6% found (`found-dogs--postcard`), 92.3% correct (`found-dogs--vaccine-first`). The target does not test single texts.

## Tuning set: no result, because the skill was improved with it

No runs are recorded.
