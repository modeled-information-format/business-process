---
id: 0d71a3da-6271-5cd1-80cc-87fa04092616
type: procedural
created: '2026-12-30T09:00:00Z'
modified: '2026-12-30T09:00:00Z'
title: Invoice rejected
summary: "The invoice goes back."
namespace: _procedural/processes
ontology:
  '@type': OntologyReference
  id: business-process
  version: 0.4.0
entity:
  name: Invoice rejected
  entity_type: process-event
  entity_id: PAYM-E3
  event_position: end
  event_kind: none
  status: draft
  evidence_level: quote-verified
relationships:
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

# Invoice rejected

The invoice goes back.

This record is invented.

## Relationships

- evidenced-by [Finance manager interview](urn:mif:61b58a72-811b-5c48-b8f3-9d3ab698e49b)
