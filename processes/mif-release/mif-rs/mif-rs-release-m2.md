---
id: "3012e457-32af-5de0-bd07-56ce38ec013c"
type: "procedural"
created: "2026-12-30T00:00:00Z"
modified: "2026-12-30T00:00:00Z"
title: "Report each run as it lands"
summary: "Report each run as it lands. A draft taken from the sources."
namespace: "_procedural/processes"
ontology:
  '@type': "OntologyReference"
  id: "business-process"
  version: "0.3.0"
entity:
  name: "Report each run as it lands"
  entity_type: "process-activity"
  entity_id: "MIF-RS-RELEASE-M2"
  activity_type: "service"
  display_order: 91
  known_ambiguities:
  - "That the /release skill does this step rests on one general sentence in RELEASING.md (lines 50-51). The step itself names nobody"
  status: "draft"
  evidence_level: "quote-verified"
relationships:
- type: "followed-by"
  target: "urn:mif:023c8690-f4ae-5453-a446-1dcd96aae63d"
- type: "activity-performed-by"
  target: "urn:mif:100b6046-3274-540a-a1a8-c910174342df"
- type: "evidenced-by"
  target: "urn:mif:7c3c6419-f8a0-5a88-ada2-6a41933fa8cc"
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

# Report each run as it lands

Report each run as it lands. A draft taken from the sources.

## Relationships

- followed-by [Report the step conclusions of the publish run and the skipped crates](urn:mif:023c8690-f4ae-5453-a446-1dcd96aae63d)
- activity-performed-by [/release skill](urn:mif:100b6046-3274-540a-a1a8-c910174342df)
- evidenced-by [SKILL.md, line 197](urn:mif:7c3c6419-f8a0-5a88-ada2-6a41933fa8cc)
- evidenced-by [RELEASING.md, lines 50-51](urn:mif:f720ef45-a411-5547-bb05-db84cdc44a88)
