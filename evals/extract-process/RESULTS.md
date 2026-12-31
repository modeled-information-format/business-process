# Results of the extraction skill

Written by `scripts/score_extraction.py --write` from the recorded runs. Do not edit it.

**Target, in the worst run:** 90.0% of the marked elements found, 90.0% of the extracted elements correct, every quote exact, every change kept. It has to be reached both in the texts as written and in the changed versions.

**What the result of 2026-12-30 shows about the version of the skill that was measured:**

Since these runs, the skill differs in two things that it writes into the records: the version number of the ontology, 0.5.0 instead of 0.3.0, and each namespace, which has no underscore before its base type now. It has not been run again, so there is no proof of the target for the version that is here.

- The skill reached the target: in each of five runs, at least 90% of the marked elements were found, at least 90% of the extracted elements were correct, every quote was exact, and every change was kept. Each single text also reached both shares in each run.
- The same model reached both 90% shares without the skill too, and every quote was exact. It missed the target because 6 of 60 changes did not count as kept.
- Over all 80 drafts, those with the skill missed 43 of 2,410 marked elements, against 122 without it. They had 51 elements that are not marked, against 146.
- With the skill, every draft gave the purpose as the text does, or left it open if the text gives none. Without it, only 42 of 80 did, although `draft-form.md` allows an open purpose.
- Two Claude models wrote and marked these texts. No person has confirmed the marks. The texts are short and in clear English.
- Not measured: the records that the skill makes, its list of gaps, and its comparison of drafts.

**Known misses with the skill:** work that is done only in a mishap. "The north truck finished its own round and then did the rest of the south one" in `night-gritting` was missed as an activity in all 20 drafts, and "the head of the department writes the corrected passage" in `press-corrections` in 16 of 20.

**Known extra elements with the skill:** rules that say what is not done, such as "No flushing" in `tank-return--no-flush`, and small parts of a step, such as opening a valve a quarter turn at a time.

**Known exception, `press-corrections--no-legal-reading`:** the marks of this one changed version count the change as kept also for a draft that lost it, because "legal" stands in the performer and not in the name of the activity. So the count of kept changes proves nothing for it, which is 5 of the 60 changes with the skill. A separate look at its 10 drafts found no reading by the legal adviser as a step in any of them. The fault was found after the runs. The owner accepted it on 2026-12-30, and the marks stay as they were frozen. A test accepts this one version and fails for any other. The two 90% shares do not depend on it.

**A fault of the marks in the earlier set:** some of its pairs in order name a step that only one of several ways reaches, so no correct draft can meet them. They were not corrected. Pairs have no target.

**These texts are used up.** They can never prove a target for a later version of the skill.

## Reported result

Made by Claude Code 2.1.358, claude-opus-5-6 on 2026-12-30, runs of each text: 5. **Target reached by an earlier version of the skill. No proof of the target: the skill has changed since these runs.**

| Texts as written | Found | Correct | Optional, not counted | Quotes exact | Changes kept | Pairs in order | Drafts without problems | Process quoted | Purpose right |
|---|---|---|---|---|---|---|---|---|---|
| Run 1 | 120 of 123, 97.5% | 120 of 122, 98.3% | 15 | 172 of 172 | none | 58 of 59 | 4 of 4 | 4 of 4 | 4 of 4 |
| Run 2 | 121 of 123, 98.3% | 121 of 124, 97.5% | 14 | 175 of 175 | none | 58 of 59 | 4 of 4 | 4 of 4 | 4 of 4 |
| Run 3 | 121 of 123, 98.3% | 121 of 124, 97.5% | 15 | 176 of 176 | none | 58 of 59 | 4 of 4 | 4 of 4 | 4 of 4 |
| Run 4 | 120 of 123, 97.5% | 120 of 123, 97.5% | 13 | 170 of 170 | none | 58 of 59 | 4 of 4 | 4 of 4 | 4 of 4 |
| Run 5 | 121 of 123, 98.3% | 121 of 122, 99.1% | 15 | 168 of 168 | none | 58 of 59 | 4 of 4 | 4 of 4 | 4 of 4 |
| **Worst** | 97.5% | 97.5% | | | | | | | |
| **Average** | 98.0% | 98.0% | | | | | | | |

| Changed versions | Found | Correct | Optional, not counted | Quotes exact | Changes kept | Pairs in order | Drafts without problems | Process quoted | Purpose right |
|---|---|---|---|---|---|---|---|---|---|
| Run 1 | 351 of 359, 97.7% | 351 of 356, 98.5% | 40 | 479 of 479 | 12 of 12 | 171 of 174 | 12 of 12 | 12 of 12 | 12 of 12 |
| Run 2 | 354 of 359, 98.6% | 354 of 364, 97.2% | 41 | 487 of 487 | 12 of 12 | 172 of 174 | 12 of 12 | 12 of 12 | 12 of 12 |
| Run 3 | 354 of 359, 98.6% | 354 of 365, 96.9% | 37 | 482 of 482 | 12 of 12 | 172 of 174 | 12 of 12 | 12 of 12 | 12 of 12 |
| Run 4 | 352 of 359, 98.0% | 352 of 356, 98.8% | 38 | 486 of 486 | 12 of 12 | 167 of 174 | 12 of 12 | 12 of 12 | 12 of 12 |
| Run 5 | 353 of 359, 98.3% | 353 of 362, 97.5% | 41 | 505 of 505 | 12 of 12 | 172 of 174 | 12 of 12 | 12 of 12 | 12 of 12 |
| **Worst** | 97.7% | 96.9% | | | | | | | |
| **Average** | 98.2% | 97.8% | | | | | | | |

The weakest single text in one run: 92.8% found (`night-gritting--locked-phone`), 90.3% correct (`tank-return--no-flush`). The target does not test single texts.

Made by Claude Code 2.1.358, claude-opus-5-6 on 2026-12-30, runs of each text: 5. **Without the skill, for comparison.**

| Texts as written | Found | Correct | Optional, not counted | Quotes exact | Changes kept | Pairs in order | Drafts without problems | Process quoted | Purpose right |
|---|---|---|---|---|---|---|---|---|---|
| Run 1 | 117 of 123, 95.1% | 117 of 122, 95.9% | 14 | 185 of 185 | none | 44 of 59 | 2 of 4 | 4 of 4 | 2 of 4 |
| Run 2 | 116 of 123, 94.3% | 116 of 120, 96.6% | 17 | 191 of 191 | none | 59 of 59 | 4 of 4 | 4 of 4 | 2 of 4 |
| Run 3 | 116 of 123, 94.3% | 116 of 122, 95.0% | 14 | 181 of 181 | none | 51 of 59 | 3 of 4 | 4 of 4 | 2 of 4 |
| Run 4 | 118 of 123, 95.9% | 118 of 124, 95.1% | 15 | 183 of 183 | none | 47 of 59 | 3 of 4 | 4 of 4 | 3 of 4 |
| Run 5 | 116 of 123, 94.3% | 116 of 119, 97.4% | 18 | 180 of 180 | none | 55 of 59 | 4 of 4 | 4 of 4 | 3 of 4 |
| **Worst** | 94.3% | 95.0% | | | | | | | |
| **Average** | 94.7% | 96.0% | | | | | | | |

| Changed versions | Found | Correct | Optional, not counted | Quotes exact | Changes kept | Pairs in order | Drafts without problems | Process quoted | Purpose right |
|---|---|---|---|---|---|---|---|---|---|
| Run 1 | 341 of 359, 94.9% | 341 of 363, 93.9% | 41 | 551 of 551 | 11 of 12 | 159 of 174 | 11 of 12 | 12 of 12 | 6 of 12 |
| Run 2 | 342 of 359, 95.2% | 342 of 373, 91.6% | 46 | 559 of 559 | 11 of 12 | 166 of 174 | 11 of 12 | 12 of 12 | 6 of 12 |
| Run 3 | 344 of 359, 95.8% | 344 of 366, 93.9% | 41 | 540 of 540 | 11 of 12 | 167 of 174 | 11 of 12 | 12 of 12 | 6 of 12 |
| Run 4 | 339 of 359, 94.4% | 339 of 361, 93.9% | 39 | 528 of 528 | 12 of 12 | 170 of 174 | 12 of 12 | 12 of 12 | 6 of 12 |
| Run 5 | 339 of 359, 94.4% | 339 of 364, 93.1% | 44 | 532 of 532 | 9 of 12 | 148 of 174 | 8 of 12 | 11 of 12 | 6 of 12 |
| **Worst** | 94.4% | 91.6% | | | | | | | |
| **Average** | 94.9% | 93.3% | | | | | | | |

The weakest single text in one run: 88.8% found (`night-gritting--empty-book`), 85.7% correct (`night-gritting--empty-book`). The target does not test single texts.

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
