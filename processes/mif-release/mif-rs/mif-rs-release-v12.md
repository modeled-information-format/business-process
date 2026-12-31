---
id: "a0ae7c9e-90e4-5630-a406-65bc1b57423a"
type: "procedural"
created: "2026-12-30T00:00:00Z"
modified: "2026-12-30T00:00:00Z"
title: "Check that the container images are pushed"
summary: "Check that the container images are pushed. A draft taken from the sources."
namespace: "_procedural/processes"
ontology:
  '@type': "OntologyReference"
  id: "business-process"
  version: "0.4.0"
entity:
  name: "Check that the container images are pushed"
  entity_type: "process-activity"
  entity_id: "MIF-RS-RELEASE-V12"
  activity_type: "manual"
  display_order: 105
  known_ambiguities:
  - "The sources do not say whether a person or a system does this. The activity_type is assumed"
  status: "draft"
  evidence_level: "quote-verified"
relationships:
- type: "followed-by"
  target: "urn:mif:6d3c23bc-88da-518d-8ac7-9d3f581f4432"
- type: "activity-performed-by"
  target: "urn:mif:6cd4ea9c-6795-5793-baf5-58b7b718f62d"
- type: "evidenced-by"
  target: "urn:mif:7735e78d-6d4f-5832-9d18-fcbff2fcbae2"
temporal:
  validFrom: "2026-12-30T00:00:00Z"
  recordedAt: "2026-12-30T00:00:00Z"
provenance:
  sourceType: "agent_inferred"
  agent: "Claude Code with Claude Opus 5.6: five separate readers, one model; differences settled with the source"
  sourceRef: "modeled-information-format/mif-rs/blob/5fa392c29bdf4dde348ab3aab84fef58629d885c/docs/runbooks/RELEASING.md, modeled-information-format/mif-rs/blob/3c7a94a2394b04f173f407b76fc4161e009f582e/.github/skills/release/SKILL.md"
---

# Check that the container images are pushed

Check that the container images are pushed. A draft taken from the sources.

## Relationships

- followed-by [Verify the attestation of each container image](urn:mif:6d3c23bc-88da-518d-8ac7-9d3f581f4432)
- activity-performed-by [Not stated in the sources](urn:mif:6cd4ea9c-6795-5793-baf5-58b7b718f62d)
- evidenced-by [RELEASING.md, line 278](urn:mif:7735e78d-6d4f-5832-9d18-fcbff2fcbae2)
