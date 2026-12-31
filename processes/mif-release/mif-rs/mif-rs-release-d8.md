---
id: "a39beef1-7f9b-53b3-b9c4-ae5d220dca9b"
type: "procedural"
created: "2026-12-30T00:00:00Z"
modified: "2026-12-30T00:00:00Z"
title: "Is the latest pipeline run on main green?"
summary: "Is the latest pipeline run on main green? A draft taken from the sources."
namespace: "_procedural/processes"
ontology:
  '@type': "OntologyReference"
  id: "business-process"
  version: "0.4.0"
entity:
  name: "Is the latest pipeline run on main green?"
  entity_type: "decision-point"
  entity_id: "MIF-RS-RELEASE-D8"
  gateway_kind: "exclusive"
  direction: "split"
  question: "Is the latest pipeline run on main green?"
  judgment_needed: false
  outcomes:
  - label: "Yes"
    target_id: "MIF-RS-RELEASE-D9"
    condition: "Latest pipeline run on main is green"
  - label: "No"
    target_id: "MIF-RS-RELEASE-E11"
    is_default: true
  status: "draft"
  evidence_level: "quote-verified"
relationships:
- type: "followed-by"
  target: "urn:mif:ae789476-9370-53eb-8642-f312034b37cd"
- type: "followed-by"
  target: "urn:mif:c2af0bc2-b1a0-5082-8ca6-53af4ffbea6c"
- type: "evidenced-by"
  target: "urn:mif:28716482-dd14-5f2d-9e31-5fb12e9ccde8"
- type: "evidenced-by"
  target: "urn:mif:514e42e8-fb67-581c-a72f-d4f31ef3203a"
temporal:
  validFrom: "2026-12-30T00:00:00Z"
  recordedAt: "2026-12-30T00:00:00Z"
provenance:
  sourceType: "agent_inferred"
  agent: "Claude Code with Claude Opus 5.6: five separate readers, one model; differences settled with the source"
  sourceRef: "modeled-information-format/mif-rs/blob/5fa392c29bdf4dde348ab3aab84fef58629d885c/docs/runbooks/RELEASING.md, modeled-information-format/mif-rs/blob/3c7a94a2394b04f173f407b76fc4161e009f582e/.github/skills/release/SKILL.md"
---

# Is the latest pipeline run on main green?

Is the latest pipeline run on main green? A draft taken from the sources.

## Relationships

- followed-by [Does a requested patch contain breaking changes or an MSRV bump?](urn:mif:ae789476-9370-53eb-8642-f312034b37cd)
- followed-by [Release stopped before release prep](urn:mif:c2af0bc2-b1a0-5082-8ca6-53af4ffbea6c)
- evidenced-by [SKILL.md, line 124](urn:mif:28716482-dd14-5f2d-9e31-5fb12e9ccde8)
- evidenced-by [SKILL.md, line 130](urn:mif:514e42e8-fb67-581c-a72f-d4f31ef3203a)
