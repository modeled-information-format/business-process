---
id: 6da80d9c-ba26-5f35-80af-82aed71e51d2
type: procedural
created: '2026-12-29T09:00:00Z'
modified: '2026-12-29T09:00:00Z'
title: Invoice received
summary: An invoice arrives by email.
namespace: _procedural/processes
ontology:
  '@type': OntologyReference
  id: business-process
  version: 0.3.0
entity:
  name: Invoice received
  entity_type: process-event
  entity_id: PAY-E1
  event_position: start
  event_kind: message
  status: confirmed
  evidence_level: quote-verified
relationships:
- type: followed-by
  target: urn:mif:6b69b176-60ad-543c-998d-959389751014
- type: evidenced-by
  target: urn:mif:fbe72eb4-21c3-5c29-81ba-16c05edbc7af
temporal:
  validFrom: '2026-12-29T09:00:00Z'
  recordedAt: '2026-12-29T09:00:00Z'
provenance:
  sourceType: agent_inferred
  sourceRef: invented-example
  agent: claude-opus-5-6
---

# Invoice received

An invoice arrives by email.

This record is invented. It shows how the draft ontology is used.

## Relationships

- followed-by [Match invoice to purchase order](urn:mif:6b69b176-60ad-543c-998d-959389751014)
- evidenced-by [Clerk interview, missing order numbers](urn:mif:fbe72eb4-21c3-5c29-81ba-16c05edbc7af)
