---
id: "1a066564-4df3-550e-8660-e57363de862b"
type: "procedural"
created: "2026-12-30T00:00:00Z"
modified: "2026-12-30T00:00:00Z"
title: "Build and push one container image per binary crate"
summary: "Build and push one container image per binary crate. A draft taken from the sources."
namespace: "_procedural/processes"
ontology:
  '@type': "OntologyReference"
  id: "business-process"
  version: "0.3.0"
entity:
  name: "Build and push one container image per binary crate"
  entity_type: "process-activity"
  entity_id: "MIF-RS-RELEASE-G1"
  activity_type: "service"
  display_order: 85
  status: "draft"
  evidence_level: "quote-verified"
relationships:
- type: "followed-by"
  target: "urn:mif:e4369040-9c8f-502e-98bd-3202284cb9f4"
- type: "activity-performed-by"
  target: "urn:mif:d039775f-c9c6-576a-97d7-06473e49c823"
- type: "evidenced-by"
  target: "urn:mif:c7984de7-b4a4-5cf9-89ef-73483a511c40"
- type: "evidenced-by"
  target: "urn:mif:ec9ce66b-9ff8-55fe-bc58-d36ee5794281"
temporal:
  validFrom: "2026-12-30T00:00:00Z"
  recordedAt: "2026-12-30T00:00:00Z"
provenance:
  sourceType: "agent_inferred"
  agent: "Claude Code with Claude Opus 5.6: five separate readers, one model; differences settled with the source"
  sourceRef: "modeled-information-format/mif-rs/blob/5fa392c29bdf4dde348ab3aab84fef58629d885c/docs/runbooks/RELEASING.md, modeled-information-format/mif-rs/blob/3c7a94a2394b04f173f407b76fc4161e009f582e/.github/skills/release/SKILL.md"
---

# Build and push one container image per binary crate

Build and push one container image per binary crate. A draft taken from the sources.

## Relationships

- followed-by [Sign and attest each image](urn:mif:e4369040-9c8f-502e-98bd-3202284cb9f4)
- activity-performed-by [Pipeline workflow](urn:mif:d039775f-c9c6-576a-97d7-06473e49c823)
- evidenced-by [RELEASING.md, line 204](urn:mif:c7984de7-b4a4-5cf9-89ef-73483a511c40)
- evidenced-by [SKILL.md, line 214](urn:mif:ec9ce66b-9ff8-55fe-bc58-d36ee5794281)
