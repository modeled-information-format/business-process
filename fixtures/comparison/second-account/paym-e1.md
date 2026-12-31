---
id: fba59fe8-a1e7-5bec-803c-614567192e31
type: procedural
created: '2026-12-30T09:00:00Z'
modified: '2026-12-30T09:00:00Z'
title: Invoice received
summary: "An invoice arrives."
namespace: _procedural/processes
ontology:
  '@type': OntologyReference
  id: business-process
  version: 0.4.0
entity:
  name: Invoice received
  entity_type: process-event
  entity_id: PAYM-E1
  event_position: start
  event_kind: message
  status: draft
  evidence_level: quote-verified
relationships:
- type: followed-by
  target: urn:mif:194096d0-4111-53f8-ad8d-01238dd8de65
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

# Invoice received

An invoice arrives.

This record is invented.

## Relationships

- followed-by [Compare the invoice with the order](urn:mif:194096d0-4111-53f8-ad8d-01238dd8de65)
- evidenced-by [Finance manager interview](urn:mif:61b58a72-811b-5c48-b8f3-9d3ab698e49b)
