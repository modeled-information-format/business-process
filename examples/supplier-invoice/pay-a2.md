---
id: 2c221e30-486d-5e33-9f0b-95b6f9d99058
type: procedural
created: '2026-12-29T09:00:00Z'
modified: '2026-12-29T09:00:00Z'
title: Approve payment
summary: A manager approves the payment.
namespace: _procedural/processes
ontology:
  '@type': OntologyReference
  id: business-process
  version: 0.4.0
entity:
  name: Approve payment
  entity_type: process-activity
  entity_id: PAY-A2
  activity_type: user
  display_order: 2
  status: disputed
  evidence_level: quote-verified
  side_effect: commit
  reversible: true
  undo_method: Withdraw the approval before the payment run
relationships:
- type: followed-by
  target: urn:mif:f0de7df3-a89a-5f95-92e4-c55c71749586
- type: activity-performed-by
  target: urn:mif:f31c71ce-9efd-5b98-bdf8-e6bfa41bd693
- type: evidenced-by
  target: urn:mif:fbe72eb4-21c3-5c29-81ba-16c05edbc7af
- type: evidenced-by
  target: urn:mif:29caf77b-1bbd-53eb-9729-478d1f25e33d
temporal:
  validFrom: '2026-12-29T09:00:00Z'
  recordedAt: '2026-12-29T09:00:00Z'
provenance:
  sourceType: agent_inferred
  sourceRef: invented-example
  agent: claude-opus-5-6
---

# Approve payment

A manager approves the payment.

This record is invented. It shows how the draft ontology is used.

## Relationships

- followed-by [Send payment](urn:mif:f0de7df3-a89a-5f95-92e4-c55c71749586)
- activity-performed-by [Finance manager](urn:mif:f31c71ce-9efd-5b98-bdf8-e6bfa41bd693)
- evidenced-by [Clerk interview, missing order numbers](urn:mif:fbe72eb4-21c3-5c29-81ba-16c05edbc7af)
- evidenced-by [Payment procedure, section 4.2](urn:mif:29caf77b-1bbd-53eb-9729-478d1f25e33d)
