---
id: "9ce0a339-d279-5db5-873e-833c160d34a5"
type: "procedural"
created: "2026-12-30T00:00:00Z"
modified: "2026-12-30T00:00:00Z"
title: "Is the new version greater than the current one?"
summary: "Is the new version greater than the current one? A draft taken from the sources."
namespace: "_procedural/processes"
ontology:
  '@type': "OntologyReference"
  id: "business-process"
  version: "0.3.0"
entity:
  name: "Is the new version greater than the current one?"
  entity_type: "decision-point"
  entity_id: "MIF-RS-RELEASE-D5"
  gateway_kind: "exclusive"
  direction: "split"
  question: "Is the new version greater than the current one?"
  judgment_needed: false
  outcomes:
  - label: "Yes"
    target_id: "MIF-RS-RELEASE-A10"
    condition: "New version is greater than `[workspace.package].version` in `Cargo.toml`"
  - label: "No"
    target_id: "MIF-RS-RELEASE-E11"
    is_default: true
  status: "draft"
  evidence_level: "quote-verified"
relationships:
- type: "followed-by"
  target: "urn:mif:e8e0ce3f-f974-5ade-a34e-f7eeae93b011"
- type: "followed-by"
  target: "urn:mif:c2af0bc2-b1a0-5082-8ca6-53af4ffbea6c"
- type: "evidenced-by"
  target: "urn:mif:28716482-dd14-5f2d-9e31-5fb12e9ccde8"
- type: "evidenced-by"
  target: "urn:mif:f7c7104a-1a7f-585c-9546-34490d2f85ba"
temporal:
  validFrom: "2026-12-30T00:00:00Z"
  recordedAt: "2026-12-30T00:00:00Z"
provenance:
  sourceType: "agent_inferred"
  agent: "Claude Code with Claude Opus 5.6: five separate readers, one model; differences settled with the source"
  sourceRef: "modeled-information-format/mif-rs/blob/5fa392c29bdf4dde348ab3aab84fef58629d885c/docs/runbooks/RELEASING.md, modeled-information-format/mif-rs/blob/3c7a94a2394b04f173f407b76fc4161e009f582e/.github/skills/release/SKILL.md"
---

# Is the new version greater than the current one?

Is the new version greater than the current one? A draft taken from the sources.

## Relationships

- followed-by [Check that the tag does not already exist](urn:mif:e8e0ce3f-f974-5ade-a34e-f7eeae93b011)
- followed-by [Release stopped before release prep](urn:mif:c2af0bc2-b1a0-5082-8ca6-53af4ffbea6c)
- evidenced-by [SKILL.md, line 124](urn:mif:28716482-dd14-5f2d-9e31-5fb12e9ccde8)
- evidenced-by [SKILL.md, line 125](urn:mif:f7c7104a-1a7f-585c-9546-34490d2f85ba)
