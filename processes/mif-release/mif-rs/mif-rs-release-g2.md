---
id: "e4369040-9c8f-502e-98bd-3202284cb9f4"
type: "procedural"
created: "2026-12-30T00:00:00Z"
modified: "2026-12-30T00:00:00Z"
title: "Sign and attest each image"
summary: "Sign and attest each image. A draft taken from the sources."
namespace: "_procedural/processes"
ontology:
  '@type': "OntologyReference"
  id: "business-process"
  version: "0.2.0"
entity:
  name: "Sign and attest each image"
  entity_type: "process-activity"
  entity_id: "MIF-RS-RELEASE-G2"
  activity_type: "service"
  display_order: 86
  status: "draft"
  evidence_level: "quote-verified"
relationships:
- type: "followed-by"
  target: "urn:mif:bd3f48fe-571f-5777-bae1-54399fbc65c1"
- type: "activity-performed-by"
  target: "urn:mif:e319ff64-6b61-551f-af3b-38851242495e"
- type: "evidenced-by"
  target: "urn:mif:5d5f4b60-6900-575b-98b6-87fd0c7e1926"
- type: "evidenced-by"
  target: "urn:mif:def791a6-d1ce-5b22-873b-496333e5c67b"
temporal:
  validFrom: "2026-12-30T00:00:00Z"
  recordedAt: "2026-12-30T00:00:00Z"
provenance:
  sourceType: "agent_inferred"
  agent: "Claude Code with Claude Opus 5.6: five separate readers, one model; differences settled with the source"
  sourceRef: "modeled-information-format/mif-rs/blob/5fa392c29bdf4dde348ab3aab84fef58629d885c/docs/runbooks/RELEASING.md, modeled-information-format/mif-rs/blob/3c7a94a2394b04f173f407b76fc4161e009f582e/.github/skills/release/SKILL.md"
---

# Sign and attest each image

Sign and attest each image. A draft taken from the sources.

## Relationships

- followed-by [Verify the image attestations](urn:mif:bd3f48fe-571f-5777-bae1-54399fbc65c1)
- activity-performed-by [Central signer workflow](urn:mif:e319ff64-6b61-551f-af3b-38851242495e)
- evidenced-by [RELEASING.md, line 204](urn:mif:5d5f4b60-6900-575b-98b6-87fd0c7e1926)
- evidenced-by [SKILL.md, line 214](urn:mif:def791a6-d1ce-5b22-873b-496333e5c67b)
