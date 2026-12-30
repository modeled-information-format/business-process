---
id: "3d1d1268-5f9e-5453-8d8e-9b712e892a01"
type: "procedural"
created: "2026-12-30T00:00:00Z"
modified: "2026-12-30T00:00:00Z"
title: "Bump the 8 workspace dependency version pins for the hotfix"
summary: "Bump the 8 workspace dependency version pins for the hotfix. A draft taken from the sources."
namespace: "_procedural/processes"
ontology:
  '@type': "OntologyReference"
  id: "business-process"
  version: "0.2.0"
entity:
  name: "Bump the 8 workspace dependency version pins for the hotfix"
  entity_type: "process-activity"
  entity_id: "MIF-RS-RELEASE-L5"
  activity_type: "manual"
  display_order: 135
  known_ambiguities:
  - "The sources do not say whether a person or a system does this. The activity_type is assumed"
  status: "draft"
  evidence_level: "quote-verified"
relationships:
- type: "followed-by"
  target: "urn:mif:a6ecee21-de81-5987-80a4-66d2dbe6cf4d"
- type: "activity-performed-by"
  target: "urn:mif:6cd4ea9c-6795-5793-baf5-58b7b718f62d"
- type: "evidenced-by"
  target: "urn:mif:06c6ba6e-eb38-5464-bc5f-98d1795f2cd5"
temporal:
  validFrom: "2026-12-30T00:00:00Z"
  recordedAt: "2026-12-30T00:00:00Z"
provenance:
  sourceType: "agent_inferred"
  agent: "Claude Code with Claude Opus 5.6: five separate readers, one model; differences settled with the source"
  sourceRef: "modeled-information-format/mif-rs/blob/5fa392c29bdf4dde348ab3aab84fef58629d885c/docs/runbooks/RELEASING.md, modeled-information-format/mif-rs/blob/3c7a94a2394b04f173f407b76fc4161e009f582e/.github/skills/release/SKILL.md"
---

# Bump the 8 workspace dependency version pins for the hotfix

Bump the 8 workspace dependency version pins for the hotfix. A draft taken from the sources.

## Relationships

- followed-by [Regenerate `Cargo.lock` for the hotfix](urn:mif:a6ecee21-de81-5987-80a4-66d2dbe6cf4d)
- activity-performed-by [Not stated in the sources](urn:mif:6cd4ea9c-6795-5793-baf5-58b7b718f62d)
- evidenced-by [RELEASING.md, lines 378-379](urn:mif:06c6ba6e-eb38-5464-bc5f-98d1795f2cd5)
