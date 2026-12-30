---
id: "ebd12d05-8860-5c8d-a989-4593d332328c"
type: "procedural"
created: "2026-12-30T00:00:00Z"
modified: "2026-12-30T00:00:00Z"
title: "Watch the runs"
summary: "Watch the runs. A draft taken from the sources."
namespace: "_procedural/processes"
ontology:
  '@type': "OntologyReference"
  id: "business-process"
  version: "0.3.0"
entity:
  name: "Watch the runs"
  entity_type: "process-activity"
  entity_id: "MIF-RS-RELEASE-M1"
  activity_type: "service"
  display_order: 90
  known_ambiguities:
  - "That the /release skill does this step rests on one general sentence in RELEASING.md (lines 50-51). The step itself names nobody"
  status: "draft"
  evidence_level: "quote-verified"
relationships:
- type: "followed-by"
  target: "urn:mif:3012e457-32af-5de0-bd07-56ce38ec013c"
- type: "activity-performed-by"
  target: "urn:mif:100b6046-3274-540a-a1a8-c910174342df"
- type: "evidenced-by"
  target: "urn:mif:3140b471-e3fc-5864-adb1-03eb86f25575"
- type: "evidenced-by"
  target: "urn:mif:9326ef84-9d54-53d9-a400-b71bf47dc2f4"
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

# Watch the runs

Watch the runs. A draft taken from the sources.

## Relationships

- followed-by [Report each run as it lands](urn:mif:3012e457-32af-5de0-bd07-56ce38ec013c)
- activity-performed-by [/release skill](urn:mif:100b6046-3274-540a-a1a8-c910174342df)
- evidenced-by [SKILL.md, line 196](urn:mif:3140b471-e3fc-5864-adb1-03eb86f25575)
- evidenced-by [RELEASING.md, line 218](urn:mif:9326ef84-9d54-53d9-a400-b71bf47dc2f4)
- evidenced-by [RELEASING.md, lines 50-51](urn:mif:f720ef45-a411-5547-bb05-db84cdc44a88)
