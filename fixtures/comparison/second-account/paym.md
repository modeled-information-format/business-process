---
id: 04ebc981-7612-53d2-b148-0fc1415b6bb7
type: procedural
created: '2026-12-30T09:00:00Z'
modified: '2026-12-30T09:00:00Z'
title: Pay a supplier invoice
summary: "The payment of an invoice, as the finance manager tells it."
namespace: _procedural/processes
ontology:
  '@type': OntologyReference
  id: business-process
  version: 0.2.0
entity:
  name: Pay a supplier invoice
  entity_type: process-definition
  entity_id: PAYM
  process_key: pay-supplier-invoice
  model_state: as-described
  definition_version: "1"
  status: draft
  evidence_level: quote-verified
  purpose: Pay suppliers what is owed, once and on time
  flow_style: ordered
relationships:
- type: has-element
  target: urn:mif:fba59fe8-a1e7-5bec-803c-614567192e31
- type: has-element
  target: urn:mif:194096d0-4111-53f8-ad8d-01238dd8de65
- type: has-element
  target: urn:mif:f0831d9e-48e3-5dbd-affd-a628332ad0fe
- type: has-element
  target: urn:mif:481d0d27-a167-5a39-877d-1aab24fb96b8
- type: has-element
  target: urn:mif:0554bada-9624-5c60-ab00-362b975e1d6f
- type: has-element
  target: urn:mif:009b93de-bcad-59b1-a771-a5d9b6f83c78
- type: has-element
  target: urn:mif:1db18fb9-543b-554a-a624-ce13d6680941
- type: has-element
  target: urn:mif:0d71a3da-6271-5cd1-80cc-87fa04092616
- type: process-owned-by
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

# Pay a supplier invoice

The payment of an invoice, as the finance manager tells it.

This record is invented.

## Relationships

- has-element [Invoice received](urn:mif:fba59fe8-a1e7-5bec-803c-614567192e31)
- has-element [Compare the invoice with the order](urn:mif:194096d0-4111-53f8-ad8d-01238dd8de65)
- has-element [Do the invoice and the purchase order agree?](urn:mif:f0831d9e-48e3-5dbd-affd-a628332ad0fe)
- has-element [Sign the payment](urn:mif:481d0d27-a167-5a39-877d-1aab24fb96b8)
- has-element [Check the bank details](urn:mif:0554bada-9624-5c60-ab00-362b975e1d6f)
- has-element [Send payment](urn:mif:009b93de-bcad-59b1-a771-a5d9b6f83c78)
- has-element [Invoice paid](urn:mif:1db18fb9-543b-554a-a624-ce13d6680941)
- has-element [Invoice rejected](urn:mif:0d71a3da-6271-5cd1-80cc-87fa04092616)
- process-owned-by [Finance manager](urn:mif:f31c71ce-9efd-5b98-bdf8-e6bfa41bd693)
- evidenced-by [Finance manager interview](urn:mif:61b58a72-811b-5c48-b8f3-9d3ab698e49b)
