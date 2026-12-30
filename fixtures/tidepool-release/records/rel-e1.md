---
id: 956a43c9-ab47-5611-a8da-ea0160454d78
type: procedural
created: '2026-12-29T09:00:00Z'
modified: '2026-12-29T09:00:00Z'
title: Changes are merged
summary: The changes for a version are merged.
namespace: _procedural/processes
ontology:
  '@type': OntologyReference
  id: business-process
  version: 0.2.0
entity:
  name: Changes are merged
  entity_type: process-event
  entity_id: REL-E1
  event_position: start
  event_kind: condition
  status: confirmed
  evidence_level: quote-verified
relationships:
- type: followed-by
  target: urn:mif:d9638823-1b24-5b70-bb74-46035b79d3a9
- type: evidenced-by
  target: urn:mif:db18f783-790d-5196-b169-1a47f31c5de7
temporal:
  validFrom: '2026-12-29T09:00:00Z'
  recordedAt: '2026-12-29T09:00:00Z'
provenance:
  sourceType: agent_inferred
  sourceRef: fixtures/tidepool-release/sources
  agent: claude-opus-5-6
---

# Changes are merged

The changes for a version are merged.

This record is invented. It belongs to the Tidepool release fixture.

## Relationships

- followed-by [Choose the version](urn:mif:d9638823-1b24-5b70-bb74-46035b79d3a9)
- evidenced-by [Procedure: when to start](urn:mif:db18f783-790d-5196-b169-1a47f31c5de7)
