---
id: 5ecaca28-514c-5c39-bc0e-1a2413e4e4e6
type: semantic
created: '2026-12-29T12:00:00Z'
modified: '2026-12-29T12:00:00Z'
title: Extraction from text is useful for a draft but needs checking
summary: With three examples, GPT-4o found process elements on a set of short texts with recall of 0.77
  and precision of 0.68.
namespace: _semantic/research
tags:
- business-process
- research-finding
ontology:
  '@type': OntologyReference
  id: research
  version: 0.1.2
entity:
  name: Extraction from text is useful for a draft but needs checking
  entity_type: research-finding
  entity_id: F-03
  statement: With three examples, GPT-4o found process elements on a set of short texts with recall of
    0.77 and precision of 0.68.
  evidence: A preprint on short, tidy texts. No scores on the same set were found for models released
    in 2025 or 2026.
relationships:
- type: relates-to
  target: urn:mif:e870fc88-dba5-5f9f-b6b9-d2e7e5788e1e
citations:
- '@type': Citation
  citationType: paper
  citationRole: supports
  title: Neuberger and others, 2024
  url: https://arxiv.org/html/2407.18540v1
  accessed: '2026-12-29'
  note: Preprint
temporal:
  validFrom: '2026-12-29T12:00:00Z'
  recordedAt: '2026-12-29T12:00:00Z'
provenance:
  sourceType: agent_inferred
  sourceRef: reports/Business process capture and modeling.md
  agent: claude-opus-5-6
---

# Extraction from text is useful for a draft but needs checking

With three examples, GPT-4o found process elements on a set of short texts with recall of 0.77 and precision of 0.68.

## Strength of the evidence

A preprint on short, tidy texts. No scores on the same set were found for models released in 2025 or 2026.

## What to do

Have a person check each extracted element against its quote.

## Relationships

- relates-to [Language models replace unusual processes with the usual one](urn:mif:e870fc88-dba5-5f9f-b6b9-d2e7e5788e1e)

## Citations

- [Neuberger and others, 2024](https://arxiv.org/html/2407.18540v1)
  - **Type**: paper
  - **Role**: supports
  - **Accessed**: 2026-12-29
  - **Note**: Preprint
