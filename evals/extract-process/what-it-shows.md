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
