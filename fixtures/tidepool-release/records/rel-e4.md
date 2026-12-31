---
id: a89527d6-7a89-53e8-88cd-78e1b89907af
type: procedural
created: '2026-12-29T09:00:00Z'
modified: '2026-12-29T09:00:00Z'
title: Withdrawn
summary: Users are warned not to install the version.
namespace: _procedural/processes
ontology:
  '@type': OntologyReference
  id: business-process
  version: 0.4.0
entity:
  name: Withdrawn
  entity_type: process-event
  entity_id: REL-E4
  event_position: end
  event_kind: none
  status: confirmed
  evidence_level: quote-verified
relationships:
- type: evidenced-by
  target: urn:mif:c8a900eb-9c16-593d-958e-4a7342c71c8a
temporal:
  validFrom: '2026-12-29T09:00:00Z'
  recordedAt: '2026-12-29T09:00:00Z'
provenance:
  sourceType: agent_inferred
  sourceRef: fixtures/tidepool-release/sources
  agent: claude-opus-5-6
---

# Withdrawn

Users are warned not to install the version.

This record is invented. It belongs to the Tidepool release fixture.

## Relationships

- evidenced-by [Procedure: withdrawing a release](urn:mif:c8a900eb-9c16-593d-958e-4a7342c71c8a)
