---
id: 194096d0-4111-53f8-ad8d-01238dd8de65
type: procedural
created: '2026-12-30T09:00:00Z'
modified: '2026-12-30T09:00:00Z'
title: Compare the invoice with the order
summary: "The clerk compares the two."
namespace: _procedural/processes
ontology:
  '@type': OntologyReference
  id: business-process
  version: 0.3.0
entity:
  name: Compare the invoice with the order
  entity_type: process-activity
  entity_id: PAYM-A1
  activity_type: user
  display_order: 1
  status: draft
  evidence_level: quote-verified
relationships:
- type: followed-by
  target: urn:mif:f0831d9e-48e3-5dbd-affd-a628332ad0fe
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

# Compare the invoice with the order

The clerk compares the two.

This record is invented.

## Relationships

- followed-by [Do the invoice and the purchase order agree?](urn:mif:f0831d9e-48e3-5dbd-affd-a628332ad0fe)
- activity-performed-by [Accounts clerk](urn:mif:9f373705-43af-5982-9d0a-0dfbb902451c)
- evidenced-by [Finance manager interview](urn:mif:61b58a72-811b-5c48-b8f3-9d3ab698e49b)
