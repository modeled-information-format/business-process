---
id: ea7edff0-644f-546a-8361-5ab64b16ac4c
type: episodic
created: '2026-12-29T09:00:00Z'
modified: '2026-12-29T09:00:00Z'
title: Pay invoice 4711 by 15 January
summary: A payment that is due and has not yet been observed.
namespace: _episodic/runs
ontology:
  '@type': OntologyReference
  id: business-process
  version: 0.2.0
entity:
  name: Pay invoice 4711 by 15 January
  entity_type: work-commitment
  entity_id: COM-1
  commitment_state: accepted
  due: '2027-01-15T17:00:00Z'
  case_ref: '4711'
relationships:
- type: commitment-under
  target: urn:mif:16dcd319-d2f7-5d02-82be-dc4c76884cbe
- type: commitment-assigned-to
  target: urn:mif:f31c71ce-9efd-5b98-bdf8-e6bfa41bd693
temporal:
  validFrom: '2026-12-29T09:00:00Z'
  recordedAt: '2026-12-29T09:00:00Z'
provenance:
  sourceType: agent_inferred
  sourceRef: invented-example
  agent: claude-opus-5-6
---

# Pay invoice 4711 by 15 January

A payment that is due and has not yet been observed.

This record is invented. It shows how the draft ontology is used.

## Relationships

- commitment-under [Pay a supplier invoice](urn:mif:16dcd319-d2f7-5d02-82be-dc4c76884cbe)
- commitment-assigned-to [Finance manager](urn:mif:f31c71ce-9efd-5b98-bdf8-e6bfa41bd693)
