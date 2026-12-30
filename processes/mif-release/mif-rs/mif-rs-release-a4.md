---
id: "5e549369-8bcd-5ead-aa27-854426a32b49"
type: "procedural"
created: "2026-12-30T00:00:00Z"
modified: "2026-12-30T00:00:00Z"
title: "Confirm with the user whether that is intentional"
summary: "Confirm with the user whether that is intentional. A draft taken from the sources."
namespace: "_procedural/processes"
ontology:
  '@type': "OntologyReference"
  id: "business-process"
  version: "0.2.0"
entity:
  name: "Confirm with the user whether that is intentional"
  entity_type: "process-activity"
  entity_id: "MIF-RS-RELEASE-A4"
  activity_type: "service"
  display_order: 8
  known_ambiguities:
  - "That the /release skill does this step rests on one general sentence in RELEASING.md (lines 50-51). The step itself names nobody"
  status: "draft"
  evidence_level: "quote-verified"
relationships:
- type: "followed-by"
  target: "urn:mif:79824e02-0f17-56fc-9381-4d0556a8a12c"
- type: "activity-performed-by"
  target: "urn:mif:100b6046-3274-540a-a1a8-c910174342df"
- type: "evidenced-by"
  target: "urn:mif:93887799-0d10-5161-9b30-5a7948a6f868"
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

# Confirm with the user whether that is intentional

Confirm with the user whether that is intentional. A draft taken from the sources.

## Relationships

- followed-by [Check out main and pull it](urn:mif:79824e02-0f17-56fc-9381-4d0556a8a12c)
- activity-performed-by [/release skill](urn:mif:100b6046-3274-540a-a1a8-c910174342df)
- evidenced-by [SKILL.md, lines 109-110](urn:mif:93887799-0d10-5161-9b30-5a7948a6f868)
- evidenced-by [RELEASING.md, lines 50-51](urn:mif:f720ef45-a411-5547-bb05-db84cdc44a88)
