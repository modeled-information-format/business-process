---
id: 6b69b176-60ad-543c-998d-959389751014
type: procedural
created: '2026-12-29T09:00:00Z'
modified: '2026-12-29T09:00:00Z'
title: Match invoice to purchase order
summary: The clerk compares the invoice with the purchase order in the finance system.
namespace: _procedural/processes
ontology:
  '@type': OntologyReference
  id: business-process
  version: 0.4.0
entity:
  name: Match invoice to purchase order
  entity_type: process-activity
  entity_id: PAY-A1
  activity_type: user
  display_order: 1
  status: confirmed
  evidence_level: observed-in-practice
  instructions:
  - Open the invoice
  - Find the purchase order by its number
  - If there is no number, phone the buyer and write the number on the invoice
  - Compare supplier, items, and amounts
  work_inputs:
  - label: Invoice
    source_system: Email
  - label: Purchase order
    source_system: Finance system
  work_outputs:
  - label: Match result
    done_when: The result is recorded on the invoice
    allowed_values:
    - agrees
    - differs
  tool_bindings:
  - tool: Finance system
    operation: Match screen
    parameters:
    - invoice number
    - purchase order number
  side_effect: commit
  reversible: true
  undo_method: Match the invoice again and correct the result
relationships:
- type: followed-by
  target: urn:mif:bd45a4e3-9155-57a5-b53a-72f624a51053
- type: activity-performed-by
  target: urn:mif:9f373705-43af-5982-9d0a-0dfbb902451c
- type: supported-by-system
  target: urn:mif:1ec6b0d2-b2b2-5f11-9b62-eb531c877afa
- type: consumes-information
  target: urn:mif:de9a09c9-4b1b-5fc9-a794-12991f1d227a
- type: measured-by
  target: urn:mif:311c1f35-5fd4-57aa-bb6f-71cb2befa0b8
- type: evidenced-by
  target: urn:mif:fbe72eb4-21c3-5c29-81ba-16c05edbc7af
- type: evidenced-by
  target: urn:mif:29caf77b-1bbd-53eb-9729-478d1f25e33d
- type: evidenced-by
  target: urn:mif:5d7249ad-4163-5d2f-b738-8107b7cd536b
temporal:
  validFrom: '2026-12-29T09:00:00Z'
  recordedAt: '2026-12-29T09:00:00Z'
provenance:
  sourceType: agent_inferred
  sourceRef: invented-example
  agent: claude-opus-5-6
---

# Match invoice to purchase order

The clerk compares the invoice with the purchase order in the finance system.

This record is invented. It shows how the draft ontology is used.

## Relationships

- followed-by [Do the invoice and the purchase order agree?](urn:mif:bd45a4e3-9155-57a5-b53a-72f624a51053)
- activity-performed-by [Accounts clerk](urn:mif:9f373705-43af-5982-9d0a-0dfbb902451c)
- supported-by-system [Finance system](urn:mif:1ec6b0d2-b2b2-5f11-9b62-eb531c877afa)
- consumes-information [Supplier invoice](urn:mif:de9a09c9-4b1b-5fc9-a794-12991f1d227a)
- measured-by [Invoices matched correctly](urn:mif:311c1f35-5fd4-57aa-bb6f-71cb2befa0b8)
- evidenced-by [Clerk interview, missing order numbers](urn:mif:fbe72eb4-21c3-5c29-81ba-16c05edbc7af)
- evidenced-by [Payment procedure, section 4.2](urn:mif:29caf77b-1bbd-53eb-9729-478d1f25e33d)
- evidenced-by [Supplier invoices paid, 1 October to 15 December](urn:mif:5d7249ad-4163-5d2f-b738-8107b7cd536b)
