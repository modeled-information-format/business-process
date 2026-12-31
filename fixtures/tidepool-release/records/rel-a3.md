---
id: 72a4ccab-2e49-5f3a-8b79-0c3ae1bafef2
type: procedural
created: '2026-12-29T09:00:00Z'
modified: '2026-12-29T09:00:00Z'
title: Correct the fault
summary: A maintainer corrects the fault, and the check runs again.
namespace: _procedural/processes
ontology:
  '@type': OntologyReference
  id: business-process
  version: 0.4.0
entity:
  name: Correct the fault
  entity_type: process-activity
  entity_id: REL-A3
  activity_type: user
  display_order: 3
  side_effect: commit
  reversible: true
  status: confirmed
  evidence_level: observed-in-practice
relationships:
- type: followed-by
  target: urn:mif:cea95bd2-63e7-5aec-abb5-77bb1479d0dc
- type: activity-performed-by
  target: urn:mif:b22f36dd-c232-5ef8-87ed-a382244fa87a
- type: evidenced-by
  target: urn:mif:c41e062b-0d91-5a60-925b-20e4e031d939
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

# Correct the fault

A maintainer corrects the fault, and the check runs again.

This record is invented. It belongs to the Tidepool release fixture.

## Relationships

- followed-by [Run the release check](urn:mif:cea95bd2-63e7-5aec-abb5-77bb1479d0dc)
- activity-performed-by [Maintainer](urn:mif:b22f36dd-c232-5ef8-87ed-a382244fa87a)
- evidenced-by [Procedure: a failed check](urn:mif:c41e062b-0d91-5a60-925b-20e4e031d939)
- evidenced-by [Ten Tidepool releases, March to November 2026](urn:mif:bea8d610-db0b-5d18-9804-640c32307709)
