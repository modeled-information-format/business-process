---
id: "deb09d4a-0461-56d2-9621-f4ebcb66cbf6"
type: "procedural"
created: "2026-12-30T00:00:00Z"
modified: "2026-12-30T00:00:00Z"
title: "Attest the SBOM"
summary: "Attest the SBOM. A draft taken from the sources."
namespace: "_procedural/processes"
ontology:
  '@type': "OntologyReference"
  id: "business-process"
  version: "0.2.0"
entity:
  name: "Attest the SBOM"
  entity_type: "process-activity"
  entity_id: "MIF-RS-RELEASE-B7"
  activity_type: "service"
  display_order: 64
  status: "draft"
  evidence_level: "quote-verified"
relationships:
- type: "followed-by"
  target: "urn:mif:350f1f8d-fc2b-5593-a922-993fba5aebcc"
- type: "activity-performed-by"
  target: "urn:mif:50e12093-3dbe-5bfb-a885-9d481ad023b9"
- type: "evidenced-by"
  target: "urn:mif:795cb6f9-a950-5085-ae83-b28393a290cd"
- type: "evidenced-by"
  target: "urn:mif:4ad57ea8-dc98-50c3-ae7e-a2cc005c098f"
temporal:
  validFrom: "2026-12-30T00:00:00Z"
  recordedAt: "2026-12-30T00:00:00Z"
provenance:
  sourceType: "agent_inferred"
  agent: "Claude Code with Claude Opus 5.6: five separate readers, one model; differences settled with the source"
  sourceRef: "modeled-information-format/mif-rs/blob/5fa392c29bdf4dde348ab3aab84fef58629d885c/docs/runbooks/RELEASING.md, modeled-information-format/mif-rs/blob/3c7a94a2394b04f173f407b76fc4161e009f582e/.github/skills/release/SKILL.md"
---

# Attest the SBOM

Attest the SBOM. A draft taken from the sources.

## Relationships

- followed-by [Verify every attestation](urn:mif:350f1f8d-fc2b-5593-a922-993fba5aebcc)
- activity-performed-by [Release workflow](urn:mif:50e12093-3dbe-5bfb-a885-9d481ad023b9)
- evidenced-by [RELEASING.md, line 202](urn:mif:795cb6f9-a950-5085-ae83-b28393a290cd)
- evidenced-by [SKILL.md, line 202](urn:mif:4ad57ea8-dc98-50c3-ae7e-a2cc005c098f)
