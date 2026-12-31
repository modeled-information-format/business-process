---
id: "6548ab8e-d87f-5c5b-ba18-127b8cbecb9c"
type: "procedural"
created: "2026-12-30T00:00:00Z"
modified: "2026-12-30T00:00:00Z"
title: "Does the tag already exist?"
summary: "Does the tag already exist? A draft taken from the sources."
namespace: "_procedural/processes"
ontology:
  '@type': "OntologyReference"
  id: "business-process"
  version: "0.4.0"
entity:
  name: "Does the tag already exist?"
  entity_type: "decision-point"
  entity_id: "MIF-RS-RELEASE-D6"
  gateway_kind: "exclusive"
  direction: "split"
  question: "Does the tag already exist?"
  judgment_needed: false
  outcomes:
  - label: "No"
    target_id: "MIF-RS-RELEASE-A11"
    condition: "Tag does not already exist, locally or on the remote"
  - label: "Yes"
    target_id: "MIF-RS-RELEASE-E11"
    is_default: true
  status: "draft"
  evidence_level: "quote-verified"
relationships:
- type: "followed-by"
  target: "urn:mif:d166e748-f520-54e8-9948-96acd1f4eea7"
- type: "followed-by"
  target: "urn:mif:c2af0bc2-b1a0-5082-8ca6-53af4ffbea6c"
- type: "evidenced-by"
  target: "urn:mif:28716482-dd14-5f2d-9e31-5fb12e9ccde8"
- type: "evidenced-by"
  target: "urn:mif:bcbe1355-f257-57a8-8f4e-4379b8650bd7"
temporal:
  validFrom: "2026-12-30T00:00:00Z"
  recordedAt: "2026-12-30T00:00:00Z"
provenance:
  sourceType: "agent_inferred"
  agent: "Claude Code with Claude Opus 5.6: five separate readers, one model; differences settled with the source"
  sourceRef: "modeled-information-format/mif-rs/blob/5fa392c29bdf4dde348ab3aab84fef58629d885c/docs/runbooks/RELEASING.md, modeled-information-format/mif-rs/blob/3c7a94a2394b04f173f407b76fc4161e009f582e/.github/skills/release/SKILL.md"
---

# Does the tag already exist?

Does the tag already exist? A draft taken from the sources.

## Relationships

- followed-by [Check that `CHANGELOG.md` has content under Unreleased](urn:mif:d166e748-f520-54e8-9948-96acd1f4eea7)
- followed-by [Release stopped before release prep](urn:mif:c2af0bc2-b1a0-5082-8ca6-53af4ffbea6c)
- evidenced-by [SKILL.md, line 124](urn:mif:28716482-dd14-5f2d-9e31-5fb12e9ccde8)
- evidenced-by [SKILL.md, line 126](urn:mif:bcbe1355-f257-57a8-8f4e-4379b8650bd7)
