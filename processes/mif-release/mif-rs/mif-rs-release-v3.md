---
id: "194ae195-18ae-5867-addb-04b4f237c76a"
type: "procedural"
created: "2026-12-30T00:00:00Z"
modified: "2026-12-30T00:00:00Z"
title: "Resolve the binary list for the verification"
summary: "Resolve the binary list for the verification. A draft taken from the sources."
namespace: "_procedural/processes"
ontology:
  '@type': "OntologyReference"
  id: "business-process"
  version: "0.2.0"
entity:
  name: "Resolve the binary list for the verification"
  entity_type: "process-activity"
  entity_id: "MIF-RS-RELEASE-V3"
  activity_type: "service"
  display_order: 96
  known_ambiguities:
  - "That the /release skill does this step rests on one general sentence in RELEASING.md (lines 50-51). The step itself names nobody"
  status: "draft"
  evidence_level: "quote-verified"
relationships:
- type: "followed-by"
  target: "urn:mif:22604e10-e706-55a2-a042-12496e35c6d5"
- type: "activity-performed-by"
  target: "urn:mif:100b6046-3274-540a-a1a8-c910174342df"
- type: "evidenced-by"
  target: "urn:mif:90dddc21-2561-56e7-98d3-2afd76a2c3ce"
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

# Resolve the binary list for the verification

Resolve the binary list for the verification. A draft taken from the sources.

## Relationships

- followed-by [Download the release assets](urn:mif:22604e10-e706-55a2-a042-12496e35c6d5)
- activity-performed-by [/release skill](urn:mif:100b6046-3274-540a-a1a8-c910174342df)
- evidenced-by [SKILL.md, line 265](urn:mif:90dddc21-2561-56e7-98d3-2afd76a2c3ce)
- evidenced-by [RELEASING.md, lines 50-51](urn:mif:f720ef45-a411-5547-bb05-db84cdc44a88)
