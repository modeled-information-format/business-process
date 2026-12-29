---
id: b5830a85-8cbc-5451-9fa6-e1aa491ce12d
type: semantic
created: '2026-12-29T09:00:00Z'
modified: '2026-12-29T09:00:00Z'
title: Second approval above the limit
summary: Large payments need two approvals.
namespace: _semantic/process-rules
ontology:
  '@type': OntologyReference
  id: business-process
  version: 0.1.0
entity:
  name: Second approval above the limit
  entity_type: process-rule
  entity_id: RULE-1
  statements:
  - When an invoice exceeds 10,000 dollars, the payment process shall require approval by two managers.
  constraint_type: financial
  hardness: firm
  modalities:
  - obligation
  status: active
  authority: Payment procedure, section 4.2
  order_template: precedence
  applies_to_ids:
  - PAY-A2
  - PAY-A3
  check_method: sampled
  check_reference: Monthly payment review
relationships:
- type: governs-work
  target: urn:mif:2c221e30-486d-5e33-9f0b-95b6f9d99058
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

# Second approval above the limit

Large payments need two approvals.

This record is invented. It shows how the draft ontology is used.

## Relationships

- governs-work [Approve payment](urn:mif:2c221e30-486d-5e33-9f0b-95b6f9d99058)
- evidenced-by [Payment procedure, section 4.2](urn:mif:29caf77b-1bbd-53eb-9729-478d1f25e33d)
