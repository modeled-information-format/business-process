---
id: "6d660727-6020-529b-9c8e-8b202d225673"
type: "procedural"
created: "2026-12-30T00:00:00Z"
modified: "2026-12-30T00:00:00Z"
title: "Bump the version in the 8 workspace dependency entries"
summary: "Bump the version in the 8 workspace dependency entries. A draft taken from the sources."
namespace: "_procedural/processes"
ontology:
  '@type': "OntologyReference"
  id: "business-process"
  version: "0.4.0"
entity:
  name: "Bump the version in the 8 workspace dependency entries"
  entity_type: "process-activity"
  entity_id: "MIF-RS-RELEASE-A17"
  activity_type: "manual"
  display_order: 28
  known_ambiguities:
  - "The sources do not say whether a person or a system does this. The activity_type is assumed"
  status: "draft"
  evidence_level: "quote-verified"
relationships:
- type: "followed-by"
  target: "urn:mif:9d4df583-ab90-5196-a96f-323cfc8283c1"
- type: "activity-performed-by"
  target: "urn:mif:6cd4ea9c-6795-5793-baf5-58b7b718f62d"
- type: "evidenced-by"
  target: "urn:mif:fa76d32a-0ee6-576d-be65-541f5abdf22a"
- type: "evidenced-by"
  target: "urn:mif:95134cd6-adf0-5c10-9dc8-d3a0ede46392"
temporal:
  validFrom: "2026-12-30T00:00:00Z"
  recordedAt: "2026-12-30T00:00:00Z"
provenance:
  sourceType: "agent_inferred"
  agent: "Claude Code with Claude Opus 5.6: five separate readers, one model; differences settled with the source"
  sourceRef: "modeled-information-format/mif-rs/blob/5fa392c29bdf4dde348ab3aab84fef58629d885c/docs/runbooks/RELEASING.md, modeled-information-format/mif-rs/blob/3c7a94a2394b04f173f407b76fc4161e009f582e/.github/skills/release/SKILL.md"
---

# Bump the version in the 8 workspace dependency entries

Bump the version in the 8 workspace dependency entries. A draft taken from the sources.

## Relationships

- followed-by [Regenerate `Cargo.lock`](urn:mif:9d4df583-ab90-5196-a96f-323cfc8283c1)
- activity-performed-by [Not stated in the sources](urn:mif:6cd4ea9c-6795-5793-baf5-58b7b718f62d)
- evidenced-by [RELEASING.md, lines 87-89](urn:mif:fa76d32a-0ee6-576d-be65-541f5abdf22a)
- evidenced-by [RELEASING.md, lines 138-139](urn:mif:95134cd6-adf0-5c10-9dc8-d3a0ede46392)
