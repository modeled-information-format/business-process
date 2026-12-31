# Build evidence first, then automate processes

**Build a small evidence-first system on top of the MIF tools you already have, and prove it on one process before you widen it.** The system should store what each source says about a process, show where sources disagree, let named roles settle the process, and only then generate automation from the approved record. Use one new MIF ontology that extends `enterprise-architecture` with thirteen record types, and map those types to outside standards instead of importing a large process ontology. MIF can already write, check, search and release records, but its current ontologies have no types for steps, order, decisions or runs, and no general tool checks whether links obey the ontology. A draft ontology and a first version of a stricter checker now exist for your review. The main build work left is the capture and generation steps at each end. The evidence supports parts of this design, but **no field trial of the whole chain was found, so the end-to-end method is a reasoned proposal**. The first trial should test it with documents, watching people work, interviews and one system log. Leave desktop recording until its legal conditions are met.

*The [plan](../docs/plans/close-mif-gaps/plan.md) holds what was decided after this report, including the four decisions in its conclusion that are settled. The correction of the inheritance pages that it asks for was already made: the research read an older copy.*

*Date: 29 December 2026. Legal content here is information, not advice. "My proposal" or "inference" marks the researcher's or writer's own reasoning, not a sourced finding. Labels such as "preprint", "vendor" and "abstract only" show weaker evidence.*

## Every capture method misses something, so combine four and keep them apart

**No single way of capturing a process finds all of it.** In the one head-to-head study found, the best method found 62% of 66 steps. That study covered one chemotherapy process and four nurses, so it is a warning and not a forecast. Watching people while they talked through the work was best for normal steps. Short, unfinished scenarios were best for exceptions. Reviewing the full written process confirmed most of the steps shown, but **found only 6% of all steps** ([Christov and others, 2016](https://web.cs.umass.edu/publication/docs/2016/UM-CS-2016-013.pdf)). An expert's approval of a finished model does not show that the model is complete.

Experts also leave out decisions. In one study of three experts, unaided teaching omitted 73% of decision steps ([Sullivan and others, 2014, abstract only](https://pubmed.ncbi.nlm.nih.gov/24667500/)). Such studies are small and medical. No measured rates were found for office work.

The four sources you chose each answer a different question:

| Source | Best use | Main weakness | Rule for the design |
|---|---|---|---|
| Interviews and workshops | Decisions, exceptions, workarounds and reasons | People may describe an ideal version, or [hold back what might bring sanctions](https://humanisticsystems.com/2016/12/05/the-varieties-of-human-work/) (practitioner text) | Ask about the last real case, then the last bad case. Speak to at least two people per role |
| Existing documents | What the rules say should happen | They may be out of date, and language models misread them | Treat every statement as prescribed, not as practice. Require an exact quote |
| System event logs | What systems recorded, how often and when | Bad links, wrong times and missing events. Work outside systems is invisible | Calculate with ordinary code. Store data-quality warnings with each result |
| Desktop observation | Manual work between systems | High privacy risk. Automatic splitting into tasks can fail | Short, targeted sample. The worker marks the start and end |

**Language models can draft from text, but cannot be left alone with it.** On a set of short, tidy process texts, GPT-4o with three examples found elements with recall of 0.77 and precision of 0.68. Roughly a quarter of true elements were missed, and about a third of the extracted ones were wrong ([Neuberger and others, 2024, preprint](https://arxiv.org/html/2407.18540v1)). No scores on that set were found for models released in 2025 or 2026.

A more serious problem is that models can replace an unusual process with the usual one. Ten models were given texts with a changed order. They drifted back to the standard process in 27 clear cases, and still did so in 13 when told strictly to follow the source ([Kourani and others, 2025](https://arxiv.org/pdf/2509.15336)). An organization's unusual steps are often the ones worth recording, so test any extractor with deliberately altered documents.

**Logs need the same care.** No process discovery algorithm won on every quality measure across 24 real logs ([Augusto and others, preprint copy](https://arxiv.org/pdf/1705.02288)). A discovered model is therefore a claim that depends on its log, time window, filter and settings. Store all four. Use OCEL 2.0, an open log format that lets one event refer to several objects, such as an order and an invoice ([OCEL 2.0 specification](https://arxiv.org/pdf/2403.01975)). It has no field for evidence, consent, or a link to a documented step. Your records must add those.

**Desktop observation is the least proven source.** Researchers recorded two logs from university staff. In one, five routines were found and confirmed. In the other, no correct routine was found, because the worker switched between worksheets ([Leno and others](https://arxiv.org/pdf/2106.13446)). No independent large field study of accuracy or return was found.

AI interviewers are useful for first-pass interviews and follow-up questions. No controlled comparison was found between them and a skilled process analyst working with real process experts. Keep decision-heavy work, disputes and final confirmation with people.

## The recommended design runs in nine stages with a person at each gate

This sequence is my proposal. It combines the notes' capture method, the PM2 process mining method ([PM2 paper](https://vdaalst.com/publications/p824.pdf)) and research on running procedures with AI.

| Stage | Takes in | Gives out | A person decides |
|---|---|---|---|
| 1. Frame | A business question and a process owner | Scope: trigger, end result, boundary, purpose, legal checks | Owner: is this process in scope, and may we capture it this way? |
| 2. Capture | Interviews, documents, logs, desktop samples | Raw files in a restricted store, with capture details | Participant: what may be recorded? Privacy lead: may it start? |
| 3. Extract | Raw files | Evidence items with a quote or query and its place, and draft process elements | Analyst: does the quote support the element? |
| 4. Compare | Evidence and drafts from all sources | Source disagreements: conflicts, variants, workarounds, gaps | Analyst: what kind of difference is it? The cause starts as "unknown" |
| 5. Settle and confirm | Drafts and disagreements | An approved process definition, with open items still visible | The people who do the work: is it right? Owner: is it approved? |
| 6. Publish | Approved records | A checked release, search index and knowledge graph | Ontology steward: do model changes pass? |
| 7. Select | Approved activities, decisions, measures | Dated automation assessments | Owner and risk lead: automate, assist, simplify first, or leave with a person? |
| 8. Generate and test | Approved elements, rules, assessments | An automation specification, plus the workflow, instructions and tests made from it | Someone who knows the work: does the generated version match? |
| 9. Run and compare | Live runs and logs | Run summaries, incidents, new disagreements | Approver: allow high-impact actions. Owner: accept a changed process |

**Stage 9 feeds stage 4.** A difference seen in operation becomes a disagreement record, not an automatic change to the process. Research on AI agents in business processes makes a similar split between adapting one case and changing the model for all later cases ([Agentic BPM manifesto, 2026](https://arxiv.org/html/2603.18916v3)). That paper is a research agenda and does not prove that the approach works.

### Confirm in parts, and hunt for gaps separately

In stage 5, read the model back in short plain sentences, one section at a time. Ask "What is wrong?" and not "Is this right?" Then give a half-finished scenario and ask the person to complete it. Finally, trace two or three recent cases, including one that went badly. No controlled study of read-back for process models was found, so the trial should measure how many planted errors people catch.

### Let code control the order, and use models for bounded language work

Several studies report gains when a rule engine or code controls the order and the model handles only language or judgment. One system, AutoSOP, reports 81.3% accuracy on one benchmark, against 61.0% for its best competitor ([AutoSOP, 2026, read as an abstract only](https://neurips.cc/virtual/2026/160091)). In another study, giving a model one step at a time raised process adherence from 76–95% to 95–99%, but larger models lost some raw accuracy ([One Step at a Time, 2026, preprint with an Amazon co-author](https://arxiv.org/abs/2610.07817)). Do not compare the two sets of figures. In most of the comparisons in the notes, the people proposing the method also ran the test.

| Use | When (my synthesis) |
|---|---|
| Fixed code | Inputs are structured and the rule is exact. Always use it for order, permissions, limits and final commits |
| Decision table | The rule has several conditions, changes often, and an owner must read it |
| Single model call | Input is language or images, output has a fixed shape, and a check can catch errors |
| Agent | The path cannot be listed in advance, tools are limited, actions can be undone, and results can be checked |
| Person | Harm is serious or cannot be undone, the law requires it, facts are contested, or no reliable check exists |

**Human approval is a weak control if it is only a click.** In experiments, people who judged before seeing wrong AI advice were more accurate (66.2% against 36.8% in the first experiment). Seeing the wrong advice afterwards pulled their final accuracy down ([Agudo and others, 2024](https://pmc.ncbi.nlm.nih.gov/articles/PMC10772030/)). Show approvers the evidence and the rule, and plant known errors now and then to test the check.

## Thirteen new record types fill the gap inside `business-process`

`enterprise-architecture` already defines `business-process`, but only as a stub: a name, a trigger, a result and an owner. The corpus has **no type for a step, an order of steps, a decision in the flow, a run or an automation** ([MIF fit notes](../research_notes/Business%20process%20capture%20and%20modeling/mif_fit_and_tools.md)).

The draft ontology `business-process` adds them. This report describes version 0.1.0. The file now holds 0.5.0, and the points below say what changed. **It is a draft for your review**, saved as [ontologies/business-process.ontology.yaml](../ontologies/business-process.ontology.yaml).

Thirteen types is close to the limit the evidence supports. A review of 65 process meta-models found only 11 elements shared by at least a quarter of them ([Adamo and others, 2025](https://www.cambridge.org/core/product/CEF1E656083E50D7FC36C68DFB60D44B/core-reader)). Remove any type that the trial does not use.

### The new types

The mappings are "close matches": similar ideas, not identical ones. They belong in a separate SKOS file, [ontologies/business-process.mappings.ttl](../ontologies/business-process.mappings.ttl), because MIF has no mapping field. That file now holds matches to P-Plan, PROV-O, PKO and W3C ORG. It names BPMN, DMN and OCEL 2.0 only in notes, because no term addresses were checked for them. Terms marked * come from other sources, and are shown only to explain the design.

| Layer | Record type | What it holds | Closest outside term |
|---|---|---|---|
| Definition | `process-definition` (subtype of `business-process`) | One versioned account of repeatable work: purpose, outcomes, trigger, end states, review dates. `model_state` says whether it is as described, documented, observed, prescribed or to be | P-Plan `Plan`, PKO `Procedure`, ISO/IEC/IEEE 24774* |
| Definition | `process-activity` | One unit of work: inputs, outputs with a done test, exact tool, side effect, whether it can be undone | P-Plan `Step`, BPMN task or subprocess |
| Definition | `decision-point` | The question, gateway kind, split or join, and `outcomes[]` with condition, target and, since version 0.2.0, a `test` that a program can decide | BPMN gateway, DMN decision |
| Definition | `process-event` | Something that starts, interrupts, resumes or ends the process | BPMN events |
| Definition | `process-rule` (subtype of `constraint`) | EARS rule sentences, strictness and authority, plus how the rule is checked and its order template | SBVR rules*, DECLARE templates* |
| Definition | `process-exception` | An exception, workaround or rework path: how it is noticed, handled and explained | BPMN boundary event, PKO fallback step |
| Planned | `work-commitment` | Work that is planned or scheduled, and not yet seen to happen | Valueflows `Commitment`* |
| Observed | `process-run` | One observed case, or a summary of many, with a pointer to the event log, how often each activity ran, and how often each outcome was taken | PROV-O `Activity`, PKO `ProcedureExecution`, OCEL 2.0 log |
| Evidence | `evidence-item` | Interview, document, log or observation: exact quote or place, capture method, legal basis, and agreement to take part as a separate field | PROV-O `Entity`, DCAT `Resource`*, W3C Web Annotation* |
| Evidence | `source-disagreement` | The competing claims, their evidence, the status and the role that decided | No standard vocabulary for causes was found |
| Measure | `process-measure` | Definition, unit, baseline, period and sample | None identified in the notes |
| Automation | `automation-assessment` | A dated judgment on one activity or decision, with ratings, assessor and model version | LARA scoring* (preprint) |
| Automation | `automation-specification` | The approved control sheet: execution type, permissions, approval, stop, fallback and tests | No standard was found that links a process to its automation and tests |

**Definition, planned work and observed run must stay separate.** PROV-O records what happened and leaves the content of plans to others ([PROV-O](https://www.w3.org/TR/prov-o/)). P-Plan adds planned steps and links from a run to a step ([P-Plan](https://vocab.linkeddata.es/p-plan/index.html)). A scheduled action is a third thing: "a commitment", not an action ([Guizzardi and others, 2008](https://nemo.inf.ufes.br/wp-content/papercite-data/pdf/grounding_software_domain_ontologies_in_the_unified_foundational_ontology__ufo___the_case_of_the_ode_software_process_ontology_2008.pdf)). Observed work that matches no definition is useful evidence of undocumented work.

**The Procedural Knowledge Ontology (PKO) is the closest outside model.** Version 2.0.0 builds on P-Plan and PROV-O and covers steps, runs, issues and sources. It lacks organization structure, named gateway types, goals, metrics and log import ([PKO file](https://w3id.org/pko)). Map to it closely, but do not make it your core.

### What is reused, and how the records link

Eleven types are reused unchanged: `business-capability`, `role`, `organization-unit`, `component`, `information-concept`, `data-object`, `control`, `policy`, `goal`, `constraint` and `standard`. Version 0.2.0 adds `technology`, for purchased systems. Assign activities to a role, a unit or a system, never to a named person.

| Purpose | Main links |
|---|---|
| Structure and order | `has-element`, `followed-by`, `decomposed-as`, `variant-of` |
| Responsibility and rules | `process-owned-by`, `activity-performed-by`, `decided-by`, `governs-work` |
| Evidence | `evidenced-by`, `disputes` |
| Plan, run and measure | `commitment-under`, `commitment-assigned-to`, `run-of`, `fulfils-commitment`, `measured-by` |
| Automation | `assesses`, `automates`, `based-on-assessment` |

New names are deliberate. In MIF, a type that repeats an inherited name replaces the inherited one completely, and the Rust tools treat relationships the same way. That is why the draft adds `activity-performed-by` instead of changing `performed-by`.

### Why each decision point needs its own record

A MIF link can carry a condition in its `metadata`. In testing, however, the retrieval tool's `list_relationships` returned the link's strength and not its metadata. An agent would see that two paths exist, but not when to take each one. The table export drops this data too. Put the conditions in the record, and keep plain `followed-by` links beside them so that graph tools can follow the path. A checker must confirm that both agree.

```yaml
# Part of a decision-point record, to show the shape. Not validated.
entity:
  name: Do the invoice and the purchase order agree?
  entity_type: decision-point
  entity_id: AP-D01
  gateway_kind: exclusive
  direction: split
  status: draft
  outcomes:
    - {label: "Agree", condition: "amounts are equal", target_id: AP-040}
    - {label: "Differ", condition: "amounts are not equal", target_id: AP-050}
```

### Why evidence and disagreement are records, not notes

Prescribed, described and observed work are different claims. **"Newest wins" is unsafe**, because a new interview does not outrank an approved procedure. Some conflicts are only a missing condition. In the nursing study, one apparent conflict was a step that applied only to one group of drugs ([Christov and others, 2016](https://web.cs.umass.edu/publication/docs/2016/UM-CS-2016-013.pdf)). MIF's `confidence` value covers a whole document, so contested statements need records of their own.

### What the review of the draft changed, and what is still open

The first draft was compared with the notes. Nine points were then changed:

| Point found | Change made |
|---|---|
| `as-described` mixed what people say with what documents say | Added `as-documented`. `as-described` now means people only |
| A decision outcome held an observed share with no period or sample | Moved the share to `process-run`, as `outcome_shares`. Version 0.2.0 stores counts there instead, in `decision_counts` |
| Several quotes from one document could look like several sources | `source_ref` is now required, and a source version and digest can be recorded |
| A run could link only to a whole process | A run can now link to one activity too |
| Planned work could not say who should do it | Added `commitment-assigned-to` |
| An automation did not say which process version it came from | Both the process and its version are now required. The checker reports an outdated one |
| The owner could be recorded in two places | `process-owned-by` is the only place for a process or an automation |
| An error could be an event or an exception | The definitions now say: the event is what happens, the exception is the path taken |
| New names were not all checked for clashes | All 38 new names were compared with the corpus. None is taken |

Three points were open for your review. Version 0.2.0 settles the first and the last:

- **No named evidence level.** The checker finds an element with no evidence, but it does not say how strong the evidence is. Version 0.2.0 settles it: each element past draft states an `evidence_level`, and `business-process evidence` counts the separate sources.
- **`case_ref` may identify a person.** The draft warns about this, but nothing enforces it.
- **`component` requires a `responsibility`.** This suits designed software better than a purchased application. Version 0.2.0 settles it: a purchased application is a `technology`, which needs only a name.

Subtypes need extra care. MIF does not copy a parent's attributes to a subtype, so the draft repeats them. Links that name `business-process` need a checker that accepts `process-definition` in its place. The new checker does.

### What was tested

An invented example of paying a supplier invoice uses all thirteen types in 24 records ([examples/supplier-invoice](../examples/supplier-invoice)). It shows that the records fit together. It does not show that the design works on a real process.

| Check | Result on 29 December 2026 |
|---|---|
| Ontology schema and namespace checks from the `ontologies` repository | Pass |
| `mif-cli validate --level 3` and `okf_validate.py` on the example and on the 15 findings | All 39 records pass |
| New checker on the same records | No problems |
| Tests of the new checker | All 24 pass. Most plant one error and confirm that the checker names it |
| `mif-retrieval` 0.21.0 | Indexed all 24 records. It found the path from the automation to the written procedure behind it, and ranked the right exception first for one test question |
| `mif-release` 0.4.0 | **Cannot release `followed-by` or `has-element` as designed.** Each link rule takes one type at each end, and these links join several. The check passed after both links were left out |

The current `mif-release` source says it accepts several rules for one link type. That change is not released, and it was not built or tested here. Until it is released, use the JSON-LD records for the graph.

## The MIF tools cover the middle, not the two ends

The tests in this section were done during the research, before this ontology was drafted. The section above gives the later results. They used the installed programs, not the current source. `mif-cli`, `mif-mcp` and `mif-retrieval` reported version 0.21.0. `mif-release` reported 0.4.0, which is behind its own `main` branch. Results and file references are in the [MIF fit notes](../research_notes/Business%20process%20capture%20and%20modeling/mif_fit_and_tools.md).

| Stage | MIF tool to use | What was shown | What it does not do |
|---|---|---|---|
| 1 to 2. Frame, capture | `mif-docs` skills, `documents[]` and `provenance` fields | An example activity record with source, dates and provenance passed validation at Level 3 | No interview, log or screen capture. No skill for a business process, SOP or BPMN |
| 3 to 4. Extract, compare | `mif-cli validate`, `okf_validate.py` | They check format. `okf_validate.py` also checks the round trip and that body and front matter links match | Both passed records with wrong attribute values, unknown types and forbidden links |
| 5. Settle | Obsidian plugin (read, not run) | Its documents describe advisory checks for types, required fields and traits | It has no process diagram. Its warnings do not block a change |
| 6. Release | `mif-release check` and `build` | It caught wrong values, missing attributes, broken targets and wrong ontology versions. It built graph, table and ArchiMate outputs | It **skipped an unknown type as "not a record"**. It checks links against its own profile, not the ontology. It missed wrong trait fields |
| 6. Search | `mif-retrieval index`, `connect`, `list_relationships` | It found links between records | `impact` returned nothing for a real `precedes` link, so do not use it for dependencies. Unknown types were indexed without a warning |
| 7 to 9. Automate, run | `mif-release` graph and policy outputs | The graph output was built. The policy loader was not run | No import or export of BPMN, DMN, XES or OCEL was found. No tool for running or monitoring processes was identified |

Three effects follow for the design. First, a misspelled type could vanish from a release without failing the check. **A stricter checker was therefore the first tool to build**, and a first version is in [scripts/check_process_records.py](../scripts/check_process_records.py). Second, attributes that are not in the shared MIF vocabulary are left out of RDF, the W3C graph format. Build the knowledge graph from the JSON-LD records with a project context file. Third, the ArchiMate output follows version 3.1, but ArchiMate 4 came out in April 2026 and has a single `Process` concept ([Open Group](https://www.opengroup.org/The-Open-Group-Announces-ArchiMate%C2%AE-4-Specification); [Bizzdesign, vendor](https://bizzdesign.com/blog/archimate-4-changes)). Treat that export as a legacy format.

### What has to be built

| Build | Purpose | Starting point |
|---|---|---|
| Ontology and mapping file | The thirteen types, links, a worked example and outside matches | Drafted, for your review |
| Strict checker | Unknown types, link endpoints, subtypes, trait fields, and outcomes that match links | First version written and tested, `scripts/check_process_records.py` |
| Flow checker | Every step is reachable, every path ends, every split closes, every process has an owner | In the same script, except that it does not check that every split closes. The `business-process check` command checks all of this, and each record against its ontology |
| Evidence extractor | Staged extraction, exact-quote check, repeat runs, coverage report | New |
| Log adapter | OCEL 2.0 in. Run summaries, measures and disagreements out, using ordinary code | A permissive library such as Rust4PM |
| Process writing skill and read-back text | A readable document and a confirmation script | Existing `mif-docs` skills |
| Generators | BPMN, decision table, agent instructions and tests, each stamped with the source version | New, after the first trial |

### Keep the files as the source and the graph as a copy

Rebuild the graph from the MIF files whenever they change. Keep raw logs and recordings outside it, with a hash and a pointer inside.

The graph earns its cost on complex questions, not simple lookup. In one reviewed study, ordinary vector search with reranking did best on simple questions, while a graph method did best on complex ones ([GraphRAG-Bench, ICLR 2026](https://arxiv.org/pdf/2506.05690)). For procedures, general graph methods did **worse than keyword search** at finding the right document in one test ([SOPRAG, preprint, benchmark built by its authors](https://arxiv.org/pdf/2602.01858)). No benchmark was found for "what is affected?" questions about business processes. Offer both kinds of search, and give each process a short summary card as its entry point.

Agents that query process graphs also make predictable errors. In one test on a single synthetic repository, an agent scored well overall but missed nested subprocesses and steps in another participant's pool ([Dolha, 2026, workshop paper](https://ceur-ws.org/Vol-4313/kgmdse-paper4.pdf)). Supply ready-made queries for both cases.

## Start with one process and stop if the evidence is weak

### Build order

| Step | Work | Move on when |
|---|---|---|
| 0. Decide | Choose the process, owner, trial questions, legal position and pass marks | The owner signs the scope |
| 1. Model | Review the ontology, build the strict checker and write one example by hand | Planted errors are all caught, and the trial questions can be answered |
| 2. First trial | Capture one process by hand and with an extractor | The measures below meet the pass marks |
| 3. Graph | Release and index the approved records | Graph search beats keyword search on "what is affected?" questions |
| 4. Automate one step | Choose a low-risk step that can be undone, and run it beside the manual work | Test cases pass on repeated runs, and results beat the measured baseline |
| 5. Widen | Add desktop samples, more processes, then more generators | Each addition meets a named need |

**First trial.** Choose one stable, well-understood process with a log and a willing owner. Use documents, in-person observation, interviews with at least two people per role, and one log extract. Have two analysts work apart, so you can see what each misses. Leave out desktop recording at first. It carries heavy legal duties and thin evidence, and watching in person can cover part of the same gap. Write 10 to 30 questions that the records must answer. For the search test, use 30 to 50 real questions with known answers.

Useful trial questions, partly from the notes' own proposals, include: Which source supports this step? Where do the interview, document and log disagree? Which observed activities have no documented step? What changes if this rule or system changes?

### Measures that would show whether it works

The notes found no tested pass marks. Set your own before the trial, and do not move them afterwards.

| Question | Measure |
|---|---|
| Is the capture complete? | Share of all known steps, decisions and exceptions found by each source and each analyst |
| Is extraction reliable? | Precision and recall against a hand-made answer, share of quotes that match exactly, results on altered documents |
| Do people catch errors? | Share of planted errors found during read-back |
| Is comparison useful? | Disagreements per process that led to a decision, and the share with cause still "unknown" |
| Does the graph help? | Correct and complete answers for keyword, vector, graph and combined search, with cost |
| Does automation help? | Time, cost and error rate against a baseline measured **before** automation |
| Is automation safe? | Required checks followed, refusals when refusal was right, and passes on every repeat run |
| Does it stay current? | Days since last confirmation, and changes that triggered a review |

Measure the baseline, because people can misjudge AI gains. In a 2025 trial with 16 experienced developers, AI made them 19% slower while they believed it had made them 20% faster ([METR, 2025, preprint](https://arxiv.org/abs/2507.09089)). METR's 2026 update suggests a speed-up, but METR calls that data unreliable ([METR, 2026, figures seen in a search summary](https://metr.org/blog/2026-02-24-uplift-update/)). Neither study is about business processes.

Check the path as well as the answer. In one preprint with a vendor co-author, 31–49% of correct answers on a customer-checking task skipped the procedure when the whole procedure was given in the prompt ([One Step at a Time](https://arxiv.org/abs/2610.07817)).

### Main risks

| Risk | What the notes found | Response |
|---|---|---|
| Worker monitoring in Europe | EU guidance calls keystroke logging and screen capture disproportionate in the remote-work setting. Consent at work is "highly unlikely" to be valid unless staff can refuse without harm ([Opinion 2/2017, non-binding](https://ec.europa.eu/newsroom/just/document.cfm?doc_id=45631)) | Do an impact assessment first. Do not rely on employee consent as the legal basis. Still let people pause or refuse |
| Works councils | German works councils have a right of co-determination over devices designed to monitor behavior or performance ([Works Constitution Act, section 87](https://www.gesetze-im-internet.de/englisch_betrvg/englisch_betrvg.html)) | Consult before choosing the tool |
| EU AI Act | AI intended to monitor and evaluate workers is listed as high-risk ([Annex III](https://artificialintelligenceact.eu/annex/3/)). Those duties now start on **2 December 2027**. The ban on inferring emotions at work already applies, with narrow exceptions ([Article 113, unofficial text](https://artificialintelligenceact.eu/article/113/)) | Measure the case, not the person. Offer no per-person views. Check the official text first |
| US rules | New York, Delaware, Connecticut and Maine have monitoring notice laws ([notes, section 8](../research_notes/Business%20process%20capture%20and%20modeling/capture_from_logs_and_desktops.md)). About 11 states mainly require everyone's consent to record a conversation ([Reporters Committee guide](https://www.rcfp.org/introduction-to-reporters-recording-guide/)) | Give notice, and ask everyone before recording |
| Identification from logs | One study of public logs concluded that potentially all cases may be re-identified. Pseudonyms can still be reversed ([Nuñez von Voigt and others](https://arxiv.org/pdf/2003.10707)) | Capture less. Use roles, coarser times and grouped results. Keep raw logs outside the graph |
| Deleting evidence | Git history and published releases are hard to undo, but a person may withdraw a statement (my inference) | Keep quotes in a restricted store. Release only role-level statements. Lower a record's status if its quote is removed |
| Copyleft code | PM4Py is AGPL-3.0, and its maker also sells a closed-source licence ([repository](https://github.com/process-intelligence-solutions/pm4py)) | Exchange OCEL files, prefer permissive tools such as [Rust4PM](https://github.com/aarkue/rust4pm), and take advice before hosting PM4Py |
| Restricted content | APQC's website terms forbid using its online resources to create, train or test AI systems ([APQC terms](https://www.apqc.org/terms-of-service)) | Store only an optional code reference |
| Decay | Interviews with 19 practitioners link failure to unclear purpose, over-building and lost sponsorship ([Li and others, 2023](https://arxiv.org/pdf/2304.01311)) | Name an owner. Remove any record type no question uses. Open a review when a linked system or rule changes |
| Overload | One file per activity and evidence item could become many files. Search with thousands was not measured | Test volume before step 5. Keep simple facts as attributes |

The French Amazon case shows why legal summaries need dates. The €32 million fine was cut to €15 million in December 2025. The court accepted a legal basis for two of the disputed indicators, but upheld the finding that keeping every indicator for 31 days broke data-minimization rules ([Conseil d'État, no. 492830](https://www.conseil-etat.fr/fr/arianeweb/CE/decision/2025-12-23/492830)). How long you keep data matters as well as what you collect.

## What was rejected, what conflicts, and what remains unproven

### Rejected options

| Option | Why it was rejected | What to keep |
|---|---|---|
| Import OPMW | Its licence bars commercial use ([OPMW 3.1](https://www.opmw.org/model/OPMW/opmw3.1.owl)), and it targets scientific workflows | The split between template and execution |
| Import BBO, a BPMN ontology | GPL-3.0, last changed in 2019 ([repository](https://github.com/AminaANNANE/BBO_BPMNbasedOntology)). No run class was found, its address does not resolve, and its check rules use wrong terms | Its competency questions as examples |
| Copy APQC content | Restrictive website terms. The licence inside version 8.0 was not read | Framework name, version and five-digit code |
| Use BPMN as the master record | It leaves out organization models, strategy and business rules ([BPMN 2.0.2](https://www.omg.org/spec/BPMN/2.0.2/PDF)) | Import and generate the commonly used subset |
| Use a foundational ontology directly | In one test, eight experts agreed with a panel only 51% of the time on average ([Stevens and others, 2018](https://arxiv.org/pdf/1810.05093)) | Its distinctions, built into simple types |
| Use PKO as the core | It lacks organization, goals, metrics and log import, and its licence sources conflict | A close mapping |
| Put raw logs in MIF or the graph | Volume and privacy | Hash, pointer and summary |
| Wait for RDF 1.2 and SHACL 1.2 | Both were still drafts in December 2026 ([RDF 1.2](https://www.w3.org/TR/rdf12-concepts/), [SHACL 1.2](https://www.w3.org/TR/shacl12-core/)) | Separate evidence records, which work without them |
| Continuous desktop recording | Very hard to justify in Europe, with thin evidence of value | Short, targeted samples |
| Quote headline AI failure rates | Most are forecasts, surveys or remarks without a method | Measure your own baseline |

### Where the notes or their sources disagree

**AutoSOP's status.** One note labels it peer-reviewed. Another calls it a workshop poster read only as an abstract. This report uses the weaker label.

**SOP-Bench's range.** One note reports one model's results from 27% to 100% by procedure. Another reports best success rates of 57% to 100% by domain. They cite different copies and appear to report different things, so this report uses neither as a planning figure.

**DMN's version.** One note lists only the 1.7 beta. The other shows that 1.6 became formal in September 2026 ([OMG](https://www.omg.org/spec/DMN/1.6)). Map to 1.6 and name the version.

**How to model a branch.** The ontology note proposes a "transition" record between steps. The MIF note proposes a decision record with outcomes. The draft follows the second, because of the tested retrieval limit.

**PKO's licence.** The current file says CC BY 4.0, but the 2025 paper says ShareAlike. Ask the authors before copying any text.

**MIF inheritance.** Several pages in the `ontologies` repository say that entity types are not inherited. The accepted specification says they are, and this design relies on it. Correct those pages.

### Limits and conflict of interest

**Conflict of interest.** Claude Opus 5.6, an Anthropic model, produced both the research and this report. Anthropic is cited as a source in the research, including for workflow guidance and Agent Skills. That same model holds the top Remote Labor Index score cited in the notes: 52.92%, read in December 2026 on the [benchmark makers' leaderboard](https://labs.scale.com/leaderboard/rli). No paper or dated post explaining that figure was found. This report does not use it as evidence that agents follow procedures, because the benchmark tests freelance projects and not internal processes.

**Evidence limits.** Much of the capture evidence comes from healthcare, students or short, tidy texts. Many AI results are preprints or come from vendors. Figures from different studies use different tasks and measures, so they must not be ranked against each other. ISO and IEEE pages refused access, so the status of those standards comes partly from search extracts. The full ISO/IEC/IEEE 24774 text was not read.

**Legal limits.** The amended EU AI Act was read on an unofficial site and in law firm summaries. UK regulator guidance came from secondary sources. Canada, Asia-Pacific and most national EU rules were not covered.

**Untried parts.** The nine stages and thirteen record types have not been tried together on a real process. The draft ontology was tested only on an invented example.

## Conclusion

The most valuable product here may not be the automation. It may be the list of places where the rule, the story and the log do not match. That list can help an organization even if no step is ever handed to an AI, and it lets you stop after the first trial with something useful. It also gives MIF a clear role: other tools draw processes or run them, while MIF can hold the evidence for why anyone should believe them.

Four decisions are yours before work starts: which process and owner to use for the trial; whether the ontology begins as a private bundle or goes to the shared corpus; whether the strict checker belongs in this project or in the MIF tools, where every ontology would benefit; and which results would make you stop. I recommend a private bundle first, a checker designed for later sharing, and written stop conditions.
