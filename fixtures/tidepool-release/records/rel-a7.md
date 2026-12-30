---
id: 3d5a6041-bc05-5061-8751-fa2354145e11
type: procedural
created: '2026-12-29T09:00:00Z'
modified: '2026-12-29T09:00:00Z'
title: Build and sign the downloads
summary: The build system builds and signs the downloads.
namespace: _procedural/processes
ontology:
  '@type': OntologyReference
  id: business-process
  version: 0.3.0
entity:
  name: Build and sign the downloads
  entity_type: process-activity
  entity_id: REL-A7
  activity_type: service
  display_order: 7
  side_effect: commit
  reversible: true
  status: confirmed
  evidence_level: observed-in-practice
relationships:
- type: followed-by
  target: urn:mif:b3e1d9dd-bdfc-55ad-8a4f-1262f616e730
- type: activity-performed-by
  target: urn:mif:5bf3f391-f0f5-5f49-8c5c-8d11411e387f
- type: evidenced-by
  target: urn:mif:98813379-3cb7-55b6-bbb7-145787e59279
- type: evidenced-by
  target: urn:mif:bea8d610-db0b-5d18-9804-640c32307709
temporal:
  validFrom: '2026-12-29T09:00:00Z'
  recordedAt: '2026-12-29T09:00:00Z'
provenance:
  sourceType: agent_inferred
  sourceRef: fixtures/tidepool-release/sources
  agent: claude-opus-5-6
---

# Build and sign the downloads

The build system builds and signs the downloads.

This record is invented. It belongs to the Tidepool release fixture.

## Relationships

- followed-by [Both jobs are done](urn:mif:b3e1d9dd-bdfc-55ad-8a4f-1262f616e730)
- activity-performed-by [Build system](urn:mif:5bf3f391-f0f5-5f49-8c5c-8d11411e387f)
- evidenced-by [Procedure: two jobs at once](urn:mif:98813379-3cb7-55b6-bbb7-145787e59279)
- evidenced-by [Ten Tidepool releases, March to November 2026](urn:mif:bea8d610-db0b-5d18-9804-640c32307709)
