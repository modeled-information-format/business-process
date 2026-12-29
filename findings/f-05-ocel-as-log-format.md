---
id: 9c1bfc63-a596-5c40-b9f2-58748deb9543
type: semantic
created: '2026-12-29T12:00:00Z'
modified: '2026-12-29T12:00:00Z'
title: OCEL 2.0 is the practical log format, but it does not link events to documented steps
summary: An OCEL 2.0 event can refer to several objects, such as an order and an invoice. The format has
  no field for evidence, agreement to take part, or a link to a documented step.
namespace: _semantic/research
tags:
- business-process
- research-finding
ontology:
  '@type': OntologyReference
  id: research
  version: 0.1.2
entity:
  name: OCEL 2.0 is the practical log format, but it does not link events to documented steps
  entity_type: research-finding
  entity_id: F-05
  statement: An OCEL 2.0 event can refer to several objects, such as an order and an invoice. The format
    has no field for evidence, agreement to take part, or a link to a documented step.
  evidence: The specification was read. The choice of OCEL over other formats is a judgment.
relationships:
- type: relates-to
  target: urn:mif:d83872a8-5c7d-586e-b741-13a9baad18e2
- type: relates-to
  target: urn:mif:76f5a0b5-11f7-5a0b-8ce9-2c0a89276ded
citations:
- '@type': Citation
  citationType: specification
  citationRole: supports
  title: OCEL 2.0 specification
  url: https://arxiv.org/pdf/2403.01975
  accessed: '2026-12-29'
temporal:
  validFrom: '2026-12-29T12:00:00Z'
  recordedAt: '2026-12-29T12:00:00Z'
provenance:
  sourceType: agent_inferred
  sourceRef: reports/Business process capture and modeling.md
  agent: claude-opus-5-6
---

# OCEL 2.0 is the practical log format, but it does not link events to documented steps

An OCEL 2.0 event can refer to several objects, such as an order and an invoice. The format has no field for evidence, agreement to take part, or a link to a documented step.

## Strength of the evidence

The specification was read. The choice of OCEL over other formats is a judgment.

## What to do

Keep logs in OCEL 2.0 outside MIF. Hold the pointer, digest, and link to the process in a process-run record.

## Relationships

- relates-to [A process model discovered from a log depends on its settings](urn:mif:d83872a8-5c7d-586e-b741-13a9baad18e2)
- relates-to [A definition, planned work, and an observed run are three different things](urn:mif:76f5a0b5-11f7-5a0b-8ce9-2c0a89276ded)

## Citations

- [OCEL 2.0 specification](https://arxiv.org/pdf/2403.01975)
  - **Type**: specification
  - **Role**: supports
  - **Accessed**: 2026-12-29
