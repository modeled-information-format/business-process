---
id: "b3e6c827-f93d-5d62-be38-4fe9997f046d"
type: "procedural"
created: "2026-12-30T00:00:00Z"
modified: "2026-12-30T00:00:00Z"
title: "Run the pre-publish checks"
summary: "Run the pre-publish checks. A draft taken from the sources."
namespace: "_procedural/processes"
ontology:
  '@type': "OntologyReference"
  id: "business-process"
  version: "0.4.0"
entity:
  name: "Run the pre-publish checks"
  entity_type: "process-activity"
  entity_id: "MIF-RS-RELEASE-C1"
  activity_type: "service"
  display_order: 77
  status: "draft"
  evidence_level: "quote-verified"
relationships:
- type: "followed-by"
  target: "urn:mif:2e032910-c12e-5814-8c90-d362047d6f10"
- type: "activity-performed-by"
  target: "urn:mif:71233afd-8ed2-5389-bb03-69d699d2653f"
- type: "evidenced-by"
  target: "urn:mif:01dddb2d-ea75-547b-bb02-bb19787b381d"
temporal:
  validFrom: "2026-12-30T00:00:00Z"
  recordedAt: "2026-12-30T00:00:00Z"
provenance:
  sourceType: "agent_inferred"
  agent: "Claude Code with Claude Opus 5.6: five separate readers, one model; differences settled with the source"
  sourceRef: "modeled-information-format/mif-rs/blob/5fa392c29bdf4dde348ab3aab84fef58629d885c/docs/runbooks/RELEASING.md, modeled-information-format/mif-rs/blob/3c7a94a2394b04f173f407b76fc4161e009f582e/.github/skills/release/SKILL.md"
---

# Run the pre-publish checks

Run the pre-publish checks. A draft taken from the sources.

## Relationships

- followed-by [Authenticate with Trusted Publishing](urn:mif:2e032910-c12e-5814-8c90-d362047d6f10)
- activity-performed-by [Publish workflow](urn:mif:71233afd-8ed2-5389-bb03-69d699d2653f)
- evidenced-by [SKILL.md, line 205](urn:mif:01dddb2d-ea75-547b-bb02-bb19787b381d)
