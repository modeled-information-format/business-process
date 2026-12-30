---
id: e19ceacd-8a3a-5bd8-8b06-21a132535db8
type: procedural
created: '2026-12-29T09:00:00Z'
modified: '2026-12-29T09:00:00Z'
title: Announce the version
summary: The release manager announces the version.
namespace: _procedural/processes
ontology:
  '@type': OntologyReference
  id: business-process
  version: 0.3.0
entity:
  name: Announce the version
  entity_type: process-activity
  entity_id: REL-A9
  activity_type: user
  display_order: 9
  side_effect: commit
  status: confirmed
  evidence_level: observed-in-practice
relationships:
- type: followed-by
  target: urn:mif:a546041c-617e-5d01-9297-55a145044d19
- type: activity-performed-by
  target: urn:mif:41d7467a-91a1-58fe-a812-7081f37648ce
- type: evidenced-by
  target: urn:mif:253e3dcd-e8f6-57c5-a016-5edb6f771238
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

# Announce the version

The release manager announces the version.

This record is invented. It belongs to the Tidepool release fixture.

## Relationships

- followed-by [Released](urn:mif:a546041c-617e-5d01-9297-55a145044d19)
- activity-performed-by [Release manager](urn:mif:41d7467a-91a1-58fe-a812-7081f37648ce)
- evidenced-by [Procedure: announcing](urn:mif:253e3dcd-e8f6-57c5-a016-5edb6f771238)
- evidenced-by [Ten Tidepool releases, March to November 2026](urn:mif:bea8d610-db0b-5d18-9804-640c32307709)
