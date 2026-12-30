---
id: "7c7d252f-98d2-5543-b737-27e955a2f2b8"
type: "procedural"
created: "2026-12-30T00:00:00Z"
modified: "2026-12-30T00:00:00Z"
title: "Build every binary crate across 5 platforms"
summary: "Build every binary crate across 5 platforms. A draft taken from the sources."
namespace: "_procedural/processes"
ontology:
  '@type': "OntologyReference"
  id: "business-process"
  version: "0.2.0"
entity:
  name: "Build every binary crate across 5 platforms"
  entity_type: "process-activity"
  entity_id: "MIF-RS-RELEASE-B4"
  activity_type: "service"
  display_order: 61
  log_names:
  - "Run the workflow Release"
  status: "draft"
  evidence_level: "quote-verified"
relationships:
- type: "followed-by"
  target: "urn:mif:c8bcc5b6-7524-578a-84a4-89691813bf74"
- type: "activity-performed-by"
  target: "urn:mif:50e12093-3dbe-5bfb-a885-9d481ad023b9"
- type: "evidenced-by"
  target: "urn:mif:7b70943e-1a9e-5432-9ef2-2baaac5d3030"
- type: "evidenced-by"
  target: "urn:mif:f1be4cf2-c82e-55db-b16f-f93c8ee0be99"
temporal:
  validFrom: "2026-12-30T00:00:00Z"
  recordedAt: "2026-12-30T00:00:00Z"
provenance:
  sourceType: "agent_inferred"
  agent: "Claude Code with Claude Opus 5.6: five separate readers, one model; differences settled with the source"
  sourceRef: "modeled-information-format/mif-rs/blob/5fa392c29bdf4dde348ab3aab84fef58629d885c/docs/runbooks/RELEASING.md, modeled-information-format/mif-rs/blob/3c7a94a2394b04f173f407b76fc4161e009f582e/.github/skills/release/SKILL.md"
---

# Build every binary crate across 5 platforms

Build every binary crate across 5 platforms. A draft taken from the sources.

## Relationships

- followed-by [Attest the build provenance](urn:mif:c8bcc5b6-7524-578a-84a4-89691813bf74)
- activity-performed-by [Release workflow](urn:mif:50e12093-3dbe-5bfb-a885-9d481ad023b9)
- evidenced-by [RELEASING.md, line 202](urn:mif:7b70943e-1a9e-5432-9ef2-2baaac5d3030)
- evidenced-by [SKILL.md, line 200](urn:mif:f1be4cf2-c82e-55db-b16f-f93c8ee0be99)
