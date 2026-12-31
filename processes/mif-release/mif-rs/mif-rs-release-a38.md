---
id: "8e6de2e3-e8a7-55dd-8742-51b49ba44fb1"
type: "procedural"
created: "2026-12-30T00:00:00Z"
modified: "2026-12-30T00:00:00Z"
title: "Create the annotated tag on the merge commit"
summary: "Create the annotated tag on the merge commit. A draft taken from the sources."
namespace: "_procedural/processes"
ontology:
  '@type': "OntologyReference"
  id: "business-process"
  version: "0.4.0"
entity:
  name: "Create the annotated tag on the merge commit"
  entity_type: "process-activity"
  entity_id: "MIF-RS-RELEASE-A38"
  activity_type: "service"
  display_order: 55
  known_ambiguities:
  - "That the /release skill does this step rests on one general sentence in RELEASING.md (lines 50-51). The step itself names nobody"
  status: "draft"
  evidence_level: "quote-verified"
relationships:
- type: "followed-by"
  target: "urn:mif:dedcbd9c-47de-50fb-97e7-bc2d5dba3bdb"
- type: "activity-performed-by"
  target: "urn:mif:100b6046-3274-540a-a1a8-c910174342df"
- type: "evidenced-by"
  target: "urn:mif:2863e9d5-cbdd-561d-83b7-7116c72d15bb"
- type: "evidenced-by"
  target: "urn:mif:d3e72951-8211-5534-99fe-f2a0eb49dd92"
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

# Create the annotated tag on the merge commit

Create the annotated tag on the merge commit. A draft taken from the sources.

## Relationships

- followed-by [Push the tag](urn:mif:dedcbd9c-47de-50fb-97e7-bc2d5dba3bdb)
- activity-performed-by [/release skill](urn:mif:100b6046-3274-540a-a1a8-c910174342df)
- evidenced-by [SKILL.md, line 176](urn:mif:2863e9d5-cbdd-561d-83b7-7116c72d15bb)
- evidenced-by [RELEASING.md, line 182](urn:mif:d3e72951-8211-5534-99fe-f2a0eb49dd92)
- evidenced-by [RELEASING.md, lines 50-51](urn:mif:f720ef45-a411-5547-bb05-db84cdc44a88)
