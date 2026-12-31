---
id: "d0ca286b-3cae-5863-bfc4-e3f33b2c8195"
type: "procedural"
created: "2026-12-30T00:00:00Z"
modified: "2026-12-30T00:00:00Z"
title: "Run the local checks on the fix"
summary: "Run the local checks on the fix. A draft taken from the sources."
namespace: "_procedural/processes"
ontology:
  '@type': "OntologyReference"
  id: "business-process"
  version: "0.4.0"
entity:
  name: "Run the local checks on the fix"
  entity_type: "process-activity"
  entity_id: "MIF-RS-RELEASE-L3"
  activity_type: "manual"
  display_order: 133
  known_ambiguities:
  - "The sources do not say whether a person or a system does this. The activity_type is assumed"
  status: "draft"
  evidence_level: "quote-verified"
relationships:
- type: "followed-by"
  target: "urn:mif:a212a784-f8f8-5e0f-942b-c1ddd93d3466"
- type: "activity-performed-by"
  target: "urn:mif:6cd4ea9c-6795-5793-baf5-58b7b718f62d"
- type: "evidenced-by"
  target: "urn:mif:55c22220-e056-5cd6-b6eb-be9c464ca0dd"
temporal:
  validFrom: "2026-12-30T00:00:00Z"
  recordedAt: "2026-12-30T00:00:00Z"
provenance:
  sourceType: "agent_inferred"
  agent: "Claude Code with Claude Opus 5.6: five separate readers, one model; differences settled with the source"
  sourceRef: "modeled-information-format/mif-rs/blob/5fa392c29bdf4dde348ab3aab84fef58629d885c/docs/runbooks/RELEASING.md, modeled-information-format/mif-rs/blob/3c7a94a2394b04f173f407b76fc4161e009f582e/.github/skills/release/SKILL.md"
---

# Run the local checks on the fix

Run the local checks on the fix. A draft taken from the sources.

## Relationships

- followed-by [Bump the workspace version for the hotfix](urn:mif:a212a784-f8f8-5e0f-942b-c1ddd93d3466)
- activity-performed-by [Not stated in the sources](urn:mif:6cd4ea9c-6795-5793-baf5-58b7b718f62d)
- evidenced-by [RELEASING.md, lines 371-372](urn:mif:55c22220-e056-5cd6-b6eb-be9c464ca0dd)
