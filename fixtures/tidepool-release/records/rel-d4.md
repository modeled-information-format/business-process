---
id: b3e1d9dd-bdfc-55ad-8a4f-1262f616e730
type: procedural
created: '2026-12-29T09:00:00Z'
modified: '2026-12-29T09:00:00Z'
title: Both jobs are done
summary: The process goes on when both jobs are done.
namespace: _procedural/processes
ontology:
  '@type': OntologyReference
  id: business-process
  version: 0.3.0
entity:
  name: Both jobs are done
  entity_type: decision-point
  entity_id: REL-D4
  gateway_kind: parallel
  direction: join
  status: confirmed
  evidence_level: quote-verified
relationships:
- type: followed-by
  target: urn:mif:43f5d02b-1654-5a21-8f9c-e98fbb32a206
- type: evidenced-by
  target: urn:mif:74331c49-11c4-596a-a383-1c3b71950016
temporal:
  validFrom: '2026-12-29T09:00:00Z'
  recordedAt: '2026-12-29T09:00:00Z'
provenance:
  sourceType: agent_inferred
  sourceRef: fixtures/tidepool-release/sources
  agent: claude-opus-5-6
---

# Both jobs are done

The process goes on when both jobs are done.

This record is invented. It belongs to the Tidepool release fixture.

## Relationships

- followed-by [Verify the signatures](urn:mif:43f5d02b-1654-5a21-8f9c-e98fbb32a206)
- evidenced-by [Procedure: verifying signatures](urn:mif:74331c49-11c4-596a-a383-1c3b71950016)
