---
id: "df138a82-c6bc-573f-9aee-1895a80517e5"
type: "procedural"
created: "2026-12-30T00:00:00Z"
modified: "2026-12-30T00:00:00Z"
title: "Ask the user what this release contains"
summary: "Ask the user what this release contains. A draft taken from the sources."
namespace: "_procedural/processes"
ontology:
  '@type': "OntologyReference"
  id: "business-process"
  version: "0.2.0"
entity:
  name: "Ask the user what this release contains"
  entity_type: "process-activity"
  entity_id: "MIF-RS-RELEASE-A12"
  activity_type: "service"
  display_order: 20
  known_ambiguities:
  - "That the /release skill does this step rests on one general sentence in RELEASING.md (lines 50-51). The step itself names nobody"
  status: "draft"
  evidence_level: "quote-verified"
relationships:
- type: "followed-by"
  target: "urn:mif:c2af0bc2-b1a0-5082-8ca6-53af4ffbea6c"
- type: "activity-performed-by"
  target: "urn:mif:100b6046-3274-540a-a1a8-c910174342df"
- type: "evidenced-by"
  target: "urn:mif:4690014c-ae73-523b-8cac-6ffb8276ad4f"
- type: "evidenced-by"
  target: "urn:mif:baddde74-f54a-5850-b7ef-189985d317a8"
- type: "evidenced-by"
  target: "urn:mif:f720ef45-a411-5547-bb05-db84cdc44a88"
temporal:
  validFrom: "2026-12-30T00:00:00Z"
  recordedAt: "2026-12-30T00:00:00Z"
provenance:
  sourceType: "agent_inferred"
  agent: "Claude Code with Claude Opus 5.6: five separate readers, one model; differences settled with the source"
  sourceRef: "modeled-information-format/mif-rs/blob/5fa392c29bdf4dde348ab3aab84fef58629d885c/docs/runbooks/RELEASING.md, modeled-information-format/mif-rs/blob/3c7a94a2394b04f173f407b76fc4161e009f582e/.github/skills/release/SKILL.md"
---

# Ask the user what this release contains

Ask the user what this release contains. A draft taken from the sources.

## Relationships

- followed-by [Release stopped before release prep](urn:mif:c2af0bc2-b1a0-5082-8ca6-53af4ffbea6c)
- activity-performed-by [/release skill](urn:mif:100b6046-3274-540a-a1a8-c910174342df)
- evidenced-by [SKILL.md, line 128](urn:mif:4690014c-ae73-523b-8cac-6ffb8276ad4f)
- evidenced-by [RELEASING.md, lines 435-436](urn:mif:baddde74-f54a-5850-b7ef-189985d317a8)
- evidenced-by [RELEASING.md, lines 50-51](urn:mif:f720ef45-a411-5547-bb05-db84cdc44a88)
