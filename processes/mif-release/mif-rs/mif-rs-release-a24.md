---
id: "1af59538-c634-507d-a5b9-d6908d9aae08"
type: "procedural"
created: "2026-12-30T00:00:00Z"
modified: "2026-12-30T00:00:00Z"
title: "Build all four release binaries locally"
summary: "Build all four release binaries locally. A draft taken from the sources."
namespace: "_procedural/processes"
ontology:
  '@type': "OntologyReference"
  id: "business-process"
  version: "0.4.0"
entity:
  name: "Build all four release binaries locally"
  entity_type: "process-activity"
  entity_id: "MIF-RS-RELEASE-A24"
  activity_type: "manual"
  display_order: 36
  known_ambiguities:
  - "The sources do not say whether a person or a system does this. The activity_type is assumed"
  status: "draft"
  evidence_level: "quote-verified"
relationships:
- type: "followed-by"
  target: "urn:mif:ef40e799-6b24-5aa4-8083-c9cba4c29c64"
- type: "activity-performed-by"
  target: "urn:mif:6cd4ea9c-6795-5793-baf5-58b7b718f62d"
- type: "evidenced-by"
  target: "urn:mif:4183b2fd-cfa1-55b2-8e8d-f41a540d6255"
temporal:
  validFrom: "2026-12-30T00:00:00Z"
  recordedAt: "2026-12-30T00:00:00Z"
provenance:
  sourceType: "agent_inferred"
  agent: "Claude Code with Claude Opus 5.6: five separate readers, one model; differences settled with the source"
  sourceRef: "modeled-information-format/mif-rs/blob/5fa392c29bdf4dde348ab3aab84fef58629d885c/docs/runbooks/RELEASING.md, modeled-information-format/mif-rs/blob/3c7a94a2394b04f173f407b76fc4161e009f582e/.github/skills/release/SKILL.md"
---

# Build all four release binaries locally

Build all four release binaries locally. A draft taken from the sources.

## Relationships

- followed-by [Review `CHANGELOG.md` and recent commits](urn:mif:ef40e799-6b24-5aa4-8083-c9cba4c29c64)
- activity-performed-by [Not stated in the sources](urn:mif:6cd4ea9c-6795-5793-baf5-58b7b718f62d)
- evidenced-by [RELEASING.md, line 158](urn:mif:4183b2fd-cfa1-55b2-8e8d-f41a540d6255)
