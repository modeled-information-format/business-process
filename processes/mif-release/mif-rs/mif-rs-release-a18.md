---
id: "9d4df583-ab90-5196-a96f-323cfc8283c1"
type: "procedural"
created: "2026-12-30T00:00:00Z"
modified: "2026-12-30T00:00:00Z"
title: "Regenerate `Cargo.lock`"
summary: "Regenerate `Cargo.lock`. A draft taken from the sources."
namespace: "_procedural/processes"
ontology:
  '@type': "OntologyReference"
  id: "business-process"
  version: "0.2.0"
entity:
  name: "Regenerate `Cargo.lock`"
  entity_type: "process-activity"
  entity_id: "MIF-RS-RELEASE-A18"
  activity_type: "service"
  display_order: 29
  known_ambiguities:
  - "That the /release skill does this step rests on one general sentence in RELEASING.md (lines 50-51). The step itself names nobody"
  status: "draft"
  evidence_level: "quote-verified"
relationships:
- type: "followed-by"
  target: "urn:mif:bc82b28d-4275-5a0d-b557-e3dfd2fe0a8e"
- type: "activity-performed-by"
  target: "urn:mif:100b6046-3274-540a-a1a8-c910174342df"
- type: "evidenced-by"
  target: "urn:mif:9811d444-8922-5e3b-82bf-285dfbea1911"
- type: "evidenced-by"
  target: "urn:mif:484d5817-a440-51e7-94b0-bffd355456c5"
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

# Regenerate `Cargo.lock`

Regenerate `Cargo.lock`. A draft taken from the sources.

## Relationships

- followed-by [Insert the new version heading in `CHANGELOG.md`](urn:mif:bc82b28d-4275-5a0d-b557-e3dfd2fe0a8e)
- activity-performed-by [/release skill](urn:mif:100b6046-3274-540a-a1a8-c910174342df)
- evidenced-by [SKILL.md, line 143](urn:mif:9811d444-8922-5e3b-82bf-285dfbea1911)
- evidenced-by [RELEASING.md, line 172](urn:mif:484d5817-a440-51e7-94b0-bffd355456c5)
- evidenced-by [RELEASING.md, lines 50-51](urn:mif:f720ef45-a411-5547-bb05-db84cdc44a88)
