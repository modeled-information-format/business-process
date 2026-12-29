---
id: 9cbcd65b-42cd-5c83-9957-d2bfebb6e181
type: semantic
created: '2026-12-29T09:00:00Z'
modified: '2026-12-29T09:00:00Z'
title: Only a checked commit is released
summary: The check comes before the tag.
namespace: _semantic/process-rules
ontology:
  '@type': OntologyReference
  id: business-process
  version: 0.2.0
entity:
  name: Only a checked commit is released
  entity_type: process-rule
  entity_id: RULE-2
  statements:
  - The release process shall release only a commit that has passed the release check.
  constraint_type: technical-platform
  hardness: hard
  modalities:
  - obligation
  status: active
  evidence_level: quote-verified
  authority: Release procedure, section 2
  order_template: precedence
  applies_to_ids:
  - REL-A2
  - REL-A5
  check_method: automatic
relationships:
- type: governs-work
  target: urn:mif:cea95bd2-63e7-5aec-abb5-77bb1479d0dc
- type: evidenced-by
  target: urn:mif:0acfe921-8527-52d5-836c-6b57cf39f54b
temporal:
  validFrom: '2026-12-29T09:00:00Z'
  recordedAt: '2026-12-29T09:00:00Z'
provenance:
  sourceType: agent_inferred
  sourceRef: fixtures/tidepool-release/sources
  agent: claude-opus-5-6
---

# Only a checked commit is released

The check comes before the tag.

This record is invented. It belongs to the Tidepool release fixture.

## Relationships

- governs-work [Run the release check](urn:mif:cea95bd2-63e7-5aec-abb5-77bb1479d0dc)
- evidenced-by [Procedure: only a checked commit](urn:mif:0acfe921-8527-52d5-836c-6b57cf39f54b)
