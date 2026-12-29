---
id: 36db7530-6f18-5758-9285-be93c9da2ad5
type: episodic
created: '2026-12-29T09:00:00Z'
modified: '2026-12-29T09:00:00Z'
title: Is every release verified before it is announced?
summary: The procedure says yes. The release manager and the log say no.
namespace: _episodic/disagreements
ontology:
  '@type': OntologyReference
  id: business-process
  version: 0.1.0
entity:
  name: Is every release verified before it is announced?
  entity_type: source-disagreement
  entity_id: DIS-2
  claims:
  - claim: A version is announced when every signature verifies
    evidence_id: EV-11
  - claim: The release manager once announced a version without checking it
    evidence_id: EV-14
  - claim: 1 of 8 announced releases has no verification
    evidence_id: RUN-1
  disagreement_kind: missing-element
  suspected_cause: unknown
  resolution_state: open
relationships:
- type: disputes
  target: urn:mif:43f5d02b-1654-5a21-8f9c-e98fbb32a206
- type: evidenced-by
  target: urn:mif:253e3dcd-e8f6-57c5-a016-5edb6f771238
- type: evidenced-by
  target: urn:mif:b6bc1b80-abbd-591d-b546-e5a8126188af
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

# Is every release verified before it is announced?

The procedure says yes. The release manager and the log say no.

This record is invented. It belongs to the Tidepool release fixture.

## Relationships

- disputes [Verify the signatures](urn:mif:43f5d02b-1654-5a21-8f9c-e98fbb32a206)
- evidenced-by [Procedure: announcing](urn:mif:253e3dcd-e8f6-57c5-a016-5edb6f771238)
- evidenced-by [Release manager: announcing without a check](urn:mif:b6bc1b80-abbd-591d-b546-e5a8126188af)
- evidenced-by [Ten Tidepool releases, March to November 2026](urn:mif:bea8d610-db0b-5d18-9804-640c32307709)
