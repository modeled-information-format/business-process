---
id: "bd57062f-4b22-5cb3-8b45-472cba460c6f"
type: "procedural"
created: "2026-12-30T00:00:00Z"
modified: "2026-12-30T00:00:00Z"
title: "Check whether the Homebrew workflow is enabled"
summary: "Check whether the Homebrew workflow is enabled. A draft taken from the sources."
namespace: "_procedural/processes"
ontology:
  '@type': "OntologyReference"
  id: "business-process"
  version: "0.4.0"
entity:
  name: "Check whether the Homebrew workflow is enabled"
  entity_type: "process-activity"
  entity_id: "MIF-RS-RELEASE-H1"
  activity_type: "service"
  display_order: 67
  known_ambiguities:
  - "That the /release skill does this step rests on one general sentence in RELEASING.md (lines 50-51). The step itself names nobody"
  status: "draft"
  evidence_level: "quote-verified"
relationships:
- type: "followed-by"
  target: "urn:mif:2066731f-5f85-5667-a334-9ece06690560"
- type: "activity-performed-by"
  target: "urn:mif:100b6046-3274-540a-a1a8-c910174342df"
- type: "evidenced-by"
  target: "urn:mif:1f10f5bc-1165-55ae-9ffa-3e876ae57144"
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

# Check whether the Homebrew workflow is enabled

Check whether the Homebrew workflow is enabled. A draft taken from the sources.

## Relationships

- followed-by [Check whether the tap repo exists](urn:mif:2066731f-5f85-5667-a334-9ece06690560)
- activity-performed-by [/release skill](urn:mif:100b6046-3274-540a-a1a8-c910174342df)
- evidenced-by [SKILL.md, line 226](urn:mif:1f10f5bc-1165-55ae-9ffa-3e876ae57144)
- evidenced-by [RELEASING.md, lines 50-51](urn:mif:f720ef45-a411-5547-bb05-db84cdc44a88)
