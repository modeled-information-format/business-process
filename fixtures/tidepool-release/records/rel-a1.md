---
id: d9638823-1b24-5b70-bb74-46035b79d3a9
type: procedural
created: '2026-12-29T09:00:00Z'
modified: '2026-12-29T09:00:00Z'
title: Choose the version
summary: The release manager chooses the version number from the list of changes.
namespace: _procedural/processes
ontology:
  '@type': OntologyReference
  id: business-process
  version: 0.4.0
entity:
  name: Choose the version
  entity_type: process-activity
  entity_id: REL-A1
  activity_type: manual
  display_order: 1
  side_effect: none
  status: confirmed
  evidence_level: observed-in-practice
relationships:
- type: followed-by
  target: urn:mif:cea95bd2-63e7-5aec-abb5-77bb1479d0dc
- type: activity-performed-by
  target: urn:mif:41d7467a-91a1-58fe-a812-7081f37648ce
- type: evidenced-by
  target: urn:mif:212380bb-46c3-53ee-a0b8-07ff387aaa5a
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

# Choose the version

The release manager chooses the version number from the list of changes.

This record is invented. It belongs to the Tidepool release fixture.

## Relationships

- followed-by [Run the release check](urn:mif:cea95bd2-63e7-5aec-abb5-77bb1479d0dc)
- activity-performed-by [Release manager](urn:mif:41d7467a-91a1-58fe-a812-7081f37648ce)
- evidenced-by [Procedure: choosing the version](urn:mif:212380bb-46c3-53ee-a0b8-07ff387aaa5a)
- evidenced-by [Ten Tidepool releases, March to November 2026](urn:mif:bea8d610-db0b-5d18-9804-640c32307709)
