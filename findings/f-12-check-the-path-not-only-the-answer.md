---
id: cfc88042-5166-5527-9aca-ae25e9ef4fb1
type: semantic
created: '2026-12-29T12:00:00Z'
modified: '2026-12-29T12:00:00Z'
title: A correct answer can hide a skipped procedure
summary: On one customer-checking task, 31 to 49 percent of correct answers skipped the procedure when
  the whole procedure was given in the prompt.
namespace: _semantic/research
tags:
- business-process
- research-finding
ontology:
  '@type': OntologyReference
  id: research
  version: 0.1.2
entity:
  name: A correct answer can hide a skipped procedure
  entity_type: research-finding
  entity_id: F-12
  statement: On one customer-checking task, 31 to 49 percent of correct answers skipped the procedure
    when the whole procedure was given in the prompt.
  evidence: A preprint with an Amazon co-author, on one task.
relationships:
- type: relates-to
  target: urn:mif:7ad6c0ac-4b96-554e-a6da-064b51cb2efb
citations:
- '@type': Citation
  citationType: paper
  citationRole: supports
  title: One Step at a Time, 2026
  url: https://arxiv.org/abs/2610.07817
  accessed: '2026-12-29'
  note: Preprint with an Amazon co-author
temporal:
  validFrom: '2026-12-29T12:00:00Z'
  recordedAt: '2026-12-29T12:00:00Z'
provenance:
  sourceType: agent_inferred
  sourceRef: reports/Business process capture and modeling.md
  agent: claude-opus-5-6
---

# A correct answer can hide a skipped procedure

On one customer-checking task, 31 to 49 percent of correct answers skipped the procedure when the whole procedure was given in the prompt.

## Strength of the evidence

A preprint with an Amazon co-author, on one task.

## What to do

Give each test case an expected path as well as an expected result, and let code control order, permissions, and commits.

## Relationships

- relates-to [Exact tools, thresholds, and edge cases help agents more than stronger wording](urn:mif:7ad6c0ac-4b96-554e-a6da-064b51cb2efb)

## Citations

- [One Step at a Time, 2026](https://arxiv.org/abs/2610.07817)
  - **Type**: paper
  - **Role**: supports
  - **Accessed**: 2026-12-29
  - **Note**: Preprint with an Amazon co-author
