# Knowledge graph of business processes: method, construction, validation and evidence

Checked on 29 December 2026. The catalog of existing process ontologies is covered in another note.

**Evidence labels.** [PR] peer-reviewed. [WS] peer-reviewed workshop or doctoral paper, usually small. [PP] preprint, or a paper whose review status I could not confirm. [STD] standard or standards draft. [GUIDE] community guide or official documentation. [V] written by a vendor or by people who sell the method. [SNIP] seen only in a search result or abstract, not in the full text; treat as a lead. A paper can carry two labels.

**Main points for the designer**

1. Use a light, iterative ontology method (LOT for the life cycle, SAMOD for the inner loop) and turn every competency question into an automated query test.
2. Language models draft well and maintain poorly. Keep an expert review and automated checks.
3. Record provenance and validity time on each statement from the start. The W3C syntax for this, RDF 1.2, is not final, and neither is SHACL 1.2.
4. A graph helps with multi-hop, cross-document and "find everything affected" questions. It gives little or nothing on single-fact lookup, and a generic automatically extracted graph can do worse than keyword search on procedures.
5. Graphs and process repositories mostly decay for organizational reasons: no owner, no clear purpose, lost sponsorship, and no trigger to update.

## 1. Which ontology engineering methods are established, which suit a small team in version control, and what is known about language models?

### Takeaway
LOT plus SAMOD-style small iterations fits a small team best, because both are built on competency questions and tests, and LOT adds publication and maintenance. Language models now draft ontologies about as well as non-experts, but the evidence on maintenance is one study out of 49.

### Cited Findings

**Established methods**

| Method | What it contributes | Source |
|---|---|---|
| Ontology Development 101 (2001) | Steps from scope and competency questions, to reuse, terms, classes, properties, facets and instances. Its rules: "There is no one correct way to model a domain", development is "necessarily an iterative process", and the best solution depends on the application | [Noy and McGuinness](https://protege.stanford.edu/publications/ontology_development/ontology101.pdf) [GUIDE] |
| NeOn | Nine scenarios for ontology networks, with emphasis on reuse, re-engineering, merging, design patterns and restructuring, plus a glossary of activities. Aimed at collaborative, distributed work | [UPM NeOn page](https://oeg.fi.upm.es/index.php/en/methodologies/59-neon-methodology/index.html) [GUIDE] |
| eXtreme Design (XD) | A family of methods based on applying ontology design patterns: match a problem to a stored pattern, then specialize it | [NeOn deliverable D2.5.2](https://research-archive.stem.open.ac.uk/stemra-data/uploads/sites/136/2025/03/NeOn_2010_D252.pdf) [GUIDE] |
| SAMOD | Small iterative steps from a "motivating scenario" (short story plus examples), to informal competency questions, to a model that is always ready to use. It says quick iterative methods suit ontologies with a limited number of entities, while heavily structured methods remain valid for very complex enterprise projects | [Peroni, SAMOD](https://essepuntato.it/samod/) [GUIDE], from an [OWLED-ORE 2016 paper](https://w3id.org/people/essepuntato/papers/samod-owled2016.html) |
| Linked Open Terms (LOT) | Four activities: requirements specification, implementation, publication and maintenance. Implementation runs in sprints, each covering some requirements and producing a new version. Publication provides documentation and a machine-readable file from the same address. Maintenance uses an issue tracker | [LOT site](https://lot.linkeddata.es/) [GUIDE], paper at [doi:10.1016/j.engappai.2022.104755](https://doi.org/10.1016/j.engappai.2022.104755) [PR, not opened] |

- LOT has been used for procedures: the authors of the Procedural Knowledge Ontology used LOT, gathered requirements from three industrial use cases, wrote them as competency questions and facts, and had domain experts validate each question — [Carriero et al.](https://arxiv.org/pdf/2503.20634) [PP copy]
- Competency questions work as unit tests. The WHOW project turned them into SPARQL queries, ran them first on toy data to test the ontology, then ran the same queries on real data to validate the graph — [WHOW-KG](https://arxiv.org/pdf/2305.11051) [PP copy]
- A 2010 experiment found XD's main benefit was its focus on testing, which reduced some common mistakes — [Experimenting with eXtreme Design](https://link.springer.com/doi/10.1007/978-3-642-16438-5_9) [PR, SNIP]
- LOT is reported as applied in 18 projects — [LOT paper](https://doi.org/10.1016/j.engappai.2022.104755) [PR, SNIP]

**Tooling for version control**
- The Ontology Development Kit (ODK) maintains more than 70 ontologies, mostly biomedical. It standardizes the repository layout, separates source files from release files, and runs a test suite through continuous integration on each pull request — [Matentzoglu et al.](https://arxiv.org/pdf/2207.02056) [PP copy]

**Language models in ontology engineering**
- A systematic review accepted by the Semantic Web Journal covers 36 papers (2018 to May 2025) with 49 task-level studies: implementation 63.3%, requirements 24.5%, publication 10.2%, maintenance 2.0% (one study) — [Li, Garijo and Poveda-Villalón](https://semantic-web-journal.net/system/files/swj4039.pdf) [PR]; acceptance shown on the [journal page](https://www.semantic-web-journal.net/node/4039)
- The same review finds strengths in early stages (competency questions, axioms, documentation). It also finds shallow reasoning, invented facts that need expert correction, and studies whose tasks, data and metrics differ so much that results are often not comparable — [same review](https://semantic-web-journal.net/system/files/swj4039.pdf) [PR]
- In a test with ten ontologies, 100 competency questions and 29 user stories, OpenAI o1-preview with the "Ontogenia" prompt significantly outperformed novice engineers. Quality varied between runs. Errors included wrong inverse relations, wrong axioms and taxonomy mistakes, plus superfluous elements. The authors conclude that such models can "perform on par with non-experts" when carefully prompted — [Lippolis et al.](https://arxiv.org/pdf/2503.05388) [PP]
- NeOn-GPT, tested in four domains with GPT-4o, Mistral, Llama-4 and DeepSeek, produced relevant concepts and rich properties. It did not reliably match the size, depth or naming of expert ontologies. It verifies output by calling third-party tools and asking the model for repairs, and the authors say grounding and validation reduce bias and drift but cannot eliminate them — [Fathallah et al.](https://semantic-web-journal.net/system/files/swj4014.pdf) [PR, [accepted](https://www.semantic-web-journal.net/node/4014)]
- Model-generated ontologies show defects that older checkers were not designed for: semantic redundancy, hierarchy conflicts and odd property modeling. The authors released a detector, tested on two ontologies — [Lisena et al., Pitfalls in AI-Generated Ontologies](https://ceur-ws.org/Vol-4246/llms4kgoe-4.pdf) [WS]

### Inferences
- Suggested method for a small team in Git: (1) one short scenario per process area; (2) 10 to 30 competency questions, each with an identifier and an expected answer; (3) reuse check; (4) smallest model that answers the questions; (5) example data; (6) each question as a query test in continuous integration; (7) review through a pull request; (8) release with version and documentation. This combines LOT, SAMOD, WHOW and ODK practice. No source tested this exact combination.
- NeOn's scenario list is most useful as a checklist when deciding whether to reuse, extend or merge. Following it in full is likely too heavy here.
- Let a model propose competency questions, definitions, mappings and test queries. Do not let it approve its own hierarchy, disjointness, inverse or identity statements, because the reported errors cluster there.
- Use the competency question to limit growth: an element that no question uses is a candidate for removal. Lippolis et al. use this as their definition of "superfluous".

### Gaps
- I could not open the METHONTOLOGY paper (the archive blocked automated access), so I make no claim about it beyond its place among the methods [named by Lippolis et al.](https://arxiv.org/pdf/2503.05388).
- I found no controlled comparison of LOT, SAMOD, XD and NeOn on the same task, and none about small teams.
- I found no solid evidence on language models maintaining an ontology over time.

## 2. How are process knowledge graphs built from documents and event data, with identity, provenance and time?

### Takeaway
Event data has a well-developed graph model (event knowledge graphs, with a temporal extension). Document extraction works but is only moderately accurate, so each extracted statement needs its source, confidence, method and review state. RDF 1.2 and SHACL 1.2 will support statement-level metadata directly, but both are still drafts.

### Cited Findings

**Status of the W3C standards on 29 December 2026** (read from each document's header)

| Document | Status and date |
|---|---|
| [RDF 1.2 Concepts](https://www.w3.org/TR/rdf12-concepts/) | Candidate Recommendation Draft, 16 November 2026 |
| [RDF 1.2 Semantics](https://www.w3.org/TR/rdf12-semantics/) | Candidate Recommendation Draft, 17 December 2026 |
| [RDF 1.2 Turtle](https://www.w3.org/TR/rdf12-turtle/) | Working Draft, 18 December 2026 |
| [RDF 1.2 Schema](https://www.w3.org/TR/rdf12-schema/) | Working Draft, 23 November 2026 |
| [RDF 1.2 Primer](https://www.w3.org/TR/rdf12-primer/) | Group Note Draft, 4 December 2026 |
| [SPARQL 1.2 Query](https://www.w3.org/TR/sparql12-query/) | Working Draft, 22 December 2026 |
| [SHACL 1.2 Core](https://www.w3.org/TR/shacl12-core/) | Working Draft, 17 December 2026 |
| [SHACL 1.2 SPARQL extensions](https://www.w3.org/TR/shacl12-sparql/) | Working Draft, 19 November 2026 |
| [SHACL 1.2 rules document (SPARQL-RL)](https://www.w3.org/TR/shacl12-rules/) | Working Draft, 22 December 2026 |
| [SHACL 1.2 User Interfaces](https://www.w3.org/TR/shacl12-ui/) | Working Draft, 23 December 2026 |

- The versions still in force as Recommendations are [RDF 1.1](https://www.w3.org/TR/rdf11-concepts/) (2014), [SPARQL 1.1](https://www.w3.org/TR/sparql11-query/) (2013), [SHACL](https://www.w3.org/TR/shacl/) (2017) and [PROV-O](https://www.w3.org/TR/prov-o/) (2013) [STD]
- To leave Candidate Recommendation, RDF 1.2 Concepts needs RDF 1.2 Semantics and at least one concrete syntax to meet their own exit criteria — [RDF 1.2 Concepts](https://www.w3.org/TR/rdf12-concepts/) [STD]

**Provenance per statement**
- RDF 1.2 lets a triple be used as a "triple term", in the object position of another triple — [RDF 1.2 Concepts](https://www.w3.org/TR/rdf12-concepts/) [STD]
- A "reifier" then stands for a concrete circumstance of that statement and can carry dates, sources and so on. One statement can have several reifiers. The Primer says this can also express suggestions or disputed claims without asserting them — [RDF 1.2 Primer](https://www.w3.org/TR/rdf12-primer/) [STD]
- Named graphs group statements under one identifier, and the Primer shows the graph name standing for the source, with publisher and license attached to it — [RDF 1.2 Primer](https://www.w3.org/TR/rdf12-primer/) [STD]
- PROV describes the entities, activities and people involved in producing something, so that others can judge its quality and reliability — [PROV Overview](https://www.w3.org/TR/prov-overview/) [STD]
- Cost of each encoding: standard reification stores four statements per triple against two for RDF-star, and was slower on every engine tested (median 1.02 to 3.94 times). Named graphs ran at 0.74 to 1.74 times RDF-star, depending on engine — [SPARQLcirc, 2026](https://arxiv.org/pdf/2611.00128) [PP]
- Triplestore support for RDF-star was uneven in 2023, with problems in loading, parsing, correctness and speed across four engines — [StarBench](https://ceur-ws.org/Vol-3565/QuWeDa2023-paper4.pdf) [WS]. This predates the current RDF 1.2 drafts.

**Event data**
- Esser and Fahland model events, entities, event classes and per-entity "directly follows" relations in a labeled property graph. Events can belong to several entities at once, which avoids forcing one case identifier. The cost is more memory and longer loading than the XES log format — [Multi-Dimensional Event Data in Graph Databases](https://arxiv.org/pdf/2005.14552) [PP copy]
- A three-layer approach (source data, object-centric event data, domain meaning) uses a declared "semantic header" to generate the Cypher that builds the graph. Loading took from 0.5 minutes to 162.4 minutes on the public logs tested — [Swevels, Fahland and Montali](https://www.inf.unibz.it/~montali/papers/swevels-etal-ICPM23W-oced-ekg.pdf) [WS]
- Original event knowledge graphs did not handle attributes that change over time. Temporal event knowledge graphs add time-stamped snapshot nodes per entity, and an algorithm converts OCEL 2.0 logs to them — [Khayatbashi, Hartig and Jalali](https://arxiv.org/pdf/2406.07596) [PP, extended version]

**Documents**
- With language models, extracting activities, actors and relations from process descriptions matched or beat earlier methods on three datasets, by up to 8% F1 — [Neuberger et al.](https://arxiv.org/pdf/2407.18540) [PP copy]
- Ontology-guided extraction can follow the ontology and still be wrong. In the 2023 Text2KGBench baseline, for the Vicuna model across ten domains, average ontology conformance was 0.83 but average F1 was only 0.35. Hallucination rates averaged 0.17 for subjects, relations and objects alike. Newer models should do better, so read this as a warning about the metric and not as today's accuracy — [Text2KGBench](https://arxiv.org/pdf/2308.02357) [PP copy]
- Extraction can silently skip input. In a code study, a model-built graph missed 377 files (success rate 0.688 per file), while a deterministic parser built the graph in seconds — [Reliable Graph-RAG for Codebases](https://arxiv.org/pdf/2601.08773) [PP]
- A 2026 design for financial documents: extract in phases against a schema, validate candidates, then resolve entities in order of cost (exact, normalized, fuzzy, embedding, language model). Rules limit merges across time periods, and provenance is kept to the page. It scores the graph separately from the answers — [Sarin et al.](https://arxiv.org/pdf/2611.27835) [PP copy; the paper lists ICAIF 2026; authors work at an asset manager]

**Entity resolution**
- Matching each record pair on its own ignores consistency across records. Asking the model to select from candidates is often the most cost-effective strategy — [Match, Compare, or Select?](https://arxiv.org/pdf/2405.16884) [SNIP]

**Time**
- Bitemporal design keeps two timelines: when a fact was true, and when the system learned it. Zep stores four timestamps per edge (created and expired in the system, valid and invalid in the world). It closes an old edge instead of deleting it when a new one contradicts it — [Zep](https://arxiv.org/pdf/2501.13956) [PP, V]
- Zep uses a language model to detect the contradictions, and always prefers newer information — [Zep](https://arxiv.org/pdf/2501.13956) [PP, V]

### Inferences
- Minimum record per captured statement: identifier, subject, relation, object, source with exact location, capture method (interview, document, event log, desktop observation), who or what asserted it, confidence, review state, valid-from, valid-to, recorded-at, and superseded-by.
- Keep "how it should run", "how people say it runs" and "how logs show it runs" as separate, sourced claims. The differences are findings. "Newest wins" is unsafe here, because a new interview does not automatically outrank an approved procedure.
- Use named graphs (or one file per source or capture session) for batch provenance, and reifiers or explicit claim nodes only where a statement needs its own history. A claim node works in RDF 1.1, RDF 1.2 and property graphs, which protects the design while the drafts settle.
- Convert structured sources (BPMN files, event logs, system catalogs) with deterministic code. Use a model only for prose, and report coverage: which sources yielded nothing.

### Gaps
- I found no W3C date for RDF 1.2 or SHACL 1.2 becoming Recommendations.
- I found no published end-to-end evaluation that joins interviews, documents, event logs and desktop observation in one graph.
- I did not check which commercial databases support the December 2026 RDF 1.2 drafts.

## 3. Labeled property graph or RDF?

### Takeaway
Choose by need: RDF for shared identifiers, standard validation and exchange; property graphs for path queries, event analysis and developer familiarity. I found no neutral, peer-reviewed head-to-head for this use, so keep the source of truth independent of either.

### Cited Findings
- GQL was published as ISO/IEC 39075:2024 in April 2024 — [GQL Standards site](https://www.gqlstandards.org/) and [ISO/IEC JTC 1](https://jtc1info.org/slug/gql-database-language/) [STD]
- openCypher now describes its purpose as helping implementers move to GQL by adding GQL features step by step — [openCypher](https://opencypher.org/) [GUIDE]
- Conformance is partial in practice. Neo4j's manual (June 2026) lists "currently unsupported mandatory GQL features" alongside the supported ones — [Neo4j GQL conformance](https://neo4j.com/docs/cypher-manual/current/appendix/gql-conformance/) [V, GUIDE]
- Property graph schemas have been the weak point: "despite documented demand, schema support is limited", which led academics and vendors to propose PG-Schema — [PG-Schema](https://arxiv.org/pdf/2211.10962) [PP copy]
- RDF has standard validation (SHACL). A practitioner survey found users want SHACL support for property graphs too — [Jakubowski et al.](https://arxiv.org/pdf/2606.03502) [PP]
- The published event knowledge graph implementations cited in section 2 run on property graphs with Cypher — [Esser and Fahland](https://arxiv.org/pdf/2005.14552), [Swevels et al.](https://www.inf.unibz.it/~montali/papers/swevels-etal-ICPM23W-oced-ekg.pdf)
- The published BPMN question-answering experiment in section 5 runs on RDF, using model exports to a triplestore — [Dolha](https://ceur-ws.org/Vol-4313/kgmdse-paper4.pdf) [WS]

| Need | Better fit | Basis |
|---|---|---|
| Stable global identifiers, linking to outside vocabularies | RDF | RDF data model |
| Standard validation in continuous integration | RDF with SHACL | Final standard since 2017 |
| Metadata on relations | Property graph today; RDF 1.2 once final | Edge properties against draft triple terms |
| Paths, variants, "directly follows" analysis | Property graph | Event graph literature |
| Automatic inference | RDF with OWL or rules | Inference |
| Portable query language | SPARQL 1.1 is final and mature; GQL is final but conformance is partial | Status above |

### Inferences
- The table's "better fit" column is my judgment from the cited facts, not a measured result.
- For Markdown or JSON-LD records in Git, treat the files as the source of truth. Generate RDF from them for SHACL checks and, if needed, load a property graph for path analysis. Both databases can then be rebuilt.
- Avoid features that exist in only one model. Turning any relation that needs metadata into its own node keeps the conversion lossless.

### Gaps
- Most comparison pages I found are written by graph vendors, so I left their claims out.
- I did not read the ISO/IEC 39075 text, which is sold, and the ISO page could not be opened.

## 4. What does retrieval with graphs add over vector search alone?

### Takeaway
The best recent studies agree: graphs clearly help multi-hop and cross-document questions and add little or no value on simple lookup, at a much higher build cost. Several early headline gains shrink or vanish under fairer evaluation.

### Cited Findings

**The original claim**
- Microsoft's GraphRAG won 72 to 83% of comparisons on comprehensiveness and 62 to 82% on diversity against vector retrieval. The questions were broad "make sense of the whole corpus" questions, and a language model was the judge. Vector retrieval gave the most direct answers. Indexing one corpus took 281 minutes — [Edge et al.](https://arxiv.org/pdf/2404.16130) [PP, V]

**Independent comparisons**

| Study | Result for simple questions | Result for complex questions |
|---|---|---|
| [GraphRAG-Bench](https://arxiv.org/pdf/2506.05690), ICLR 2026 [PR] | Vector retrieval with reranking: 83.2% evidence recall, against 61.0% for Microsoft GraphRAG and 80.4% for HippoRAG (novels) | On complex reasoning: 64.5% for vector retrieval, against 87.9% for HippoRAG and 73.0% for Microsoft GraphRAG |
| [Han et al.](https://arxiv.org/pdf/2502.11371), KDD 2026 [PR] | NovelQA average: vector 57.1%, local GraphRAG 53.0%, global GraphRAG 39.2% | MultiHop-RAG overall: vector 67.0%, local GraphRAG 69.0%, HippoRAG2 70.3%, plain triples 41.2%. Time-related questions: vector 30.7%, local GraphRAG 50.6% |
| [RAGSearch](https://arxiv.org/pdf/2604.09666), April 2026 [PP] | Average gain from graphs +0.47 points | Average gain +27.23 points in one-shot retrieval |

- Cost: on MultiHop-RAG, building the index took 135 seconds for vectors, against 5,560 and 7,702 seconds for two graph methods. On LongBench-v2, total token use was 32.9 million against 220.6 million for HippoRAG2 — [Han et al.](https://arxiv.org/pdf/2502.11371) [PR]
- Prompts also grow: Microsoft GraphRAG's global mode reached about 40,000 tokens, while HippoRAG2 stayed near 1,000 — [GraphRAG-Bench](https://arxiv.org/pdf/2506.05690) [PR]

**Critical evaluations**
- Language model judges favor the first answer, favor longer answers, and change their minds between runs. Comparing a method with itself could shift win rates by over 30%. After correction, LightRAG's 72% to 28% win over plain retrieval became a slight loss, and most remaining gains were moderate, for example under 10% for the best method except against LightRAG — [Unbiased Evaluation Framework](https://arxiv.org/pdf/2506.06331) [PP]
- Han et al. confirm position bias. Against human-written reference summaries, community-based GraphRAG generally underperformed plain retrieval — [Han et al.](https://arxiv.org/pdf/2502.11371) [PR]

**With agents that search repeatedly**
- Agentic search narrows the gap but does not remove it on multi-hop questions. Moving a trained system from a 3B to a 7B model cut the average gap from 14.70 to 9.75 points. Graph methods were also more stable between runs — [RAGSearch](https://arxiv.org/pdf/2604.09666) [PP]
- On one biomedical dataset, a curated graph with no text search did badly (13.8% top-1 accuracy, against 69.7% for documents that included relation text). An autonomous agent with a single vector search tool did best overall. Better retrieval did not give proportionally better answers — [Is GraphRAG Needed?](https://arxiv.org/pdf/2606.25656) [WS, V: authors at Amazon and Cisco]

**Structured enterprise data**
- With GPT-4 and 43 questions on an insurance schema, accuracy rose from 16.7% on SQL alone to 54.2% over a knowledge graph. On the simplest quadrant it was 25.5% against 71.1% — [Sequeda, Allemang and Jacob](https://arxiv.org/pdf/2311.07509) [PP copy, V: data.world]
- Adding an ontology-based query check and repair raised this to 72.55%, with 8% "I don't know" and a 20% error rate — [follow-up](https://arxiv.org/pdf/2405.11706) [PP, V]

**Impact analysis**
- In requirements engineering, a dependency graph raised F1 from 77% to 81% inside a language model pipeline. The full pipeline reached 87% recall and 76.3% precision on three automotive systems — [DRILS](https://arxiv.org/pdf/2610.33920) [PP]
- On 15 code architecture questions, a parser-built graph answered 15 correctly, a model-built graph 13, and vector search 6. Cost relative to vector search was about 2.25 times and 19.75 times. On another repository the parser-built graph only tied with vector search — [Reliable Graph-RAG for Codebases](https://arxiv.org/pdf/2601.08773) [PP, very small test]

### Inferences
- Route by question type. Use text search for "what does step 4 say?" and graph queries for "which processes use this system, form or role?", "what changes if this rule changes?" and "where do the approved and observed versions differ?"
- The strongest case for a process graph is completeness: an impact question needs all affected items, and top-k search returns a sample. The evidence is from neighboring fields (code, requirements), not from business processes.
- Put relation text into the searchable documents. In the study above this simple step gave much of the benefit.
- Before investing, run a local test: 30 to 50 real questions with known answers, comparing keyword, vector, graph and combined retrieval, with cost recorded and answers in random order if a model judges them.

### Gaps
- I found no benchmark of business process impact analysis that compares graph with vector retrieval.
- Published figures use different models, metrics and data, so numbers must not be compared across studies.

## 5. What exists for business processes, enterprise architecture and procedures, including with agents?

### Takeaway
Early work shows agents can query process graphs accurately on small, clean models, and that compiling a procedure into an explicit graph improves compliance. Generic GraphRAG performs poorly on procedures; structure designed for procedures performs better.

### Cited Findings

**Business processes**
- A 2026 experiment let an agent (Codex) query BPMN models stored as RDF, through GraphDB's MCP server. Macro-averaged precision, recall and F1 were between 92.7% and 97.7% across three runs. By category, fully correct structured answers were 23 of 27 (elements), 13 of 18 (order and routes), 60 of 69 (resources and performance), 20 of 24 (documents), 15 of 15 (communication) and 10 of 12 (weaknesses) — [Dolha](https://ceur-ws.org/Vol-4313/kgmdse-paper4.pdf) [WS: one synthetic repository, one agent]
- Its errors are useful design input. The agent missed nested sub-processes and steps in another participant's pool. It dropped facts it had already retrieved. It never asked for clarification although told to. More tool calls did not give fuller answers — [same paper](https://ceur-ws.org/Vol-4313/kgmdse-paper4.pdf) [WS]
- Related doctoral work reports early results suggesting a benefit from RDF process graphs over standard BPMN XML as model context — [Dolha, ER 2025](https://ceur-ws.org/Vol-4099/ER25_DC_dolha.pdf) [WS, preliminary]
- A modeling tool for governance between organizations extends BPMN and exposes models to graphs and agents — [Grigorovici and Buchmann](https://ceur-ws.org/Vol-4352/paper30.pdf) [WS, demo]

**Enterprise architecture and strategy**
- ArchiMate models can be converted to an enterprise architecture knowledge graph and enriched with graph measures to find design "smells". It is an open-source plugin for the Archi tool, shown on one case and not yet tested for usefulness in practice — [Glaser et al., EDOC 2022](https://repositum.tuwien.at/bitstream/20.500.12708/136173/1/Glaser-2022-Model-Based%20Construction%20ofEnterprise%20Architecture%20Knowledge%20G...-am.pdf) [PR]
- When mapping domain concepts to ArchiMate elements, ChatGPT-4o was more consistent than human experts but still varied, and reliability fell on harder tasks. The authors conclude that human modelers must validate results — [Reitemeyer and Fill](https://arxiv.org/pdf/2501.03566) [PP copy]
- A business strategy GraphRAG scored slightly above vector retrieval on completeness (3.88 against 3.73) and usefulness (4.26 against 4.11). The model with no retrieval scored highest on accuracy (4.17), but with almost no grounding in the sources — [Ghizzota et al.](https://ceur-ws.org/Vol-4364/paper82.pdf) [WS]

**Procedures and agents**
- On 800 documents and 1,000 queries in four industries, general graph methods did worse than keyword search at finding the right procedure. In the data center set, top-1 accuracy was 0.28 for BM25, 0.16 for GraphRAG and 0.20 for HippoRAG 2. A method with separate entity, cause and flow graphs plus a "procedure card" reached 0.40 — [SOPRAG](https://arxiv.org/pdf/2602.01858) [PP, benchmark built by the authors]
- AutoSOP compiles a procedure offline into a workflow graph. A rule engine then controls which step runs, and the agent only interprets language and gathers inputs. It reports 81.3% against 61.0% for the best baseline on RuleArena, and gains of 20.0 to 28.7 points on FlowBench — [NeurIPS 2026 workshop poster](https://neurips.cc/virtual/2026/160091) [WS, abstract only]
- SOP-Bench has over 2,000 tasks from expert-written procedures in 12 domains. The best success rates ranged from 57% to 100% by domain, and newer models did not always do better — [SOP-Bench, KDD 2026](https://arxiv.org/pdf/2506.08119) [PR, V: Amazon]
- SAGE turns procedures into dialogue graphs to test 27 models. It reports an "execution gap": models classify the user's intent correctly but then fail to act correctly — [SAGE](https://arxiv.org/pdf/2604.09285) [PP copy]

### Inferences
- For automation, the graph should hold the approved flow, conditions, roles, inputs, outputs and stop points, and a deterministic engine should enforce the order. The agent fills gaps in language, not in control.
- Model containment, participant boundaries and "calls sub-process" as explicit relations. Give agents ready-made queries for "all steps including nested ones" and "all steps across participants", because agents failed at exactly these.
- Create a short, searchable card per procedure (purpose, trigger, owner, conditions of use) as the entry point before graph traversal.

### Gaps
- I found no independent field study showing business results (time, cost, errors) from a process knowledge graph in production.
- I found no evaluation of agents over graphs that mix modeled processes and event logs.

## 6. Which quality measures and checks apply?

### Takeaway
Combine four automated layers: shape validation, logical consistency, competency question tests and freshness checks. Treat general scores such as OQuaRE as trends at most, not as release gates.

### Cited Findings
- A widely used survey of knowledge graphs groups quality into accuracy (syntactic, semantic, timeliness) and coverage, among other dimensions. It splits completeness into schema, property, population and linkability completeness. It warns that a graph can be accurate now and become outdated without update procedures — [Hogan et al., Knowledge Graphs](https://arxiv.org/pdf/2003.02320) [PP copy]

**Shapes**
- A survey with 94 responses (December 2024 to March 2025) found validation widely valued for data quality. Common complaints were weak documentation, tools and performance. Of the respondents, 67% validate graphs that change, and many must adjust shapes by hand when the graph changes — [Jakubowski et al.](https://arxiv.org/pdf/2606.03502) [PP]
- The SHACL 1.2 draft adds features that fit this use: `sh:reifierShape` and `sh:reificationRequired` (check the metadata on a statement), `sh:uniqueValuesFor`, severities per constraint, and `sh:agentInstruction` and `sh:intent` (guidance attached to shapes) — [SHACL 1.2 Core](https://www.w3.org/TR/shacl12-core/) [STD, draft]

**Pitfalls**
- OOPS! lists 41 pitfalls graded critical, important or minor. Critical examples are cycles in the class hierarchy, wrong inverse, transitive or equivalent relations, and several domains or ranges on one property — [OOPS! catalog](https://oops.linkeddata.es/catalogue.jsp) [GUIDE]
- A study of 406 ontologies found only minor differences between novice, random and well-known ontologies. The most common pitfalls were missing annotations and missing domains and ranges — [Keet, Suárez-Figueroa and Poveda-Villalón](https://www.scitepress.org/Papers/2013/45179/45179.pdf) [PR]. A low count therefore does not show a good ontology.
- Lippolis et al. report only critical OOPS! issues, because the others are not certain to be real flaws — [Lippolis et al.](https://arxiv.org/pdf/2503.05388) [PP]

**OQuaRE and similar metrics**
- Metrics that have been proposed for ontology quality sometimes conflict or are described inconclusively. The authors tried to consolidate OQuaRE's scattered documentation — [Reiz and Sandkuhl](https://doi.org/10.5220/0011077200003179) [PR, SNIP]

**Checking the graph apart from the answers**
- Final answer accuracy cannot show whether an error came from construction, retrieval, reasoning or wording. One design scores the graph on seven weighted dimensions with two hard gates before any question answering — [Sarin et al.](https://arxiv.org/pdf/2611.27835) [PP copy]

### Inferences
Suggested checks. The set and the gate levels are mine, built from the sources above:

| Check | Example for processes | Gate |
|---|---|---|
| Shape | Every process has one owner, a trigger, an outcome and a source | Block |
| Reference | Every link points to an existing, current item | Block |
| Consistency | No activity is also a role; no cycle in "part of" | Block |
| Flow | Every step is reachable and leads to an end; every branch has a condition | Block, with recorded exceptions |
| Competency questions | Each question returns its expected answer on test data | Block |
| Provenance | Every statement has a source and capture method | Block |
| Completeness | Share of processes with roles, systems, inputs, outputs, controls | Report trend |
| Freshness | Days since last confirmation, against a limit set by risk | Warn, then mark as stale |
| Agreement | Share of statements confirmed by two capture methods | Report trend |
| Pitfalls | Critical OOPS! items, plus the new checks for model-generated ontologies | Review |

- SHACL checks what is present and well-formed. It cannot tell that a recorded step is false. Only confirmation by a person or by event data can.
- Write shapes against SHACL 2017 now, and isolate any 1.2 feature.

### Gaps
- I found no study linking OQuaRE or OOPS! scores to success in use.
- I found no published threshold for how old a process description may be before it is unreliable.

## 7. Which governance practices work?

### Takeaway
The OBO Foundry rules are the most concrete tested model: permanent identifiers, meanings that never change, dated releases that stay available, and deprecation with a pointer to the replacement. They fit well with pull request review.

### Cited Findings
- **Identifiers.** Each OBO identifier belongs to one term only, maps one-to-one to a web address, and should keep resolving to useful information — [OBO ID policy](https://obofoundry.org/id-policy.html) [GUIDE]
- **Stable meaning.** A definition must always denote the same things. If a change would alter what the term refers to, create a new term with a new identifier. Edits for clarity or grammar are allowed — [OBO term stability](https://obofoundry.org/principles/fp-019-term-stability.html) [GUIDE]
- **Versioning.** Each official release must have its own version address, and users must be able to retrieve unaltered copies indefinitely — [OBO versioning](https://obofoundry.org/principles/fp-004-versioning.html) [GUIDE]. A date (YYYY-MM-DD, preferred) or a numbered scheme such as semantic versioning is accepted — [same page](https://obofoundry.org/principles/fp-004-versioning.html).
- **Deprecation.** Developers should say how to handle a deprecated term, with an exact replacement or alternatives — [OBO term stability](https://obofoundry.org/principles/fp-019-term-stability.html) [GUIDE]. Before retiring a term, check where it is used, notify affected groups, and replace it in any definitions that rely on it. Some projects announce a date in advance — [OBO Academy](https://oboacademy.github.io/obook/howto/obsolete-term/) [GUIDE]
- **Change review.** ODK encourages pull requests that are tested automatically before a change is applied, and documentation deployed with the ontology — [ODK](https://arxiv.org/pdf/2207.02056) [PP copy]
- **FAIR.** The principles ask for globally unique and persistent identifiers, rich metadata that includes the identifier, and registration in a searchable resource — [GO FAIR](https://www.go-fair.org/fair-principles/) [GUIDE]
- **FAIR for ontologies.** Common faults are missing definitions, addresses that do not resolve, no versioning, and missing examples and diagrams — [Garijo and Poveda-Villalón](https://arxiv.org/pdf/2003.13084) [PP copy]
- A gap analysis against LOT found no FAIR guidelines at all for requirements specification, and gaps in reuse, evaluation, documentation and maintenance — [Poveda-Villalón et al., FOAM 2024](https://utwente.nl/en/eemcs/fois2024/resources/papers/poveda-villalon-et-al-ontology-engineering-and-the-fair-principles.pdf) [WS]
- FOOPS! scores an ontology against FAIR indicators automatically — described in [Lisena et al.](https://ceur-ws.org/Vol-4246/llms4kgoe-4.pdf) [WS]

### Inferences
- Separate three version lines: the ontology, the shapes and the process content. A process change should not force an ontology release.
- Use identifiers with no meaning in them, or at least never derive them from a department or system name, since both change.
- Suggested ontology change classes: patch (wording), minor (new optional element), major (removed element, new required field, changed meaning). A changed meaning always gets a new identifier. For a major change, ship a migration and rerun all competency questions.
- Two approvals suit two kinds of change: the process owner approves content, and the ontology steward approves the model.
- FAIR does not mean public. An organization can apply it inside its own network with access control.

### Gaps
- I found no study measuring which governance practices reduce decay. The evidence is long use in the biomedical community, not experiments.

## 8. Why do knowledge graph and process repository projects fail or decay?

### Takeaway
The documented reasons are mostly social: unclear purpose, over-building, lost sponsorship, disputed terms and no route to daily use. For process models, change goes unnoticed because nothing triggers an update. The research base is thin and mostly qualitative.

### Cited Findings

**Knowledge graphs** (19 practitioners, interviews) — [Li et al., Knowledge Graphs in Practice, IEEE TVCG 2023](https://arxiv.org/pdf/2304.01311) [PR]
- When the desired outcome is unclear, builders overcomplicate the graph until it is unsustainable, analysts struggle to deliver insight, users see no benefit, and the organization does not adopt it.
- One participant, on a failed project: "The reason for failure was more political. You need funding and resources from leadership, but the interest died out."
- Another participant noted that people use one word for several meanings, such as "profit".
- Shared challenges were difficult querying, poor data quality, mismanaged provenance, inconsistent schemas and no organizational standard.
- Creating a reliable schema could take several months, which halted development of the graph.
- Node-link diagrams worked poorly for end users, who needed views made for their domain.

**Process repositories**
- A four-organization study (21 participants) defined sustained use as continued regular use for a year or more, with a growing user group. Factors with a positive influence included the model's structure, user motivation, and management support and example — [Process model sustained use](https://kodu.ut.ee/~dumas/pubs/ProcessModelSustainedUse.pdf) [PP copy; small qualitative sample]
- Organizations struggle to update process models because they lack event data showing that the process changed. The authors propose watching the entities a model depends on (in three entity groups), derived from 25 processes and tried on 85 existing models — [Business Process Management Journal, 2024](https://doi.org/10.1108/BPMJ-11-2023-0863) [PR, abstract only]

**Knowledge management in general**
- A review of five failed projects groups causes into technology, culture, content and project management — [Chua and Lam, 2005](https://doi.org/10.1108/13673270510602737) [PR, abstract only]

**Quality of the graph limits its value**
- GraphRAG performance falls when the graph is sparse or lacks relevant connections — [Ghizzota et al.](https://ceur-ws.org/Vol-4364/paper82.pdf) [WS]

### Inferences

| Cause of decay | Design response |
|---|---|
| Unclear purpose | Start from the competency questions of one real use case |
| Over-building | Remove elements that no question or automation uses |
| Sponsor leaves | Tie each area to a named owner and a visible running use |
| Terms disputed | Allow several labels per concept and record who uses which |
| No trigger to update | Watch linked roles, systems, forms and rules, and open a review when one changes |
| Hard to use | Give people documents, cards and answers, not a raw graph view |
| Manual upkeep | Rebuild from sources and compare; ask people only about differences |

- The graph can serve its own upkeep: since it knows which processes depend on a system or rule, a change there can create the review task. The 2024 journal framework points the same way, but I found no test of this in a knowledge graph.

### Gaps
- I found no reliable failure rate for enterprise knowledge graph projects. A vendor page repeats a claim that under 15% pass the pilot stage. I could not trace its source, so it should not be used.
- I found no long-term study that measures how fast a process repository goes out of date.

## 9. What could not be verified

- METHONTOLOGY's own paper, the full LOT journal article, the full XD experiment and the full OQuaRE review were not opened.
- The two journal papers from 2005 and 2024 in section 8, and AutoSOP, were read as abstracts only.
- "PP copy" means I read an open-access copy. The work may also have a peer-reviewed version, which I did not confirm.
- Figures from preprints and vendors (marked PP and V) have not been independently replicated as far as I found.
