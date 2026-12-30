---
id: "d166e748-f520-54e8-9948-96acd1f4eea7"
type: "procedural"
created: "2026-12-30T00:00:00Z"
modified: "2026-12-30T00:00:00Z"
title: "Check that `CHANGELOG.md` has content under Unreleased"
summary: "Check that `CHANGELOG.md` has content under Unreleased. A draft taken from the sources."
namespace: "_procedural/processes"
ontology:
  '@type': "OntologyReference"
  id: "business-process"
  version: "0.2.0"
entity:
  name: "Check that `CHANGELOG.md` has content under Unreleased"
  entity_type: "process-activity"
  entity_id: "MIF-RS-RELEASE-A11"
  activity_type: "service"
  display_order: 18
  known_ambiguities:
  - "That the /release skill does this step rests on one general sentence in RELEASING.md (lines 50-51). The step itself names nobody"
  status: "draft"
  evidence_level: "quote-verified"
relationships:
- type: "followed-by"
  target: "urn:mif:0e5017fa-1b90-5271-8e75-4fdf66547996"
- type: "activity-performed-by"
  target: "urn:mif:100b6046-3274-540a-a1a8-c910174342df"
- type: "evidenced-by"
  target: "urn:mif:765fbe35-40e4-5db0-9510-85a8a4fe93c2"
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

# Check that `CHANGELOG.md` has content under Unreleased

Check that `CHANGELOG.md` has content under Unreleased. A draft taken from the sources.

## Relationships

- followed-by [Does the Unreleased section have content?](urn:mif:0e5017fa-1b90-5271-8e75-4fdf66547996)
- activity-performed-by [/release skill](urn:mif:100b6046-3274-540a-a1a8-c910174342df)
- evidenced-by [SKILL.md, line 127](urn:mif:765fbe35-40e4-5db0-9510-85a8a4fe93c2)
- evidenced-by [RELEASING.md, lines 50-51](urn:mif:f720ef45-a411-5547-bb05-db84cdc44a88)
