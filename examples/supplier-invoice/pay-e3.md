---
id: a89586d3-4814-538f-a9c1-e6068c96f0a6
type: procedural
created: '2026-12-29T09:00:00Z'
modified: '2026-12-29T09:00:00Z'
title: Invoice rejected
summary: The invoice goes back to the supplier.
namespace: _procedural/processes
ontology:
  '@type': OntologyReference
  id: business-process
  version: 0.3.0
entity:
  name: Invoice rejected
  entity_type: process-event
  entity_id: PAY-E3
  event_position: end
  event_kind: message
  status: confirmed
  evidence_level: quote-verified
relationships:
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

# Invoice rejected

The invoice goes back to the supplier.

This record is invented. It shows how the draft ontology is used.

## Relationships

- evidenced-by [Clerk interview, missing order numbers](urn:mif:fbe72eb4-21c3-5c29-81ba-16c05edbc7af)
