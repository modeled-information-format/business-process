# Notations, standards and documentation practices for business processes

Checked 29 December 2026. Each finding carries a source label:

- **[Primary]**: the standard, specification, licence or publisher's own page, opened and read.
- **[Peer-reviewed]**: a journal or conference paper. "(abstract)" means only the abstract was read.
- **[Preprint]**: an arXiv or working paper whose peer review was not checked.
- **[Vendor]**: a claim by a company with a commercial interest.
- **[Practitioner]**: guidance from a professional body, public agency or method community.
- **[Search only]**: seen only in a search summary, because the page refused access or was not opened. Treat as a lead, not as proof.

## What must a text-based process record hold, and what should it map to?

### Takeaway
No single standard covers a whole process record. BPMN covers flow, and explicitly leaves out organization models, functional breakdowns, data models, strategy and business rules. A general record therefore needs a small core of its own (identity, purpose, outcomes, roles, steps, control), and should point to BPMN, DMN and similar standards for detail.

### Cited Findings
- BPMN states that five things are out of scope: organizational models and resources, functional breakdowns, data and information models, strategy, and business rules models. It also excludes simulation, monitoring and deployment, and says it "is not a data flow language". [Primary] — [BPMN 2.0.2, clause 7.2](https://www.omg.org/spec/BPMN/2.0.2/PDF)
- ISO/IEC/IEEE 24774:2021 is a standard for describing a process in words. Its contents list requires a name, purpose and outcomes. Activities, tasks, notes, inputs, outputs, and controls and constraints are optional. Its introduction says the requirements "can be applied to any process model developed for any purpose", although its scope clause ties it to systems and software engineering. [Primary, free preview only] — [ISO/IEC/IEEE 24774:2021 preview](https://cdn.standards.iteh.ai/samples/78981/d5a681c2bd4c4245a681aed382088cd2/ISO-IEC-IEEE-24774-2021.pdf)
- The Workflow Patterns initiative separates four views of a process: control flow, data, resource, and exception handling. [Primary, academic project site] — [Workflow Patterns](http://www.workflowpatterns.com/patterns/)

### Inferences
These are design suggestions drawn from the findings in this file. No source states this list as a whole.

| Concept to hold | Why | Map to |
|---|---|---|
| Identifier, name (verb plus object), version, status, dates | Document control; clear labels | ISO 9001 clause 7.5; 7PMG guideline 6 |
| Purpose and outcomes | The required parts of a process description | ISO/IEC/IEEE 24774 |
| Scope: trigger, preconditions, end states (success and failure) | BPMN events carry these weakly; use cases carry them well | BPMN start and end events; use case template |
| Level and parent process; external classification code | Needed for a process architecture | APQC PCF element ID, stored as a reference only |
| Owner, approver, last and next review date | Not in BPMN's own model | ISO 9001, SOP practice |
| Roles, and who is accountable, responsible, consulted, informed | BPMN lanes show only the performer | BPMN lane and potential owner; RACI |
| Steps, with type (person, system, decision, subprocess) | Core flow | BPMN task types |
| Flow: sequence, exclusive choice, parallel, loop, wait for event | The part of BPMN people really use | BPMN Descriptive subset plus a few events |
| Constraints: "A before B", "if A then later B", "never both" | Work that has no fixed order | DECLARE templates or DCR relations; CMMN |
| Exceptions tied to the step they affect, with handling and recovery | A separate view of the process | Use case extensions; BPMN boundary events |
| Decisions, kept apart from flow | Avoids large gateway networks | DMN decision, inputs, table |
| Business rules and policies, each with a source and how strictly it is enforced | Rules outlive any one process | SBVR rule types |
| Inputs, outputs, suppliers, customers, controls | Gives the boundary in one view | SIPOC; IDEF0 |
| Terms | Shared language | SBVR vocabulary |
| Measures: cycle time, lead time, volume | Needed for improvement | Value stream mapping |
| As-is or to-be, and evidence for each statement | Discovery and redesign give different models | BPM lifecycle |

- Keep the text record as the source, and generate BPMN XML from it for the parts that BPMN covers. Diagram coordinates do not belong in the record.
- Support both a flow style and a constraint style. Allow a record to hold only an ordered list of steps, because many processes need nothing more.

### Gaps
- No source found tests a Markdown plus JSON-LD process record with real organizations.
- The full text of ISO/IEC/IEEE 24774 is paid. Its exact rules for wording a purpose or an outcome were not read.

## What are the concepts, status and limits of BPMN, CMMN, DMN, SBVR and ArchiMate/TOGAF, and is anything newer out?

### Takeaway
Two things changed in 2026: ArchiMate 4 (April) replaced version 3.2, and DMN 1.6 became formal (September), with a 1.7 beta already listed. BPMN 2.0.2, CMMN 1.1 and SBVR 1.5 are unchanged and remain current. No BPMN 2.1 or 3.0 was found.

### Cited Findings

**Status table** (all [Primary] unless noted)

| Standard | Current version | Newer or in progress | Patent terms shown by OMG |
|---|---|---|---|
| BPMN | 2.0.2, formal, listed January 2014 ([OMG](https://www.omg.org/spec/BPMN/)) | None listed | RF-RAND |
| CMMN | 1.1, formal, December 2016 ([OMG](https://www.omg.org/spec/CMMN/)) | None listed | RF-RAND |
| DMN | 1.6, formal, September 2026 ([OMG](https://www.omg.org/spec/DMN/1.6)) | 1.7 beta, September 2026 ([OMG](https://www.omg.org/spec/DMN/1.7/Beta1)) | RF-Limited |
| SBVR | 1.5, formal, December 2019 ([OMG](https://www.omg.org/spec/SBVR/)) | None listed | RF-Limited |
| ArchiMate | 4, April 2026 ([Open Group](https://www.opengroup.org/The-Open-Group-Announces-ArchiMate%C2%AE-4-Specification)) | Not checked | Licence needed to download [Search only] |

- OMG's business modeling list (18 specifications) confirms these versions. It also lists newer or related work: Specification Common Elements 1.0 (June 2026), Pedigree and Provenance Model and Notation 1.0 (September 2026), Business Architecture Core Metamodel 1.0 (August 2024), Value Delivery Modeling Language 1.1 (March 2018), and Business Motivation Model 1.3 (April 2015). [Primary] — [OMG business modeling category](https://www.omg.org/spec/category/business-modeling/)

**BPMN**
- The BPMN document is dated December 2013 and says 2.0.2 makes only a minor change to Clause 15. [Primary] — [BPMN 2.0.2](https://www.omg.org/spec/BPMN/2.0.2/PDF)
- The ISO edition, ISO/IEC 19510:2013, is identical to BPMN **2.0.1**, not 2.0.2, and was last confirmed in 2022. [Search only: ISO refused direct access] — [ISO 62652](https://www.iso.org/standard/62652.html)
- BPMN defines nested subsets. **Descriptive** holds pool, lane, sequence flow, message flow, exclusive and parallel gateway, plain, user and service task, subprocess, call activity, data object, data store, text annotation, documentation, group, and plain, message, timer and terminate events. **Analytic** adds conditional flow, loops, multi-instance, inclusive and event-based gateways, and boundary events, and is "about half" of the full set. **Common Executable** covers what engines need. [Primary] — [BPMN 2.0.2, clause 2](https://www.omg.org/spec/BPMN/2.0.2/PDF)
- BPMN has a formal extension mechanism, and assigns people through resource roles such as "potential owner". [Primary] — [BPMN 2.0.2](https://www.omg.org/spec/BPMN/2.0.2/PDF)
- The document's licence allows building software and "special purpose specifications" from BPMN, but not changing the specification or posting copies of it. [Primary] — [BPMN 2.0.2, notices](https://www.omg.org/spec/BPMN/2.0.2/PDF)

**CMMN**
- A case is "a proceeding that involves actions taken regarding a subject in a particular situation to achieve a desired outcome". Planning while the work is under way is "a fundamental characteristic". [Primary] — [CMMN 1.1](https://www.omg.org/spec/CMMN/1.1/PDF)
- Its concepts include stage, task, milestone, entry and exit criteria, discretionary items, case file and case roles. [Primary] — [CMMN 1.1](https://www.omg.org/spec/CMMN/1.1/PDF)
- In a study of master's students trained for eight weeks, both CMMN and DCR were rated acceptable for usefulness and ease of use. The sample limits what this shows about business users. [Preprint] — [Jalali 2021](https://arxiv.org/pdf/2103.11218)

**DMN**
- DMN has two levels that can be used apart: decision requirements (which decisions, on which inputs and knowledge) and decision logic (tables, boxed expressions and the FEEL language). It can be used with BPMN or alone, including to model human decisions. [Primary] — [DMN 1.6](https://www.omg.org/spec/DMN/1.6/PDF)
- DMN has three conformance levels. Level 1 never requires software to run the expressions, so natural-language decision logic can conform. [Primary for the level; the last clause is an inference] — [DMN 1.6, clause 2](https://www.omg.org/spec/DMN/1.6/PDF)

**SBVR**
- SBVR separates **behavioral** rules, which oblige people and can be broken, from **definitional** rules, which state what is always or never the case. It also records an enforcement level. [Primary] — [SBVR 1.5](https://www.omg.org/spec/SBVR/1.5/PDF)
- A business rule must be practicable and under the business's own control. Laws and outside standards are treated as things to which business rules respond. [Primary] — [SBVR 1.5](https://www.omg.org/spec/SBVR/1.5/PDF)
- SBVR Structured English is explained in an annex and is non-normative. The clause on rules says it does not standardize any one rule language. [Primary] — [SBVR 1.5](https://www.omg.org/spec/SBVR/1.5/PDF)

**ArchiMate and TOGAF**
- ArchiMate 4 cuts the language from 60 concepts to 42. Separate Business, Application and Technology Process become a single **Process** in a "Common Domain", so an author no longer has to say early whether work is manual or automated. [Vendor, but written by a contributor to the change] — [Bizzdesign](https://bizzdesign.com/blog/archimate-4-changes)
- It removes the three Interaction concepts, Representation, Contract, Constraint and Gap, and adds multiplicity to relationships. "Layers" are now "domains". [Vendor] — [Bizzdesign](https://bizzdesign.com/blog/archimate-4-changes)
- The same author says ArchiMate shows how elements relate at a high level, and that BPMN should hold process detail. [Vendor] — [Bizzdesign](https://bizzdesign.com/blog/why-archimate-4-puts-simplicity-first)
- A TOGAF value stream stage has a name, description, stakeholders, entrance criteria, exit criteria and value item. [Search only] — [TOGAF value streams](https://pubs.opengroup.org/togaf-standard/business-architecture/value-streams.html)

### Inferences
- Map to BPMN 2.0.2 and note the ISO difference in one line. A 13-year-old stable version is a safe target.
- Name the DMN version in every mapping, because DMN changes about every one to two years.
- Any mapping to ArchiMate "Business Process" is now out of date. Map to "Process" and keep 3.2 as a legacy alias.

### Gaps
- The ArchiMate 4 text and the TOGAF guide need a sign-in, so neither was read. Whether Value Stream is unchanged in ArchiMate 4 was not confirmed.
- What changed between DMN 1.5 and 1.6 was not found.
- OMG's page shows no BPMN revision. That does not rule out members-only work.
- CMMN's use in the market was not measured.

## What do the workflow patterns, Petri nets, YAWL, DCR graphs and DECLARE show?

### Takeaway
Control flow is only one of at least four views of a process. Flow-style models suit work with a fixed order. Constraint-style models suit work where order is the exception, but people find them harder to read.

### Cited Findings

**Workflow patterns**
- The control-flow set began with 20 patterns and grew to 43 (20 revised plus 23 new). The five basic ones are sequence, parallel split, synchronization, exclusive choice and simple merge. [Primary, academic project site] — [Control-flow patterns](http://www.workflowpatterns.com/patterns/control/)
- Data patterns cover who can see data (task, case, workflow, environment), how data moves, and how data drives routing, including preconditions and postconditions on tasks. [Primary] — [Data patterns](http://www.workflowpatterns.com/patterns/data/)
- Resource patterns include role-based and capability-based distribution, authorization, separation of duties, "retain familiar" (same person continues), and delegation. [Primary] — [Resource patterns](http://www.workflowpatterns.com/patterns/resource/)
- Exception patterns combine an exception type, handling for the work item, handling for the whole case, and a recovery action. [Primary] — [Exception patterns](http://www.workflowpatterns.com/patterns/exception/)

**Petri nets, workflow nets and YAWL**
- A workflow net is **sound** when a case can always finish, nothing is left over when it finishes, and no step is unreachable. [Peer-reviewed] — [van der Aalst et al.](https://www.vdaalst.com/publications/p628.pdf)
- All eight published kinds of soundness can be decided for plain workflow nets, but most extensions, such as cancellation, make them undecidable. [Peer-reviewed] — [van der Aalst et al.](https://www.vdaalst.com/publications/p628.pdf)
- Errors are common in practice. More than 10% of over 2,000 studied models were flawed, as were more than 20% of the 604 models in the SAP reference model. [Peer-reviewed, citing earlier work] — [van der Aalst et al.](https://www.vdaalst.com/publications/p628.pdf)
- YAWL is a free, open source workflow language and system covering control flow, data and resources. It calls itself the "most powerful" language for control flow and resourcing, which is its own claim. [Project's own claim] — [YAWL](https://yawlfoundation.github.io/)

**DCR graphs and DECLARE**
- A DCR graph is a set of events with a few relations: condition, response, include and exclude, with milestone added later. Events can carry roles. Its state is three sets: executed, included, and pending. [Peer-reviewed] — [Hildebrandt, Mukkamala and Slaats 2011](https://raghavamukkamala.github.io/files/pubs/2011_FSEN_NestedDCRGraphs.pdf)
- The DCR authors argue that constraint models fit when strict sequence is the exception, and admit that such models make the current state harder to see. [Peer-reviewed] — [Hildebrandt et al. 2011](https://raghavamukkamala.github.io/files/pubs/2011_FSEN_NestedDCRGraphs.pdf)
- DECLARE offers named templates with formal meaning. Response(a,b) means that after a, b must follow at some time. Precedence(a,b) means b cannot happen before a. [Preprint, secondary to the original authors] — [Direct encoding of Declare constraints](https://arxiv.org/pdf/2412.10152)

**Flow versus constraint models**
- In an experiment with 27 students, flow models were understood better, even on tasks expected to favor constraint models. [Peer-reviewed; Search only] — [Pichler et al. 2012](https://doi.org/10.1007/978-3-642-28108-2_37)
- People misread constraint models by overlooking hidden dependencies between constraints, and by reading them as if they were flows. [Preprint] — [Haisjackl and Zugal](https://ar5iv.labs.arxiv.org/html/1511.03489)

### Inferences
- A record needs the five basic flow patterns, loops, event waits and cancellation. Rare patterns can stay as prose or in linked BPMN.
- A validator can check useful parts of soundness on a small, structured step list: every step reachable, every path ends, every split closes.
- Write constraints as sentences with a template name, such as "response: refund requested, then refund decided", so that they are readable and testable.

### Gaps
- No systematic review of mixed flow-and-constraint models was read.
- The original DECLARE papers were not opened.
- Studies here mostly use students, and small groups.

## What do lighter methods contribute?

### Takeaway
Each light method adds something BPMN lacks: SIPOC gives the boundary, IDEF0 separates inputs from controls, value stream mapping adds time, RACI adds accountability, use cases add failure paths, and storytelling methods give plain sentences and open questions.

### Cited Findings

| Method | What it adds | Source |
|---|---|---|
| SIPOC | Suppliers, inputs, process, outputs and customers in one high-level view; little or no training needed | [AHRQ](https://digital.ahrq.gov/health-it-tools-and-resources/evaluation-resources/workflow-assessment-health-it-toolkit/all-workflow-tools/sipoc) [Practitioner, US agency] |
| Value stream mapping | Material and information flow with cycle or processing time, gathered where the work happens; current-state and future-state maps | [ASQ](https://asq.org/quality-resources/lean/value-stream-mapping) [Practitioner] |
| IDEF0 | Functions with inputs, controls, outputs and mechanisms; a stated purpose and viewpoint for each model; three to six boxes per diagram | [FIPS 183](https://nvlpubs.nist.gov/nistpubs/Legacy/FIPS/fipspub183.pdf) [Primary] |
| Use cases | Goal, scope, trigger, preconditions, success and failure end states, main scenario, and extensions tied to a step number | [Cockburn template](https://cis.bentley.edu/lwaguespack/CS360_Site/Downloads_files/Use%20Case%20Template%20(Cockburn).pdf) [Primary, by the method's author] |
| Domain storytelling | Sentences: an actor does an activity with a work object, with another actor; numbered; notes hold variations and assumptions | [Quick-start guide](https://domainstorytelling.org/quick-start-guide) [Primary, method authors] |
| Event storming | Past-tense events, actors, systems, commands, policies ("whenever X happens, we do Y"), and hotspots for conflicts and open questions | [DDD Crew glossary](https://github.com/ddd-crew/eventstorming-glossary-cheat-sheet) [Practitioner] |
| RACI | Who is responsible, accountable, consulted and informed; common advice is exactly one accountable role per task | [Overview](https://www.wikipedia.org/wiki/RACI_matrix) [Search only] |

- IDEF0 arrows "do not represent flow or sequence". IDEF0 therefore shows what a function needs, not the order of work. [Primary] — [FIPS 183](https://nvlpubs.nist.gov/nistpubs/Legacy/FIPS/fipspub183.pdf)
- Domain storytelling advises starting with typical cases and adding conditions later, to avoid abstracting too early. [Primary, method authors] — [Quick-start guide](https://domainstorytelling.org/quick-start-guide)
- EPC, an older event-and-function notation, was published without a precise semantics, and its OR-join is hard to define. [Search only] — [TU Eindhoven record](https://research.tue.nl/en/publications/formalization-and-verification-of-epcs-with-or-joins-based-on-sta/)

**Standard operating procedures (US EPA guidance, 2007)** [Practitioner, US agency] — [EPA QA/G-6](https://www.epa.gov/sites/default/files/2015-06/documents/g6-final.pdf)
- Write short, step-by-step text in the active voice and present tense, and include a flow chart.
- The title page should hold a title, ID, issue or revision date, the unit it applies to, and dated signatures of the author and approver.
- Sections include scope, summary, definitions, warnings, cautions, qualifications, steps, quality control and references.
- Someone other than the author should test a draft.
- Update and re-approve when the procedure changes. Review regularly, "e.g. every 1-2 years", and archive procedures no longer followed.
- "The checklist is not the SOP, but a part of the SOP."
- Even the best-written SOPs fail if nobody follows them.

**Checklists**
- A review of surgical checklists found that their use and completion were inconsistent, and that results differ between studies. One large Ontario study found no striking improvement. [Peer-reviewed] — [Realist synthesis, 2015](https://pmc.ncbi.nlm.nih.gov/articles/PMC4587654)

### Inferences
- Capture in the order boundary (SIPOC), story (typical case in sentences), exceptions (extensions), then flow. Each stage leaves a usable record.
- Make open questions and conflicts a real field, following event storming's hotspots. Most formal notations have no place for them.
- Keep "control" (a rule or policy that governs a step) separate from "input" (something the step uses up or changes), as IDEF0 does.

### Gaps
- FIPS 183 is believed to have been withdrawn as a US federal standard. This was not confirmed: the NIST page tried returned an error.
- No controlled comparison of SIPOC, RACI or storytelling methods was found.
- The rule of one accountable role has no single authoritative origin in the sources seen.

## How do process classification frameworks and architecture levels work, and what are the licence terms?

### Takeaway
APQC's Process Classification Framework (PCF) is a five-level list of what organizations do. It does not say how or in what order. Its stable five-digit IDs are useful as references, but its terms are restrictive enough that a project should not copy the content without checking the licence, especially for AI use.

### Cited Findings

**How the PCF works**
- Cross-industry version 8.0 was published on 27 February 2026, and industry versions followed through September 2026. [Primary] — [APQC PCF 8.0](https://www.apqc.org/pcf-pdf)
- The levels are category, process group, process, activity and task. [Primary] — [PCF business rules](https://www.apqc.org/sites/default/files/files/PCF%20Collateral/PCF%20Business%20Rules.pdf)
- Every name starts with a verb. Items should not overlap and should together cover everything. Order does not imply sequence. [Primary] — [PCF business rules](https://www.apqc.org/sites/default/files/files/PCF%20Collateral/PCF%20Business%20Rules.pdf)
- Two numbers exist. The dotted number (such as 6.1.2) changes between releases. The five-digit element ID is stable and tied to the definition. IDs 95000 to 99999 are set aside for an organization's own additions. [Primary] — [PCF business rules](https://www.apqc.org/sites/default/files/files/PCF%20Collateral/PCF%20Business%20Rules.pdf)
- APQC says the PCF is an index of what an organization does, "not how an organization manages and executes its processes". [Primary] — [PCF FAQ](https://www.apqc.org/process-frameworks/pcf-faqs)

**Licence**
- Version 6.0 (2012) allowed internal use and adaptation. It allowed outside publication with acknowledgment, but "no modifications to the look or content" outside the organization. [Primary, old version] — [PCF 6.0](https://dspace.uevora.pt/rdpc/bitstream/10174/20829/1/APQC_K03785_PCF_Cross_Industry_v6_July2012.pdf)
- APQC's current website terms allow use for an organization's internal processes. They forbid publishing or distributing its online resources without a further agreement, and forbid using them "to create, train, or test any large language models or other artificial intelligence or machine learning systems". [Primary] — [APQC Terms of Service](https://www.apqc.org/terms-of-service)
- A third-party guide says version 7.4 grants a perpetual, worldwide, royalty-free licence to use, copy and modify with attribution. This conflicts in tone with the website terms and was not confirmed in APQC's own text. [Search only] — [Rework guide](https://resources.rework.com/libraries/process-management/apqc-process-classification-framework)

**Architecture levels**
- A survey of 39 practitioners and four case studies found a preference for approaches based on reference models, business functions or business objects, and that people combine approaches. [Peer-reviewed (abstract)] — [Dijkman, Vanderfeesten and Reijers](https://doi.org/10.1080/17517575.2014.928951)
- Of 67 process maps studied, more than 90% grouped processes in line with Porter's value chain, commonly described as core, support and management. [Preprint, reporting another study] — [Poels et al.](https://arxiv.org/pdf/1812.05395)
- SAP's training suggests three to five levels: value chain, process area, end-to-end process, subprocess. [Vendor] — [SAP Learning](https://learning.sap.com/courses/introducing-business-process-management-for-enterprise-architects/explain-the-process-of-defining-process-levels-and-architecture)

### Inferences
- Store a PCF code as an optional outside reference: framework name, version and five-digit ID. Do not ship PCF names, definitions or hierarchy in an ontology.
- Allow any classification scheme, not only the PCF. Fix the category to core, support or management, and let organizations choose the number of levels.
- Get the licence file inside the 8.0 download, and written permission if needed, before any AI use of PCF content.

### Gaps
- The licence text packaged with PCF 8.0 was not read. This is the most important open legal point here.
- Other frameworks (SCOR, eTOM, ITIL, BIAN) were not researched.

## What makes process models understandable and correct?

### Takeaway
Smaller, more structured models with verb-object labels are better understood and have fewer errors. People use a small part of BPMN: in one study, only 20 of 85 elements appeared in 10% or more of models.

### Cited Findings

**Seven Process Modeling Guidelines (7PMG)** [Peer-reviewed] — [Mendling, Reijers and van der Aalst 2010](https://www.vdaalst.com/publications/p574.pdf)
1. Use as few elements as possible.
2. Minimize the routing paths per element.
3. Use one start and one end event.
4. Model as structured as possible: every split has a matching join.
5. Avoid OR routing.
6. Use verb-object labels, such as "Inform complainant".
7. Decompose a model with more than 50 elements.

- Above 50 elements, the chance of an error tends to exceed 50%. The evidence comes from EPC models. [Peer-reviewed] — [7PMG](https://www.vdaalst.com/publications/p574.pdf)
- Professional modelers ranked structure (4) as most useful, then decomposition (7) and fewer elements (1). Avoiding OR came last. [Peer-reviewed] — [7PMG](https://www.vdaalst.com/publications/p574.pdf)
- The authors state a limit: 7PMG covers how content is organized, not whether the content is right. [Peer-reviewed] — [7PMG](https://www.vdaalst.com/publications/p574.pdf)

**Which BPMN elements people use**
- In 25,590 models, usage follows a power law. Five elements appear in more than half of models: sequence flow, plain end event, plain start event, task and exclusive gateway. [Peer-reviewed] — [Compagnucci et al.](https://ivancomp.github.io/assets/file/BIR.pdf)
- Eight more appear in 20% to 50%: pool, user task, lane, parallel gateway, message flow, message start event, association and service task. [Peer-reviewed] — [Compagnucci et al.](https://ivancomp.github.io/assets/file/BIR.pdf)
- 65 of 85 elements appear in fewer than 10% of models, and 36 in fewer than 1%. [Peer-reviewed] — [Compagnucci et al.](https://ivancomp.github.io/assets/file/BIR.pdf)
- A later study by the same group covers 54,500 models and also reports breaches of the standard and of good practice. [Peer-reviewed (abstract)] — [BISE 66(1)](https://aisel.aisnet.org/bise/vol66/iss1/4)
- In SAP's academic dataset, the average BPMN model has 46.7 elements (median 40) of 11.3 types. Its licence covers non-commercial research only. [Preprint, vendor authors] — [SAP-SAM](https://arxiv.org/pdf/2208.12223)
- An early study of 120 diagrams found an average of 9 different constructs per model, with only 4 to 5 shared between similar models. [Peer-reviewed; Search only] — [zur Muehlen and Recker 2008](https://doi.org/10.1007/978-3-540-69534-9_35)

**Quality frameworks and reading**
- SEQUAL judges a model on several kinds of quality. The original three are syntactic (follows the language), semantic (matches the domain) and pragmatic (is understood). Later versions add others, including social (people agree). [Secondary] — [SEQUAL overview](https://en.wikipedia.org/wiki/SEQUAL_framework)
- A 2006 revision argued that process models also change the work they describe, so quality must include how a model is used. [Peer-reviewed (abstract)] — [Krogstie, Sindre and Jørgensen](https://doi.org/10.1057/palgrave.ejis.3000598)
- A review drew on 40 studies of objective comprehension, 7 of preference and 32 articles on influencing factors. [Peer-reviewed (abstract)] — [Figl 2017](https://doi.org/10.1007/s12599-016-0460-2)
- With 196 students, trained and untrained readers both learned from written use cases, but only trained readers learned from BPMN diagrams. [Peer-reviewed; Search only] — [Ottensooser et al. 2012](https://doi.org/10.1016/j.jss.2011.09.023)
- For constraint models the opposite holds: pictures gave fewer errors, less time and less effort than text alone. [Preprint; result from Search only] — [Haisjackl and Zugal](https://ar5iv.labs.arxiv.org/html/1511.03489)

### Inferences
- About 13 to 20 BPMN elements are enough for a first mapping. Anything rarer can use an extension point.
- 7PMG can become lint rules: label form, number of steps, unmatched splits, OR routing, number of starts and ends.
- Text as the main form is defensible for a general audience, with a generated diagram for trained readers and for constraint models.
- Checking needs three separate results: valid format, agreed by the people who do the work, and understood by readers. Only the first can be automated.

### Gaps
- How often an element appears does not show how important it is. A rare exception event may matter most.
- Public collections contain many student and test models, so they may not represent business use.
- The 50-element limit was derived from EPCs. No BPMN or text-specific threshold was confirmed.

## What do the BPM lifecycle and quality standards require of documentation, versioning, ownership and review?

### Takeaway
ISO 9001 requires control of documented information but leaves the form and amount to the organization. The new edition, ISO 9001:2026, was published on 16 September 2026, and commentators describe it as an evolution. The BPM lifecycle adds the need to tell as-is, to-be and executable models apart.

### Cited Findings

**BPM lifecycle**
- The Dumas, La Rosa, Mendling and Reijers lifecycle has six phases: identification, discovery, analysis, redesign, implementation and monitoring. Identification happens at the start, and the others repeat. [Preprint of a journal review, summarizing the textbook] — [Weinzierl et al. 2024](https://arxiv.org/pdf/2405.16396)
- The phases produce a process architecture, as-is models, a list of issues, to-be models, executable models, and conformance and performance data. [Same source] — [Weinzierl et al. 2024](https://arxiv.org/pdf/2405.16396)

**ISO 9001:2015 wording** [Clauses as reproduced in a trade association handout] — [ASA handout](https://www.aviationsuppliers.org/ASA/files/ccLibraryFiles/Filename/000000001626/ASA-ISO-AS-Changes-For-Distributors-Handouts-part-2.pdf)
- Clause 4.4.2: "to the extent necessary", *maintain* documents that support processes, and *retain* records that show processes ran as planned.
- Clause 7.5.2: identification (such as title, date, author or reference number), suitable format, and review and approval.
- Clause 7.5.3: available where and when needed, protected, with control of access, storage, changes ("e.g. version control"), retention and disposal. Outside documents must be identified and controlled.
- The amount depends on the organization's size, the complexity of its processes and people's competence.

**ISO 9001:2026**
- Published on 16 September 2026. It replaces the 2015 edition, whose certificates stop being valid after 30 September 2029. [Practitioner, certification body] — [DNV](https://www.dnv.com/ca/assurance/Management-Systems/00_new-iso-index-page/transition/revisions-of-iso-9001-and-14001)
- The new wording separates information *available to support* activities from information *available as evidence*. Existing document controls still apply, and documents need not be renamed. [Vendor, consultancy] — [Advisera](https://advisera.com/articles/iso-9001-2015-vs-9001-2026-main-differences/)

**ISO 10013:2021 (guidance, not requirements)**
- It lists process maps, flow charts and process descriptions, procedures and work instructions, **automated workflows**, and forms and checklists as kinds of documented information. [Primary, free redline preview] — [ISO 10013:2021 redline](https://cdn.standards.iteh.ai/samples/75736/9fe5cb341a67408884916866c1e58751/ISO-10013-2021.pdf)
- It says work instructions may be written descriptions, flow charts, templates, videos or checklists. [Primary, preview] — [same document](https://cdn.standards.iteh.ai/samples/75736/9fe5cb341a67408884916866c1e58751/ISO-10013-2021.pdf)

### Inferences
- Records need: identifier, title, version, status, author, owner, approver, approval date, next review date, change note, and a link to the version replaced.
- Keep the process definition apart from evidence that it ran, matching ISO's "maintain" and "retain".
- A Git history helps with version control, but it does not by itself show that a named person approved a version as suitable. Record approval in the document.
- Do not claim that using a format makes an organization ISO 9001 compliant.

### Gaps
- ISO's own site refused access, and the 2026 text was not read. All 2026 details come from secondary sources.
- The textbook itself was not opened, so its advice on discovery and quality checks is not quoted.
- The 2015 clauses above do not name a "process owner". Clause 4.4.1, which covers assigning responsibilities, was not in the source read.

## Which text or machine formats exist, and which are open?

### Takeaway
BPMN XML and DMN XML remain the only standard exchange formats for general process and decision models. Open YAML and JSON formats exist, but they describe automated workflows rather than human work. Text forms of BPMN are appearing, and none is a standard yet.

### Cited Findings

| Format | What it is for | Status and openness |
|---|---|---|
| BPMN 2.0 XML | Exchange of process models and diagram layout | Published XSD files; royalty-free licence with limits on copying the document ([OMG](https://www.omg.org/spec/BPMN/2.0.2/PDF)) [Primary] |
| DMN XML and FEEL | Exchange and execution of decisions | Formal 1.6; RF-Limited ([OMG](https://www.omg.org/spec/DMN/1.6)) [Primary] |
| Open Workflow Specification (was CNCF Serverless Workflow) | YAML or JSON automation of services and events | 1.1.0, 12 November 2026; Apache 2.0; CNCF Sandbox ([releases](https://github.com/serverlessworkflow/specification/releases), [CNCF](https://www.cncf.io/projects/open-workflow-specification/)) [Primary] |
| Arazzo | Sequences of API calls | 1.1.0, 17 May 2026; Apache 2.0 ([OpenAPI Initiative](https://spec.openapis.org/arazzo/latest.html)) [Primary] |
| Amazon States Language | JSON state machines | Free to copy, but may not be modified ([specification](https://states-language.net/spec.html)) [Vendor's own text] |
| YAWL | Research-based workflow language | Open source ([YAWL](https://yawlfoundation.github.io/)) [Project's own page] |
| tok | Plain-text form of BPMN 2.0.2 and DMN 1.5 | New, one author; see below ([preprint](https://arxiv.org/pdf/2611.07945)) |
| bpmn-txt, bpmn-as-code, BPMN Sketch Miner | Text that compiles to BPMN | Small tools or prototypes ([bpmn-txt](https://cwygoda.github.io/bpmn-txt/), [bpmn-as-code](https://boyanangelov.github.io/bpmn-as-code), [Sketch Miner](https://design.inf.usi.ch/sites/default/files/biblio/bpmn-sketch-miner-models2020.pdf)) [Search only] |

- **The Serverless Workflow name is out of date.** The 1.1.0 release notes include "Rename to Open Workflow Specification", and the old site now redirects to open-workflow-specification.org. [Primary] — [Release 1.1.0](https://github.com/serverlessworkflow/specification/releases/tag/v1.1.0)
- Its built-in tasks are call, do, emit, for, fork, listen, raise, run, set, switch, try and wait. None represents work done by a person, or a role. [Primary for the list] — [DSL document](https://github.com/serverlessworkflow/specification/blob/main/dsl.md)
- The tok paper reports 2.2 times fewer tokens than the smallest BPMN XML, and 7.7 times fewer than files as exported by tools. Its checker flagged 98.2% of 1,411 planted faults, against 85.8% for the XML schema with a common lint tool. [Preprint, November 2026; the notation's author ran the study and wrote the test faults] — [tok](https://arxiv.org/pdf/2611.07945)
- The same paper notes that a BPMN file without diagram layout is still a complete model, and that changes to drawn models mostly show up as layout noise in version control. [Preprint] — [tok](https://arxiv.org/pdf/2611.07945)
- The widely used bpmn.io toolkits (bpmn-js, dmn-js, cmmn-js) are free, but their visible watermark must stay. This is not a standard open source licence term. [Primary for the term] — [bpmn.io licence](https://bpmn.io/license/)

### Inferences
- Use BPMN XML for exchange and Open Workflow for optional automation of system-only steps. Neither should be the master record.
- A new full text syntax for BPMN would repeat existing work. A short structured step list, exported to BPMN, meets the need.
- Check the bpmn.io watermark term before embedding its viewer.

### Gaps
- Tool support for DMN 1.6 was not checked.
- The licence of tok and of the smaller text tools was not confirmed.
- XPDL, BPEL and PNML (ISO/IEC 15909) were not researched. BPMN 2.0.2 includes a mapping of part of BPMN to BPEL.
- No lossless round trip between any text format and all of BPMN was independently verified.
