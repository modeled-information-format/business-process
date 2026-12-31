---
id: f87194f0-c2f2-56a2-9897-7b5feb7240ed
type: episodic
created: '2026-12-29T09:00:00Z'
modified: '2026-12-29T09:00:00Z'
title: Is every release approved?
summary: The procedure and the maintainer say yes. The release manager and the log say no.
namespace: _episodic/disagreements
ontology:
  '@type': OntologyReference
  id: business-process
  version: 0.4.0
entity:
  name: Is every release approved?
  entity_type: source-disagreement
  entity_id: DIS-1
  claims:
  - claim: A maintainer approves or refuses every release
    evidence_id: EV-17
  - claim: Every release is approved first
    evidence_id: EV-15
  - claim: The release manager pushes the tag when nobody is around
    evidence_id: EV-12
  - claim: 2 of 9 tagged releases have no approval
    evidence_id: RUN-1
  disagreement_kind: missing-element
  suspected_cause: unknown
  resolution_state: open
relationships:
- type: disputes
  target: urn:mif:579d27bd-cb0d-5a21-b770-dc427a0e4d01
- type: disputes
  target: urn:mif:295d7725-7e67-5d24-905d-abd92aed0add
- type: evidenced-by
  target: urn:mif:27095d06-dc71-5e4f-b4f2-83a203e83697
- type: evidenced-by
  target: urn:mif:0e04d8b9-b689-5d30-8178-d8bf57c5a735
- type: evidenced-by
  target: urn:mif:6a12975a-fe7d-5e00-9f5c-d00b50454fa1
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

# Is every release approved?

The procedure and the maintainer say yes. The release manager and the log say no.

This record is invented. It belongs to the Tidepool release fixture.

## Relationships

- disputes [Approve or refuse the release](urn:mif:579d27bd-cb0d-5a21-b770-dc427a0e4d01)
- disputes [Two people for a release](urn:mif:295d7725-7e67-5d24-905d-abd92aed0add)
- evidenced-by [Procedure: who approves](urn:mif:27095d06-dc71-5e4f-b4f2-83a203e83697)
- evidenced-by [Maintainer: always approved](urn:mif:0e04d8b9-b689-5d30-8178-d8bf57c5a735)
- evidenced-by [Release manager: pushing without approval](urn:mif:6a12975a-fe7d-5e00-9f5c-d00b50454fa1)
- evidenced-by [Ten Tidepool releases, March to November 2026](urn:mif:bea8d610-db0b-5d18-9804-640c32307709)
