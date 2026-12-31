---
id: 16dcd319-d2f7-5d02-82be-dc4c76884cbe
type: procedural
created: '2026-12-29T09:00:00Z'
modified: '2026-12-29T09:00:00Z'
title: Pay a supplier invoice
summary: How the finance team pays a supplier invoice, from its arrival to payment or rejection.
namespace: _procedural/processes
ontology:
  '@type': OntologyReference
  id: business-process
  version: 0.4.0
entity:
  name: Pay a supplier invoice
  entity_type: process-definition
  entity_id: PAY
  process_key: pay-supplier-invoice
  model_state: as-described
  definition_version: '1'
  status: disputed
  evidence_level: quote-verified
  purpose: Pay suppliers what is owed, once and on time
  outcomes:
  - The supplier is paid the agreed amount
  - Every payment can be traced to an order
  trigger: A supplier invoice arrives
  result: The invoice is paid or rejected
  end_states:
  - label: Invoice paid
    success: true
  - label: Invoice rejected
    success: false
  flow_style: ordered
  process_level: 3
  review_triggers:
  - The finance system changes
  - The approval limit changes
  next_review: '2027-06-30'
relationships:
- type: has-element
  target: urn:mif:6da80d9c-ba26-5f35-80af-82aed71e51d2
- type: has-element
  target: urn:mif:6b69b176-60ad-543c-998d-959389751014
- type: has-element
  target: urn:mif:bd45a4e3-9155-57a5-b53a-72f624a51053
- type: has-element
  target: urn:mif:2c221e30-486d-5e33-9f0b-95b6f9d99058
- type: has-element
  target: urn:mif:f0de7df3-a89a-5f95-92e4-c55c71749586
- type: has-element
  target: urn:mif:cec5363b-90c1-56e1-b5ea-c8256930eca8
- type: has-element
  target: urn:mif:a89586d3-4814-538f-a9c1-e6068c96f0a6
- type: has-element
  target: urn:mif:4dc95630-0ad9-5e88-a9b3-9956523bdc4f
- type: process-owned-by
  target: urn:mif:f31c71ce-9efd-5b98-bdf8-e6bfa41bd693
- type: serves-goal
  target: urn:mif:94237d5a-902d-5828-93b6-4fba0ff36cdc
- type: measured-by
  target: urn:mif:719fd6ef-c319-5387-b177-2f484580d49e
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

# Pay a supplier invoice

How the finance team pays a supplier invoice, from its arrival to payment or rejection.

This record is invented. It shows how the draft ontology is used.

## Relationships

- has-element [Invoice received](urn:mif:6da80d9c-ba26-5f35-80af-82aed71e51d2)
- has-element [Match invoice to purchase order](urn:mif:6b69b176-60ad-543c-998d-959389751014)
- has-element [Do the invoice and the purchase order agree?](urn:mif:bd45a4e3-9155-57a5-b53a-72f624a51053)
- has-element [Approve payment](urn:mif:2c221e30-486d-5e33-9f0b-95b6f9d99058)
- has-element [Send payment](urn:mif:f0de7df3-a89a-5f95-92e4-c55c71749586)
- has-element [Invoice paid](urn:mif:cec5363b-90c1-56e1-b5ea-c8256930eca8)
- has-element [Invoice rejected](urn:mif:a89586d3-4814-538f-a9c1-e6068c96f0a6)
- has-element [Purchase order number is missing](urn:mif:4dc95630-0ad9-5e88-a9b3-9956523bdc4f)
- process-owned-by [Finance manager](urn:mif:f31c71ce-9efd-5b98-bdf8-e6bfa41bd693)
- serves-goal [Pay suppliers on time](urn:mif:94237d5a-902d-5828-93b6-4fba0ff36cdc)
- measured-by [Time from receipt to payment](urn:mif:719fd6ef-c319-5387-b177-2f484580d49e)
- evidenced-by [Clerk interview, missing order numbers](urn:mif:fbe72eb4-21c3-5c29-81ba-16c05edbc7af)
- evidenced-by [Payment procedure, section 4.2](urn:mif:29caf77b-1bbd-53eb-9729-478d1f25e33d)
