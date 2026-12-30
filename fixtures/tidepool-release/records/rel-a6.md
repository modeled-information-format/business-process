---
id: 7427de38-ea5f-5cd9-ad7b-1cc41ffb4c8f
type: procedural
created: '2026-12-29T09:00:00Z'
modified: '2026-12-29T09:00:00Z'
title: Publish the package
summary: The build system publishes the package.
namespace: _procedural/processes
ontology:
  '@type': OntologyReference
  id: business-process
  version: 0.3.0
entity:
  name: Publish the package
  entity_type: process-activity
  entity_id: REL-A6
  activity_type: service
  display_order: 6
  side_effect: commit
  reversible: false
  status: confirmed
  evidence_level: observed-in-practice
relationships:
- type: followed-by
  target: urn:mif:b3e1d9dd-bdfc-55ad-8a4f-1262f616e730
- type: activity-performed-by
  target: urn:mif:5bf3f391-f0f5-5f49-8c5c-8d11411e387f
- type: evidenced-by
  target: urn:mif:f06f2532-8a89-5d2f-beb9-69ff339848f8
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

# Publish the package

The build system publishes the package.

This record is invented. It belongs to the Tidepool release fixture.

## Relationships

- followed-by [Both jobs are done](urn:mif:b3e1d9dd-bdfc-55ad-8a4f-1262f616e730)
- activity-performed-by [Build system](urn:mif:5bf3f391-f0f5-5f49-8c5c-8d11411e387f)
- evidenced-by [Procedure: a published package](urn:mif:f06f2532-8a89-5d2f-beb9-69ff339848f8)
- evidenced-by [Ten Tidepool releases, March to November 2026](urn:mif:bea8d610-db0b-5d18-9804-640c32307709)
