---
id: f0de7df3-a89a-5f95-92e4-c55c71749586
type: procedural
created: '2026-12-29T09:00:00Z'
modified: '2026-12-29T09:00:00Z'
title: Send payment
summary: The finance system pays the supplier in the next payment run.
namespace: _procedural/processes
ontology:
  '@type': OntologyReference
  id: business-process
  version: 0.2.0
entity:
  name: Send payment
  entity_type: process-activity
  entity_id: PAY-A3
  activity_type: service
  display_order: 3
  status: confirmed
  evidence_level: observed-in-practice
  side_effect: commit
  reversible: false
  undo_method: Ask the supplier for a refund
relationships:
- type: followed-by
  target: urn:mif:cec5363b-90c1-56e1-b5ea-c8256930eca8
- type: activity-performed-by
  target: urn:mif:1ec6b0d2-b2b2-5f11-9b62-eb531c877afa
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

# Send payment

The finance system pays the supplier in the next payment run.

This record is invented. It shows how the draft ontology is used.

## Relationships

- followed-by [Invoice paid](urn:mif:cec5363b-90c1-56e1-b5ea-c8256930eca8)
- activity-performed-by [Finance system](urn:mif:1ec6b0d2-b2b2-5f11-9b62-eb531c877afa)
- evidenced-by [Supplier invoices paid, 1 October to 15 December](urn:mif:5d7249ad-4163-5d2f-b738-8107b7cd536b)
