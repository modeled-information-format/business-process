---
id: "bd3f48fe-571f-5777-bae1-54399fbc65c1"
type: "procedural"
created: "2026-12-30T00:00:00Z"
modified: "2026-12-30T00:00:00Z"
title: "Verify the image attestations"
summary: "Verify the image attestations. A draft taken from the sources."
namespace: "_procedural/processes"
ontology:
  '@type': "OntologyReference"
  id: "business-process"
  version: "0.3.0"
entity:
  name: "Verify the image attestations"
  entity_type: "process-activity"
  entity_id: "MIF-RS-RELEASE-G3"
  activity_type: "service"
  display_order: 87
  status: "draft"
  evidence_level: "quote-verified"
relationships:
- type: "followed-by"
  target: "urn:mif:f02444ed-9aaa-5d74-a80f-5982a874f522"
- type: "activity-performed-by"
  target: "urn:mif:d039775f-c9c6-576a-97d7-06473e49c823"
- type: "evidenced-by"
  target: "urn:mif:aa381ec4-25b7-545b-b3c3-a09b2c1d89a8"
- type: "evidenced-by"
  target: "urn:mif:33e88ccd-a863-5c17-879b-a8f7005ea5f5"
temporal:
  validFrom: "2026-12-30T00:00:00Z"
  recordedAt: "2026-12-30T00:00:00Z"
provenance:
  sourceType: "agent_inferred"
  agent: "Claude Code with Claude Opus 5.6: five separate readers, one model; differences settled with the source"
  sourceRef: "modeled-information-format/mif-rs/blob/5fa392c29bdf4dde348ab3aab84fef58629d885c/docs/runbooks/RELEASING.md, modeled-information-format/mif-rs/blob/3c7a94a2394b04f173f407b76fc4161e009f582e/.github/skills/release/SKILL.md"
---

# Verify the image attestations

Verify the image attestations. A draft taken from the sources.

## Relationships

- followed-by [Scan the image of the first resolved bin](urn:mif:f02444ed-9aaa-5d74-a80f-5982a874f522)
- activity-performed-by [Pipeline workflow](urn:mif:d039775f-c9c6-576a-97d7-06473e49c823)
- evidenced-by [RELEASING.md, line 204](urn:mif:aa381ec4-25b7-545b-b3c3-a09b2c1d89a8)
- evidenced-by [SKILL.md, line 215](urn:mif:33e88ccd-a863-5c17-879b-a8f7005ea5f5)
