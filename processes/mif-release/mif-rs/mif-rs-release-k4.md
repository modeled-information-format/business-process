---
id: "fd5a1414-21e8-5d84-9fd5-a3790fac909e"
type: "procedural"
created: "2026-12-30T00:00:00Z"
modified: "2026-12-30T00:00:00Z"
title: "Yank the version"
summary: "Yank the version. A draft taken from the sources."
namespace: "_procedural/processes"
ontology:
  '@type': "OntologyReference"
  id: "business-process"
  version: "0.2.0"
entity:
  name: "Yank the version"
  entity_type: "process-activity"
  entity_id: "MIF-RS-RELEASE-K4"
  activity_type: "manual"
  display_order: 124
  known_ambiguities:
  - "The sources do not say whether a person or a system does this. The activity_type is assumed"
  status: "draft"
  evidence_level: "quote-verified"
relationships:
- type: "followed-by"
  target: "urn:mif:50bd08df-71fb-5f58-91ac-146106af11e1"
- type: "activity-performed-by"
  target: "urn:mif:6cd4ea9c-6795-5793-baf5-58b7b718f62d"
- type: "evidenced-by"
  target: "urn:mif:3222b630-2f10-585c-89dd-54b587b8be15"
temporal:
  validFrom: "2026-12-30T00:00:00Z"
  recordedAt: "2026-12-30T00:00:00Z"
provenance:
  sourceType: "agent_inferred"
  agent: "Claude Code with Claude Opus 5.6: five separate readers, one model; differences settled with the source"
  sourceRef: "modeled-information-format/mif-rs/blob/5fa392c29bdf4dde348ab3aab84fef58629d885c/docs/runbooks/RELEASING.md, modeled-information-format/mif-rs/blob/3c7a94a2394b04f173f407b76fc4161e009f582e/.github/skills/release/SKILL.md"
---

# Yank the version

Yank the version. A draft taken from the sources.

## Relationships

- followed-by [Version yanked](urn:mif:50bd08df-71fb-5f58-91ac-146106af11e1)
- activity-performed-by [Not stated in the sources](urn:mif:6cd4ea9c-6795-5793-baf5-58b7b718f62d)
- evidenced-by [RELEASING.md, line 332](urn:mif:3222b630-2f10-585c-89dd-54b587b8be15)
