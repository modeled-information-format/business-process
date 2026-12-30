---
id: "5ee0749d-560a-52f1-bb3b-1321b8ab4137"
type: "procedural"
created: "2026-12-30T00:00:00Z"
modified: "2026-12-30T00:00:00Z"
title: "State the resolved version in the first progress message"
summary: "State the resolved version in the first progress message. A draft taken from the sources."
namespace: "_procedural/processes"
ontology:
  '@type': "OntologyReference"
  id: "business-process"
  version: "0.2.0"
entity:
  name: "State the resolved version in the first progress message"
  entity_type: "process-activity"
  entity_id: "MIF-RS-RELEASE-A8"
  activity_type: "service"
  display_order: 13
  known_ambiguities:
  - "That the /release skill does this step rests on one general sentence in RELEASING.md (lines 50-51). The step itself names nobody"
  status: "draft"
  evidence_level: "quote-verified"
relationships:
- type: "followed-by"
  target: "urn:mif:7e675ae0-fb12-5c81-83ff-3332127d261f"
- type: "activity-performed-by"
  target: "urn:mif:100b6046-3274-540a-a1a8-c910174342df"
- type: "evidenced-by"
  target: "urn:mif:1071e611-c835-5e92-8943-cbba7f78d9fe"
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

# State the resolved version in the first progress message

State the resolved version in the first progress message. A draft taken from the sources.

## Relationships

- followed-by [Check that the new version is greater](urn:mif:7e675ae0-fb12-5c81-83ff-3332127d261f)
- activity-performed-by [/release skill](urn:mif:100b6046-3274-540a-a1a8-c910174342df)
- evidenced-by [SKILL.md, lines 122-123](urn:mif:1071e611-c835-5e92-8943-cbba7f78d9fe)
- evidenced-by [RELEASING.md, lines 50-51](urn:mif:f720ef45-a411-5547-bb05-db84cdc44a88)
