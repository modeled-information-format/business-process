---
id: 8119214a-5df1-538e-847e-2f0edaeb2f70
type: episodic
created: '2026-12-29T09:00:00Z'
modified: '2026-12-29T09:00:00Z'
title: Should code run the release check?
summary: The check follows fixed rules and gives pass or fail.
namespace: _episodic/assessments
ontology:
  '@type': OntologyReference
  id: business-process
  version: 0.4.0
entity:
  name: Should code run the release check?
  entity_type: automation-assessment
  entity_id: ASM-1
  assessed_on: '2026-12-29'
  recommendation: automate
  recommended_execution: code
  factors:
  - factor: Stability of rules
    rating: high
    basis: EV-02
  - factor: Harm if wrong
    rating: high
    basis: EV-08
  assessor_kind: model
relationships:
- type: assesses
  target: urn:mif:cea95bd2-63e7-5aec-abb5-77bb1479d0dc
- type: decided-by
  target: urn:mif:41d7467a-91a1-58fe-a812-7081f37648ce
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

# Should code run the release check?

The check follows fixed rules and gives pass or fail.

This record is invented. It belongs to the Tidepool release fixture.

## Relationships

- assesses [Run the release check](urn:mif:cea95bd2-63e7-5aec-abb5-77bb1479d0dc)
- decided-by [Release manager](urn:mif:41d7467a-91a1-58fe-a812-7081f37648ce)
- evidenced-by [Ten Tidepool releases, March to November 2026](urn:mif:bea8d610-db0b-5d18-9804-640c32307709)
