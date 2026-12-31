---
id: "ab1502b4-aef6-5bb3-bd26-123bb7a39dc8"
type: "procedural"
created: "2026-12-30T00:00:00Z"
modified: "2026-12-30T00:00:00Z"
title: "Say what is pending and what unblocks it"
summary: "Say what is pending and what unblocks it. A draft taken from the sources."
namespace: "_procedural/processes"
ontology:
  '@type': "OntologyReference"
  id: "business-process"
  version: "0.4.0"
entity:
  name: "Say what is pending and what unblocks it"
  entity_type: "process-activity"
  entity_id: "MIF-RS-RELEASE-F2"
  activity_type: "service"
  display_order: 114
  known_ambiguities:
  - "That the /release skill does this step rests on one general sentence in RELEASING.md (lines 50-51). The step itself names nobody"
  status: "draft"
  evidence_level: "quote-verified"
relationships:
- type: "followed-by"
  target: "urn:mif:0fcffda6-10ce-57f3-9937-d1e137a43153"
- type: "activity-performed-by"
  target: "urn:mif:100b6046-3274-540a-a1a8-c910174342df"
- type: "evidenced-by"
  target: "urn:mif:9fb432b2-cec0-5f42-809e-5761bf986932"
- type: "evidenced-by"
  target: "urn:mif:ae06581d-20d1-595a-8fcd-a9f72a691f02"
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

# Say what is pending and what unblocks it

Say what is pending and what unblocks it. A draft taken from the sources.

## Relationships

- followed-by [Release reported as incomplete](urn:mif:0fcffda6-10ce-57f3-9937-d1e137a43153)
- activity-performed-by [/release skill](urn:mif:100b6046-3274-540a-a1a8-c910174342df)
- evidenced-by [SKILL.md, line 325](urn:mif:9fb432b2-cec0-5f42-809e-5761bf986932)
- evidenced-by [SKILL.md, line 326](urn:mif:ae06581d-20d1-595a-8fcd-a9f72a691f02)
- evidenced-by [RELEASING.md, lines 50-51](urn:mif:f720ef45-a411-5547-bb05-db84cdc44a88)
