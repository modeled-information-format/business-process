---
id: 5d7249ad-4163-5d2f-b738-8107b7cd536b
type: episodic
created: '2026-12-29T09:00:00Z'
modified: '2026-12-29T09:00:00Z'
title: Supplier invoices paid, 1 October to 15 December
summary: A summary of 1,204 cases from the finance system.
namespace: _episodic/runs
ontology:
  '@type': OntologyReference
  id: business-process
  version: 0.4.0
entity:
  name: Supplier invoices paid, 1 October to 15 December
  entity_type: process-run
  entity_id: RUN-01
  run_scope: summary
  case_count: 1204
  started: '2026-10-01T00:00:00Z'
  ended: '2026-12-15T23:59:59Z'
  run_outcome: 1,108 paid, 96 rejected. Of 214 paid invoices above 10,000 dollars, 81 had one approval
  log_format: ocel-2.0
  log_ref: https://example.org/logs/invoices-2026-10-01-to-2026-12-15.json
  log_digest: sha256:80914f0274ced542b3c64fd18666296efc1be86f90fc57f02ac5b46ed46d4489
  discovery_settings: Invented for this example
  decision_counts:
  - decision_id: PAY-D1
    count: 1204
    outcome_counts:
    - outcome_label: Agree
      count: 1108
    - outcome_label: Differ
      count: 96
relationships:
- type: run-of
  target: urn:mif:16dcd319-d2f7-5d02-82be-dc4c76884cbe
temporal:
  validFrom: '2026-12-29T09:00:00Z'
  recordedAt: '2026-12-29T09:00:00Z'
provenance:
  sourceType: agent_inferred
  sourceRef: invented-example
  agent: claude-opus-5-6
---

# Supplier invoices paid, 1 October to 15 December

A summary of 1,204 cases from the finance system.

This record is invented. It shows how the draft ontology is used.

## Relationships

- run-of [Pay a supplier invoice](urn:mif:16dcd319-d2f7-5d02-82be-dc4c76884cbe)
