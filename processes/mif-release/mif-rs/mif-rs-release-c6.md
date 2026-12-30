---
id: "5eb8c599-ca7f-505b-bf7a-ae5fca03a588"
type: "procedural"
created: "2026-12-30T00:00:00Z"
modified: "2026-12-30T00:00:00Z"
title: "Compare each crate with the local package"
summary: "Compare each crate with the local package. A draft taken from the sources."
namespace: "_procedural/processes"
ontology:
  '@type': "OntologyReference"
  id: "business-process"
  version: "0.3.0"
entity:
  name: "Compare each crate with the local package"
  entity_type: "process-activity"
  entity_id: "MIF-RS-RELEASE-C6"
  activity_type: "service"
  display_order: 82
  status: "draft"
  evidence_level: "quote-verified"
relationships:
- type: "followed-by"
  target: "urn:mif:1a1c70e1-c0d8-5f77-ab71-1d4f185b3444"
- type: "activity-performed-by"
  target: "urn:mif:71233afd-8ed2-5389-bb03-69d699d2653f"
- type: "evidenced-by"
  target: "urn:mif:0b43f7d5-c81a-5ae0-bf47-87732cea8d63"
- type: "evidenced-by"
  target: "urn:mif:f5cd91da-e38b-580d-8406-b5f9babdc261"
temporal:
  validFrom: "2026-12-30T00:00:00Z"
  recordedAt: "2026-12-30T00:00:00Z"
provenance:
  sourceType: "agent_inferred"
  agent: "Claude Code with Claude Opus 5.6: five separate readers, one model; differences settled with the source"
  sourceRef: "modeled-information-format/mif-rs/blob/5fa392c29bdf4dde348ab3aab84fef58629d885c/docs/runbooks/RELEASING.md, modeled-information-format/mif-rs/blob/3c7a94a2394b04f173f407b76fc4161e009f582e/.github/skills/release/SKILL.md"
---

# Compare each crate with the local package

Compare each crate with the local package. A draft taken from the sources.

## Relationships

- followed-by [Attest the crate provenance](urn:mif:1a1c70e1-c0d8-5f77-ab71-1d4f185b3444)
- activity-performed-by [Publish workflow](urn:mif:71233afd-8ed2-5389-bb03-69d699d2653f)
- evidenced-by [RELEASING.md, line 203](urn:mif:0b43f7d5-c81a-5ae0-bf47-87732cea8d63)
- evidenced-by [SKILL.md, line 52](urn:mif:f5cd91da-e38b-580d-8406-b5f9babdc261)
