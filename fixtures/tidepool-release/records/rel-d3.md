---
id: edaca0cc-3ed3-5480-b3e6-3635c33c5d57
type: procedural
created: '2026-12-29T09:00:00Z'
modified: '2026-12-29T09:00:00Z'
title: Start both publishing jobs
summary: The tag starts two jobs at the same time.
namespace: _procedural/processes
ontology:
  '@type': OntologyReference
  id: business-process
  version: 0.3.0
entity:
  name: Start both publishing jobs
  entity_type: decision-point
  entity_id: REL-D3
  status: confirmed
  evidence_level: quote-verified
  outcomes:
  - label: Package
    condition: Always
    target_id: REL-A6
  - label: Downloads
    condition: Always
    target_id: REL-A7
  gateway_kind: parallel
  direction: split
relationships:
- type: followed-by
  target: urn:mif:7427de38-ea5f-5cd9-ad7b-1cc41ffb4c8f
- type: followed-by
  target: urn:mif:3d5a6041-bc05-5061-8751-fa2354145e11
- type: evidenced-by
  target: urn:mif:98813379-3cb7-55b6-bbb7-145787e59279
temporal:
  validFrom: '2026-12-29T09:00:00Z'
  recordedAt: '2026-12-29T09:00:00Z'
provenance:
  sourceType: agent_inferred
  sourceRef: fixtures/tidepool-release/sources
  agent: claude-opus-5-6
---

# Start both publishing jobs

The tag starts two jobs at the same time.

This record is invented. It belongs to the Tidepool release fixture.

## Relationships

- followed-by [Publish the package](urn:mif:7427de38-ea5f-5cd9-ad7b-1cc41ffb4c8f)
- followed-by [Build and sign the downloads](urn:mif:3d5a6041-bc05-5061-8751-fa2354145e11)
- evidenced-by [Procedure: two jobs at once](urn:mif:98813379-3cb7-55b6-bbb7-145787e59279)
