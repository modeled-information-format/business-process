---
id: 43f5d02b-1654-5a21-8f9c-e98fbb32a206
type: procedural
created: '2026-12-29T09:00:00Z'
modified: '2026-12-29T09:00:00Z'
title: Verify the signatures
summary: The release manager downloads the files and verifies their signatures.
namespace: _procedural/processes
ontology:
  '@type': OntologyReference
  id: business-process
  version: 0.4.0
entity:
  name: Verify the signatures
  entity_type: process-activity
  entity_id: REL-A8
  activity_type: user
  display_order: 8
  side_effect: read
  reversible: true
  work_outputs:
  - label: Signature result
    done_when: The signature of every file was checked
    allowed_values:
    - pass
    - fail
  status: disputed
  evidence_level: observed-in-practice
relationships:
- type: followed-by
  target: urn:mif:ba640757-facd-53e2-891d-313c1e5da68f
- type: activity-performed-by
  target: urn:mif:41d7467a-91a1-58fe-a812-7081f37648ce
- type: evidenced-by
  target: urn:mif:74331c49-11c4-596a-a383-1c3b71950016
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

# Verify the signatures

The release manager downloads the files and verifies their signatures.

This record is invented. It belongs to the Tidepool release fixture.

## Relationships

- followed-by [Do the signatures verify?](urn:mif:ba640757-facd-53e2-891d-313c1e5da68f)
- activity-performed-by [Release manager](urn:mif:41d7467a-91a1-58fe-a812-7081f37648ce)
- evidenced-by [Procedure: verifying signatures](urn:mif:74331c49-11c4-596a-a383-1c3b71950016)
- evidenced-by [Ten Tidepool releases, March to November 2026](urn:mif:bea8d610-db0b-5d18-9804-640c32307709)
