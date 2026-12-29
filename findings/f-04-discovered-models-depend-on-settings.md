---
id: d83872a8-5c7d-586e-b741-13a9baad18e2
type: semantic
created: '2026-12-29T12:00:00Z'
modified: '2026-12-29T12:00:00Z'
title: A process model discovered from a log depends on its settings
summary: No discovery algorithm was best on every measure across 24 real logs.
namespace: _semantic/research
tags:
- business-process
- research-finding
ontology:
  '@type': OntologyReference
  id: research
  version: 0.1.2
entity:
  name: A process model discovered from a log depends on its settings
  entity_type: research-finding
  entity_id: F-04
  statement: No discovery algorithm was best on every measure across 24 real logs.
  evidence: A benchmark read as a preprint copy of a journal article.
relationships:
- type: relates-to
  target: urn:mif:9c1bfc63-a596-5c40-b9f2-58748deb9543
citations:
- '@type': Citation
  citationType: paper
  citationRole: supports
  title: Augusto and others, benchmark of process discovery
  url: https://arxiv.org/pdf/1705.02288
  accessed: '2026-12-29'
temporal:
  validFrom: '2026-12-29T12:00:00Z'
  recordedAt: '2026-12-29T12:00:00Z'
provenance:
  sourceType: agent_inferred
  sourceRef: reports/Business process capture and modeling.md
  agent: claude-opus-5-6
---

# A process model discovered from a log depends on its settings

No discovery algorithm was best on every measure across 24 real logs.

## Strength of the evidence

A benchmark read as a preprint copy of a journal article.

## What to do

Store the log, time window, filter, and settings with every discovered model.

## Relationships

- relates-to [OCEL 2.0 is the practical log format, but it does not link events to documented steps](urn:mif:9c1bfc63-a596-5c40-b9f2-58748deb9543)

## Citations

- [Augusto and others, benchmark of process discovery](https://arxiv.org/pdf/1705.02288)
  - **Type**: paper
  - **Role**: supports
  - **Accessed**: 2026-12-29
