# Capturing business processes from people and documents

Research date: 29 December 2026. Scope: interviews, workshops, in-person observation, and existing documents, including extraction with language models. System logs and desktop recording are out of scope.

**How to read the labels**

- **[Peer-reviewed]**: journal, conference, or refereed workshop paper.
- **[Preprint]**: arXiv, working paper, or thesis. No refereed venue confirmed.
- **[Guidance]**: public body, standards body, or practitioner text.
- **[Abstract only]**: I read the abstract, not the full paper.
- **[Search summary only]**: I saw the claim in a search result and could not open the source. Treat it as a lead, not as a fact.

**Words used here.** *Precision* is the share of extracted items that are right. *Recall* is the share of true items that were found. *F1* combines the two (1.0 is perfect).

## 1. What process discovery methods exist, and what are their strengths, costs and biases?

### Takeaway
No single method finds the whole process. In the one head-to-head study found, the best single method found 62% of the steps. Observation was best for normal steps, and interviews built on short incomplete scenarios were best for exceptions. Showing people the full model was good for confirming steps and poor for finding missing ones.

### Cited Findings

**Families of methods**
- The standard textbook methods, as summarized in a 2024 review of manual discovery, are document analysis, observation, interviews and workshops. Automated discovery from logs is the other evidence-based route. [Preprint] — [Guideline for Manual Process Discovery in Industrial IoT](https://arxiv.org/pdf/2410.11915)

**Head-to-head measurement (Christov and others, Applied Ergonomics, 2016)** [Peer-reviewed]. One chemotherapy plan review process, four nurses, 66 steps found in total. All figures: [Assessing the Effectiveness of Five Process Elicitation Methods](https://web.cs.umass.edu/publication/docs/2016/UM-CS-2016-013.pdf)

| Method | All steps found | Ordinary normal steps | Steps that respond to exceptions | Expert time (minutes) | Normal steps found per hour | Exception steps found per hour |
|---|---|---|---|---|---|---|
| Unstructured interviews | 53% | 55% | 55% | 360 | 3 | 2.8 |
| Observation with think-aloud | 62% | 82% | 52% | 107 | 14 | 9 |
| Semi-structured, partial scenarios | 61% | 55% | 68% | 68 | 16.8 | 18.5 |
| Semi-structured, complete scenarios | 11% | 0% | 10% | 46 | 5.2 | 3.9 |
| Review of the full process description | 6% | 0% | 3% | 42 | 2.9 | 4.3 |

- Full-description review confirmed 16 of 18 normal steps and 14 of 17 exception steps, and exposed 2 and 3 disputed steps, at about 20 or more confirmations per hour. — [same study](https://web.cs.umass.edu/publication/docs/2016/UM-CS-2016-013.pdf)
- The authors suggest reviewers use their mental effort on checking what is there, not on noticing gaps. The full description held only about 53% of the steps, and reviewers were asked directly what to add. — [same study](https://web.cs.umass.edu/publication/docs/2016/UM-CS-2016-013.pdf)
- In unstructured interviews people tended to tell "war stories" (memorable cases) and did not cover situations systematically. — [same study](https://web.cs.umass.edu/publication/docs/2016/UM-CS-2016-013.pdf)
- Every method missed critical steps. Observation, the best overall, missed at least two. Some important steps came only from the unstructured interviews. — [same study](https://web.cs.umass.edu/publication/docs/2016/UM-CS-2016-013.pdf)
- Limits: one process, one role, a fixed order of methods, and scenarios built from the first interviews, so the efficiency figures favor the later methods. — [same study](https://web.cs.umass.edu/publication/docs/2016/UM-CS-2016-013.pdf)

**Tangible modeling compared with interviews (Luebbe and Weske)** [Peer-reviewed conference paper, read as a technical report]. 17 trade-school students, each did both. All figures: [technical report](https://publishup.uni-potsdam.de/files/4733/tbhpi41.pdf)
- Building the model with physical tiles produced about 3.0 corrections per session, against 0.3 in interviews.
- Sessions took 19.5 minutes on average, against 5.4 for interviews.
- Self-reported insight was slightly higher (3.75 against 3.43 on a 5-point scale).
- There was no significant difference in the number of mistakes people found afterwards in a separate model.
- Differences between people were much larger than differences between methods.

**Strengths and biases of each method** (2024 review, citing the main BPM textbook) — all from [Guideline for Manual Process Discovery](https://arxiv.org/pdf/2410.11915) [Preprint]

| Method | Strength | Bias or cost |
|---|---|---|
| Observation | Independent of participants' accounts. Does not stop the work | People may change their behavior when watched. Rare paths are missed |
| Interview | Current detail. Questions can be cleared up at once | Slow. The person may describe an idealized process or leave things out. Contradictions cost extra time |
| Workshop | Contradictions can be settled directly. Several views at once | Hard to schedule. Rank can push people to agree. More than one session needed |

- Workshop rules reported there: use small groups of similar rank, do not mix managers with their staff, and invite no more than 12 experts. — [same review](https://arxiv.org/pdf/2410.11915)
- Interviews can run forward (from the trigger) or backward (from the result, asking "What happens before?"). Structured questions can miss exceptions that nobody thought to ask about; open questions leave gaps the expert does not mention. — [same review](https://arxiv.org/pdf/2410.11915)
- Acquiring as-is models is said to take up to 60% of the time in process management projects. This is a repeated claim that the authors attribute to Friedrich and others (2011), not a measurement of theirs. — [Klievtsova and others](https://arxiv.org/html/2304.11065v2)
- Public guidance puts one in-depth interview at 30 minutes to 2 hours. — [GOV.UK, in-depth interviews](https://www.gov.uk/service-manual/user-research/using-in-depth-interviews) [Guidance]
- It puts one contextual visit at 1 to 3 hours, with pairs of researchers. — [GOV.UK, contextual research](https://www.gov.uk/service-manual/user-research/contextual-research-and-observation) [Guidance]

### Inferences
- Use a sequence, not a choice: read documents, observe, run partial-scenario interviews, then use the full model only for confirmation.
- Never read "the experts approved the model" as proof that it is complete. Approval tests what is shown.
- Interview at least two people per role. The study above found differences between the first nurse and the other three.

### Gaps
- I found no larger replication of the five-method comparison, and none in office work.
- I could not open the main textbook (Dumas and others). Its content here is second-hand.
- I found no controlled figures for workshops against interviews on completeness.

## 2. Which techniques recover tacit knowledge, and what do experts leave out?

### Takeaway
In small medical studies, experts who describe a task unaided leave out about 50% to 75% of decision points. Structured probing recovers part of this, not all. The often-quoted "70%" has real support, but from studies of three to ten experts.

### Cited Findings

**What experts omit** (all peer-reviewed, abstracts read)

| Task and sample | What was left out | Source |
|---|---|---|
| Emergency airway procedure, 3 experts teaching | 71% of clinical knowledge steps, 51% of action steps, 73% of decision steps. "How to do it" was described for only 13% of action steps | [Sullivan and others, 2014](https://pubmed.ncbi.nlm.nih.gov/24667500/) |
| Same study, free recall and then probing | Steps described rose from 44% unprompted to 66% prompted. About a third were still missing | [Sullivan and others, 2014](https://pubmed.ncbi.nlm.nih.gov/24667500/) |
| Colonoscopy, 3 experts | Described 50%, 30% and 26% of steps, and 43%, 25% and 38% of decision points | [Sullivan and others, 2008](https://pubmed.ncbi.nlm.nih.gov/18082538/) |
| Femoral shunt, 10 surgeons | Unaided recall omitted nearly 70% of necessary decision steps. Using a simulation improved completeness | [Clark and others, 2012](https://pubmed.ncbi.nlm.nih.gov/22099596/) |
| Eye examination in dogs, 4 experts | Not spoken: 57% of knowledge steps, 68% of action steps, 73% of decision steps. Neither spoken nor shown: 9.5% of action steps and 40% of decision steps | [McMillan and others, 2022](https://pubmed.ncbi.nlm.nih.gov/34613884/) |

- One cognitive task analysis interview with one expert gave a more complete and accurate account than unaided recall from several experts. — [Clark and others, 2012](https://pubmed.ncbi.nlm.nih.gov/22099596/)
- Across studies, training built on cognitive task analysis had a large effect (Hedges's g = 0.871), with large variation by method and setting and few studies. — [Tofel-Grehl and Feldon, 2013](https://doi.org/10.1177/1555343412474821) [Peer-reviewed, abstract only]

**Techniques**

| Technique | What it does | Evidence and limits |
|---|---|---|
| Critical decision method | Goes over one real, non-routine case several times: tell it, build a timeline of events and thoughts, split into 4 or 5 decision points, then probe each | Widely used. Needs a skilled analyst, and relies on what people say, so its match to real thinking is uncertain — [AHRQ toolkit](https://digital.ahrq.gov/health-it-tools-and-resources/evaluation-resources/workflow-assessment-health-it-toolkit/all-workflow-tools/critical-decision-method) [Guidance]; [Hoffman and others, 1998](https://doi.org/10.1518/001872098779480442) [abstract only] |
| Cognitive task analysis (family) | Interviews plus observation aimed at decisions and cues | A review of 80 clinical studies found the critical decision method and task analysis interviews used most, think-aloud less — [systematic review, 2022](https://doi.org/10.1186/s40814-022-01002-6) [abstract only] |
| Contextual inquiry and apprenticeship | The researcher acts as an apprentice, watches real work, and asks as it happens | Descriptive support only — [Nielsen Norman Group](https://www.nngroup.com/articles/contextual-inquiry/) [Guidance] |
| Think-aloud during work | The person explains each step while doing it | Gives the deepest understanding, but people do not work exactly as normal — [GOV.UK](https://www.gov.uk/service-manual/user-research/contextual-research-and-observation) [Guidance] |
| Laddering | Moves up ("why?") and down ("how?") from a statement | Almost as effective as interviews, fuller information than sorting, but harder to apply — [Dieste and others, 2008](https://www.inf.puc-rio.br/wer/WERpapers/artigos/artigos_WER08/dieste.pdf) [Peer-reviewed] |

- The same review of requirements studies found interviews the most effective technique overall, structured better than unstructured, and sorting and protocol analysis (think-aloud) less effective. The evidence is thin and not uniform. — [Dieste and others, 2008](https://www.inf.puc-rio.br/wer/WERpapers/artigos/artigos_WER08/dieste.pdf)

### Inferences
- **Where to probe.** Decision points deserve more probing than action steps, because the losses are larger there. For each decision, ask: what did you notice, what options did you consider, what would have changed your mind, what would a new person get wrong?
- **Anchor on a real case.** Ask for the last real case, then the last one that went wrong. Do not ask "How do you usually do it?" first.
- **Two results conflict.** Think-aloud scored poorly in requirements studies, but observation with think-aloud scored best for normal steps in the nursing study. A likely reason is that the first group tested it as a stand-alone verbal task, and the second used it during real work. I did not find a study that tests this.
- **Planning figure.** Assume that a single unaided account misses about half of the steps and up to three quarters of the decisions. These numbers come from expert physical and clinical work, so office work may differ.

### Gaps
- I found no measured omission rates for office or administrative processes.
- The frequently cited original for "70% of decisions" (Feldon and Clark, 2006) was not opened.
- I found no reliability figures for the critical decision method in a source I could open.

## 3. How should conflicts, variants, exceptions and workarounds be recorded?

### Takeaway
Keep each account separate and attributed, and label which kind of work it describes: imagined, prescribed, disclosed, or done. Record a disagreement as data, not as an error to clean away. Interviews alone will miss workarounds that people do not notice or do not want to reveal.

### Cited Findings
- Shorrock separates four varieties of human work: work-as-imagined, work-as-prescribed (rules and procedures), work-as-disclosed (what people say), and work-as-done. — [The Varieties of Human Work](https://humanisticsystems.com/2016/12/05/the-varieties-of-human-work/) [Guidance, practitioner text]
- People may limit what they disclose for fear of sanctions, lost resources or tighter rules. In fair and trusting cultures, the overlap between disclosed and done is larger. — [same](https://humanisticsystems.com/2016/12/05/the-varieties-of-human-work/)
- In 15 biomedical laboratory interviews, workers did not always follow written procedures. They made on-the-spot risk judgments and kept strictly to the steps they saw as high-risk. Work pressure and time were the most common reasons. — [Vijayan, 2025](https://doi.org/10.1089/apb.2025.0012) [Peer-reviewed, abstract only]
- Alter's theory treats a workaround as a process: factors decide whether a workaround is considered and how it is carried out. Workarounds sometimes lead to larger planned changes. — [Theory of Workarounds, 2014](https://aisel.aisnet.org/cais/vol34/iss1/55/) [Peer-reviewed, abstract only]
- Interviews and observation are slow and may miss workarounds. — [Putting the SWORD to the Test](https://doi.org/10.1007/s12599-023-00846-3) [Peer-reviewed, abstract only]
- Five Dutch healthcare organizations yielded 51 workarounds. Differences in rank and system restrictions were the two main sources of power behind them. — [Working around health information systems: the role of power, 2019](https://research.vu.nl/en/publications/0eb2b91d-2425-4e8e-807d-9ff2ad9a0a16) [abstract only]
- A study of ten hospital workarounds found that those in knowledge-heavy work or involving a patient were generally judged unacceptable. Those in highly collaborative work were more likely to be accepted. — [Beerepoot and others, ECIS 2019](https://aisel.aisnet.org/ecis2019_rp/182) [Peer-reviewed, abstract only]
- A 2026 method links repeated workarounds to mismatches in goals and process, then to improvement options. It was developed in three organizations and demonstrated in a fourth. — [Leveraging Workarounds, 2026](https://doi.org/10.1007/s12599-026-00985-3) [Peer-reviewed, abstract only]
- Disputed steps can mean someone is working incorrectly, or that a variation is acceptable. Settling them often needs all parties together and a check against best-practice guidance. One apparent conflict was a condition: the step applied only to platinum-based drugs. — [Christov and others, 2016](https://web.cs.umass.edu/publication/docs/2016/UM-CS-2016-013.pdf)
- Where process owners contradict each other, one guideline recommends a joint conversation about the affected part. — [Guideline for Manual Process Discovery](https://arxiv.org/pdf/2410.11915) [Preprint]

### Inferences
Suggested record for each disagreement or deviation:

| Field | Purpose |
|---|---|
| Claim, speaker role, source passage | Keeps each account whole |
| Kind of work (imagined, prescribed, disclosed, done) | Stops a policy being read as practice |
| Type: conflict, variant, exception, or workaround | Each needs different handling |
| Condition ("when does this apply?") | Many conflicts are missing conditions |
| Frequency and last time seen | Separates habit from anecdote |
| Reason and what it gets around | Needed for improvement and automation |
| Effect or risk, and who accepts it | Supports a decision to adopt, redesign or prevent |
| Status: open, explained, resolved, accepted as variant | Makes unresolved items visible |

- Working definitions (mine): a *variant* is an accepted alternative path; an *exception* is a planned response to an unusual event; a *workaround* is a goal-driven departure from the prescribed way; a *conflict* is two claims that cannot both hold under the same conditions.
- Ask about workarounds without blame: "What do you do when the system will not let you?" Report them by role, not by name.

### Gaps
- I found no controlled study of formats for recording conflicting accounts.
- The claim that informants must be aware of and willing to reveal their workarounds appeared in a [search summary only], so check it before use.
- The full workaround papers were blocked, so detailed taxonomies are not covered.

## 4. How good is extraction of process models from text?

### Takeaway
Language models beat older rule-based tools, but results remain well short of automatic use. On the standard PET dataset, the best reported figures in the main 2024 study are F1 of about 0.74 for finding process elements and 0.89 to 0.91 for relations **when the correct elements are supplied**. Errors build up across stages. The most serious error for real organizations is that models replace an unusual process with the textbook version.

### Cited Findings

**Before language models**
- Friedrich, Mendling and Puhlmann (2011) reported that on 47 text and model pairs they could "generate on average 77 % of the models correctly". [Peer-reviewed; abstract text seen in search summary only] — [Springer record](https://doi.org/10.1007/978-3-642-21640-4_36)
- Re-tested on PET, the same tool scored much lower. — [Bellan and others, benchmark](https://ar5iv.labs.arxiv.org/html/2110.03754) [Preprint]

| Friedrich 2011 tool on PET | Precision | Recall | F1 |
|---|---|---|---|
| Activity | 0.59 | 0.82 | 0.68 |
| Activity data | 0.40 | 0.52 | 0.44 |
| Actor | 0.69 | 0.66 | 0.65 |
| Exclusive (XOR) gateway | 0.50 | 0.26 | 0.32 |
| Parallel (AND) gateway | 0.12 | 0.12 | 0.12 |
| Actor performer | 0.99 | 0.75 | 0.84 |
| Flow (order of steps) | 0.92 | 0.27 | 0.39 |

**The PET dataset**
- PET has 45 annotated process descriptions. Human annotators agreed with each other at F1 0.85 for elements and 0.81 for relations. Agreement by type: activity 0.91, actor 0.89, XOR gateway 0.87, AND gateway 0.80, further specification 0.37, flow 0.80. — [PET paper](https://ar5iv.labs.arxiv.org/html/2203.04860) [Peer-reviewed workshop]
- PET holds only 8 AND gateways against 117 XOR gateways. A model trained on it scored 0.00 for AND gateways. After 15 more texts were added, the score was still only 0.23. Moving to a new writing style cut overall F1 from 0.72 to 0.61. — [Parallelism study, 2025](https://arxiv.org/html/2507.08362v1) [Preprint]

**Language models, element by element** — [Neuberger and others, 2024](https://arxiv.org/html/2407.18540v1) [Preprint; publication venue not checked]

| Task on PET (GPT-4o) | Baseline F1 | No examples | 1 example | 3 examples |
|---|---|---|---|---|
| Find elements | 0.69 | 0.68 | 0.73 | 0.74 |
| Match mentions of the same thing | 0.52 | 0.60 | 0.73 | 0.74 |
| Find relations | 0.72 | 0.86 | 0.89 | 0.89 |

| Model, 3 examples | Elements (P / R / F1) | Relations (P / R / F1) |
|---|---|---|
| GPT-4o | 0.68 / 0.77 / 0.72 | 0.90 / 0.89 / 0.89 |
| Claude 3 Opus | 0.66 / 0.80 / 0.73 | 0.92 / 0.91 / 0.91 |
| Llama 3 70B | 0.62 / 0.71 / 0.67 | 0.88 / 0.81 / 0.84 |
| GPT-3.5 | 0.51 / 0.70 / 0.59 | 0.74 / 0.64 / 0.69 |

- What helped: format examples (removing them cost 0.22 F1 on elements), definitions of each type (removing them cost 0.09), and one narrow prompt per type passing results along (gained 0.08). A persona made almost no difference. — [same study](https://arxiv.org/html/2407.18540v1)
- The two tables differ slightly for GPT-4o on elements (0.74 and 0.72). Both come from the paper.

**Errors build up**
- In a 2023 pipeline, relation extraction scored F1 0.82 with correct inputs and 0.31 from raw text. — [Neuberger and others, 2023](https://arxiv.org/pdf/2305.03960) [Preprint; published version not checked]

**Whole models**

| Study | Result |
|---|---|
| [Grohs and others, 2023](https://arxiv.org/pdf/2307.09923) [Peer-reviewed workshop] | GPT-4 recall of 0.50 to 0.54 on six PET texts, close to the rule-based benchmark (0.56). Authors warn the measure is harsh: one missed gateway counts as five misses. Models held few, often too few, tasks |
| [Klievtsova and others](https://arxiv.org/html/2304.11065v2) [Preprint; extends a conference paper] | GPT-4: 17 of 21 models correct (81%) with the best notation on PET. Only about 43% on a second dataset. Repeat runs got the same verdict in only 52% of cases. Up to 30% of activities ignored in complex texts. The longest text gave no correct model |
| [Kourani and others, 2024](https://arxiv.org/html/2412.00023v1) [Preprint] | 20 processes, 16 models. Best was Claude 3.5 Sonnet at 0.93 (reference 0.98), GPT-4 family 0.74 to 0.76. **Activity names were supplied**, so this tests order, not discovery |
| [BEF4LLM](https://arxiv.org/html/2601.21787v1) (Information Systems, 2026) [Peer-reviewed] | 105 text and model pairs, open models only. On nine texts, five human experts scored best on meaning (0.515, against 0.233 to 0.501). Several models matched or beat them on syntax and readability. Matching join gateways were often missing, labels were weak, and valid file output ranged from 0.49 to 0.97 |
| [Multi-stage pipeline, 2026](https://arxiv.org/pdf/2604.12105) [Preprint] | Average similarity of about 0.77. The model often invented logic for exclusive gateways to make the file run |

**The model's own knowledge overrides the source**
- Ten models were given texts whose order was reversed or shuffled. Models drifted back to the standard process in 27 clear cases with a normal prompt, and 13 with a strict "follow the source" prompt. All ten models were affected. Size and reasoning ability did not predict safety. One leading model fell from 0.80 on standard text to 0.11 on shuffled text. — [Kourani and others, 2025](https://arxiv.org/pdf/2509.15336) [Peer-reviewed workshop, accepted]

**Common errors to test for** (from the sources above)
1. Missing steps, mostly in long texts.
2. Gateways: missing joins, parallel work read as sequence, made-up conditions.
3. Examples in the text treated as steps.
4. Two steps merged, or one step split.
5. Unusual order replaced by the usual order.
6. Different results on repeat runs.

### Inferences
- Even human annotators reach only 0.81 to 0.85, so scores near 0.9 are close to the ceiling of the task as defined.
- **Planning rates for a first pass on clean text:** expect about 1 in 4 true elements missed and about 1 in 3 extracted elements wrong under exact matching (recall 0.77 and precision 0.68). Real documents are messier than PET.
- 27 of at most 80 atypical text cases is roughly one in three, and 13 of 80 roughly one in six. This is my arithmetic (10 models, 4 processes, 2 distortions). Low-quality outputs were left out of the count, so the true rate may differ.
- **Design rules:** extract in stages, one type at a time, with one to three examples; require a source passage for every element; run several times and compare; check gateways by hand; keep conditions blank instead of letting the model fill them; split long texts.
- Test the system with deliberately altered documents before trusting it with real ones.

### Gaps
- I found no PET scores for models released in 2025 or 2026.
- I found no extraction study on tickets, policies or photographed diagrams, or on several sources that contradict each other.
- PET texts are short and tidy, so transfer to real procedures is unproven.

## 5. What is known about AI-led interviews and conversational process modeling?

### Takeaway
AI interviewers now perform close to average human interviewers in text chat, and get more words per interview. The evidence comes from social research and simulated requirements interviews. I found no controlled comparison with a skilled process analyst interviewing real process experts.

### Cited Findings

**General interviewing**
- In text chat interviews, sociology PhD students graded an AI interviewer 2.95 out of 5, where 3 is an average human expert (20 transcripts, two grades each). — [Geiecke and Jaravel](https://conference.nber.org/conf_papers/f221279.pdf), published in the [Review of Economic Studies, 2026](https://doi.org/10.1093/restud/rdag114) [Peer-reviewed; figures from the conference version]
- Judged against a face-to-face expert: human face-to-face 3.6, AI by voice 3.4, AI by text 2.8, human by text chat 2.3. Groups had 15 to 17 transcripts. — [same](https://conference.nber.org/conf_papers/f221279.pdf)
- In one application, 15% would prefer a human next time, 35% an AI, and 48% did not mind. Some said the AI did not judge them. — [same](https://conference.nber.org/conf_papers/f221279.pdf)
- A randomized study of 41 students found that AI interviewers asked more than twice as many questions and drew out about 65% more text in similar time. No difference in specificity was found, but the study was too small to rule one out. Only people interviewed by AI skipped questions (5 of 20). — [Guven, Gårdhus and others, October 2026](https://arxiv.org/pdf/2610.23149) [Preprint]

**Requirements interviews**
- LLMREI fully drew out up to 60.9% of requirements and partly drew out another 12.8% (73.7% in total) in 33 simulated interviews. It made a similar number of common mistakes to 18 trained student interviewers. A long prompt reduced mistakes; a short one drew out more. — [LLMREI, 2025](https://arxiv.org/html/2507.02564v1) [Preprint; venue not checked]
- The same tool first asked several questions at once and had to be told to ask one at a time. Its suggestions sometimes steered the conversation. — [same](https://arxiv.org/html/2507.02564v1)
- Follow-up questions by GPT-4o were no worse than human ones on relevance, clarity and informativeness. When told which interviewer mistakes to avoid, they were preferred on relevance 59% to 21%. — [Shen and others, RE 2025](https://arxiv.org/html/2507.02858v1) [Peer-reviewed]
- One tested mistake is "fail to elicit tacit assumptions". GPT-4o and a human analyst agreed on whether it had happened only 67% of the time. — [same](https://arxiv.org/html/2507.02858v1)

**Process-specific tools**
- PKAI uses several cooperating agents to prepare, interview and model. In a quasi-experiment, analysts supported by it made better models in meaning and readability. — [Business & Information Systems Engineering, 2025](https://doi.org/10.1007/s12599-025-00976-w) [Peer-reviewed, abstract only]
- Five modeling experts rated a BPMN copilot 67.2 for usability (benchmark 68) but only 48.8% for trust. Long descriptions produced models holding only part of the process, and edits changed parts that should have stayed the same. They warned that non-experts cannot spot the errors. — [CHI 2026 workshop paper](https://arxiv.org/html/2603.12895v1) [Peer-reviewed workshop]
- In a survey of 40 people, almost 70% preferred models made by a language model over the hand-made reference. Preference is not accuracy. — [Klievtsova and others](https://arxiv.org/html/2304.11065v2) [Preprint]
- A chatbot for small firms was shown on one scenario with no formal quality test. Three generations took 12 minutes. — [Radhakrishnan, 2025](https://arxiv.org/pdf/2512.05122v1) [Preprint]
- A yes/no question approach built control-flow models after asking just over half of the possible questions (for example 80 of 144). — [SCITEPRESS, 2025](https://scitepress.org/publishedPapers/2025/133620/pdf/index.html) [Peer-reviewed]
- An agent that asked around a **simulated** company recovered knowledge with 94.9% recall. The employees were language models, so this says little about real people. — [Tacit knowledge discovery, 2025](https://arxiv.org/pdf/2507.03811) [Preprint]

### Inferences
- **Good uses now:** first-pass interviews at scale, gap-finding questions between human sessions, and checking an interviewer's questions for known mistakes.
- **Keep with people:** decision-heavy work, disputes, sensitive workarounds, and final confirmation.
- Prompt rules supported by the evidence: one question at a time, never suggest answers, ask for the last real case, summarize at the end, and ask who else to talk to.

### Gaps
- No controlled study found with real process experts, real organizations and a human analyst as comparison.
- No evidence found on whether AI interviewers recover tacit decisions as well as cognitive task analysis does.

## 6. How are extracted models checked with people?

### Takeaway
Turn the model back into plain text and walk through it with experts. Generated text covers every element and most readers rebuild the model correctly from it. Sending people a transcript or a whole model to review finds few new facts. Pair confirmation with a separate search for what is missing.

### Cited Findings

**Model to text**
- Texts generated from models covered 100% of activities, events and gateways. Texts written by people covered 99% of activities and 96% of events. — [Leopold, Mendling and Polyvyanyy, 2014](https://research.wu.ac.at/ws/files/27131572/2014_IEEE_TSE_Natural-Language-Generation.pdf) [Peer-reviewed]
- Eleven students who knew BPMN rebuilt models from the text. 22 of 33 matched the original exactly, and the lowest score was 83%. Most errors were missing elements in large models, probably from oversight. — [same](https://research.wu.ac.at/ws/files/27131572/2014_IEEE_TSE_Natural-Language-Generation.pdf)
- The authors say the benefit for people in industry still needs testing. — [same](https://research.wu.ac.at/ws/files/27131572/2014_IEEE_TSE_Natural-Language-Generation.pdf)
- Domain experts often do not feel able to judge whether a process model is correct and complete, so checks fall back on ordinary language. — [abstract, same paper](https://doi.org/10.1109/tse.2014.2327044)

**Text or diagram?**
- The best format depends on the task. — [Ritchi and others, 2019](https://doi.org/10.2308/isys-52385) [Peer-reviewed, abstract only]
- A study with 196 students reportedly found that everyone learned from text, but only trained readers learned from the diagram. [Search summary only] — [Ottensooser and others](https://doi.org/10.1016/j.jss.2011.09.023)

**Transcript review**
- Of 51 interviewees sent their transcripts, 22 (43%) replied and 16 (31%) made changes. Only 2 added significant new insight, and 7 removed at least one statement. — [Hagens and others, 2009](https://doi.org/10.1186/1471-2288-9-47) [Peer-reviewed]
- Most revised transcripts no longer showed what had been said. — [same](https://doi.org/10.1186/1471-2288-9-47)

**Walkthroughs and repeat checks**
- Review of a full description confirmed most steps quickly but found only 6% of all steps. — [Christov and others, 2016](https://web.cs.umass.edu/publication/docs/2016/UM-CS-2016-013.pdf)
- One guideline recommends a separate validation interview on another day, and a second, backward observation to find missed paths. — [Guideline for Manual Process Discovery](https://arxiv.org/pdf/2410.11915) [Preprint]

**Self-checks by the model**
- Asking a model to improve its own output gave small average gains (up to +0.05) with a risk of making it worse. — [Kourani and others, 2024](https://arxiv.org/html/2412.00023v1) [Preprint]

### Inferences
Suggested check, in order:
1. **Machine check:** the model is well formed, every split has a matching join, and every element has a source.
2. **Read-back:** short plain sentences, one section at a time. Ask "What is wrong?" and not "Is this right?"
3. **Gap hunt:** give a half-finished scenario and ask the person to complete it. This is the method that found the most exceptions.
4. **Trace a real case:** follow two or three recent cases, including one that went badly.
5. **Second person:** confirm with someone else in the same role, then with the next role in the chain.
6. **Teach-back:** the analyst or a newcomer explains or performs the process, and the expert corrects them.

- Send the interviewee the statements you derived, not the raw transcript.

### Gaps
- I found no controlled study of teach-back or read-back for process models. Steps 2 and 6 rest on reasoning and related evidence.
- I found no study that measures how many extraction errors experts catch when they review model output.

## 7. How should evidence be linked: quotes, confidence, and who confirmed?

### Takeaway
Tie every statement to an exact passage that software can check, record who confirmed it and how, and do not store a model's self-reported confidence as if it were a probability. Standards already exist for the links (W3C Web Annotation and PROV).

### Cited Findings
- The W3C Web Annotation model has a text quote selector: an exact copy of the passage (required), plus the text just before and after it (recommended). — [W3C Web Annotation](https://www.w3.org/TR/annotation-model/) [Standard]
- A position selector stores start and end positions. It is brittle if the text changes. Media fragments such as `t=30,60` can point to a span of audio or video. — [same](https://www.w3.org/TR/annotation-model/)
- W3C PROV describes entities, activities and agents, and links them with relations such as "was derived from", "was attributed to" and "was associated with". — [PROV-O](https://www.w3.org/TR/prov-o/) [Standard]
- "Attributable to Identified Sources" is a tested framework for people to judge whether generated text is supported by a given source. — [Rashkin and others, 2023](https://doi.org/10.1162/coli_a_00486) [Peer-reviewed, abstract only]
- When models state their own confidence, they are overconfident, mostly answering 80% to 100%. Asking several times and measuring agreement works better in most cases. — [Xiong and others, 2023](https://arxiv.org/html/2306.13063v1) [Preprint; not tested on process extraction]
- In one study of 82 interview transcripts with a small model (8 billion parameters), unsupported content was 2% for expert speakers and 22% for non-expert speakers. A multi-pass check cut the second figure to 9%. The check combined exact text matching, similarity, and human review. — [Adeseye and others, 2026](https://arxiv.org/pdf/2605.20193) [Preprint]

### Inferences
Suggested minimum record for each statement:

| Field | Note |
|---|---|
| Statement and its type | Step, actor, order, condition, and so on |
| Exact quote, text before and after | Software checks that the quote exists word for word |
| Source, version, position or time span | Page or paragraph for documents, seconds for audio |
| Speaker role | Name kept separately, with restricted access |
| Basis | Stated, observed, prescribed, or **inferred by analyst or model** |
| Extracted by | Person, or model with version and prompt |
| Support | Number of independent sources, and agreement across repeat runs |
| Confirmation | Who, their role, date, and method (read-back, observed, document) |
| Challenge | Any statement that contradicts it |

- Prefer named evidence levels to a percentage. Example: *extracted*, *quote verified*, *confirmed by one person*, *confirmed by two roles*, *observed in practice*.
- A quote that exists can still fail to support the claim. Check both: a program checks existence, and a person or second model checks meaning.
- The same quote repeated by three people from one training document is one source, not three.

### Gaps
- I found no published rate of invented quotes for current large models working on interviews.
- I found no study that tests which evidence labels help process owners judge quality.

## 8. What consent, confidentiality and recording practices apply?

### Takeaway
Tell people who is asking, why, what is recorded, who will see it, and how long it is kept, and let them stop. In the EU, an employer should normally not rely on employee consent as its legal basis, because staff may not feel free to refuse. Agreement to take part is still good practice, but it is a separate matter. This is a summary of guidance, not legal advice.

### Cited Findings

**Legal basis at work**
- The European Data Protection Board says it is "unlikely" that employees can freely refuse their employer. For most processing at work, the legal basis "cannot and should not be the consent of the employees". Exceptions exist where refusal has no bad effects. — [EDPB Guidelines 05/2020](https://www.dataprotection.ro/servlet/ViewDocument?id=2491), copy hosted by the Romanian authority; [EDPB record](https://www.edpb.europa.eu/our-work-tools/our-documents/guidelines/guidelines-052020-consent-under-regulation-2016679_en) [Guidance]

**Research practice (UK government)**
- Keep a record that each person understands the research and agrees. Say whether and how the session is recorded and who is watching. People can withdraw at any time, and their data must then be deleted. — [GOV.UK, consent](https://www.gov.uk/service-manual/user-research/getting-users-consent-for-research) [Guidance]
- Treat all notes and recordings as personal data. Collect only what you need. Keep the consent record with the data. Suggested retention is 2 or 3 years, or less. — [GOV.UK, managing research data](https://www.gov.uk/service-manual/user-research/managing-user-research-data-participant-privacy) [Guidance]
- Use fully anonymized extracts where possible. Where that is impossible, restrict access. — [same](https://www.gov.uk/service-manual/user-research/managing-user-research-data-participant-privacy)

**Recording in the United States**
- Federal law requires one party's consent. About 11 states mainly require everyone's consent, including California, Florida, Illinois, Pennsylvania and Washington. A few states have different rules for calls and in-person talks. — [Reporters Committee guide](https://www.rcfp.org/introduction-to-reporters-recording-guide/) [Guidance]

**AI interviewers in the EU**
- The AI Act requires that people are told they are interacting with an AI system, unless it is obvious. — [Article 50](https://artificialintelligenceact.eu/article/50/) [Law text, unofficial site]
- Several law firms report that this duty has applied since 2 August 2026. [Search summary only]
- Using AI to infer emotions in the workplace is prohibited, with narrow exceptions. — [Article 5](https://artificialintelligenceact.eu/article/5/) [Law text, unofficial site]

**Confidentiality affects the data**
- Seven of 51 interviewees removed statements on review, and two of them removed important or controversial points. — [Hagens and others, 2009](https://doi.org/10.1186/1471-2288-9-47)
- People hide real practice when they expect punishment. — [Shorrock](https://humanisticsystems.com/2016/12/05/the-varieties-of-human-work/) [Guidance]

### Inferences
Opening script content for any organization:
1. Purpose: to understand the work, not to assess the person.
2. What is recorded, by which tool, and whether an AI system transcribes, asks or analyzes.
3. Who sees the raw recording, and who sees only role-level findings.
4. The right to skip a question, go off the record, or stop.
5. How long the recording is kept, and what happens to it after checking.
6. How to correct or withdraw a statement, and up to what point.

- Default to consent from everyone before recording, wherever they are.
- Keep the key that links names to roles apart from the process record. In small teams a role can identify a person, so group roles or paraphrase.
- Do not promise full anonymity in small teams.
- Decide early what happens if an interview reveals a safety or legal breach, and say so at the start.
- Plan for withdrawal: if a quote is deleted, the statement it supports must drop in status.

### Gaps
- The UK Information Commissioner's guidance on monitoring workers could not be opened. Search summaries say it asks for clear purpose, transparency and the least intrusive method, but I did not confirm this.
- Works council, union and sector rules (health, finance) were not researched.
- Rules outside the EU, UK and US were not researched.

## 9. A capture method built from this evidence

### Takeaway
This is a proposal that combines the findings above. The parts have evidence behind them; the whole sequence has not been tested.

### Cited Findings
- Using several methods together is the direct recommendation of the five-method comparison. — [Christov and others, 2016](https://web.cs.umass.edu/publication/docs/2016/UM-CS-2016-013.pdf)
- Prior observation helps an analyst prepare better interview questions. — [Guideline for Manual Process Discovery](https://arxiv.org/pdf/2410.11915) [Preprint]

### Inferences

| Stage | What to do | Whom | Output |
|---|---|---|---|
| 1. Frame | Set trigger, end result, boundary and purpose | Process owner | Scope note |
| 2. Documents | Extract in stages with quotes. Label all of it *prescribed* | None | Draft claims, list of gaps |
| 3. Observe | Watch two or more real cases with light questions | Two or more people per role | *Done* claims |
| 4. Interview | Last real case, then last bad case, then decision probes, then partial scenarios | Experienced and newer staff, plus the roles before and after | *Disclosed* claims, exceptions, workarounds |
| 5. Compare | Line up prescribed, disclosed and done. Log conflicts and conditions | Analyst | Disagreement log |
| 6. Settle | Small group of similar rank, only on disputed parts | Those who disagree | Variants, open items |
| 7. Confirm | Read-back by section, half-finished scenarios, trace real cases | A person not yet interviewed | Confirmation record |
| 8. Maintain | Re-check when a rule, system or role changes | Process owner | Dated status |

**Core interview questions**
- Think of the last one you handled. What started it?
- What did you do next? How did you know to do that?
- What did you have to decide? What did you look at?
- When does it go differently? When did that last happen?
- What do you do when the system or the rule gets in the way?
- What would a new person get wrong?
- Who gets it next, and what do they send back?
- Working back from the end result: what had to be true just before?
- Who would describe this differently from you?

**Error rates to plan for**

| Point of failure | Planning figure | Basis |
|---|---|---|
| One capture method used alone | Misses about 40% or more of steps | One nursing study |
| Unaided expert account | Misses about half of steps and up to three quarters of decisions | Five small clinical results |
| Probed expert account | Still misses about a third | One study, 3 experts |
| Language model finding elements in clean text | About a quarter missed, about a third wrong | PET, exact match |
| Language model on an unusual process | Slides back to the standard version in very roughly one case in six, even with strict prompts | One experiment, my arithmetic |
| Expert review of a full model | Confirms well, finds few gaps | One nursing study |

### Gaps
- No field trial of a complete capture method was found that measures completeness, cost and accuracy together.
- Before relying on the planning figures, run a small pilot: capture one well-understood process, have two analysts work apart, and measure what each method misses.

## 10. What I could not verify

### Takeaway
Several sites refused automated reading. I did not try to get around this, and used abstracts or other open copies where they existed.

### Cited Findings
- None. This section lists limits only.

### Inferences
- Claims marked [Search summary only] or [Abstract only] should be checked against the full paper before they are used in a design decision.

### Gaps
- **Friedrich and others (2011):** the 77% figure comes from the abstract as shown in a search result. I did not see how it was measured. It should not be read as accuracy on today's datasets.
- **Not opened in full:** the main BPM textbook, the PKAI paper, the workaround papers (Alter, Beerepoot, SWORD, the 2026 improvement cycle), Feldon and Clark (2006), Ottensooser and others, the ICO guidance, and Hoffman and others (1998).
- **Vendor claims:** none are used as evidence in these notes.
- **Publication status:** for several arXiv papers I did not confirm a refereed version. They are marked as preprints even if one may exist.
- **Generalization:** most measured evidence comes from healthcare, students, or short tidy texts. Evidence from ordinary administrative work is scarce.
