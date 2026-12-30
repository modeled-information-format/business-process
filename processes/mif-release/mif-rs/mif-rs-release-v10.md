---
id: "d1618605-fbcb-5854-8ef2-d3ad1df1ad0c"
type: "procedural"
created: "2026-12-30T00:00:00Z"
modified: "2026-12-30T00:00:00Z"
title: "Verify the attestation of each crate"
summary: "Verify the attestation of each crate. A draft taken from the sources."
namespace: "_procedural/processes"
ontology:
  '@type': "OntologyReference"
  id: "business-process"
  version: "0.2.0"
entity:
  name: "Verify the attestation of each crate"
  entity_type: "process-activity"
  entity_id: "MIF-RS-RELEASE-V10"
  activity_type: "service"
  display_order: 103
  known_ambiguities:
  - "That the /release skill does this step rests on one general sentence in RELEASING.md (lines 50-51). The step itself names nobody"
  status: "draft"
  evidence_level: "quote-verified"
relationships:
- type: "followed-by"
  target: "urn:mif:e11172c0-50ae-5fd2-ba6d-b0fd690cd743"
- type: "activity-performed-by"
  target: "urn:mif:100b6046-3274-540a-a1a8-c910174342df"
- type: "evidenced-by"
  target: "urn:mif:d84a32ae-b632-5681-924c-ee852183e913"
- type: "evidenced-by"
  target: "urn:mif:fa6f547f-9433-5358-963e-6077ca840c6f"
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

# Verify the attestation of each crate

Verify the attestation of each crate. A draft taken from the sources.

## Relationships

- followed-by [Check the version of each crate on crates.io](urn:mif:e11172c0-50ae-5fd2-ba6d-b0fd690cd743)
- activity-performed-by [/release skill](urn:mif:100b6046-3274-540a-a1a8-c910174342df)
- evidenced-by [SKILL.md, line 294](urn:mif:d84a32ae-b632-5681-924c-ee852183e913)
- evidenced-by [RELEASING.md, lines 285-286](urn:mif:fa6f547f-9433-5358-963e-6077ca840c6f)
- evidenced-by [RELEASING.md, lines 50-51](urn:mif:f720ef45-a411-5547-bb05-db84cdc44a88)
