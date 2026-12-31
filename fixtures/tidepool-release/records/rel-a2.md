---
id: cea95bd2-63e7-5aec-abb5-77bb1479d0dc
type: procedural
created: '2026-12-29T09:00:00Z'
modified: '2026-12-29T09:00:00Z'
title: Run the release check
summary: The build system checks the exact commit to be released.
namespace: _procedural/processes
ontology:
  '@type': OntologyReference
  id: business-process
  version: 0.4.0
entity:
  name: Run the release check
  entity_type: process-activity
  entity_id: REL-A2
  activity_type: service
  display_order: 2
  side_effect: read
  reversible: true
  work_outputs:
  - label: Check result
    done_when: The result is recorded on the commit
    allowed_values:
    - pass
    - fail
  status: confirmed
  evidence_level: observed-in-practice
relationships:
- type: followed-by
  target: urn:mif:405761cd-6020-5df9-ad29-06961203085f
- type: activity-performed-by
  target: urn:mif:5bf3f391-f0f5-5f49-8c5c-8d11411e387f
- type: evidenced-by
  target: urn:mif:de2a14a4-47b5-5467-88a5-800aeecb63d9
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

# Run the release check

The build system checks the exact commit to be released.

This record is invented. It belongs to the Tidepool release fixture.

## Relationships

- followed-by [Did the check pass?](urn:mif:405761cd-6020-5df9-ad29-06961203085f)
- activity-performed-by [Build system](urn:mif:5bf3f391-f0f5-5f49-8c5c-8d11411e387f)
- evidenced-by [Procedure: running the check](urn:mif:de2a14a4-47b5-5467-88a5-800aeecb63d9)
- evidenced-by [Ten Tidepool releases, March to November 2026](urn:mif:bea8d610-db0b-5d18-9804-640c32307709)
