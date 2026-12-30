---
id: b78a96d0-2eed-5f08-bff7-ff02a89fd9a5
type: procedural
created: '2026-12-29T09:00:00Z'
modified: '2026-12-29T09:00:00Z'
title: Push the tag
summary: The release manager pushes the version tag.
namespace: _procedural/processes
ontology:
  '@type': OntologyReference
  id: business-process
  version: 0.2.0
entity:
  name: Push the tag
  entity_type: process-activity
  entity_id: REL-A5
  activity_type: user
  display_order: 5
  side_effect: commit
  reversible: false
  status: confirmed
  evidence_level: observed-in-practice
relationships:
- type: followed-by
  target: urn:mif:edaca0cc-3ed3-5480-b3e6-3635c33c5d57
- type: activity-performed-by
  target: urn:mif:41d7467a-91a1-58fe-a812-7081f37648ce
- type: evidenced-by
  target: urn:mif:c89532e4-5cd9-542e-88fa-de6fa4ff575e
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

# Push the tag

The release manager pushes the version tag.

This record is invented. It belongs to the Tidepool release fixture.

## Relationships

- followed-by [Start both publishing jobs](urn:mif:edaca0cc-3ed3-5480-b3e6-3635c33c5d57)
- activity-performed-by [Release manager](urn:mif:41d7467a-91a1-58fe-a812-7081f37648ce)
- evidenced-by [Procedure: a pushed tag](urn:mif:c89532e4-5cd9-542e-88fa-de6fa4ff575e)
- evidenced-by [Ten Tidepool releases, March to November 2026](urn:mif:bea8d610-db0b-5d18-9804-640c32307709)
