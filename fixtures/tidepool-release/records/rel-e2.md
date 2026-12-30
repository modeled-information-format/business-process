---
id: a546041c-617e-5d01-9297-55a145044d19
type: procedural
created: '2026-12-29T09:00:00Z'
modified: '2026-12-29T09:00:00Z'
title: Released
summary: The version is announced.
namespace: _procedural/processes
ontology:
  '@type': OntologyReference
  id: business-process
  version: 0.3.0
entity:
  name: Released
  entity_type: process-event
  entity_id: REL-E2
  event_position: end
  event_kind: none
  status: confirmed
  evidence_level: quote-verified
relationships:
- type: evidenced-by
  target: urn:mif:253e3dcd-e8f6-57c5-a016-5edb6f771238
temporal:
  validFrom: '2026-12-29T09:00:00Z'
  recordedAt: '2026-12-29T09:00:00Z'
provenance:
  sourceType: agent_inferred
  sourceRef: fixtures/tidepool-release/sources
  agent: claude-opus-5-6
---

# Released

The version is announced.

This record is invented. It belongs to the Tidepool release fixture.

## Relationships

- evidenced-by [Procedure: announcing](urn:mif:253e3dcd-e8f6-57c5-a016-5edb6f771238)
