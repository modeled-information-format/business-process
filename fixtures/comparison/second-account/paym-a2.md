---
id: 481d0d27-a167-5a39-877d-1aab24fb96b8
type: procedural
created: '2026-12-30T09:00:00Z'
modified: '2026-12-30T09:00:00Z'
title: Sign the payment
summary: "The manager signs."
namespace: _procedural/processes
ontology:
  '@type': OntologyReference
  id: business-process
  version: 0.2.0
entity:
  name: Sign the payment
  entity_type: process-activity
  entity_id: PAYM-A2
  activity_type: manual
  display_order: 2
  status: draft
  evidence_level: quote-verified
relationships:
- type: followed-by
  target: urn:mif:0554bada-9624-5c60-ab00-362b975e1d6f
- type: activity-performed-by
  target: urn:mif:f31c71ce-9efd-5b98-bdf8-e6bfa41bd693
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

# Sign the payment

The manager signs.

This record is invented.

## Relationships

- followed-by [Check the bank details](urn:mif:0554bada-9624-5c60-ab00-362b975e1d6f)
- activity-performed-by [Finance manager](urn:mif:f31c71ce-9efd-5b98-bdf8-e6bfa41bd693)
- evidenced-by [Finance manager interview](urn:mif:61b58a72-811b-5c48-b8f3-9d3ab698e49b)
