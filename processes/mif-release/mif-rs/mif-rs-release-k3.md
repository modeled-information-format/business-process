---
id: "1d4f3693-b047-54d8-8211-827aaeb8aa8f"
type: "procedural"
created: "2026-12-30T00:00:00Z"
modified: "2026-12-30T00:00:00Z"
title: "Delete the local tag"
summary: "Delete the local tag. A draft taken from the sources."
namespace: "_procedural/processes"
ontology:
  '@type': "OntologyReference"
  id: "business-process"
  version: "0.2.0"
entity:
  name: "Delete the local tag"
  entity_type: "process-activity"
  entity_id: "MIF-RS-RELEASE-K3"
  activity_type: "manual"
  display_order: 121
  known_ambiguities:
  - "The sources do not say whether a person or a system does this. The activity_type is assumed"
  status: "draft"
  evidence_level: "quote-verified"
relationships:
- type: "followed-by"
  target: "urn:mif:4158bb90-366d-5725-b18f-3aeed2be0cee"
- type: "activity-performed-by"
  target: "urn:mif:6cd4ea9c-6795-5793-baf5-58b7b718f62d"
- type: "evidenced-by"
  target: "urn:mif:107b7351-de13-5535-8a53-b36def4a3c5e"
temporal:
  validFrom: "2026-12-30T00:00:00Z"
  recordedAt: "2026-12-30T00:00:00Z"
provenance:
  sourceType: "agent_inferred"
  agent: "Claude Code with Claude Opus 5.6: five separate readers, one model; differences settled with the source"
  sourceRef: "modeled-information-format/mif-rs/blob/5fa392c29bdf4dde348ab3aab84fef58629d885c/docs/runbooks/RELEASING.md, modeled-information-format/mif-rs/blob/3c7a94a2394b04f173f407b76fc4161e009f582e/.github/skills/release/SKILL.md"
---

# Delete the local tag

Delete the local tag. A draft taken from the sources.

## Relationships

- followed-by [GitHub Release rolled back](urn:mif:4158bb90-366d-5725-b18f-3aeed2be0cee)
- activity-performed-by [Not stated in the sources](urn:mif:6cd4ea9c-6795-5793-baf5-58b7b718f62d)
- evidenced-by [RELEASING.md, line 325](urn:mif:107b7351-de13-5535-8a53-b36def4a3c5e)
