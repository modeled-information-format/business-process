---
id: c19dc40f-15a3-5e83-b76b-cff3e7f5825a
type: procedural
created: '2026-12-29T09:00:00Z'
modified: '2026-12-29T09:00:00Z'
title: Is the release approved?
summary: A refused release goes no further.
namespace: _procedural/processes
ontology:
  '@type': OntologyReference
  id: business-process
  version: 0.4.0
entity:
  name: Is the release approved?
  entity_type: decision-point
  entity_id: REL-D2
  status: confirmed
  evidence_level: quote-verified
  outcomes:
  - label: Approved
    condition: A maintainer approved the release
    target_id: REL-A5
  - label: Refused
    condition: A maintainer refused the release
    target_id: REL-E3
  gateway_kind: exclusive
  direction: split
  question: Did a maintainer approve the release?
  judgment_needed: true
relationships:
- type: followed-by
  target: urn:mif:b78a96d0-2eed-5f08-bff7-ff02a89fd9a5
- type: followed-by
  target: urn:mif:bfdc253a-be1a-5d64-94c5-947b419f39e2
- type: decided-by
  target: urn:mif:b22f36dd-c232-5ef8-87ed-a382244fa87a
- type: evidenced-by
  target: urn:mif:27095d06-dc71-5e4f-b4f2-83a203e83697
- type: evidenced-by
  target: urn:mif:690659e2-7c99-5b8c-8cd3-6ed044f3e4f1
temporal:
  validFrom: '2026-12-29T09:00:00Z'
  recordedAt: '2026-12-29T09:00:00Z'
provenance:
  sourceType: agent_inferred
  sourceRef: fixtures/tidepool-release/sources
  agent: claude-opus-5-6
---

# Is the release approved?

A refused release goes no further.

This record is invented. It belongs to the Tidepool release fixture.

## Relationships

- followed-by [Push the tag](urn:mif:b78a96d0-2eed-5f08-bff7-ff02a89fd9a5)
- followed-by [Refused](urn:mif:bfdc253a-be1a-5d64-94c5-947b419f39e2)
- decided-by [Maintainer](urn:mif:b22f36dd-c232-5ef8-87ed-a382244fa87a)
- evidenced-by [Procedure: who approves](urn:mif:27095d06-dc71-5e4f-b4f2-83a203e83697)
- evidenced-by [Procedure: a refused release](urn:mif:690659e2-7c99-5b8c-8cd3-6ed044f3e4f1)
