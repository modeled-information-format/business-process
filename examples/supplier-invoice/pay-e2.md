---
id: cec5363b-90c1-56e1-b5ea-c8256930eca8
type: procedural
created: '2026-12-29T09:00:00Z'
modified: '2026-12-29T09:00:00Z'
title: Invoice paid
summary: The supplier has been paid.
namespace: _procedural/processes
ontology:
  '@type': OntologyReference
  id: business-process
  version: 0.4.0
entity:
  name: Invoice paid
  entity_type: process-event
  entity_id: PAY-E2
  event_position: end
  event_kind: none
  status: confirmed
  evidence_level: observed-in-practice
relationships:
- type: evidenced-by
  target: urn:mif:5d7249ad-4163-5d2f-b738-8107b7cd536b
temporal:
  validFrom: '2026-12-29T09:00:00Z'
  recordedAt: '2026-12-29T09:00:00Z'
provenance:
  sourceType: agent_inferred
  sourceRef: invented-example
  agent: claude-opus-5-6
---

# Invoice paid

The supplier has been paid.

This record is invented. It shows how the draft ontology is used.

## Relationships

- evidenced-by [Supplier invoices paid, 1 October to 15 December](urn:mif:5d7249ad-4163-5d2f-b738-8107b7cd536b)
