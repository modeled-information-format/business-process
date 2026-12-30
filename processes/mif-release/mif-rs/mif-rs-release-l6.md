---
id: "a6ecee21-de81-5987-80a4-66d2dbe6cf4d"
type: "procedural"
created: "2026-12-30T00:00:00Z"
modified: "2026-12-30T00:00:00Z"
title: "Regenerate `Cargo.lock` for the hotfix"
summary: "Regenerate `Cargo.lock` for the hotfix. A draft taken from the sources."
namespace: "_procedural/processes"
ontology:
  '@type': "OntologyReference"
  id: "business-process"
  version: "0.2.0"
entity:
  name: "Regenerate `Cargo.lock` for the hotfix"
  entity_type: "process-activity"
  entity_id: "MIF-RS-RELEASE-L6"
  activity_type: "manual"
  display_order: 136
  known_ambiguities:
  - "The sources do not say whether a person or a system does this. The activity_type is assumed"
  status: "draft"
  evidence_level: "quote-verified"
relationships:
- type: "followed-by"
  target: "urn:mif:794ac8e9-482d-5982-a885-e46569144c9d"
- type: "activity-performed-by"
  target: "urn:mif:6cd4ea9c-6795-5793-baf5-58b7b718f62d"
- type: "evidenced-by"
  target: "urn:mif:de38f138-918b-57e0-a653-a7010d5880dc"
temporal:
  validFrom: "2026-12-30T00:00:00Z"
  recordedAt: "2026-12-30T00:00:00Z"
provenance:
  sourceType: "agent_inferred"
  agent: "Claude Code with Claude Opus 5.6: five separate readers, one model; differences settled with the source"
  sourceRef: "modeled-information-format/mif-rs/blob/5fa392c29bdf4dde348ab3aab84fef58629d885c/docs/runbooks/RELEASING.md, modeled-information-format/mif-rs/blob/3c7a94a2394b04f173f407b76fc4161e009f582e/.github/skills/release/SKILL.md"
---

# Regenerate `Cargo.lock` for the hotfix

Regenerate `Cargo.lock` for the hotfix. A draft taken from the sources.

## Relationships

- followed-by [Commit the hotfix](urn:mif:794ac8e9-482d-5982-a885-e46569144c9d)
- activity-performed-by [Not stated in the sources](urn:mif:6cd4ea9c-6795-5793-baf5-58b7b718f62d)
- evidenced-by [RELEASING.md, line 384](urn:mif:de38f138-918b-57e0-a653-a7010d5880dc)
