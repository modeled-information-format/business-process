---
id: "350f1f8d-fc2b-5593-a922-993fba5aebcc"
type: "procedural"
created: "2026-12-30T00:00:00Z"
modified: "2026-12-30T00:00:00Z"
title: "Verify every attestation"
summary: "Verify every attestation. A draft taken from the sources."
namespace: "_procedural/processes"
ontology:
  '@type': "OntologyReference"
  id: "business-process"
  version: "0.3.0"
entity:
  name: "Verify every attestation"
  entity_type: "process-activity"
  entity_id: "MIF-RS-RELEASE-B8"
  activity_type: "service"
  display_order: 65
  status: "draft"
  evidence_level: "quote-verified"
relationships:
- type: "followed-by"
  target: "urn:mif:e560cca7-5d81-5d71-a640-46f473eb06a1"
- type: "activity-performed-by"
  target: "urn:mif:50e12093-3dbe-5bfb-a885-9d481ad023b9"
- type: "evidenced-by"
  target: "urn:mif:8161136a-aefe-5160-adb6-a6e6eb7b1155"
- type: "evidenced-by"
  target: "urn:mif:1a3417a2-0819-5305-807c-3b7b77aa107e"
temporal:
  validFrom: "2026-12-30T00:00:00Z"
  recordedAt: "2026-12-30T00:00:00Z"
provenance:
  sourceType: "agent_inferred"
  agent: "Claude Code with Claude Opus 5.6: five separate readers, one model; differences settled with the source"
  sourceRef: "modeled-information-format/mif-rs/blob/5fa392c29bdf4dde348ab3aab84fef58629d885c/docs/runbooks/RELEASING.md, modeled-information-format/mif-rs/blob/3c7a94a2394b04f173f407b76fc4161e009f582e/.github/skills/release/SKILL.md"
---

# Verify every attestation

Verify every attestation. A draft taken from the sources.

## Relationships

- followed-by [Create the GitHub Release with auto-generated notes](urn:mif:e560cca7-5d81-5d71-a640-46f473eb06a1)
- activity-performed-by [Release workflow](urn:mif:50e12093-3dbe-5bfb-a885-9d481ad023b9)
- evidenced-by [RELEASING.md, line 202](urn:mif:8161136a-aefe-5160-adb6-a6e6eb7b1155)
- evidenced-by [SKILL.md, line 203](urn:mif:1a3417a2-0819-5305-807c-3b7b77aa107e)
