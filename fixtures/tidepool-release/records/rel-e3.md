---
id: bfdc253a-be1a-5d64-94c5-947b419f39e2
type: procedural
created: '2026-12-29T09:00:00Z'
modified: '2026-12-29T09:00:00Z'
title: Refused
summary: The changes wait for a later version.
namespace: _procedural/processes
ontology:
  '@type': OntologyReference
  id: business-process
  version: 0.2.0
entity:
  name: Refused
  entity_type: process-event
  entity_id: REL-E3
  event_position: end
  event_kind: none
  status: confirmed
  evidence_level: quote-verified
relationships:
- type: evidenced-by
  target: urn:mif:690659e2-7c99-5b8c-8cd3-6ed044f3e4f1
temporal:
  validFrom: '2026-12-29T09:00:00Z'
  recordedAt: '2026-12-29T09:00:00Z'
provenance:
  sourceType: agent_inferred
  sourceRef: fixtures/tidepool-release/sources
  agent: claude-opus-5-6
---

# Refused

The changes wait for a later version.

This record is invented. It belongs to the Tidepool release fixture.

## Relationships

- evidenced-by [Procedure: a refused release](urn:mif:690659e2-7c99-5b8c-8cd3-6ed044f3e4f1)
