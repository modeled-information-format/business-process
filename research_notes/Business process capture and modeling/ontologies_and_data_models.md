# Ontologies and data models for business processes, their execution, and the organizations that perform them

Research date: 29 December 2026.

**How facts were checked.** "File" means I downloaded the ontology document on the research date and read its terms, licence and version from it by script. "Paper" means I read the text of the paper. "Search extract" means I saw only a search engine's summary, because the site refused automated access. Treat those as weaker. Every inference is under an "Inferences" heading and is mine.

**Short answer for the designer**

1. Use PROV-O for what happened and P-Plan for what was planned. Both are small, and P-Plan links the two.
2. Look first at the **Procedural Knowledge Ontology (PKO) 2.0.0**. It already combines P-Plan, PROV-O, DCAT, ODRL and OWL-Time, was built for capturing process know-how, and is actively maintained. It was not in the original question list.
3. Use W3C ORG for organizations, roles and posts, SKOS for lists of terms, and SHACL for checks.
4. Use OCEL 2.0 or OCED ideas for event logs. Give each log event a link to a step.
5. Borrow the *distinctions* of UFO, DUL and BFO/IOF. Do not require users to work with those ontologies directly.
6. BPMN ontologies model the drawing, not the run. Treat BPMN as a format to import and link to, not as the core.

## 1. What do PROV-O, P-Plan, OPMW and related plan-versus-execution vocabularies offer?

### Takeaway
PROV-O records what happened and has only a placeholder for the plan. P-Plan fills that gap with seven classes, and PKO builds a fuller, maintained procedure model on both. In all three, the plan and the run are different things joined by an explicit link.

### Cited Findings

**PROV-O**
- Namespace `http://www.w3.org/ns/prov#`; version text "Recommendation version 2013-04-30". 30 classes and 50 properties in the file (checked) — [PROV-O file](https://www.w3.org/ns/prov-o.ttl)
- Core classes: `prov:Activity`, `prov:Entity`, `prov:Agent` (with `Person`, `Organization`, `SoftwareAgent`), `prov:Plan` (a subclass of `Entity`), `prov:Role`, `prov:Bundle`. Core properties: `used`, `wasGeneratedBy`, `wasInformedBy` (activity to activity), `wasAssociatedWith`, `actedOnBehalfOf`, `startedAtTime`, `endedAtTime` — [PROV-O file](https://www.w3.org/ns/prov-o.ttl)
- The link from a run to its plan goes through a middle node: `Activity – qualifiedAssociation → Association`, and the association carries `agent`, `hadRole` and `hadPlan`. `hadPlan` has domain `Association`, not `Activity` — [PROV-O file](https://www.w3.org/ns/prov-o.ttl)
- `prov:Activity` and `prov:Entity` are declared disjoint. Because `Plan` is an `Entity`, nothing can be both a plan and an activity — [PROV-O file](https://www.w3.org/ns/prov-o.ttl)
- What it leaves out, on purpose: "There exist no prescriptive requirement on the nature of plans, their representation, the actions or steps they consist of, or their intended goals." `Plan` and `Role` "are left to be extended by applications" — [PROV-O Recommendation](https://www.w3.org/TR/prov-o/)
- The specification gives a reason to record plans: "to validate the execution as represented in the provenance record, to manage expectation failures, or to provide explanations" — [PROV-O Recommendation](https://www.w3.org/TR/prov-o/)

**P-Plan**
- Namespace `http://purl.org/net/p-plan#`; version 1.3, last modified 2014-03-12; licence CC BY 4.0 (checked) — [P-Plan OWL file](https://vocab.linkeddata.es/p-plan/p-plan.owl)
- Plan side: `Plan` (subclass of `prov:Plan`), `Step`, `MultiStep` (a step that is itself a plan), `Variable`. Run side: `Activity` (subclass of `prov:Activity`), `Entity`, `Bundle` — [P-Plan OWL file](https://vocab.linkeddata.es/p-plan/p-plan.owl)
- Properties: `isStepOfPlan`, `isPrecededBy`, `hasInputVar`, `hasOutputVar`, `isVariableOfPlan`, `isSubPlanOfPlan`, `isDecomposedAsPlan`. The two bridges are `correspondsToStep` (Activity → Step) and `correspondsToVariable` (Entity → Variable) — [P-Plan OWL file](https://vocab.linkeddata.es/p-plan/p-plan.owl)
- Its stated benefit is that expectations "can then be contrasted with the provenance to detect deviations and correct abnormalities" — [P-Plan specification](https://vocab.linkeddata.es/p-plan/index.html)
- What it leaves out: P-Plan and OPMW "do not capture complex control-flow constructs", steps are linked only by sequence, and states are not modeled — [PKO paper](https://arxiv.org/pdf/2503.20634)

**OPMW**
- Namespace `http://www.opmw.org/ontology/`; version 3.1, modified 2014-12-22; licence **CC BY-NC-SA 2.0**, which bars commercial use (checked) — [OPMW 3.1 file](https://www.opmw.org/model/OPMW/opmw3.1.owl)
- It has separate template classes (`WorkflowTemplate`, `WorkflowTemplateProcess`, `WorkflowTemplateArtifact`) and execution classes (`WorkflowExecutionAccount`, `WorkflowExecutionProcess`, `WorkflowExecutionArtifact`), joined by `correspondsToTemplate`, `correspondsToTemplateProcess` and `correspondsToTemplateArtifact` — [OPMW 3.1 file](https://www.opmw.org/model/OPMW/opmw3.1.owl)
- It is aimed at scientific workflows and imports the older OPMO vocabulary and P-Plan — [OPMW 3.1 file](https://www.opmw.org/model/OPMW/opmw3.1.owl)

**PKO, the Procedural Knowledge Ontology (strongest single candidate)**
- Ontology IRI `https://w3id.org/pko`, terms under `https://w3id.org/pko#`; version 2.0.0, issued 2026-06-29; licence CC BY 4.0 in the file (checked) — [PKO file](https://w3id.org/pko). The 2025 paper states a ShareAlike licence, so the two disagree; the current file is the later source — [PKO paper](https://arxiv.org/pdf/2503.20634)
- The repository was last pushed to on 2026-09-18 — [PKO repository](https://github.com/perks-project/pk-ontology)
- Specification side: `pko:Procedure` (subclass of `p-plan:Plan` and `dcat:Resource`), `p-plan:Step`, `p-plan:MultiStep`, `pko:Transition` (`fromStep`, `toStep`), `StepVerification`, `Requirement`, `Error`, `ExpertiseLevel`; properties include `hasFirstStep`, `nextStep`, `nextAlternativeStep`, `hasFallbackStep`, `requiresTool`, `requiresAction`, `nextVersion`, `versionNumber`, `newVersionMotivation`, `wasExtractedFrom` — [PKO file](https://w3id.org/pko)
- Execution side: `pko:ProcedureExecution` and `pko:StepExecution` (both subclasses of `prov:Activity`), `ProcedureExecutionStatus`, `IssueOccurrence`, `UserQuestionOccurrence`, `UserFeedbackOccurrence`; bridges `executesProcedure`, `executesStep` — [PKO file](https://w3id.org/pko)
- It started from 54 competency questions and 67 facts from three industrial use cases — [PKO paper](https://arxiv.org/pdf/2503.20634)
- Its authors rejected BPMN-based models "since they do not address the procedure execution level, nor the modelling of organizational and resource related" aspects — [PKO paper](https://arxiv.org/pdf/2503.20634)
- What it leaves out, from reading its class list: no organization structure, no named gateway types (AND, XOR, OR), no goal class, no event-log import model, no metric class — [PKO file](https://w3id.org/pko)

### Inferences
- The safest pattern is three layers: **definition** (Plan, Step), **run** (Activity), and an explicit **bridge** (`correspondsToStep` or `executesStep`). A run with no bridge is itself a finding: work that happens but is not documented.
- Keep `prov:qualifiedAssociation` for "who did it, in which role, following which version of the process". A plain `wasAssociatedWith` link cannot carry the role or the plan.
- P-Plan has not changed since 2014. It is small enough that this is a low risk, but do not expect fixes.
- Avoid importing OPMW because of its non-commercial licence. Its pattern can be followed without copying it.

### Gaps
- ProvONE and EP-Plan appeared in search results as extensions for workflow provenance and large plans. I did not open their files, so their IRIs, licences and status are unchecked.

## 2. What do process-specific ontologies offer?

### Takeaway
No older process ontology does the whole job. A 2020 comparison of nine found that those built from scratch separate specification from execution but are weak on workflow, while those derived from modeling languages are strong on workflow but skip or blur execution. Most are no longer available online.

### Cited Findings

**The key comparison (Annane, Kamel, Aussenac-Gilles, 2020)**
- Nine ontologies were compared: Enterprise Ontology, PSL, COBRA, SMPO, IMAMO, Petri-Net, EPC, BPMN 2.0 and BPMO — [ICAART 2020 paper](https://www.scitepress.org/Papers/2020/89787/89787.pdf)
- Ontologies from scratch, except SMPO, "establish a clear distinction between process specification and process execution". Those from modeling languages either omit execution (EPC, BPMO) or mix the two (Petri-Net, BPMN) — [ICAART 2020 paper](https://www.scitepress.org/Papers/2020/89787/89787.pdf)
- **None of the nine** represents the place where work happens, at either level. Only IMAMO covers organizational resources — [ICAART 2020 paper, Table 2](https://www.scitepress.org/Papers/2020/89787/89787.pdf)
- The same idea has many names: activity execution is "Activity" (Enterprise Ontology), "Activity occurrence" (PSL), "Process instance" (COBRA) and "Process" (IMAMO). "Process" also names different ideas in different ontologies — [ICAART 2020 paper](https://www.scitepress.org/Papers/2020/89787/89787.pdf)
- The authors could not obtain working files for the Petri-Net, EPC, BPMN 2.0 (Natschläger), BPMO and COBRA ontologies — [ICAART 2020 paper](https://www.scitepress.org/Papers/2020/89787/89787.pdf)

**PSL (ISO 18629)**
- PSL Core has four disjoint kinds of thing: `activity`, `activity_occurrence`, `object`, `timepoint`. Relations: `occurrence_of(occ, activity)`, `participates_in(object, occ, time)`, `before`; functions: `beginof`, `endof` — [PSL in the SWSF submission](https://www.w3.org/submissions/SWSF-SWSO/appendices/psl-swsl.html); [NISTIR 6459](https://nvlpubs.nist.gov/nistpubs/Legacy/IR/nistir6459.pdf)
- Every occurrence is an occurrence of some activity — [PSL in the SWSF submission](https://www.w3.org/submissions/SWSF-SWSO/appendices/psl-swsl.html)
- It is written in first-order logic, not OWL. Its stated scope covers "workflow, and business process reengineering" as well as manufacturing — [NISTIR 7165](https://nvlpubs.nist.gov/nistpubs/Legacy/IR/nistir7165.pdf)
- Weakness: order constraints can only be placed on occurrences, so a specification cannot be stated apart from its execution — [ICAART 2020 paper](https://www.scitepress.org/Papers/2020/89787/89787.pdf); [PKO paper](https://arxiv.org/pdf/2503.20634)
- Sources disagree on the format. The 2020 comparison says PSL "is formalized in OWL"; the PKO paper says it is a set of CLIF axioms, which matches the NIST reports — [ICAART 2020](https://www.scitepress.org/Papers/2020/89787/89787.pdf); [PKO paper](https://arxiv.org/pdf/2503.20634)
- Status: Part 1 (2004) was last reviewed and confirmed in 2019 (search extract; the ISO site refused direct access) — [ISO 18629-1](https://www.iso.org/standard/35431.html)

**BBO, the BPMN 2.0 Based Ontology**
- Ontology IRI `http://BPMNbasedOntology`, terms under `http://BPMNbasedOntology#`. This is not a real web address, so terms cannot be looked up. 155 classes and 139 properties (checked) — [BBO file](https://raw.githubusercontent.com/AminaANNANE/BBO_BPMNbasedOntology/master/BBO.owl)
- Licence **GPL-3.0** in the repository; last push 2019-06-26 — [BBO repository](https://github.com/AminaANNANE/BBO_BPMNbasedOntology)
- Classes include `Process`, `SubProcess`, `Activity`, `Task` (`UserTask`, `ManualTask`, `ServiceTask`, `BusinessRuleTask`, and others), `Event`, `Gateway` (`ExclusiveGateway`, `InclusiveGateway`, `ParallelGateway`), `SequenceFlow`, `Agent`, `Role`, `Job`, `HumanResource`, `SoftwareResource`, `WorkProduct`, `ManufacturingFacility`, `Parameter`. Properties include `has_nextFlowNode`, `has_sourceRef`, `has_targetRef`, `is_responsibleFor`, `plays`, `takesPlaceAt`, `has_superiorJob` — [BBO file](https://raw.githubusercontent.com/AminaANNANE/BBO_BPMNbasedOntology/master/BBO.owl)
- It leaves out execution: I found no class for a process run, case or activity instance — [BBO file](https://raw.githubusercontent.com/AminaANNANE/BBO_BPMNbasedOntology/master/BBO.owl)
- Defect found: its SHACL file uses `sh:targetSubjectOf` and `sh:targetObjectOf` on 83 lines each. The standard's terms are `sh:targetSubjectsOf` and `sh:targetObjectsOf`, so those shapes would select nothing — [BBO shapes](https://raw.githubusercontent.com/AminaANNANE/BBO_BPMNbasedOntology/master/SHACLshapes.ttl); [SHACL Recommendation](https://www.w3.org/TR/shacl/)

**Other BPMN ontologies**
- Singer (2019) presents an OWL version of BPMN and shows that a BPMN model can be written as an OWL file and mapped to an actor-based notation — [arXiv 1905.00499](https://arxiv.org/pdf/1905.00499)
- An analysis presented at FOIS 2014 says BPMN focuses on "an intuitive graphical language, rather than formal semantics specifications", which leaves its events and activities ambiguous — [Sanfilippo, Borgo, Masolo](https://ebooks.iospress.nl/volumearticle/37964)
- BPMN handles execution only as extra attributes, such as state and actual owner, on instances of specification concepts. It cannot define organization or resource models — [ICAART 2020 paper](https://www.scitepress.org/Papers/2020/89787/89787.pdf)

**SUPER project (sBPMN, sEPC, sBPEL, BPMO, COBRA)**
- SUPER ran from 1 April 2006 to 31 March 2009 at a total cost of about EUR 16.4 million — [CORDIS](https://cordis.europa.eu/project/rcn/105285_en.html)
- BPMO is the notation-neutral layer. sBPMN and sEPC describe the notations, sBPEL the executable form, and an Upper Process Ontology holds shared concepts. They are written in WSML, not OWL — [Cabral and Domingue](https://research-archive.stem.open.ac.uk/stemra-data/uploads/files/SWSIP09Cabral.pdf)
- COBRA (`BusinessActivity` and `BusinessActivityRealization`) separates specification from execution and has detailed state and monitoring events, but had "no accessible link" by 2020 — [ICAART 2020 paper](https://www.scitepress.org/Papers/2020/89787/89787.pdf)
- BPMO's published IRI is on `ip-super.org` — [Cabral and Domingue](https://research-archive.stem.open.ac.uk/stemra-data/uploads/files/SWSIP09Cabral.pdf). That domain now serves an unrelated WordPress site with a casino header image, not the project — [ip-super.org, seen 2026-12-29](https://www.ip-super.org/)

**Enterprise Ontology (Uschold and others)**
- Terms: `Activity` (the doing), `Activity-Spec`, `Plan` (a spec with an intended purpose), `Process-Specification` (a repeatable one), `Doer`, `Potential-Actor`, `Have-Capability`, `Hold-Authority`, `Activity-Owner`, `Resource`, `Effect`, `Purpose`, `Organisational-Unit`, `Legal-Entity` — [AIAI, Edinburgh](https://www.aiai.ed.ac.uk/project/enterprise/enterprise/ontology.html)
- It is a historical source. It was built in Ontolingua, and its main editor wrote in 2017 that it never moved to Protégé; he pointed readers to **gist** instead — [AIAI, Edinburgh](https://www.aiai.ed.ac.uk/project/enterprise/enterprise/ontology.html)
- It does not represent workflow order — [ICAART 2020 paper](https://www.scitepress.org/Papers/2020/89787/89787.pdf)
- gist is active: release 14.1.0 on 2026-04-17, licence CC BY 4.0 — [gist repository](https://github.com/semanticarts/gist)

**TOVE (Fox and Grüninger)**
- A set of ontologies for commercial and public enterprises, including activity and activity-based costing, published as papers — [TOVE page](https://eil.mie.utoronto.ca/theory/enterprise-modelling/tove/)
- Its lasting contribution is method: motivating scenarios, then informal competency questions, then terms and axioms in first-order logic — [TOVE methodology](https://eil.mie.utoronto.ca/theory/enterprise-modelling/entmethod/)

**DEMO (Dietz)**
- DEMO treats a business process as a tree of transactions between an initiator and an executor. The basic path is request, promise, (production act), declare, accept; decline, quit, reject and stop are the exceptions. Coordination acts are kept apart from production acts — [arXiv 2012.09557](https://arxiv.org/pdf/2012.09557)
- Guerreiro and Dietz argue BPMN lacks formal semantics, uses about 100 symbols, and does not separate the essence of the work from its implementation — [arXiv 2410.08215](https://arxiv.org/pdf/2410.08215)
- A UFO analysis recast DEMO transactions as social relationships and noted "little guidelines" for combining DEMO with other organization models — [Poletaeva and others, 2017](https://nemo.inf.ufes.br/wp-content/papercite-data/pdf/revisiting_the_demo_transaction_pattern_with_the_unified_foundational_ontology__ufo__2017.pdf)

**REA (McCarthy; ISO/IEC 15944-4) and Valueflows**
- ISO/IEC 15944-4 uses REA (Resource, Event, Agent) as the basis for its Open-edi transaction ontology. The 2007 edition is withdrawn; Valueflows cites a 2015 second edition (search extracts) — [ISO 2007 entry](https://www.iso.org/standard/40348.html); [Valueflows REA page](https://valueflows.gitbook.io/valueflows/mkdocs/docs/appendix/rea)
- **Valueflows** is a usable REA vocabulary: ontology IRI `https://w3id.org/valueflows/ont/vf`, terms after `#`, version 1.1.1, licence CC BY-SA 4.0 (checked) — [Valueflows file](https://codeberg.org/valueflows/pages/raw/branch/main/assets/all_vf.TTL)
- It has three levels. Type: `ProcessSpecification`, `Recipe`, `RecipeProcess`. Planned: `Plan`, `Intent`, `Commitment` ("a planned economic flow that has been scheduled or promised"). Observed: `EconomicEvent` ("an observed economic flow"). Links: `basedOn`, `plannedWithin`, `satisfies`, `fulfills` — [Valueflows file](https://codeberg.org/valueflows/pages/raw/branch/main/assets/all_vf.TTL)
- It leaves out, from its class list, gateways, conditions, and roles as classes — [Valueflows file](https://codeberg.org/valueflows/pages/raw/branch/main/assets/all_vf.TTL)

**FIBO**
- Licence MIT; active, with release 2026 Q3 on 2026-10-20 — [FIBO repository](https://github.com/edmcouncil/fibo)
- The process module, `https://spec.edmcouncil.org/fibo/ontology/BP/Process/FinancialContextAndProcess/`, is marked **Provisional**. It has 32 classes and one property, all financial contexts such as `Clearing`. It has no steps, order or actors (checked) — [FIBO process module](https://raw.githubusercontent.com/edmcouncil/fibo/master/BP/Process/FinancialContextAndProcess.rdf)
- More useful are the general modules: `…/FND/DatesAndTimes/Occurrences/` (`Occurrence`, `OccurrenceKind`), `…/FND/Arrangements/Lifecycles/` (`Lifecycle`, `LifecycleStage`, `LifecycleStageOccurrence`, `LifecycleEvent`, `LifecycleEventOccurrence`), `…/FND/GoalsAndObjectives/Objectives/` (`Goal`, `Objective`, `BusinessObjective`, `Strategy`, `Method`), and `…/FND/TransactionsExt/REATransactions/` — [Occurrences](https://raw.githubusercontent.com/edmcouncil/fibo/master/FND/DatesAndTimes/Occurrences.rdf); [Lifecycles](https://raw.githubusercontent.com/edmcouncil/fibo/master/FND/Arrangements/Lifecycles.rdf); [Objectives](https://raw.githubusercontent.com/edmcouncil/fibo/master/FND/GoalsAndObjectives/Objectives.rdf); [REA](https://raw.githubusercontent.com/edmcouncil/fibo/master/FND/TransactionsExt/REATransactions.rdf)

### Inferences
- Link to BPMN element types by name or by identifier in the source file. Do not import BBO: its IRI does not resolve, it has not changed since 2019, and GPL-3.0 may cause licence questions for anything that copies it.
- DEMO suggests a cheap improvement to interviews and models: for each handoff, ask who requests, who promises, who declares it done, and who accepts. Missing accept steps are a common gap to look for.
- Valueflows shows that "planned versus actual" is often three levels, not two: a reusable recipe, a scheduled commitment, and an observed event.
- Place, organization and goal are weak across the field. They are where a new small ontology can add something.

### Gaps
- I did not read Dietz's or McCarthy's original books and papers, or any ISO standard text. DEMO and REA facts come from later papers and open vocabularies.
- I found no OWL version of DEMO. One search is not proof that none exists.
- The BBO paper was behind a bot check, so BBO facts come from its files and later papers.
- The Natschläger BPMN 2.0 ontology and the FBK BPMN ontology were not available to me (the FBK page returned "not found").

## 3. What do foundational ontologies say about processes, events, roles, plans and participation?

### Takeaway
They agree on the points that matter: a plan is information, a run is an event, a role is not a person, and a scheduled action is a commitment rather than an event. The distinctions prevent real errors, but experts apply the ontologies inconsistently, so build the distinctions into simple classes and checks.

### Cited Findings

**BFO 2020 (ISO/IEC 21838-2)**
- Ontology IRI `http://purl.obolibrary.org/obo/bfo.owl`, version IRI `…/bfo/2020/bfo-core.ttl`; terms are numbered `http://purl.obolibrary.org/obo/BFO_…`; licence CC BY 4.0; 36 classes and 40 properties (checked) — [BFO core file](https://raw.githubusercontent.com/BFO-ontology/BFO-2020/master/21838-2/owl/bfo-core.ttl)
- Status: repository active to 2026-12-24; latest tagged release 2024-01-29 — [BFO repository](https://github.com/BFO-ontology/BFO-2020). Published as ISO/IEC 21838-2 in November 2021 (search extract) — [ISO](https://www.iso.org/standard/74572.html)
- Relevant terms: `process` BFO_0000015, `role` BFO_0000023, `realizable entity` BFO_0000017, `generically dependent continuant` BFO_0000031 (copyable information, such as a document's content), `process boundary` BFO_0000035; relations `realizes` BFO_0000055, `has participant` BFO_0000057, `precedes` BFO_0000063 — [BFO core file](https://raw.githubusercontent.com/BFO-ontology/BFO-2020/master/21838-2/owl/bfo-core.ttl)
- A role exists because its bearer is "in some special physical, social, or institutional set of circumstances in which this bearer does not have to be"; losing it does not change the bearer physically — [BFO core file](https://raw.githubusercontent.com/BFO-ontology/BFO-2020/master/21838-2/owl/bfo-core.ttl)
- It leaves out plans, organizations and goals. No class with those labels is in the core — [BFO core file](https://raw.githubusercontent.com/BFO-ontology/BFO-2020/master/21838-2/owl/bfo-core.ttl)

**IOF Core (extends BFO with exactly those terms)**
- Ontology IRI `https://spec.industrialontologies.org/ontology/core/Core/`; terms are under a different path, `https://spec.industrialontologies.org/ontology/construct/`; licence CC BY 4.0; release 202604, published 2026-12-22 (checked) — [IOF Core file](https://raw.githubusercontent.com/iofoundry/ontology/Release_202604/core/Core.rdf); [IOF repository](https://github.com/iofoundry/ontology)
- `PlanSpecification`: information that has action specifications and objective specifications as parts. `PlannedProcess`: "process that is prescribed by a plan specification". `BusinessProcess`: a planned process prescribed by a plan with objectives "specified by a business organization" — [IOF Core file](https://raw.githubusercontent.com/iofoundry/ontology/Release_202604/core/Core.rdf)
- Also `ActionSpecification`, `ObjectiveSpecification`, `InputSpecification`, `RequirementSpecification`, `Agent`, `AgentRole`, `Capability`, `Event` ("recognized by an agent and typically recorded"), `GainOfRole`, `LossOfRole`; properties `hasInput`, `hasOutput`, `hasSpecifiedOutput`, `hasRole`, `satisfiesRequirement` — [IOF Core file](https://raw.githubusercontent.com/iofoundry/ontology/Release_202604/core/Core.rdf)
- Limits: `BusinessOrganization` is defined by profit, and many classes are about manufacturing — [IOF Core file](https://raw.githubusercontent.com/iofoundry/ontology/Release_202604/core/Core.rdf)

**UFO and gUFO**
- gUFO, the OWL version: `http://purl.org/nemo/gufo#`, version 1.0.0, November 2021, licence CC BY 4.0 (checked) — [gUFO file](https://purl.org/nemo/gufo)
- It models types as well as individuals: `Event` and `EventType`, `Role` (a type that is "anti-rigid", so a thing can stop being one), `Situation`, `Participation`, `Relator`; properties `participatedIn`, `broughtAbout`, `contributedToTrigger`, `mediates` — [gUFO file](https://purl.org/nemo/gufo)
- gUFO covers a selected subset of UFO-A and UFO-B, with only "minimalistic support" for events — [gUFO documentation](https://nemo-ufes.github.io/gufo/)
- UFO-B: events are sums of the participations of objects, are triggered by a situation, and bring about a new one — [Guizzardi and others, 2013](https://nemo.inf.ufes.br/wp-content/papercite-data/pdf/towards_ontological_foundations_for_the_conceptual_modeling_of_events_2013.pdf)
- UFO-C, the social layer: actions are intentional events that instantiate a plan (an "action universal"). It covers commitments, goals, normative descriptions, and four ways a resource takes part: creation, termination, change and usage — [Guizzardi, Falbo, Guizzardi, 2008](https://nemo.inf.ufes.br/wp-content/papercite-data/pdf/grounding_software_domain_ontologies_in_the_unified_foundational_ontology__ufo___the_case_of_the_ode_software_process_ontology_2008.pdf)
- UFO-C names an error "commonly blurred in several process models": mixing the plan, the occurrence and the scheduled action. "A scheduled action is not an action at all. Instead, it is a commitment to instantiate a specific action universal (plan) in a specific time interval" — [same 2008 paper](https://nemo.inf.ufes.br/wp-content/papercite-data/pdf/grounding_software_domain_ontologies_in_the_unified_foundational_ontology__ufo___the_case_of_the_ode_software_process_ontology_2008.pdf)

**DOLCE+DnS Ultralite (DUL)**
- Terms under `http://www.ontologydesignpatterns.org/ont/dul/DUL.owl#`; version 4.6; licence CC BY 4.0 (checked) — [DUL file](http://www.ontologydesignpatterns.org/ont/dul/DUL.owl)
- Plan side: `Plan` and `Workflow` (kinds of `Description`), `Task` (a kind of `EventType`), `Role` (a `Concept`), `Goal`, `Norm`. Run side: `Action`, `Event`, `PlanExecution` (a `Situation`) — [DUL file](http://www.ontologydesignpatterns.org/ont/dul/DUL.owl)
- Links: `executesTask` (Action → Task), `satisfies` (Situation → Description), `definesTask`, `definesRole`, `classifies` (for example, the role "student" classifies John), `isTaskOf` (Task → Role) — [DUL file](http://www.ontologydesignpatterns.org/ont/dul/DUL.owl)
- DOLCE is ISO/IEC 21838-3:2023 (search extract) — [Standards Council of Canada](https://scc-ccn.ca/standardsdb/standards/8180240)

**Errors these distinctions prevent**
- *Role, actor and resource collapse into one.* Merging the elements of 65 published meta-models gave subsumption loops that made `actor`, `role` and `resource` equivalent — [Adamo and others, 2025](https://www.cambridge.org/core/product/CEF1E656083E50D7FC36C68DFB60D44B/core-reader)
- *A subtype is confused with a part.* The same work found both "is a" and "part of" between the same pairs of elements — [Adamo and others, 2025](https://www.cambridge.org/core/product/CEF1E656083E50D7FC36C68DFB60D44B/core-reader)
- *A plan is treated as an event.* The PROV-to-BFO mapping notes that placing `prov:Plan` under both continuant and occurrent makes the class impossible to fill. It maps `prov:Activity` to process, `prov:Role` under BFO role, and `prov:Plan` under information content — [Prudhomme and others](https://arxiv.org/pdf/2408.03866)
- *Order is mistaken for dependence.* Arrows show sequence only. Activities can also be linked by historical dependence, causal dependence, or a shared goal — [Adamo and others, 2018](https://www.loa.istc.cnr.it/wp-content/uploads/2020/02/BPM2018final.pdf)

### Inferences
- Use a small error checklist as SHACL shapes: (1) nothing is both a definition and a run; (2) a step is assigned to a role, and a run is performed by an agent; (3) only runs have actual start and end times; (4) a due date belongs to a commitment, not to a run; (5) step order and dependence are separate properties.
- Provide an optional mapping file to BFO/IOF and DUL. Keep it out of the core file, so that ordinary users never meet terms such as "generically dependent continuant".
- For a general audience, DUL's wording (Plan, Task, Role, Action) is the closest match to everyday process language.

### Gaps
- I did not read the ISO/IEC 21838 texts. Their status in late 2026 is unchecked.
- UFO-C has no OWL file that I found; gUFO does not cover it.

## 4. Which supporting vocabularies should be reused?

### Takeaway
Reuse ORG, SKOS, OWL-Time and SHACL widely. Use DCAT for source documents, ODRL only for permission-style rules, and EPCIS or SOSA only where goods or sensors are involved. schema.org is good for publishing, not for the core model.

### Cited Findings

| Vocabulary | Namespace (checked in file) | Status and licence | Use for | Leaves out |
|---|---|---|---|---|
| W3C ORG | `http://www.w3.org/ns/org#` | Recommendation, 16 January 2014; PDDL 1.0 — [spec](https://www.w3.org/TR/vocab-org/), [file](https://www.w3.org/ns/org) | `Organization`, `OrganizationalUnit`, `Role`, `Post`, `Membership`, `Site`, `reportsTo`, `ChangeEvent` | Processes, tasks, duties, authority |
| SKOS | `http://www.w3.org/2004/02/skos/core#` | Recommendation, 18 August 2009 — [spec](https://www.w3.org/TR/skos-reference/) | Glossary, status lists, `prefLabel`/`altLabel`, `exactMatch`/`closeMatch` | Formal classes |
| OWL-Time | `http://www.w3.org/2006/time#` | Still a Candidate Recommendation Draft, 15 November 2022; CC BY 4.0 — [spec](https://www.w3.org/TR/owl-time/), [file](https://www.w3.org/2006/time) | `Instant`, `ProperInterval`, `Duration`, `before`, `intervalMeets`, `intervalOverlaps` | Repeating schedules (none in the class list) |
| SHACL | `http://www.w3.org/ns/shacl#` | Recommendation, 20 July 2017 — [spec](https://www.w3.org/TR/shacl/). Version 1.2 is a Working Draft, 17 December 2026 — [draft](https://www.w3.org/TR/shacl12-core/) | Checking data; `NodeShape`, `PropertyShape`, `severity`, `message` | Inference (core only) |
| DCAT 3 | `http://www.w3.org/ns/dcat#` | Recommendation, 22 August 2024; CC BY 4.0 — [spec](https://www.w3.org/TR/vocab-dcat-3/), [file](https://www.w3.org/ns/dcat.ttl) | Cataloguing source documents, logs and versions | Content of the documents |
| ODRL 2.2 | `http://www.w3.org/ns/odrl/2/` | Recommendation, 15 February 2018; W3C document terms — [spec](https://www.w3.org/TR/odrl-model/), [file](http://www.w3.org/ns/odrl/2/ODRL22.ttl) | `Policy`, `Permission`, `Prohibition`, `Duty`, `Constraint`, `assignee` | Business calculations and decision tables |
| SOSA | `http://www.w3.org/ns/sosa/` | Recommendation, 19 October 2017 — [spec](https://www.w3.org/TR/vocab-ssn/). New edition is a Working Draft, 4 December 2026 — [draft](https://www.w3.org/TR/vocab-ssn-2023/) | `Procedure`, `Observation`, `Actuation`, `usedProcedure`, `hasResult` | Roles, organizations; step structure is "outside the scope" |
| schema.org | `https://schema.org/` | Version 30.1, 15 September 2026; code under Apache-2.0 — [repository](https://github.com/schemaorg/schemaorg) | `HowTo`, `HowToStep`, `Action`, `Schedule` for web publishing | Link from an `Action` to the `HowToStep` it follows |
| EPCIS 2.0 | `https://ref.gs1.org/epcis/` | Vocabulary 2.0, 2021-09-30; repository active September 2026; GS1 terms, not a standard open licence — [file](https://raw.githubusercontent.com/gs1/EPCIS/master/Ontology/EPCIS.ttl), [licence](https://github.com/gs1/EPCIS/blob/master/LICENSE) | Events on physical goods: what, when, where, why | Services, office work, who performed it |
| CBV | `https://ref.gs1.org/cbv/` | Same as EPCIS — [file](https://raw.githubusercontent.com/gs1/EPCIS/master/Ontology/CBV.ttl) | 41 business steps (`BizStep-receiving`, `BizStep-inspecting`, and so on) | Steps outside supply chains |

- ORG separates four things often merged: `Role` ("the abstract role"), `Post` (a position that "exists independently of the person or persons filling it"), `Membership` (a link among agent, organization and role) and the agent. `org:Role` is a subclass of `skos:Concept`, and `org:ChangeEvent` of `prov:Activity` — [ORG file](https://www.w3.org/ns/org)
- schema.org `Action` has `agent`, `object`, `instrument`, `participant`, `result`, `startTime`, `endTime`, `error`, `actionStatus`, and the newer `actionProcess`. Status values are potential, active, completed and failed — [schema.org vocabulary file](https://schema.org/version/latest/schemaorg-current-https.ttl)
- EPCIS event classes are `ObjectEvent`, `AggregationEvent`, `AssociationEvent`, `TransactionEvent` and `TransformationEvent`; key properties are `eventTime`, `recordTime`, `bizStep`, `disposition`, `readPoint`, `bizLocation`, `bizTransactionList` — [EPCIS vocabulary file](https://raw.githubusercontent.com/gs1/EPCIS/master/Ontology/EPCIS.ttl)
- SOSA's new draft adds a general `sosa:Execution` class with `usedProcedure`, `startTime` and `endTime` — [SSN 2023 edition draft](https://www.w3.org/TR/vocab-ssn-2023/). The live namespace file still holds the 2017 terms and does not have it — [SOSA file](https://www.w3.org/ns/sosa/)

### Inferences
- Assign steps to `org:Role` or `org:Post`, never to a named person. This keeps the model valid when people change, and reduces personal data.
- Use two times from the EPCIS pattern in any event log: when it happened (`eventTime`) and when it was recorded (`recordTime`).
- Do not rely on `sosa:Execution` until the new edition is a Recommendation.
- Keep business rules as identified statements linked to the step they govern. Add ODRL only when the rule is truly "may, must, must not".

### Gaps
- I could not confirm schema.org's licence for the vocabulary text, only the repository's code licence.
- I did not review decision-rule standards such as DMN or SBVR; they were outside this scope.

## 5. What data models represent executions?

### Takeaway
The field is moving from one case per event (XES) to many objects per event (OCEL 2.0, OCED). OCEL 2.0 is the practical choice now; OCED is a proposed core model and was not a formal standard in the sources I found. Event knowledge graphs show how to put the same data in a property graph.

### Cited Findings

**XES (IEEE 1849)**
- IEEE 1849-2023 is the active version, published 8 September 2023, replacing the 2016 edition (search extract) — [IEEE](https://standards.ieee.org/ieee/1849/10907)
- A survey with 289 participants found that its single case is "very limiting", that it is "too complex", with many extensions rarely used, and that it is tied to an XML format — [OCED report](https://arxiv.org/pdf/2410.14495)

**OCEL 2.0**
- Formal model: events, objects, event types, object types, attributes; `E2O` (event, qualifier, object) and `O2O` (object, qualifier, object) relations; object attribute values that change over time — [OCEL 2.0 specification](https://arxiv.org/pdf/2403.01975)
- Exchange formats are SQLite, XML and JSON — [OCEL 2.0 specification](https://arxiv.org/pdf/2403.01975)
- "E2O relationship qualifiers describe in which role an object takes part in an event" — [OCEL 2.0 specification](https://arxiv.org/pdf/2403.01975)
- It leaves out, from its formal definition, any link to a process model, plan or step. An event type is just a string — [OCEL 2.0 specification](https://arxiv.org/pdf/2403.01975)

**OCED**
- Led by the IEEE Task Force on Process Mining since 2021 to design a successor to XES. The 2024 report says the current models should not be called a "standard" because they do not yet meet the requirements — [OCED report](https://arxiv.org/pdf/2410.14495)
- Core model: `event`, `time`, `event type`, `event attribute value`, `object`, `object type`, `object attribute value`, `object relation`, and a qualified `observes` relation. Suggested qualifiers are CREATE, MODIFY and DELETE, but they are not required — [OCED report](https://arxiv.org/pdf/2410.14495)
- An event is atomic: one point in time, no duration — [OCED report](https://arxiv.org/pdf/2410.14495)
- Reviewers said an earlier draft was both "not expressive enough" and "too complex", which "underlined the difficulty of striking the right balance" — [OCED report](https://arxiv.org/pdf/2410.14495)
- A February 2026 paper revision still describes standardization as in progress — [Latif and others](https://arxiv.org/pdf/2511.03351)

**RDF versions of event logs**
- **OCEDO** (Latif and others): classes `Event`, `Object`, `EventAttribute`, `ObjectAttribute`, `EventObject`, `ObjectRelation`; terms under `https://w3id.org/ocedo/core#`; ontology licence CC BY 4.0, repository MIT, last push 2025-11-28 — [OCEDO](https://w3id.org/ocedo/core); [repository](https://github.com/wu-semsys/ocedo)
- Caution: the file declares a different ontology IRI and preferred namespace (`https://w3id.org/semsys/ns/ocedo/core#`) from the one its terms use (checked) — [OCEDO](https://w3id.org/ocedo/core)
- **Ont-OCEL** has six classes and SPARQL templates for turning object-centric logs into classic logs — [Soltani and others](https://ceur-ws.org/Vol-3447/Text2KG_Paper_6.pdf)

**Event knowledge graph (Esser and Fahland)**
- Node labels `:Event`, `:Entity`, `:Log`, `:Class`; relationships `:CORR` (event to entity), `:DF` (directly follows, one per entity type), `:HAS` (log to event), `:REL` (entity to entity), and `:DF_C` between classes — [Esser and Fahland](https://arxiv.org/pdf/2005.14552)
- It drops the fixed case identifier. Each entity has its own path through the events, and a relation can be turned into an entity to study interactions — [Esser and Fahland](https://arxiv.org/pdf/2005.14552)
- Stated limits: no semantics for relations between entities, heavy reliance on domain knowledge when loading, loss of detail when an event has several entities of one type, and graph databases that were "significantly slower" than relational ones for this work — [Esser and Fahland](https://arxiv.org/pdf/2005.14552)

### Inferences
- Bridge needed: OCEL event → `prov:Activity` or an instant on it → `p-plan:Step`. Because an OCED or OCEL event has no duration, build one activity run from its start and end events; do not equate one event with one run.
- Map OCEL qualifiers to UFO-C's four participation kinds (create, change, use, end). That gives a short controlled list that OCED itself leaves open.
- The `:CORR` and `:DF` relations can be derived from timestamps and event-object links. Store the links as facts and compute "directly follows" when needed.
- Raw events may be too many for a document-based knowledge graph. Keep logs in OCEL and store only summaries and evidence links.

### Gaps
- I found no published mapping from OCEL 2.0 or OCED to PROV-O. The mapping above is mine and needs testing.
- I found no source confirming whether OCED entered a formal IEEE project in 2025 or 2026.

## 6. Which design patterns recur, and what competency questions do published ontologies use?

### Takeaway
Six patterns recur across sources with different names. The published competency questions are concrete and can be reused almost as they stand as acceptance tests.

### Cited Findings

**Patterns and where they appear**

| Pattern | Evidence |
|---|---|
| Definition versus run | `p-plan:Step`/`Activity` — [P-Plan](https://vocab.linkeddata.es/p-plan/p-plan.owl); `Activity-Spec`/`Activity` — [Enterprise Ontology](https://www.aiai.ed.ac.uk/project/enterprise/enterprise/ontology.html); `activity`/`activity_occurrence` — [PSL](https://www.w3.org/submissions/SWSF-SWSO/appendices/psl-swsl.html); `Task`/`Action` — [DUL](http://www.ontologydesignpatterns.org/ont/dul/DUL.owl); `OccurrenceKind`/`Occurrence` — [FIBO](https://raw.githubusercontent.com/edmcouncil/fibo/master/FND/DatesAndTimes/Occurrences.rdf) |
| Planned versus scheduled versus actual | `RecipeProcess`, `Commitment`, `EconomicEvent` — [Valueflows](https://codeberg.org/valueflows/pages/raw/branch/main/assets/all_vf.TTL); universal, appointment, occurrence — [UFO-C](https://nemo.inf.ufes.br/wp-content/papercite-data/pdf/grounding_software_domain_ontologies_in_the_unified_foundational_ontology__ufo___the_case_of_the_ode_software_process_ontology_2008.pdf) |
| Participation with a stated role | `prov:Association` with `hadRole` — [PROV-O](https://www.w3.org/ns/prov-o.ttl); E2O qualifier — [OCEL 2.0](https://arxiv.org/pdf/2403.01975); `gufo:Participation` — [gUFO](https://purl.org/nemo/gufo) |
| N-ary relation (a node stands for a link with several parts) | W3C note, 12 April 2006 — [Defining N-ary Relations](https://www.w3.org/TR/swbp-n-aryRelations/); `org:Membership` — [ORG](https://www.w3.org/ns/org) |
| State and transition | `Situation` before and after an event — [UFO-B](https://nemo.inf.ufes.br/wp-content/papercite-data/pdf/towards_ontological_foundations_for_the_conceptual_modeling_of_events_2013.pdf); `ChangeOfStatus` with `fromStatus`, `toStatus` — [PKO](https://w3id.org/pko); lifecycle stage and stage occurrence — [FIBO](https://raw.githubusercontent.com/edmcouncil/fibo/master/FND/Arrangements/Lifecycles.rdf) |
| Step that contains a process | `p-plan:MultiStep` with `isDecomposedAsPlan` — [P-Plan](https://vocab.linkeddata.es/p-plan/p-plan.owl) |

- P-Plan explains why a sub-process needs its own node: if plan A is placed directly in plan B, asking what comes before A gives mixed answers when A is also used elsewhere — [P-Plan specification](https://vocab.linkeddata.es/p-plan/index.html)

**Which elements published models share**
- Of 65 meta-models, only 11 elements appear in at least 25%: activity, atomic activity, compound activity, precondition, gateway, the three gateway kinds (AND, OR, XOR), actor, organization unit, and role — [Adamo and others, 2025](https://www.cambridge.org/core/product/CEF1E656083E50D7FC36C68DFB60D44B/core-reader)
- Goal, rule, value and capability are rare. Goal takes part in only about 3% of relations, although most modern definitions of a business process mention goals — [Adamo and others, 2025](https://www.cambridge.org/core/product/CEF1E656083E50D7FC36C68DFB60D44B/core-reader)

**Published competency questions**
- BBO has 22, collected from companies and literature. By topic: *Process:* "Which activities must precede a given activity?", "What is the duration of a given activity?", "When can the activity be started?", "What is the first/last activity of a given process?", "How many times should this activity be repeated?" *Agent:* "Who should/can perform a given activity?", "Who does a particular employee report to?" *Inputs and outputs:* "Which resources are required by an activity?", "Which resources are produced by a given activity?" *Place:* "Where the activity should be performed?" — [BBO competency questions](https://raw.githubusercontent.com/AminaANNANE/BBO_BPMNbasedOntology/master/Competency%20questions.txt)
- Annane and others collected 26 that add the execution side, such as "Who can perform/has performed a given activity?" and "What is the context (i.e., task\agent\resource\..) of a given anomaly?" — [ICAART 2020 paper](https://www.scitepress.org/Papers/2020/89787/89787.pdf)
- PKO's 54 add versions, sources and problems, for example "From which resource was a piece of information collected and associated to a procedure?" — [PKO paper](https://arxiv.org/pdf/2503.20634); the full list is in the [PKO repository](https://github.com/perks-project/pk-ontology/tree/master/requirements)
- Competency questions began with TOVE as the way to define an ontology's scope — [TOVE methodology](https://eil.mie.utoronto.ca/theory/enterprise-modelling/entmethod/). The Enterprise Ontology team disagreed on timing: "it may not be necessary to identify competency questions before building the ontology" — [AIAI, Edinburgh](https://www.aiai.ed.ac.uk/project/enterprise/enterprise/ontology.html)

### Inferences

**A small core that follows the evidence (my proposal, not a published model)**

| Proposed class | Meaning | Map to |
|---|---|---|
| Process | A versioned definition of repeatable work | `p-plan:Plan`, close to `pko:Procedure`, `dul:Workflow`, `iof:PlanSpecification` |
| Step | A unit of planned work; may contain a process | `p-plan:Step`, `p-plan:MultiStep`, `dul:Task` |
| Transition | A link between steps, with an optional condition and split or join kind | `pko:Transition` |
| Role | The abstract role that a step is assigned to | `org:Role` |
| Agent | A person, unit or software that acts | `prov:Agent` |
| Artifact | An input or output, at type level | `p-plan:Variable`; its instances are `prov:Entity` |
| Rule | A statement that governs a step | `odrl:Rule` where it fits |
| Goal | A desired state that a process serves | `dul:Goal`, `iof:ObjectiveSpecification` |
| Process run, Step run | One actual occurrence | `prov:Activity`, `pko:ProcedureExecution`, `pko:StepExecution` |
| Issue | A problem seen in a run | `pko:IssueOccurrence` |
| Source | The interview, document, log or recording that supports a claim | `prov:Entity`, `dcat:Resource` |

- `iof:` here stands for `https://spec.industrialontologies.org/ontology/construct/`. Use `skos:closeMatch` for most of these mappings. Reserve `rdfs:subClassOf` for PROV-O and P-Plan, whose definitions fit directly.
- Extra competency questions worth adding for a capture system, because I did not see them in the published samples: "Which source supports this step, and how was it captured?", "Where do the interview, the document and the log disagree?", "Which observed activities have no documented step?", "Which steps are never observed?", "Which steps could be automated, and what do they need?"
- RDF 1.2, which was still a Candidate Recommendation Draft on 16 November 2026 — [W3C](https://www.w3.org/TR/rdf12-concepts/) — may later simplify notes on links. Use explicit middle nodes for now, because they work in every tool.

### Gaps
- I read PKO's question examples in the paper, not the full spreadsheet of 54.
- I did not find a published, tested set of competency questions covering process capture from several sources at once.

## 7. What criticism exists?

### Takeaway
The criticism is well supported on three points: ontologies vanish after projects end, experts classify inconsistently under upper ontologies, and the most expressive logic has a very high worst-case cost. Evidence on real adoption by businesses is thin.

### Cited Findings
- **Availability.** Of nine popular process ontologies in 2020, only the Enterprise Ontology, PSL and IMAMO had a reachable formal version, plus BPMN's own meta-model — [ICAART 2020 paper](https://www.scitepress.org/Papers/2020/89787/89787.pdf)
- **Lack of agreement.** After decades of work there is still no commonly agreed process meta-model. The review's authors do not call for a single one; they want reference models with clear relations between them — [Adamo and others, 2025](https://www.cambridge.org/core/product/CEF1E656083E50D7FC36C68DFB60D44B/core-reader)
- **Weak evaluation.** Of 65 primary studies, only 14 reported some form of evaluation; 21 gave only illustrative examples — [Adamo and others, review preprint](https://arxiv.org/pdf/2011.09177)
- **Hard to use correctly.** Eight BFO experts sorted 46 everyday travel terms into BFO classes. Mean agreement with an expert panel was 51%, and agreement among raters was moderate (Fleiss' kappa 0.52) — [Stevens and others, 2018](https://arxiv.org/pdf/1810.05093)
- **Scope of upper ontologies.** DeBellis (2025) argues that BFO is not domain neutral. The argument rests on quantum physics, not business, so it has little bearing here — [IC3K 2025 paper](https://www.scitepress.org/publishedPapers/2025/137712/pdf/index.html)
- **Reasoning cost.** Consistency checking in full OWL 2 DL is N2EXPTIME-complete in the worst case. The EL and RL profiles are polynomial, and QL answers queries in LOGSPACE in the size of the data — [OWL 2 Profiles](https://www.w3.org/TR/owl2-profiles/)
- **Complexity hinders adoption of data standards too.** See the XES survey and OCED feedback in section 5 — [OCED report](https://arxiv.org/pdf/2410.14495)

### Inferences
- Keep the core to about a dozen classes. Of the 65 meta-models reviewed, only 11 elements were shared by a quarter, so a larger core has little support.
- Prefer SHACL checks to OWL axioms for data quality. OWL assumes that missing facts are unknown, so it does not report a step with no role as an error; SHACL does. If inference is needed, stay within the OWL 2 RL profile.
- Publish under a stable, resolvable IRI, with an open licence, and keep copies of what you depend on. BBO and SUPER show what happens otherwise.
- Do not ask people who capture processes to pick upper-ontology classes. Map once, centrally.

### Gaps
- I found no study that measures how many organizations use a process ontology in production.
- I found no source that explains why SUPER's ontologies were not adopted. Any reason would be a guess.
- I found no benchmark of reasoning over business process ontologies. The complexity results are worst cases, not measurements.

## Summary: candidates at a glance

This table restates checked facts from the sections above, with my recommendation in the last column. Sources are given in those sections.

| Candidate | Definition/run split | Licence | Last sign of life | Recommendation |
|---|---|---|---|---|
| PROV-O | Run only; plan is a placeholder | W3C | 2013, stable | Reuse |
| P-Plan | Yes | CC BY 4.0 | 2014 | Reuse |
| PKO 2.0.0 | Yes | CC BY 4.0 (paper said ShareAlike) | September 2026 | Reuse or map closely |
| OPMW 3.1 | Yes | CC BY-NC-SA 2.0 | 2014 | Learn from, do not import |
| BBO | No run | GPL-3.0 | 2019 | Learn from, do not import |
| PSL | Yes, but plan depends on run | ISO | Confirmed 2019 (search extract) | Learn from |
| SUPER family | COBRA yes, BPMO no | Unknown | Project ended 2009 | Historical |
| Valueflows 1.1.1 | Yes, three levels | CC BY-SA 4.0 | Not checked | Map for economic exchange |
| FIBO | Yes, in `Occurrences` | MIT | October 2026 | Map for finance |
| IOF Core | Yes | CC BY 4.0 | December 2026 | Optional mapping |
| DUL 4.6 | Yes | CC BY 4.0 | Not checked | Optional mapping |
| gUFO 1.0.0 | Types and events | CC BY 4.0 | October 2026 (repository) | Use as design guidance |
| W3C ORG | Not applicable | PDDL 1.0 | 2014, stable | Reuse |
| OCEL 2.0 | Run only | Not checked | Active site | Use as log format |

## What could not be verified

- **ISO and IEEE pages** refused automated access. The status of ISO 18629, ISO/IEC 15944-4, ISO/IEC 21838 and IEEE 1849 comes from search extracts only.
- **Licences not confirmed:** the schema.org vocabulary text, SKOS and SHACL files (no licence statement in the file), OCEL 2.0 schemas, and the SUPER ontologies.
- **Not opened:** ProvONE, EP-Plan, IMAMO, the Natschläger BPMN ontology, and the books by Dietz.
- **Absence claims** ("leaves out") come from reading class and property lists. An idea could be present under an unexpected name.
