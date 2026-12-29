---
id: d73ece5d-7eda-52d8-bc14-b2ca20061117
type: semantic
created: '2026-12-29T12:00:00Z'
modified: '2026-12-29T12:00:00Z'
title: No field trial of the whole chain was found
summary: No study was found that goes from captured process, to structured record, to automation in use,
  with results.
namespace: _semantic/research
tags:
- business-process
- research-finding
ontology:
  '@type': OntologyReference
  id: research
  version: 0.1.2
entity:
  name: No field trial of the whole chain was found
  entity_type: research-finding
  entity_id: F-15
  statement: No study was found that goes from captured process, to structured record, to automation in
    use, with results.
  evidence: An absence in this search, which does not prove that none exists.
relationships:
- type: relates-to
  target: urn:mif:a290505e-31d5-50a6-b7c7-86cbe24895aa
- type: relates-to
  target: urn:mif:cfc88042-5166-5527-9aca-ae25e9ef4fb1
citations:
- '@type': Citation
  citationType: paper
  citationRole: background
  title: Agentic BPM manifesto, 2026
  url: https://arxiv.org/html/2603.18916v3
  accessed: '2026-12-29'
  note: A research agenda that calls for empirical work
temporal:
  validFrom: '2026-12-29T12:00:00Z'
  recordedAt: '2026-12-29T12:00:00Z'
provenance:
  sourceType: agent_inferred
  sourceRef: reports/Business process capture and modeling.md
  agent: claude-opus-5-6
---

# No field trial of the whole chain was found

No study was found that goes from captured process, to structured record, to automation in use, with results.

## Strength of the evidence

An absence in this search, which does not prove that none exists.

## What to do

Treat the recommended method as a proposal, and test it on one process with pass marks set in advance.

## Relationships

- relates-to [No single capture method finds a whole process](urn:mif:a290505e-31d5-50a6-b7c7-86cbe24895aa)
- relates-to [A correct answer can hide a skipped procedure](urn:mif:cfc88042-5166-5527-9aca-ae25e9ef4fb1)

## Citations

- [Agentic BPM manifesto, 2026](https://arxiv.org/html/2603.18916v3)
  - **Type**: paper
  - **Role**: background
  - **Accessed**: 2026-12-29
  - **Note**: A research agenda that calls for empirical work
