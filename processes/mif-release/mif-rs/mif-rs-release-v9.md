---
id: "4893b5cb-23f2-5205-975e-b158ce58b69c"
type: "procedural"
created: "2026-12-30T00:00:00Z"
modified: "2026-12-30T00:00:00Z"
title: "Download each published crate"
summary: "Download each published crate. A draft taken from the sources."
namespace: "_procedural/processes"
ontology:
  '@type': "OntologyReference"
  id: "business-process"
  version: "0.4.0"
entity:
  name: "Download each published crate"
  entity_type: "process-activity"
  entity_id: "MIF-RS-RELEASE-V9"
  activity_type: "service"
  display_order: 102
  known_ambiguities:
  - "That the /release skill does this step rests on one general sentence in RELEASING.md (lines 50-51). The step itself names nobody"
  status: "draft"
  evidence_level: "quote-verified"
relationships:
- type: "followed-by"
  target: "urn:mif:d1618605-fbcb-5854-8ef2-d3ad1df1ad0c"
- type: "activity-performed-by"
  target: "urn:mif:100b6046-3274-540a-a1a8-c910174342df"
- type: "evidenced-by"
  target: "urn:mif:325d0d52-c710-5011-8bf0-79e210661652"
- type: "evidenced-by"
  target: "urn:mif:c02cc8c0-4a88-5fe1-b002-e34851f009a4"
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

# Download each published crate

Download each published crate. A draft taken from the sources.

## Relationships

- followed-by [Verify the attestation of each crate](urn:mif:d1618605-fbcb-5854-8ef2-d3ad1df1ad0c)
- activity-performed-by [/release skill](urn:mif:100b6046-3274-540a-a1a8-c910174342df)
- evidenced-by [SKILL.md, line 292](urn:mif:325d0d52-c710-5011-8bf0-79e210661652)
- evidenced-by [RELEASING.md, line 289](urn:mif:c02cc8c0-4a88-5fe1-b002-e34851f009a4)
- evidenced-by [RELEASING.md, lines 50-51](urn:mif:f720ef45-a411-5547-bb05-db84cdc44a88)
