---
id: 76f5a0b5-11f7-5a0b-8ce9-2c0a89276ded
type: semantic
created: '2026-12-29T12:00:00Z'
modified: '2026-12-29T12:00:00Z'
title: A definition, planned work, and an observed run are three different things
summary: PROV-O records what happened and leaves the content of plans to others. P-Plan adds planned steps.
  Work on foundational ontologies treats a scheduled action as a commitment, not as an action.
namespace: _semantic/research
tags:
- business-process
- research-finding
ontology:
  '@type': OntologyReference
  id: research
  version: 0.1.2
entity:
  name: A definition, planned work, and an observed run are three different things
  entity_type: research-finding
  entity_id: F-07
  statement: PROV-O records what happened and leaves the content of plans to others. P-Plan adds planned
    steps. Work on foundational ontologies treats a scheduled action as a commitment, not as an action.
  evidence: The vocabularies and the paper were read. Applying them to MIF is a design choice.
relationships:
- type: relates-to
  target: urn:mif:9c1bfc63-a596-5c40-b9f2-58748deb9543
- type: relates-to
  target: urn:mif:abb9d1b0-7e81-5d75-be09-b1b3831d336e
citations:
- '@type': Citation
  citationType: specification
  citationRole: supports
  title: PROV-O
  url: https://www.w3.org/TR/prov-o/
  accessed: '2026-12-29'
- '@type': Citation
  citationType: specification
  citationRole: supports
  title: P-Plan
  url: https://vocab.linkeddata.es/p-plan/index.html
  accessed: '2026-12-29'
- '@type': Citation
  citationType: paper
  citationRole: supports
  title: Guizzardi and others, 2008
  url: https://nemo.inf.ufes.br/wp-content/papercite-data/pdf/grounding_software_domain_ontologies_in_the_unified_foundational_ontology__ufo___the_case_of_the_ode_software_process_ontology_2008.pdf
  accessed: '2026-12-29'
temporal:
  validFrom: '2026-12-29T12:00:00Z'
  recordedAt: '2026-12-29T12:00:00Z'
provenance:
  sourceType: agent_inferred
  sourceRef: reports/Business process capture and modeling.md
  agent: claude-opus-5-6
---

# A definition, planned work, and an observed run are three different things

PROV-O records what happened and leaves the content of plans to others. P-Plan adds planned steps. Work on foundational ontologies treats a scheduled action as a commitment, not as an action.

## Strength of the evidence

The vocabularies and the paper were read. Applying them to MIF is a design choice.

## What to do

Use process-definition, work-commitment, and process-run as separate records.

## Relationships

- relates-to [OCEL 2.0 is the practical log format, but it does not link events to documented steps](urn:mif:9c1bfc63-a596-5c40-b9f2-58748deb9543)
- relates-to [Use a small core and map it to outside vocabularies](urn:mif:abb9d1b0-7e81-5d75-be09-b1b3831d336e)

## Citations

- [PROV-O](https://www.w3.org/TR/prov-o/)
  - **Type**: specification
  - **Role**: supports
  - **Accessed**: 2026-12-29
- [P-Plan](https://vocab.linkeddata.es/p-plan/index.html)
  - **Type**: specification
  - **Role**: supports
  - **Accessed**: 2026-12-29
- [Guizzardi and others, 2008](https://nemo.inf.ufes.br/wp-content/papercite-data/pdf/grounding_software_domain_ontologies_in_the_unified_foundational_ontology__ufo___the_case_of_the_ode_software_process_ontology_2008.pdf)
  - **Type**: paper
  - **Role**: supports
  - **Accessed**: 2026-12-29
