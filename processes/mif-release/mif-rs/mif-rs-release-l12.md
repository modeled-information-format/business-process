---
id: "b8ce22fc-cdea-50fa-be63-09401ec6f0f2"
type: "procedural"
created: "2026-12-30T00:00:00Z"
modified: "2026-12-30T00:00:00Z"
title: "Yank the bad version from each affected crate"
summary: "Yank the bad version from each affected crate. A draft taken from the sources."
namespace: "_procedural/processes"
ontology:
  '@type': "OntologyReference"
  id: "business-process"
  version: "0.2.0"
entity:
  name: "Yank the bad version from each affected crate"
  entity_type: "process-activity"
  entity_id: "MIF-RS-RELEASE-L12"
  activity_type: "manual"
  display_order: 143
  known_ambiguities:
  - "The sources do not say whether a person or a system does this. The activity_type is assumed"
  status: "draft"
  evidence_level: "quote-verified"
relationships:
- type: "followed-by"
  target: "urn:mif:84114d1c-f1e4-5a16-8182-7594ca234637"
- type: "activity-performed-by"
  target: "urn:mif:6cd4ea9c-6795-5793-baf5-58b7b718f62d"
- type: "evidenced-by"
  target: "urn:mif:0f909f31-484f-5d2a-9d40-7b3aa2a9eb5d"
temporal:
  validFrom: "2026-12-30T00:00:00Z"
  recordedAt: "2026-12-30T00:00:00Z"
provenance:
  sourceType: "agent_inferred"
  agent: "Claude Code with Claude Opus 5.6: five separate readers, one model; differences settled with the source"
  sourceRef: "modeled-information-format/mif-rs/blob/5fa392c29bdf4dde348ab3aab84fef58629d885c/docs/runbooks/RELEASING.md, modeled-information-format/mif-rs/blob/3c7a94a2394b04f173f407b76fc4161e009f582e/.github/skills/release/SKILL.md"
---

# Yank the bad version from each affected crate

Yank the bad version from each affected crate. A draft taken from the sources.

## Relationships

- followed-by [The tag push triggers the workflows](urn:mif:84114d1c-f1e4-5a16-8182-7594ca234637)
- activity-performed-by [Not stated in the sources](urn:mif:6cd4ea9c-6795-5793-baf5-58b7b718f62d)
- evidenced-by [RELEASING.md, line 403](urn:mif:0f909f31-484f-5d2a-9d40-7b3aa2a9eb5d)
