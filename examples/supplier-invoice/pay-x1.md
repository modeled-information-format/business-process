---
id: 4dc95630-0ad9-5e88-a9b3-9956523bdc4f
type: procedural
created: '2026-12-29T09:00:00Z'
modified: '2026-12-29T09:00:00Z'
title: Purchase order number is missing
summary: Some invoices arrive without a purchase order number.
namespace: _procedural/processes
ontology:
  '@type': OntologyReference
  id: business-process
  version: 0.4.0
entity:
  name: Purchase order number is missing
  entity_type: process-exception
  entity_id: PAY-X1
  exception_kind: workaround
  status: confirmed
  evidence_level: quote-verified
  detected_when: The clerk cannot find the number on the invoice
  handling: The clerk phones the buyer and writes the number on the invoice
  reason: The finance system cannot search by supplier
  sanctioned: unknown
relationships:
- type: exception-of
  target: urn:mif:6b69b176-60ad-543c-998d-959389751014
- type: handled-by-activity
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

# Purchase order number is missing

Some invoices arrive without a purchase order number.

This record is invented. It shows how the draft ontology is used.

## Relationships

- exception-of [Match invoice to purchase order](urn:mif:6b69b176-60ad-543c-998d-959389751014)
- handled-by-activity [Match invoice to purchase order](urn:mif:6b69b176-60ad-543c-998d-959389751014)
- evidenced-by [Clerk interview, missing order numbers](urn:mif:fbe72eb4-21c3-5c29-81ba-16c05edbc7af)
