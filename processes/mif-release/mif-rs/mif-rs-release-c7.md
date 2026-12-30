---
id: "1a1c70e1-c0d8-5f77-ab71-1d4f185b3444"
type: "procedural"
created: "2026-12-30T00:00:00Z"
modified: "2026-12-30T00:00:00Z"
title: "Attest the crate provenance"
summary: "Attest the crate provenance. A draft taken from the sources."
namespace: "_procedural/processes"
ontology:
  '@type': "OntologyReference"
  id: "business-process"
  version: "0.3.0"
entity:
  name: "Attest the crate provenance"
  entity_type: "process-activity"
  entity_id: "MIF-RS-RELEASE-C7"
  activity_type: "service"
  display_order: 83
  status: "draft"
  evidence_level: "quote-verified"
relationships:
- type: "followed-by"
  target: "urn:mif:c9b594cb-901c-5391-82d7-6a1df0f0cdda"
- type: "activity-performed-by"
  target: "urn:mif:71233afd-8ed2-5389-bb03-69d699d2653f"
- type: "evidenced-by"
  target: "urn:mif:b0288276-cc1b-5140-9a35-d0f80ff62eda"
- type: "evidenced-by"
  target: "urn:mif:f39170d2-dda8-5f85-9413-06feb792f107"
temporal:
  validFrom: "2026-12-30T00:00:00Z"
  recordedAt: "2026-12-30T00:00:00Z"
provenance:
  sourceType: "agent_inferred"
  agent: "Claude Code with Claude Opus 5.6: five separate readers, one model; differences settled with the source"
  sourceRef: "modeled-information-format/mif-rs/blob/5fa392c29bdf4dde348ab3aab84fef58629d885c/docs/runbooks/RELEASING.md, modeled-information-format/mif-rs/blob/3c7a94a2394b04f173f407b76fc4161e009f582e/.github/skills/release/SKILL.md"
---

# Attest the crate provenance

Attest the crate provenance. A draft taken from the sources.

## Relationships

- followed-by [All workflows are complete](urn:mif:c9b594cb-901c-5391-82d7-6a1df0f0cdda)
- activity-performed-by [Publish workflow](urn:mif:71233afd-8ed2-5389-bb03-69d699d2653f)
- evidenced-by [RELEASING.md, line 203](urn:mif:b0288276-cc1b-5140-9a35-d0f80ff62eda)
- evidenced-by [SKILL.md, line 210](urn:mif:f39170d2-dda8-5f85-9413-06feb792f107)
