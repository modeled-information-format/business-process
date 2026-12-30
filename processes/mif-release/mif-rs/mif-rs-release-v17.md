---
id: "c3fa67d7-7fa0-5eb7-b3f5-e8fc086b08a3"
type: "procedural"
created: "2026-12-30T00:00:00Z"
modified: "2026-12-30T00:00:00Z"
title: "Test each installed binary crate"
summary: "Test each installed binary crate. A draft taken from the sources."
namespace: "_procedural/processes"
ontology:
  '@type': "OntologyReference"
  id: "business-process"
  version: "0.2.0"
entity:
  name: "Test each installed binary crate"
  entity_type: "process-activity"
  entity_id: "MIF-RS-RELEASE-V17"
  activity_type: "manual"
  display_order: 111
  known_ambiguities:
  - "The sources do not say whether a person or a system does this. The activity_type is assumed"
  status: "draft"
  evidence_level: "quote-verified"
relationships:
- type: "followed-by"
  target: "urn:mif:f673142c-5ba1-528c-a906-b04afd87bade"
- type: "activity-performed-by"
  target: "urn:mif:6cd4ea9c-6795-5793-baf5-58b7b718f62d"
- type: "evidenced-by"
  target: "urn:mif:6cafbfed-211d-5853-bbe3-c9f4a26c365e"
- type: "evidenced-by"
  target: "urn:mif:4ced4514-5665-5ad3-8d69-b0d08d3a9e31"
temporal:
  validFrom: "2026-12-30T00:00:00Z"
  recordedAt: "2026-12-30T00:00:00Z"
provenance:
  sourceType: "agent_inferred"
  agent: "Claude Code with Claude Opus 5.6: five separate readers, one model; differences settled with the source"
  sourceRef: "modeled-information-format/mif-rs/blob/5fa392c29bdf4dde348ab3aab84fef58629d885c/docs/runbooks/RELEASING.md, modeled-information-format/mif-rs/blob/3c7a94a2394b04f173f407b76fc4161e009f582e/.github/skills/release/SKILL.md"
---

# Test each installed binary crate

Test each installed binary crate. A draft taken from the sources.

## Relationships

- followed-by [Summarize the release for the user](urn:mif:f673142c-5ba1-528c-a906-b04afd87bade)
- activity-performed-by [Not stated in the sources](urn:mif:6cd4ea9c-6795-5793-baf5-58b7b718f62d)
- evidenced-by [RELEASING.md, line 304](urn:mif:6cafbfed-211d-5853-bbe3-c9f4a26c365e)
- evidenced-by [RELEASING.md, line 310](urn:mif:4ced4514-5665-5ad3-8d69-b0d08d3a9e31)
