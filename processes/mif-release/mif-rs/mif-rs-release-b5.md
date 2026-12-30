---
id: "c8bcc5b6-7524-578a-84a4-89691813bf74"
type: "procedural"
created: "2026-12-30T00:00:00Z"
modified: "2026-12-30T00:00:00Z"
title: "Attest the build provenance"
summary: "Attest the build provenance. A draft taken from the sources."
namespace: "_procedural/processes"
ontology:
  '@type': "OntologyReference"
  id: "business-process"
  version: "0.2.0"
entity:
  name: "Attest the build provenance"
  entity_type: "process-activity"
  entity_id: "MIF-RS-RELEASE-B5"
  activity_type: "service"
  display_order: 62
  status: "draft"
  evidence_level: "quote-verified"
relationships:
- type: "followed-by"
  target: "urn:mif:a7501920-61f9-5a10-b44b-37a6d423768a"
- type: "activity-performed-by"
  target: "urn:mif:50e12093-3dbe-5bfb-a885-9d481ad023b9"
- type: "evidenced-by"
  target: "urn:mif:b287f6fb-bdc1-5d2f-81ee-6fc0189afea1"
- type: "evidenced-by"
  target: "urn:mif:58035c92-7dc7-5525-a5f4-ec68245c5d5c"
temporal:
  validFrom: "2026-12-30T00:00:00Z"
  recordedAt: "2026-12-30T00:00:00Z"
provenance:
  sourceType: "agent_inferred"
  agent: "Claude Code with Claude Opus 5.6: five separate readers, one model; differences settled with the source"
  sourceRef: "modeled-information-format/mif-rs/blob/5fa392c29bdf4dde348ab3aab84fef58629d885c/docs/runbooks/RELEASING.md, modeled-information-format/mif-rs/blob/3c7a94a2394b04f173f407b76fc4161e009f582e/.github/skills/release/SKILL.md"
---

# Attest the build provenance

Attest the build provenance. A draft taken from the sources.

## Relationships

- followed-by [Generate the SBOM](urn:mif:a7501920-61f9-5a10-b44b-37a6d423768a)
- activity-performed-by [Release workflow](urn:mif:50e12093-3dbe-5bfb-a885-9d481ad023b9)
- evidenced-by [SKILL.md, line 48](urn:mif:b287f6fb-bdc1-5d2f-81ee-6fc0189afea1)
- evidenced-by [RELEASING.md, line 202](urn:mif:58035c92-7dc7-5525-a5f4-ec68245c5d5c)
