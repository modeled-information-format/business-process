---
id: "84472e40-d878-5d01-98fa-5367fb9cb497"
type: "procedural"
created: "2026-12-30T00:00:00Z"
modified: "2026-12-30T00:00:00Z"
title: "Update the workspace version in `Cargo.toml`"
summary: "Update the workspace version in `Cargo.toml`. A draft taken from the sources."
namespace: "_procedural/processes"
ontology:
  '@type': "OntologyReference"
  id: "business-process"
  version: "0.4.0"
entity:
  name: "Update the workspace version in `Cargo.toml`"
  entity_type: "process-activity"
  entity_id: "MIF-RS-RELEASE-A16"
  activity_type: "service"
  display_order: 27
  known_ambiguities:
  - "That the /release skill does this step rests on one general sentence in RELEASING.md (lines 50-51). The step itself names nobody"
  status: "draft"
  evidence_level: "quote-verified"
relationships:
- type: "followed-by"
  target: "urn:mif:6d660727-6020-529b-9c8e-8b202d225673"
- type: "activity-performed-by"
  target: "urn:mif:100b6046-3274-540a-a1a8-c910174342df"
- type: "evidenced-by"
  target: "urn:mif:ebcbaa5b-a358-5217-ac0e-231f8fd100e9"
- type: "evidenced-by"
  target: "urn:mif:963b4d89-c191-5d80-aaa1-627005f63bf1"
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

# Update the workspace version in `Cargo.toml`

Update the workspace version in `Cargo.toml`. A draft taken from the sources.

## Relationships

- followed-by [Bump the version in the 8 workspace dependency entries](urn:mif:6d660727-6020-529b-9c8e-8b202d225673)
- activity-performed-by [/release skill](urn:mif:100b6046-3274-540a-a1a8-c910174342df)
- evidenced-by [SKILL.md, line 142](urn:mif:ebcbaa5b-a358-5217-ac0e-231f8fd100e9)
- evidenced-by [RELEASING.md, line 138](urn:mif:963b4d89-c191-5d80-aaa1-627005f63bf1)
- evidenced-by [RELEASING.md, lines 50-51](urn:mif:f720ef45-a411-5547-bb05-db84cdc44a88)
