---
id: 579d27bd-cb0d-5a21-b770-dc427a0e4d01
type: procedural
created: '2026-12-29T09:00:00Z'
modified: '2026-12-29T09:00:00Z'
title: Approve or refuse the release
summary: A maintainer reads the changes and approves or refuses the release.
namespace: _procedural/processes
ontology:
  '@type': OntologyReference
  id: business-process
  version: 0.4.0
entity:
  name: Approve or refuse the release
  entity_type: process-activity
  entity_id: REL-A4
  activity_type: user
  display_order: 4
  side_effect: commit
  reversible: true
  status: disputed
  evidence_level: observed-in-practice
relationships:
- type: followed-by
  target: urn:mif:c19dc40f-15a3-5e83-b76b-cff3e7f5825a
- type: activity-performed-by
  target: urn:mif:b22f36dd-c232-5ef8-87ed-a382244fa87a
- type: evidenced-by
  target: urn:mif:27095d06-dc71-5e4f-b4f2-83a203e83697
- type: evidenced-by
  target: urn:mif:0e04d8b9-b689-5d30-8178-d8bf57c5a735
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

# Approve or refuse the release

A maintainer reads the changes and approves or refuses the release.

This record is invented. It belongs to the Tidepool release fixture.

## Relationships

- followed-by [Is the release approved?](urn:mif:c19dc40f-15a3-5e83-b76b-cff3e7f5825a)
- activity-performed-by [Maintainer](urn:mif:b22f36dd-c232-5ef8-87ed-a382244fa87a)
- evidenced-by [Procedure: who approves](urn:mif:27095d06-dc71-5e4f-b4f2-83a203e83697)
- evidenced-by [Maintainer: always approved](urn:mif:0e04d8b9-b689-5d30-8178-d8bf57c5a735)
- evidenced-by [Ten Tidepool releases, March to November 2026](urn:mif:bea8d610-db0b-5d18-9804-640c32307709)
