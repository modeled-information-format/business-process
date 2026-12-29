# Capturing business processes from system event logs and desktop observation

Research date: 2026-12-29. Evidence labels: **[PR]** peer-reviewed (or the author copy of a peer-reviewed paper), **[Pre]** preprint, technical report or project page, **[Std]** specification or standard, **[Law]** statute, judgment or regulator text, **[Sec]** secondary legal summary, **[V]** vendor documentation or claim, **[Repo]** repository or package metadata read on the research date. Every linked page was opened unless the text says "search result only". Legal content is information, not advice.

## 1. What are the main process mining tasks and discovery algorithms, and how do they trade off fitness, precision, generalization and simplicity?

### Takeaway
There are three core tasks: discovery (log to model), conformance checking (log against model) and enhancement (log data added to a model). No discovery algorithm wins on every quality measure, so record which algorithm, settings and filters produced a model, along with its scores.

### Cited Findings
**Tasks**
- Discovery takes an event log and returns a fact-based process model. Conformance checking detects inconsistencies between a model, "discovered or documented", and its log. Enhancement extends or repairs a model with log information, such as times or costs [PR] — [PM2 paper](https://vdaalst.com/publications/p824.pdf)

**Quality measures**
- A discovered model should (i) generate the traces in the log, (ii) generate traces not in the log but similar to those the process would produce, and (iii) not generate other traces. These correspond to fitness, generalization and precision [Pre copy of a journal article] — [Augusto et al.](https://arxiv.org/pdf/1705.02288)
- The same benchmark measures complexity by model size, control-flow complexity (CFC) and structuredness, and also checks soundness — [Augusto et al.](https://arxiv.org/pdf/1705.02288)

**Benchmark: 24 real-life logs (12 public, 12 private), 9 measures, 4-hour limit** — all from [Augusto et al.](https://arxiv.org/pdf/1705.02288)

| Method | Strength measured | Weakness measured |
|---|---|---|
| Inductive Miner (IM) | Fitness above 0.90 on 20 logs. Always sound and fully block-structured | Did not stand out for precision. Default settings are not optimal for F-score |
| Evolutionary Tree Miner (ETM) | Precision above 0.80 on 19 logs. Always sound and block-structured | Lower fitness. Hit the 4-hour limit on 22 logs |
| Split Miner (SM) | Best F-score balance. Fastest on 23 of 24 logs, under 1 second on 19 | Cannot guarantee soundness (deadlock-freedom only) |
| Fodina (FO) and Structured Heuristics Miner (S-HM6) | Often high fitness | Often unsound models |
| Alpha$ | Fair balance when it finished | Timed out on many logs |

- "A method outperforming all other across all metrics could not be identified" — [Augusto et al.](https://arxiv.org/pdf/1705.02288)
- IM, ETM and SM all failed on one large unfiltered log (PRT11). For very complex logs, filtering first was necessary; without it, precision was close to zero — [Augusto et al.](https://arxiv.org/pdf/1705.02288)
- Example of the trade-off on log PRT9 with default settings: IM fitness 0.90, precision 0.61; SM fitness 0.92, precision 1.00 — [Augusto et al.](https://arxiv.org/pdf/1705.02288)
- The authors found no universal fitness and precision measures that also cover declarative models — [Augusto et al.](https://arxiv.org/pdf/1705.02288)

**Conformance techniques** — [Rehse et al., 2025](https://arxiv.org/pdf/2507.11976) [Pre]
- *Rule-based*: derive rules from the model (cardinality, response, exclusiveness) and test each trace.
- *Token replay*: replay the trace and count missing and remaining tokens. It needs a model with token semantics.
- *Alignments* (described as the current state of the art): find the closest model run. A **synchronous move** is a match, a **log move** is an activity the model does not allow, and a **model move** is a required activity that is missing.
- Alignment methods have limited scalability on long traces and complex models. An improved token replay in PM4Py was built to be faster (author claim, with experiments) — [Berti and van der Aalst](https://arxiv.org/pdf/2007.14237) [Pre]

### Inferences
- For a first pass, IM suits "show everything that happened" and SM suits "show a balanced, readable model". Running both and storing both sets of scores is cheap.
- A discovered model is a claim that depends on a log, a time window, a filter and settings. A process record should store all four, or the model cannot be reproduced.
- Rule-based checks fit best where the documented process is prose rather than a formal model.

### Gaps
- The benchmark is several years old and covers single-case logs. I did not find an equally broad benchmark for object-centric discovery.
- The *Process Mining Handbook* chapters could not be opened (the publisher site returned errors). Crossref shows a CC BY 4.0 licence for its [conformance chapter](https://api.crossref.org/works/10.1007/978-3-031-08848-3_5), so it should be free to read by hand.

## 2. What do OCEL 2.0 and object-centric process mining fix compared with XES? What does an OCEL 2.0 log contain, and which tools read it?

### Takeaway
XES ties each event to one case. OCEL 2.0 lets an event refer to many typed objects, names the role of each, links objects to each other, and tracks object attributes over time. This makes it the better base for a knowledge graph.

### Cited Findings
**The problem with one case**
- Traditional methods assume that each event refers to exactly one case, so real data must be "flattened", which may mislead. Changing the viewpoint means going back to the source systems to extract again [Std] — [OCEL 2.0 specification](https://arxiv.org/pdf/2403.01975)
- **Convergence**: an event that refers to several objects is copied. An order for 10 products, viewed by product, gives 10 copies of one "place order" event, which distorts time and cost [PR] — [van der Aalst and colleagues](https://ar5iv.labs.arxiv.org/html/2107.13066)
- **Divergence**: independent events on different objects look causally related because they share one case — [same paper](https://ar5iv.labs.arxiv.org/html/2107.13066)
- **Deficiency**: events that belong to no case disappear when flattened (search result only) — [literature review](https://arxiv.org/pdf/2311.08795)
- XES remains an active IEEE standard. IEEE 1849-2023 replaced the 2016 version and is active until 2033 [Std] — [XES site](https://xes-standard.org/)

**What an OCEL 2.0 log contains** — [specification](https://arxiv.org/pdf/2403.01975) (version 2.0, 16 October 2023) [Std]

| Element | Rule |
|---|---|
| Event | Unique identifier, exactly one event type (activity), one timestamp. Atomic: no duration |
| Event attributes | Values for attributes declared for that event type |
| Object | Unique identifier, exactly one object type |
| Object attributes | Values with a time, so they can change. A missing time means "from the start" |
| Event-to-object (E2O) | Many-to-many, with a **qualifier** for the object's role in the event |
| Object-to-object (O2O) | Exists apart from any event, also with a qualifier (such as part-of or reports-to) |

- New since OCEL 1.0: O2O relations, qualifiers and changing attribute values — [specification](https://arxiv.org/pdf/2403.01975)
- Three exchange formats: SQLite, XML and JSON. XML and JSON have published schemas — [specification](https://arxiv.org/pdf/2403.01975)
- SQLite tables: `event`, `object`, `event_map_type`, `object_map_type`, `event_object`, `object_object`, plus one table per event type and per object type. Key columns are `ocel_id`, `ocel_type`, `ocel_time`, `ocel_changed_field` and `ocel_qualifier`. The qualifier is part of the primary key in both relation tables — [specification](https://arxiv.org/pdf/2403.01975)
- Attribute changes are deliberately not linked to the event that caused them. The value at an event's time must be looked up — [specification](https://arxiv.org/pdf/2403.01975)
- **Conflict between sources**: the specification allows events without objects, but the project's home page says every event has at least one — [specification](https://arxiv.org/pdf/2403.01975); contradicted by [OCEL site](https://www.ocel-standard.org/)

**Standards status**
- The IEEE Task Force working group on object-centric event data did not converge after 1.5 years, so the OCEL team released OCEL 2.0 itself — [specification](https://arxiv.org/pdf/2403.01975)
- That group later published a core model with five implementations, as guidance toward a standard rather than a finished standard (October 2024) [Pre] — [OCED report](https://arxiv.org/pdf/2410.14495)

**Tools**
- The official list has more than 30 entries, including PM4Py, ProM (OCPM), pm4js, ocpa, Rust4PM/r4pm, Ocelescope, Ocelot.pm, OCPQ, OC-DECLARE, an Oracle EBS connector and a provisional Celonis upload — [OCEL tool list](https://www.ocel-standard.org/tool-support/)

### Inferences
- OCEL 2.0 maps closely to a graph: events and objects become nodes, E2O and O2O become typed edges, and qualifiers become edge labels.
- OCEL has no fields for evidence source, confidence, consent or link to a documented step. A process record needs its own layer for these.
- OCEL events have no duration, so waiting and working time need paired start and complete events or a computed attribute.

### Gaps
- Being on the tool list does not prove that a tool supports every OCEL 2.0 feature. I ran no round-trip tests.

## 3. What event data quality problems are documented, and what methods prepare data?

### Takeaway
Two catalogues give ready-made checks: 11 patterns for single-case logs and 8 for object-centric logs. PM2 supplies the working method, and extraction is the most expensive part.

### Cited Findings
**Four broad categories**: missing, incorrect, imprecise and irrelevant data — [PM2 paper](https://vdaalst.com/publications/p824.pdf)

**11 patterns for single-case logs** (Suriadi et al., 2017, as described in an open review) [PR] — [review of event log preprocessing](https://www.mdpi.com/2227-7390/11/13/2858)

| Pattern | Meaning |
|---|---|
| Scattered event | One record hides information about other events |
| Elusive case | Events are not linked to a case |
| Scattered case | Events of a case are missing from the log, so links are wrong |
| Polluted label | Same structure, different actual values |
| Distorted label | Near-identical names not recorded the same way |
| Form-based event capture | Saving a form stamps every field with one time |
| Inadvertent time travel | A person entered a wrong time close to another event's time |
| Unanchored event | Wrong timestamp format |
| Synonymous labels | One activity, several names |
| Homonymous labels | Several activities, one name |
| Collateral events | Many events describe one step |

**8 patterns for object-centric logs** (Information Systems 141, 2026) [PR] — [Sadeghianasl et al.](https://www.vdaalst.com/publications/z1609.pdf)

| Pattern | Meaning |
|---|---|
| Object Clones | Same object, several identifiers |
| Dissociative Object | Different objects, one identifier |
| Misinformed Object | Contradictory attribute values |
| Transmogrifying Object | A change to a value that history shows is wrong |
| Lost Relative | Missing object-to-object link |
| Cuckoo's Egg | Wrong object-to-object link |
| Lost Memory | Missing event-to-object link |
| False Memory | Wrong event-to-object link |

- In a survey of 24 experts (21 of them academics), each pattern had been seen by at least 18. The most frequent were Misinformed Object, Lost Relative and Lost Memory. At least one instance of each was found in a public dataset — [same paper](https://www.vdaalst.com/publications/z1609.pdf)

**PM2 method: six stages** [PR] — [PM2 paper](https://vdaalst.com/publications/p824.pdf)
1. *Planning*: choose processes, set research questions, build the team (business owners, business experts, system experts, process analysts).
2. *Extraction*: set granularity, period, attributes and correlation; extract; transfer process knowledge, including written documentation and hand-made models.
3. *Data processing*: create views (case notion and event classes), aggregate (is-a or part-of), enrich, filter.
4. *Mining and analysis*: discovery, conformance, enhancement, analytics.
5. *Evaluation*: diagnose, then **verify** against original data and **validate** with the people who do the work.
6. *Process improvement and support*.
- OCPM2 extends PM2 for object-centric extraction, tested on one educational case [Pre] — [Miri et al.](https://arxiv.org/pdf/2503.10735)

**Extraction from ERP systems**
- Extraction is "the first and the most expensive step". Open-source support is scarce, and commercial connectors cover a limited number of processes. The authors propose storing SAP data as object-centric logs [Pre copy of a workshop paper] — [Berti et al.](https://arxiv.org/pdf/2110.03467)
- The method builds a graph of relations between SAP tables, then extracts events. Example tables are EKKO and EKPO (purchase orders), and CDHDR and CDPOS (change documents) (table details from search result only) — [Berti et al.](https://arxiv.org/pdf/2110.03467); [demo paper](https://ceur-ws.org/Vol-3299/Paper13.pdf)

**Logs from text**
- Object-centric logs can also be drawn from free text. The best setups reached F1 0.66 to 0.67 on synthetic texts, against 0.53 to 0.54 with a rule-based collector [PR, 2026] — [Buss et al.](https://epub.uni-bayreuth.de/9430/1/1-s2.0-S030643792600027X-main.pdf)

### Inferences
- The two tables can become an automated check list. Results should be stored with each log, because they limit which conclusions are safe. For example, form-based capture makes step times inside one form meaningless.
- PM2 stage 5 is the natural place to join log evidence with interviews.
- An F1 near 0.67 means that events drawn from text need human review before use.

### Gaps
- I did not open the original 2017 paper; the table relies on the review's descriptions.
- No independent figure was found for the share of project time spent on extraction.

## 4. Which open-source tools are current, and under what licences?

### Takeaway
PM4Py, bupaR, ProM and Rust4PM are current. Apromore Core is archived and deprecated. PM4Py's AGPL licence is the main legal design decision, since Rust4PM (Apache or MIT) and bupaR (MIT) are permissive alternatives.

### Cited Findings
Metadata read on 2026-12-29 [Repo].

| Tool | Licence | Latest release | Status |
|---|---|---|---|
| [PM4Py](https://github.com/process-intelligence-solutions/pm4py) (Python) | AGPL-3.0 | [2.7.23.18 on PyPI](https://pypi.org/project/pm4py/), 21 Dec 2026 | Active. Its site offers [two licences](https://processintelligence.solutions/pm4py): open source "for academic and research purposes" and closed source for commercial use |
| [ProM](https://promtools.org/) (Java) | Core GPL; plug-ins usually LGPL | 6.16; ProM Lite 1.4 | Current; exact release date not found |
| [bupaR](https://github.com/bupaverse/bupaR) (R) | [MIT](https://crandb.r-pkg.org/bupaR) | 1.0.1 on CRAN, 27 Jan 2026 | Current |
| [Rust4PM](https://github.com/aarkue/rust4pm) (Rust, Python bindings, CLI) | [Apache-2.0 or MIT](https://raw.githubusercontent.com/aarkue/rust4pm/main/README.md) | v0.7.0, 18 Nov 2026 | Very active; warns of API changes |
| [pm4js](https://github.com/pm4js/pm4js-core) (JavaScript) | BSD-3-Clause | No GitHub release; last push Aug 2026 | Maintained |
| [Ocelescope](https://github.com/promi4s/ocelescope) | AGPL-3.0 | Last push 28 Dec 2026 | Active |
| [ocpa](https://github.com/ocpm/ocpa) | GPL-3.0 | v1.1, Nov 2022 | Quiet; last push May 2025 |
| [Cortado](https://github.com/cortado-tool/cortado) (interactive discovery) | GPL-3.0 | v1.12.1, Jun 2024 | Last push Mar 2026 |
| [Simod](https://github.com/AutomatedProcessImprovement/Simod) (simulation models from logs) | Apache-2.0 | 5.2.1, 23 Sep 2026 | Active |
| [ProMoAI](https://github.com/fit-process-mining/ProMoAI) (models from text with LLMs) | AGPL-3.0 | v2.1, Apr 2026 | Active |
| [Apromore Core](https://github.com/apromore/ApromoreCore) | LGPL-3.0 | v7.20.1, Jul 2021 | **Archived 29 Aug 2025**; its README calls the source "deprecated" and points to the commercial edition |

Desktop recording:

| Tool | Licence | Latest release | Status |
|---|---|---|---|
| [ActivityWatch](https://github.com/ActivityWatch/activitywatch) (app and window time) | MPL-2.0 | v0.14.6, 26 Dec 2026 | Active |
| [OpenAdapt](https://github.com/OpenAdaptAI/OpenAdapt) (records GUI demonstrations) | MIT | openadapt-desktop v0.41.0, 29 Dec 2026 | Active |
| [SmartRPA](https://github.com/bpm-diag/smartRPA) (UI log to robot) | MIT | Last push Nov 2024 | Quiet |
| [RPA UI Logger](https://github.com/apromore/RPA_UILogger) (used in the academic studies) | LGPL-3.0 | None | **Archived** |
| [RPM_Miner](https://github.com/volodymyrLeno/RPM_Miner) (routine discovery) | None detected | Last push Oct 2020 | Dormant |

### Inferences
- Use a neutral exchange file (OCEL 2.0 or XES) between capture and analysis, so that no single tool or licence binds the design. The AGPL itself does not forbid commercial use, whatever the vendor's wording suggests, but it does carry source-sharing duties. Take legal advice before building PM4Py into a hosted or closed product.
- A repository with no detected licence should not be reused without permission.

### Gaps
- Commercial tools were not compared. The repository data does not show dependency licences or security posture.

## 5. What is the state of task mining and robotic process mining?

### Takeaway
There is a reference model for UI logs, and routine discovery works well on clean, repetitive, single-task recordings. It breaks down with noise, overlapping work and information a person reads but does not copy. Evidence from real workplaces is thin.

### Cited Findings
**UI log formats**
- A UI log event is one interaction between a user and an interface. Each study and tool has used its own format [PR, author copy] — [Abb and Rehse, 2022](https://arxiv.org/pdf/2207.12054)
- Six attributes appear in more than half of the 12 approaches reviewed: action type, target element, application, position in the UI hierarchy, input value and timestamp — [Abb and Rehse](https://arxiv.org/pdf/2207.12054)
- The reference model has nine components. The central *activity* combines an *action* with a *target object* in a hierarchy: UI element, UI group, application, system. It deliberately sets **no case notion**, and only the activity and its name are mandatory. It is implemented as an XES extension — [Abb and Rehse](https://arxiv.org/pdf/2207.12054)
- A 2024 journal version adds an object-centric implementation (search result only) — [Information Systems 124](https://madoc.bib.uni-mannheim.de/67173/1/1-s2.0-S0306437924000449-main.pdf)

**The pipeline**: preprocess, segment, find candidate routines, test whether each can be automated, merge equivalents — [Leno et al.](https://arxiv.org/pdf/2106.13446) [PR, author copy]

**Measured results** (13 logs: 9 synthetic, 2 simulated, 2 recorded from university staff) — [Leno et al.](https://arxiv.org/pdf/2106.13446)
- Candidate routines: Jaccard similarity to the truth above 0.95 on all logs with a known truth except one (0.88).
- Automatable steps: F-score above 0.85 except on two logs (0.841 and 0.845).
- First staff log: five routines found and confirmed by the worker, though three were variants of one.
- Second staff log: **no correct routine found**, because the worker switched between several worksheets.

**Noise** (2025 [Pre]) — [de Leoni et al.](https://arxiv.org/pdf/2510.08118)
- On the log the paper calls real-world, older techniques returned empty routine logs in 33% to 85% of cases, except one variant with 0%. The authors' clustering method returned none.
- Their method needs a user-supplied list of actions that end a routine. Their own limitations section says the assessment used synthetic data, so read the "real-world" label with care.

**Stated limits** — [Leno et al.](https://arxiv.org/pdf/2106.13446)
- Only frequent routines are found. Overlapping routines, conditional rules and no-effect clicks cause errors.
- If a person reads a value and types it, with no copy action, the link is missed. The authors suggest adding text recognition on screenshots.

**Newer screen-based capture**
- *cotomi Act* (2026 conference paper) records site actions, tab changes and periodic screenshots, then uses a language model to segment and summarize. A model-chosen segmentation beat fixed rules in a blind comparison, but with only two annotators and 50 browsing sessions. Recording is opt-in and personal data is masked before artifacts are saved — [Oyamada et al.](https://arxiv.org/pdf/2605.03231)

### Inferences
- Segmentation is the weak link. Asking the worker to mark the start and end of a task is likely to beat automatic segmentation, and is easier to justify under privacy law.
- Task mining explains the manual gaps between system events. It should be a short, targeted sample and not a permanent feed.
- Joining the two sources needs a shared key, such as an order number seen on screen. That is also a personal data risk.

### Gaps
- I found no independent large-scale field study of task mining accuracy or return on investment. Vendor savings claims were left out.

## 6. What happens when process mining is combined with language models?

### Takeaway
Language models help to name, group and explain, but should not calculate. The safest documented design has the model write code that runs locally on the log, then explain the computed result. Untuned models did little better than chance on some tasks that depend on process meaning.

### Cited Findings
**Why not send the raw log to a model**
- Models struggle with deterministic reasoning and may invent metrics, and sending large, sensitive logs to outside services raises privacy concerns. PMAx therefore uses an Engineer agent that sees only log metadata and writes local scripts, and an Analyst agent that interprets the outputs [Pre, not peer-reviewed; tool demonstration] — [PMAx, 2026](https://arxiv.org/pdf/2603.15351)
- Event logs also strain context limits — [Berti et al.](https://arxiv.org/pdf/2403.06749) [Pre]

**Benchmarks**

| Study | Finding | Caution |
|---|---|---|
| [Rebmann et al., 2025](https://arxiv.org/pdf/2504.21074) (later in the journal Process Science) | Out of the box, a model scored macro F1 0.51 on trace anomaly detection, where random is 0.50. Fine-tuned models reached 0.79 on traces, 0.88 on activity pairs and 0.69 on next activity | One author works for a process mining vendor |
| [PM-LLM-Benchmark, 2024](https://arxiv.org/pdf/2407.13244) | Most models tested did some tasks satisfactorily; tiny models did not | Authors warn of evaluation bias |
| [PM-LLM-Benchmark 3.0, 2026](https://www.alessandroberti.it/new_papers/2026_Berti_PMLLMBenchmark3.pdf) | 56 tasks, 86 candidates. The top score was 43.2 of 56 | Graded by another model, mostly without executable gold answers. Authors say small gaps need human review |
| [text2SQL4PM, 2025](https://arxiv.org/pdf/2509.09684) | 1,655 questions and 205 SQL statements for querying logs in Portuguese and English | Baseline is only GPT-3.5 Turbo |

- A June 2026 preprint reports that multi-agent setups did not reliably beat direct answers on 57 benchmark questions (search result only; page blocked) — [preprint](https://www.preprints.org/manuscript/202606.1316)

**Event abstraction**
- WorkflowView (Microsoft, 2026) turns low-level action sequences into higher-level activities. It reports 0.91 mean semantic similarity when rebuilding task descriptions from browser logs [Pre, vendor-authored] — [Verma and Counts](https://arxiv.org/pdf/2606.14654)

**Agents**
- A 2026 position paper argues that process-aware agents need evidence packages and governance contracts, and benchmarks where act, defer, ask and refuse are all valid outcomes [Pre, opinion] — [Yang et al.](https://arxiv.org/pdf/2609.07984)

### Inferences
- Record any model-made label as a proposal, with the model name, the prompt, the source events and a human decision.
- Semantic similarity shows that a description reads alike, not that the process is right.

### Gaps
- No benchmark was found that tests question answering on OCEL logs with checked numeric answers. A relevant 2026 paper, "Enabling natural language analysis for object-centric event logs" (Process Science), was cited by PMAx but could not be found.

## 7. How can observed behaviour be compared with the documented process, and the difference recorded?

### Takeaway
Turn the document into a formal model or explicit rules, check the log against it, then have people decide what each deviation means. A deviation is a difference and not automatically a fault: the document, the log or the work may be wrong.

### Cited Findings
- Conformance checking accepts a documented model as well as a discovered one, and alignments give activity-level differences: inserted (log move) or missing (model move) — [PM2 paper](https://vdaalst.com/publications/p824.pdf); [Rehse et al.](https://arxiv.org/pdf/2507.11976)
- A study of 33 process mining case studies found 102 conformance tasks, classified by goal, means, constraint type and data — [Rehse et al.](https://arxiv.org/pdf/2507.11976) [Pre]
- PM2 separates *verification* (against original data and systems) from *validation* (against what stakeholders say), and warns that analysts who are not domain experts may struggle to find causes — [PM2 paper](https://vdaalst.com/publications/p824.pdf)
- **Text against model**: an automated method finds activities that are missing or in a different order. The journal version was tested on 53 real model and text pairs (search result only) [PR] — [van der Aa et al., 2017](https://research.vu.nl/en/publications/comparing-textual-descriptions-to-process-models-the-automatic-de/)
- **Text against log**: a 2026 study used several language models to extract 50 rules from a stroke guideline and check traces taken from 463 discharge letters. More than 86% conformed. Experts checked a random 20% of traces and judged them all correct [Pre; one hospital] — [Leonardi et al.](https://arxiv.org/pdf/2606.09489)

### Inferences
A suggested difference record (design proposal, not taken from a source):

| Field | Content |
|---|---|
| Expected | Documented step or rule, document version, exact passage |
| Observed | Log, time window, filter, matching events or a query |
| Type | Missing, extra, wrong order, wrong role, late, wrong data |
| Extent | Cases affected out of cases checked |
| Method | Technique, tool, version, cost settings |
| Data quality | Known patterns that could explain it (section 3) |
| Meaning | Document out of date, accepted workaround, real breach, logging gap, or not yet known |
| Decision | Who decided, when, on what evidence |

- Default the meaning to "not yet known". Store counts and not worker names, which also helps with section 8.
- Keep the documented, stated and observed versions as separate claims with their own sources. Merging them early destroys the finding.

### Gaps
- No standard vocabulary for recording causes of deviation was found, and no benchmark for prose-against-log checking.

## 8. What law and guidance limits employee monitoring?

### Takeaway
In Europe, continuous keystroke or screen capture of identified workers is very hard to justify. Short, targeted and transparent studies of the *process* stand on firmer ground. EU high-risk AI duties for employment systems now start on **2 December 2027**, but the ban on workplace emotion inference has applied since 2 February 2025.

### Cited Findings
**GDPR** [Law; text read on an unofficial copy]
- Article 88 lets member states set more specific employment rules, with safeguards for dignity and transparency, including for "monitoring systems at the work place" — [Article 88](https://gdpr-info.eu/art-88-gdpr/)
- Article 35 requires an impact assessment **before** processing that is likely to be high risk, covering necessity, proportionality, risks and safeguards — [Article 35](https://gdpr-info.eu/art-35-gdpr/)

**EU guidance**
- Working Party Opinion 2/2017: consent is "highly unlikely" to be a valid basis at work unless employees can refuse without harm. Logging keystrokes and mouse movements, and screen capture, are called disproportionate in the remote work context, and the employer is "very unlikely" to have a legitimate interest ground [Law, non-binding] — [Opinion 2/2017, WP249](https://ec.europa.eu/newsroom/just/document.cfm?doc_id=45631)
- EDPB Guidelines 1/2024, **version 2.0 adopted 10 November 2026**: three cumulative conditions for legitimate interest. An employer relationship will likely need a different assessment, and employers should not assume that all employees share the same interests — [EDPB](https://www.edpb.europa.eu/system/files/2026-11/edpb_guidelines_202401_legitimateinterest_v2_en.pdf)

**France: two decisions that must be read together**
- *Real estate company, €40,000 (December 2024)*: software detected inactivity from mouse and keyboard and took regular screenshots. Breaches covered legal basis, minimization, transparency, security (a shared administrator account) and the missing impact assessment [Sec; the CNIL page refused access] — [Arthur Cox](https://www.arthurcox.com/knowledge/employee-monitoring-at-work-regulatory-enforcement-actions-against-excessive-employee-monitoring-practices-continue/); primary page not opened: [CNIL](https://www.cnil.fr/fr/surveillance-excessive-des-salaries-sanction-de-40-000-euros-entreprise-secteur-immobilier)
- *Amazon France Logistique*: the €32 million fine of December 2023 was **cut to €15 million by the Conseil d'État on 23 December 2025**. The court held that the real-time "idle time" indicator (over 10 minutes) and "latency" indicator did have a legal basis. It **upheld** the finding that keeping all indicators for 31 days without distinction broke data minimization [Law] — [Conseil d'État, no. 492830](https://www.conseil-etat.fr/fr/arianeweb/CE/decision/2025-12-23/492830)
- Many articles still quote €32 million and the idle-time finding. Both are out of date.

**United Kingdom** [Sec; the ICO site refused access]
- ICO guidance of October 2023: keystroke monitoring is an example of high-risk processing that needs an impact assessment. Seek and document workers' views unless there is good reason not to. Avoid function creep. Privacy expectations are higher at home — [Fox Williams](https://www.foxwilliams.com/2024/01/19/new-standards-for-workplace-monitoring/); primary page not opened: [ICO](https://ico.org.uk/for-organisations/uk-gdpr-guidance-and-resources/employment/monitoring-workers/)

**Works councils: Germany** [Law, official translation]
- The works council has a **right of co-determination** over "the introduction and use of technical devices designed to monitor the behaviour or performance of the employees". Without agreement, a conciliation committee decides — [Works Constitution Act, section 87(1) no. 6 and 87(2)](https://www.gesetze-im-internet.de/englisch_betrvg/englisch_betrvg.html)
- When a council must assess the use of AI, calling in an expert is deemed necessary — [same Act, section 80(3)](https://www.gesetze-im-internet.de/englisch_betrvg/englisch_betrvg.html)

**United States: state notice laws**

| State | Main duty | Penalty | Source |
|---|---|---|---|
| New York | Written notice on hiring, acknowledged by the employee, and a posted notice. Private employers only | Up to $500, $1,000, then $3,000 | [Civil Rights Law 52-c*2](https://newyork.public.law/laws/n.y._civil_rights_law_section_52-c*2) |
| Delaware | Daily electronic notice, or one-time notice with acknowledgement | $100 per violation | [Title 19, section 705](https://delcode.delaware.gov/title19/c007/sc01/index.html) |
| Connecticut | Prior written notice of monitoring types. **From 1 October 2026** also the specific locations, and a plain-language statement for new hires | Up to $500, $1,000, then $3,000 | [Public Act 26-73](https://prdext3.cga.ct.gov/2026/ACT/PA/PDF/2026PA-00073-R00SB-00472-PA.PDF) |
| Maine | Notice before surveillance starts, at interview, and yearly in writing. Workers may refuse monitoring apps on their own devices. Limits audiovisual monitoring at home | $100 to $500 per violation | [Title 26, section 620-A](https://legislature.maine.gov/statutes/26/title26sec620-A.html) |

- California, 2026 [Sec]: AB 1883 bans AI workplace tools that infer emotional state or collect neural data. SB 947 bars relying solely on automated systems for discipline or termination, from 1 July 2027. AB 1331 covers only bathrooms. It is **not** a general monitoring notice law — [Ogletree](https://ogletree.com/insights-resources/blog-posts/california-governor-signs-3-bills-targeting-ai-and-workplace-surveillance/)

**EU AI Act: dates after the 2026 amendment**
- Regulation (EU) 2026/1744 (Digital Omnibus on AI) was published on 24 July 2026 and in force from 27 July 2026 [Sec] — [Cooley](https://cdp.cooley.com/digital-ai-omnibus-delays-key-deadlines-introduces-new-rules/)

| Provision | Applies from |
|---|---|
| Prohibited practices, including workplace emotion inference | 2 February 2025 (unchanged) |
| High-risk under Annex III, **including employment** | **2 December 2027** (was 2 August 2026) |
| High-risk under Annex I products | 2 August 2028 (was 2 August 2027) |

Source for the table: [amended Article 113, unofficial consolidated text](https://artificialintelligenceact.eu/article/113/)

- **Emotion inference**: Article 5 bans AI that infers emotions in the workplace, except for medical or safety reasons — [Article 5](https://artificialintelligenceact.eu/article/5/)
- Commission guidelines state that inferring emotions from **keystroke (way of typing)**, facial expressions or posture is within the ban. Inferring emotion from written text alone is not, because it is not biometric data — [Commission guidelines, C(2025) 5052, paragraph 251](https://ec.europa.eu/newsroom/dae/redirection/document/112367)
- **High-risk employment use**: AI intended "to allocate tasks based on individual behaviour or personal traits" or "to monitor and evaluate the performance and behaviour" of workers — [Annex III, point 4(b)](https://artificialintelligenceact.eu/annex/3/)
- Employers must inform workers' representatives and affected workers before using a high-risk system at work — [Article 26](https://artificialintelligenceact.eu/article/26/)
- **Draft** Commission guidelines (19 May 2026) read "monitor" and "evaluate" as alternatives, so either is enough. An example *outside* the category tracks parcels for route deviations and informs only the employee in charge, provided it is not also used for performance assessment. Tools that flag issues only to the worker should also fall outside — [draft Annex III guidelines, paragraphs 274 to 278](https://ec.europa.eu/newsroom/dae/redirection/document/128561)

### Inferences
- The draft guidelines suggest a design line: measure the case or the document, not the person. Using the same log for appraisal could move the system into the high-risk category. State the purpose, enforce it technically, and do not offer per-person views.
- After the French ruling, how long data is kept, and in what detail, matters as much as what is captured. Set short, purpose-specific deletion periods.
- A practical minimum before any desktop capture: written purpose, impact assessment, worker consultation, notice, application allow-list, pause button, redaction, short retention, and a ban on use for discipline.
- Do not rely on "the employee agreed" as the European legal basis, even where recording is voluntary. Voluntary recording is still a good safeguard.

### Gaps
- EUR-Lex returned no text, so the 2026 amending regulation was read through an unofficial consolidated copy and law firm summaries. Check the [official text](https://eur-lex.europa.eu/eli/reg/2026/1744/oj/eng) before relying on dates.
- No final version of the high-risk guidelines was found. Whether the draft wording will change is unknown.
- Sources disagree on when the Maine law took effect (January or July 2026), and the statute page gives no date.
- California bills were not read in the official text. Not covered: other EU states, federal US law, state privacy acts, the EU Platform Work Directive, Canada and Asia-Pacific.

## 9. What privacy techniques exist?

### Takeaway
Replacing names with codes is not enough, because the sequence of events can itself identify a person. Combine less capture, redaction at the source, coarser times, aggregation and access limits. Differential privacy is promising but has practical limits.

### Cited Findings
**Risk**
- A study of public event logs concluded that potentially all cases in a log may be re-identified. In one log, one attribute made 40.9% of cases unique in the sample, and all attributes together 84.5%. In a hospital log (Sepsis), four known events with exact times were enough to identify every trace; with times cut to days this fell to 31% [PR] — [Nuñez von Voigt et al.](https://arxiv.org/pdf/2003.10707)

**Pseudonymization**
- Pseudonymized data that could be linked to a person with additional information is still personal data, even if the two are held by different parties. Erasing the key does not by itself make the data anonymous (version for public consultation, January 2025) [Law, guidance] — [EDPB Guidelines 01/2025](https://www.edpb.europa.eu/system/files/2025-01/edpb_guidelines_202501_pseudonymisation_en.pdf)
- Pseudonyms in event logs can still be reversed by someone who knows the domain and the data's distribution — [Nuñez von Voigt et al.](https://arxiv.org/pdf/2003.10707)

**Grouping (k-anonymity)**
- k-anonymity and log sanitization can fail against an attacker with enough background knowledge [PR, ICPM 2024] — [Schulze et al.](https://arxiv.org/pdf/2407.04595)

**Differential privacy**
- *Private log*: samples cases and adds noise to timestamps to cap how much an attacker's chance of singling someone out can rise. It did better than earlier methods on 14 real logs. Limits: it handles only case, activity and time (no resource column), and may break calendar rules [PR, author copy] — [Elkoumy et al.](https://arxiv.org/pdf/2201.03010)
- *Private model*: the Differentially Private Inductive Miner learns the process tree directly under differential privacy, so the log itself is not released — [Schulze et al.](https://arxiv.org/pdf/2407.04595)

**Encrypted comparison**
- Conformance checking can run with model and log hidden from each other's owner, at high memory and processing cost [Pre, 2026] — [Rodríguez-Flores et al.](https://arxiv.org/pdf/2605.00283)

**Redaction in task mining products** [V]
- Microsoft documents manual clean-up after recording: delete screenshots and edit text entries (page dated July 2023) — [Microsoft Learn](https://learn.microsoft.com/en-us/power-automate/process-advisor-protect)
- UiPath offers automatic masking of detected personal data, but states that "PII masking is done on server side and not by the desktop client". Recordings are cached locally, then uploaded — [UiPath](https://docs.uipath.com/task-mining/automation-cloud/latest/user-guide/information-about-the-collected-data)
- UiPath settings include allow and deny lists for applications and websites (search result only) — [UiPath settings](https://docs.uipath.com/task-mining/automation-suite/2024.10/user-guide/settings)

### Inferences
Suggested order of controls, strongest first (design proposal):
1. Do not capture: allow-list applications, omit typed values, prefer element names to screenshots.
2. Redact on the device before upload. The vendor pages above describe redaction only after recording or upload.
3. Replace worker identity with a role. If a link is needed, use a rotating code with the key held elsewhere.
4. Reduce time detail to what the question needs.
5. Publish only aggregates above a minimum group size, and suppress rare variants.
6. Delete raw recordings once the process record is approved, and keep only the derived steps and evidence counts.

- A knowledge graph raises the risk, because linking sources is what re-identifies people. Keep the raw log outside the graph and store a reference and summary figures inside it.
- Rare variants matter most for process insight and are also the most identifying. This conflict needs a named decision-maker.

### Gaps
- No differential privacy method was found for full OCEL 2.0 logs or for screen recordings.
- No independent test of the accuracy of vendor masking was found.
- No source gave an accepted minimum group size for process mining results.
