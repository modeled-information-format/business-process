---
id: 009b93de-bcad-59b1-a771-a5d9b6f83c78
type: procedural
created: '2026-12-30T09:00:00Z'
modified: '2026-12-30T09:00:00Z'
title: Send payment
summary: "The clerk sends the payment."
namespace: _procedural/processes
ontology:
  '@type': OntologyReference
  id: business-process
  version: 0.4.0
entity:
  name: Send payment
  entity_type: process-activity
  entity_id: PAYM-A4
  activity_type: user
  display_order: 4
  status: draft
  evidence_level: quote-verified
relationships:
- type: followed-by
  target: urn:mif:1db18fb9-543b-554a-a624-ce13d6680941
- type: activity-performed-by
  target: urn:mif:9f373705-43af-5982-9d0a-0dfbb902451c
- type: evidenced-by
  target: urn:mif:61b58a72-811b-5c48-b8f3-9d3ab698e49b
temporal:
  validFrom: '2026-12-30T09:00:00Z'
  recordedAt: '2026-12-30T09:00:00Z'
provenance:
  sourceType: agent_inferred
  sourceRef: invented-example
  agent: claude-opus-5-6
---

# Send payment

The clerk sends the payment.

This record is invented.

## Relationships

- followed-by [Invoice paid](urn:mif:1db18fb9-543b-554a-a624-ce13d6680941)
- activity-performed-by [Accounts clerk](urn:mif:9f373705-43af-5982-9d0a-0dfbb902451c)
- evidenced-by [Finance manager interview](urn:mif:61b58a72-811b-5c48-b8f3-9d3ab698e49b)
