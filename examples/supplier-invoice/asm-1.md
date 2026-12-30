---
id: 154295b0-23f6-56ef-af2f-ba603559302e
type: episodic
created: '2026-12-29T09:00:00Z'
modified: '2026-12-29T09:00:00Z'
title: Should matching be automated?
summary: Matching follows stated rules and happens often. The missing number needs a person.
namespace: _episodic/assessments
ontology:
  '@type': OntologyReference
  id: business-process
  version: 0.2.0
entity:
  name: Should matching be automated?
  entity_type: automation-assessment
  entity_id: ASM-1
  assessed_on: '2026-12-20'
  recommendation: automate
  recommended_execution: code
  factors:
  - factor: Volume
    rating: high
    basis: RUN-01
  - factor: Exception rate
    rating: unknown
    basis: The log does not record missing numbers
  assessor_kind: both
  reassess_by: '2027-06-30'
relationships:
- type: assesses
  target: urn:mif:6b69b176-60ad-543c-998d-959389751014
- type: decided-by
  target: urn:mif:f31c71ce-9efd-5b98-bdf8-e6bfa41bd693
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

# Should matching be automated?

Matching follows stated rules and happens often. The missing number needs a person.

This record is invented. It shows how the draft ontology is used.

## Relationships

- assesses [Match invoice to purchase order](urn:mif:6b69b176-60ad-543c-998d-959389751014)
- decided-by [Finance manager](urn:mif:f31c71ce-9efd-5b98-bdf8-e6bfa41bd693)
- evidenced-by [Supplier invoices paid, 1 October to 15 December](urn:mif:5d7249ad-4163-5d2f-b738-8107b7cd536b)
