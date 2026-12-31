---
id: "6278b5df-c7a2-5fea-a502-2f4e0a6c7e09"
type: "procedural"
created: "2026-12-30T00:00:00Z"
modified: "2026-12-30T00:00:00Z"
title: "Point users to a previous version"
summary: "Point users to a previous version. A draft taken from the sources."
namespace: "_procedural/processes"
ontology:
  '@type': "OntologyReference"
  id: "business-process"
  version: "0.4.0"
entity:
  name: "Point users to a previous version"
  entity_type: "process-activity"
  entity_id: "MIF-RS-RELEASE-K5"
  activity_type: "manual"
  display_order: 126
  known_ambiguities:
  - "The sources do not say whether a person or a system does this. The activity_type is assumed"
  status: "draft"
  evidence_level: "quote-verified"
relationships:
- type: "followed-by"
  target: "urn:mif:5a76088f-31ac-5c18-a8f2-f2e07107fe6e"
- type: "activity-performed-by"
  target: "urn:mif:6cd4ea9c-6795-5793-baf5-58b7b718f62d"
- type: "evidenced-by"
  target: "urn:mif:6a95d0f8-6443-5edb-8b0c-4f6b76e705a8"
temporal:
  validFrom: "2026-12-30T00:00:00Z"
  recordedAt: "2026-12-30T00:00:00Z"
provenance:
  sourceType: "agent_inferred"
  agent: "Claude Code with Claude Opus 5.6: five separate readers, one model; differences settled with the source"
  sourceRef: "modeled-information-format/mif-rs/blob/5fa392c29bdf4dde348ab3aab84fef58629d885c/docs/runbooks/RELEASING.md, modeled-information-format/mif-rs/blob/3c7a94a2394b04f173f407b76fc4161e009f582e/.github/skills/release/SKILL.md"
---

# Point users to a previous version

Point users to a previous version. A draft taken from the sources.

## Relationships

- followed-by [Delete the package version](urn:mif:5a76088f-31ac-5c18-a8f2-f2e07107fe6e)
- activity-performed-by [Not stated in the sources](urn:mif:6cd4ea9c-6795-5793-baf5-58b7b718f62d)
- evidenced-by [RELEASING.md, line 344](urn:mif:6a95d0f8-6443-5edb-8b0c-4f6b76e705a8)
