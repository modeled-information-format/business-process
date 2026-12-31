---
id: 60decc32-816e-59c4-a655-07c217993c9a
type: procedural
created: '2026-12-29T09:00:00Z'
modified: '2026-12-29T09:00:00Z'
title: Withdraw the release
summary: The release manager withdraws the release and warns users.
namespace: _procedural/processes
ontology:
  '@type': OntologyReference
  id: business-process
  version: 0.4.0
entity:
  name: Withdraw the release
  entity_type: process-activity
  entity_id: REL-A10
  activity_type: user
  display_order: 10
  side_effect: commit
  status: confirmed
  evidence_level: observed-in-practice
relationships:
- type: followed-by
  target: urn:mif:a89527d6-7a89-53e8-88cd-78e1b89907af
- type: activity-performed-by
  target: urn:mif:41d7467a-91a1-58fe-a812-7081f37648ce
- type: evidenced-by
  target: urn:mif:c8a900eb-9c16-593d-958e-4a7342c71c8a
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

# Withdraw the release

The release manager withdraws the release and warns users.

This record is invented. It belongs to the Tidepool release fixture.

## Relationships

- followed-by [Withdrawn](urn:mif:a89527d6-7a89-53e8-88cd-78e1b89907af)
- activity-performed-by [Release manager](urn:mif:41d7467a-91a1-58fe-a812-7081f37648ce)
- evidenced-by [Procedure: withdrawing a release](urn:mif:c8a900eb-9c16-593d-958e-4a7342c71c8a)
- evidenced-by [Ten Tidepool releases, March to November 2026](urn:mif:bea8d610-db0b-5d18-9804-640c32307709)
