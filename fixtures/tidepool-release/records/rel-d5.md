---
id: ba640757-facd-53e2-891d-313c1e5da68f
type: procedural
created: '2026-12-29T09:00:00Z'
modified: '2026-12-29T09:00:00Z'
title: Do the signatures verify?
summary: Only a verified release is announced.
namespace: _procedural/processes
ontology:
  '@type': OntologyReference
  id: business-process
  version: 0.3.0
entity:
  name: Do the signatures verify?
  entity_type: decision-point
  entity_id: REL-D5
  status: confirmed
  evidence_level: quote-verified
  outcomes:
  - label: Verified
    condition: Every signature verifies
    test:
      input: Signature result
      operator: equal
      value: pass
    target_id: REL-A9
  - label: Not verified
    condition: A signature does not verify
    test:
      input: Signature result
      operator: equal
      value: fail
    target_id: REL-A10
  gateway_kind: exclusive
  direction: split
  question: Does every signature verify?
  judgment_needed: false
relationships:
- type: followed-by
  target: urn:mif:e19ceacd-8a3a-5bd8-8b06-21a132535db8
- type: followed-by
  target: urn:mif:60decc32-816e-59c4-a655-07c217993c9a
- type: decided-by
  target: urn:mif:41d7467a-91a1-58fe-a812-7081f37648ce
- type: evidenced-by
  target: urn:mif:c8a900eb-9c16-593d-958e-4a7342c71c8a
- type: evidenced-by
  target: urn:mif:253e3dcd-e8f6-57c5-a016-5edb6f771238
temporal:
  validFrom: '2026-12-29T09:00:00Z'
  recordedAt: '2026-12-29T09:00:00Z'
provenance:
  sourceType: agent_inferred
  sourceRef: fixtures/tidepool-release/sources
  agent: claude-opus-5-6
---

# Do the signatures verify?

Only a verified release is announced.

This record is invented. It belongs to the Tidepool release fixture.

## Relationships

- followed-by [Announce the version](urn:mif:e19ceacd-8a3a-5bd8-8b06-21a132535db8)
- followed-by [Withdraw the release](urn:mif:60decc32-816e-59c4-a655-07c217993c9a)
- decided-by [Release manager](urn:mif:41d7467a-91a1-58fe-a812-7081f37648ce)
- evidenced-by [Procedure: withdrawing a release](urn:mif:c8a900eb-9c16-593d-958e-4a7342c71c8a)
- evidenced-by [Procedure: announcing](urn:mif:253e3dcd-e8f6-57c5-a016-5edb6f771238)
