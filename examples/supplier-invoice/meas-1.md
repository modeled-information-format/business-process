---
id: 719fd6ef-c319-5387-b177-2f484580d49e
type: semantic
created: '2026-12-29T09:00:00Z'
modified: '2026-12-29T09:00:00Z'
title: Time from receipt to payment
summary: How long a supplier waits.
namespace: _semantic/process-measures
ontology:
  '@type': OntologyReference
  id: business-process
  version: 0.1.0
entity:
  name: Time from receipt to payment
  entity_type: process-measure
  entity_id: MEAS-1
  measure_definition: Median days from Invoice received to Invoice paid
  unit: days
  baseline_value: 9
  baseline_period: 1 October to 15 December 2026
  sample_size: 1108
  measurement_method: From the event log
relationships:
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

# Time from receipt to payment

How long a supplier waits.

This record is invented. It shows how the draft ontology is used.

## Relationships

- evidenced-by [Supplier invoices paid, 1 October to 15 December](urn:mif:5d7249ad-4163-5d2f-b738-8107b7cd536b)
