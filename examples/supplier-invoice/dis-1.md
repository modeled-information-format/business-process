---
id: 55ac2020-a98b-513e-bf67-014f318bfeca
type: episodic
created: '2026-12-29T09:00:00Z'
modified: '2026-12-29T09:00:00Z'
title: Is a second approval given?
summary: The written procedure and the log do not agree.
namespace: _episodic/disagreements
ontology:
  '@type': OntologyReference
  id: business-process
  version: 0.1.0
entity:
  name: Is a second approval given?
  entity_type: source-disagreement
  entity_id: DIS-1
  claims:
  - claim: Two managers approve every invoice above 10,000 dollars
    evidence_id: EV-02
  - claim: 38 percent of those invoices have one approval
    evidence_id: RUN-01
  disagreement_kind: missing-element
  suspected_cause: unknown
  resolution_state: open
relationships:
- type: disputes
  target: urn:mif:2c221e30-486d-5e33-9f0b-95b6f9d99058
- type: disputes
  target: urn:mif:b5830a85-8cbc-5451-9fa6-e1aa491ce12d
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

# Is a second approval given?

The written procedure and the log do not agree.

This record is invented. It shows how the draft ontology is used.

## Relationships

- disputes [Approve payment](urn:mif:2c221e30-486d-5e33-9f0b-95b6f9d99058)
- disputes [Second approval above the limit](urn:mif:b5830a85-8cbc-5451-9fa6-e1aa491ce12d)
- evidenced-by [Payment procedure, section 4.2](urn:mif:29caf77b-1bbd-53eb-9729-478d1f25e33d)
- evidenced-by [Supplier invoices paid, 1 October to 15 December](urn:mif:5d7249ad-4163-5d2f-b738-8107b7cd536b)
