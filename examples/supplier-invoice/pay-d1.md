---
id: bd45a4e3-9155-57a5-b53a-72f624a51053
type: procedural
created: '2026-12-29T09:00:00Z'
modified: '2026-12-29T09:00:00Z'
title: Do the invoice and the purchase order agree?
summary: The clerk decides whether the invoice can go forward.
namespace: _procedural/processes
ontology:
  '@type': OntologyReference
  id: business-process
  version: 0.3.0
entity:
  name: Do the invoice and the purchase order agree?
  entity_type: decision-point
  entity_id: PAY-D1
  gateway_kind: exclusive
  direction: split
  status: confirmed
  evidence_level: quote-verified
  question: Do the supplier and the items match, and do the amounts agree within the limit?
  outcomes:
  - label: Agree
    condition: The supplier and the items match, and the amounts differ by 2 percent or less
    test:
      input: Match result
      operator: equal
      value: agrees
    target_id: PAY-A2
  - label: Differ
    condition: The supplier or an item does not match, or the amounts differ by more than 2 percent
    test:
      input: Match result
      operator: equal
      value: differs
    target_id: PAY-E3
  judgment_needed: false
relationships:
- type: followed-by
  target: urn:mif:2c221e30-486d-5e33-9f0b-95b6f9d99058
- type: followed-by
  target: urn:mif:a89586d3-4814-538f-a9c1-e6068c96f0a6
- type: decided-by
  target: urn:mif:9f373705-43af-5982-9d0a-0dfbb902451c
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

# Do the invoice and the purchase order agree?

The clerk decides whether the invoice can go forward.

This record is invented. It shows how the draft ontology is used.

## Relationships

- followed-by [Approve payment](urn:mif:2c221e30-486d-5e33-9f0b-95b6f9d99058)
- followed-by [Invoice rejected](urn:mif:a89586d3-4814-538f-a9c1-e6068c96f0a6)
- decided-by [Accounts clerk](urn:mif:9f373705-43af-5982-9d0a-0dfbb902451c)
- evidenced-by [Clerk interview, missing order numbers](urn:mif:fbe72eb4-21c3-5c29-81ba-16c05edbc7af)
- evidenced-by [Payment procedure, section 4.2](urn:mif:29caf77b-1bbd-53eb-9729-478d1f25e33d)
