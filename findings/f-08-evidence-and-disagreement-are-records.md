---
id: 614dfed2-f19f-5e88-bfd2-67257acc49cf
type: semantic
created: '2026-12-29T12:00:00Z'
modified: '2026-12-29T12:00:00Z'
title: Evidence, and disagreement between sources, need records of their own
summary: What a rule says, what people say, and what a log shows are different claims. In the nursing
  study, one apparent conflict was a condition that applied only to one group of drugs.
namespace: _semantic/research
tags:
- business-process
- research-finding
ontology:
  '@type': OntologyReference
  id: research
  version: 0.1.2
entity:
  name: Evidence, and disagreement between sources, need records of their own
  entity_type: research-finding
  entity_id: F-08
  statement: What a rule says, what people say, and what a log shows are different claims. In the nursing
    study, one apparent conflict was a condition that applied only to one group of drugs.
  evidence: The example is from a peer-reviewed study. The record design is a proposal, and no standard
    vocabulary for the causes of disagreement was found.
relationships:
- type: relates-to
  target: urn:mif:a290505e-31d5-50a6-b7c7-86cbe24895aa
- type: relates-to
  target: urn:mif:e870fc88-dba5-5f9f-b6b9-d2e7e5788e1e
citations:
- '@type': Citation
  citationType: paper
  citationRole: supports
  title: Christov and others, 2016
  url: https://web.cs.umass.edu/publication/docs/2016/UM-CS-2016-013.pdf
  accessed: '2026-12-29'
temporal:
  validFrom: '2026-12-29T12:00:00Z'
  recordedAt: '2026-12-29T12:00:00Z'
provenance:
  sourceType: agent_inferred
  sourceRef: reports/Business process capture and modeling.md
  agent: claude-opus-5-6
---

# Evidence, and disagreement between sources, need records of their own

What a rule says, what people say, and what a log shows are different claims. In the nursing study, one apparent conflict was a condition that applied only to one group of drugs.

## Strength of the evidence

The example is from a peer-reviewed study. The record design is a proposal, and no standard vocabulary for the causes of disagreement was found.

## What to do

Use evidence-item and source-disagreement records. Do not let the newest source win by default.

## Relationships

- relates-to [No single capture method finds a whole process](urn:mif:a290505e-31d5-50a6-b7c7-86cbe24895aa)
- relates-to [Language models replace unusual processes with the usual one](urn:mif:e870fc88-dba5-5f9f-b6b9-d2e7e5788e1e)

## Citations

- [Christov and others, 2016](https://web.cs.umass.edu/publication/docs/2016/UM-CS-2016-013.pdf)
  - **Type**: paper
  - **Role**: supports
  - **Accessed**: 2026-12-29
