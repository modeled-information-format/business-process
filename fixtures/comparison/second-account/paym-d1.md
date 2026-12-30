---
id: f0831d9e-48e3-5dbd-affd-a628332ad0fe
type: procedural
created: '2026-12-30T09:00:00Z'
modified: '2026-12-30T09:00:00Z'
title: "Do the invoice and the purchase order agree?"
summary: "The amounts may differ a little."
namespace: _procedural/processes
ontology:
  '@type': OntologyReference
  id: business-process
  version: 0.2.0
entity:
  name: "Do the invoice and the purchase order agree?"
  entity_type: decision-point
  entity_id: PAYM-D1
  gateway_kind: exclusive
  direction: split
  outcomes:
  - label: Agree
    condition: The amounts differ by 5 percent or less
    target_id: PAYM-A2
  - label: Differ
    condition: The amounts differ by more than 5 percent
    target_id: PAYM-E3
  judgment_needed: false
  status: draft
  evidence_level: quote-verified
relationships:
- type: followed-by
  target: urn:mif:481d0d27-a167-5a39-877d-1aab24fb96b8
- type: followed-by
  target: urn:mif:0d71a3da-6271-5cd1-80cc-87fa04092616
- type: decided-by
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

# Do the invoice and the purchase order agree?

The amounts may differ a little.

This record is invented.

## Relationships

- followed-by [Sign the payment](urn:mif:481d0d27-a167-5a39-877d-1aab24fb96b8)
- followed-by [Invoice rejected](urn:mif:0d71a3da-6271-5cd1-80cc-87fa04092616)
- decided-by [Finance manager](urn:mif:f31c71ce-9efd-5b98-bdf8-e6bfa41bd693)
- evidenced-by [Finance manager interview](urn:mif:61b58a72-811b-5c48-b8f3-9d3ab698e49b)
