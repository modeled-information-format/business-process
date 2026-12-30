---
id: 295d7725-7e67-5d24-905d-abd92aed0add
type: semantic
created: '2026-12-29T09:00:00Z'
modified: '2026-12-29T09:00:00Z'
title: Two people for a release
summary: One person must not both approve and tag a release.
namespace: _semantic/process-rules
ontology:
  '@type': OntologyReference
  id: business-process
  version: 0.2.0
entity:
  name: Two people for a release
  entity_type: process-rule
  entity_id: RULE-1
  statements:
  - The release process shall have a release approved by a person other than the one who pushes its tag.
  constraint_type: organizational
  hardness: hard
  modalities:
  - obligation
  status: active
  evidence_level: quote-verified
  authority: Release procedure, section 3
  order_template: separation-of-duties
  applies_to_ids:
  - REL-A4
  - REL-A5
  check_method: not-checked
relationships:
- type: governs-work
  target: urn:mif:579d27bd-cb0d-5a21-b770-dc427a0e4d01
- type: governs-work
  target: urn:mif:b78a96d0-2eed-5f08-bff7-ff02a89fd9a5
- type: evidenced-by
  target: urn:mif:42337341-8fb4-577e-88bb-f4cad8b70b6e
temporal:
  validFrom: '2026-12-29T09:00:00Z'
  recordedAt: '2026-12-29T09:00:00Z'
provenance:
  sourceType: agent_inferred
  sourceRef: fixtures/tidepool-release/sources
  agent: claude-opus-5-6
---

# Two people for a release

One person must not both approve and tag a release.

This record is invented. It belongs to the Tidepool release fixture.

## Relationships

- governs-work [Approve or refuse the release](urn:mif:579d27bd-cb0d-5a21-b770-dc427a0e4d01)
- governs-work [Push the tag](urn:mif:b78a96d0-2eed-5f08-bff7-ff02a89fd9a5)
- evidenced-by [Procedure: two people](urn:mif:42337341-8fb4-577e-88bb-f4cad8b70b6e)
