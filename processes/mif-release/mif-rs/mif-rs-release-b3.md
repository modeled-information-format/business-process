---
id: "f3caba6a-c649-596e-8d39-557b39609247"
type: "procedural"
created: "2026-12-30T00:00:00Z"
modified: "2026-12-30T00:00:00Z"
title: "Audit `Cargo.lock`"
summary: "Audit `Cargo.lock`. A draft taken from the sources."
namespace: "_procedural/processes"
ontology:
  '@type': "OntologyReference"
  id: "business-process"
  version: "0.2.0"
entity:
  name: "Audit `Cargo.lock`"
  entity_type: "process-activity"
  entity_id: "MIF-RS-RELEASE-B3"
  activity_type: "service"
  display_order: 60
  status: "draft"
  evidence_level: "quote-verified"
relationships:
- type: "followed-by"
  target: "urn:mif:7c7d252f-98d2-5543-b737-27e955a2f2b8"
- type: "activity-performed-by"
  target: "urn:mif:50e12093-3dbe-5bfb-a885-9d481ad023b9"
- type: "evidenced-by"
  target: "urn:mif:cf622936-d1aa-5976-91d3-e488e0ac4bc0"
- type: "evidenced-by"
  target: "urn:mif:e3c6e508-12b1-5fbc-8e9d-185c8e744512"
temporal:
  validFrom: "2026-12-30T00:00:00Z"
  recordedAt: "2026-12-30T00:00:00Z"
provenance:
  sourceType: "agent_inferred"
  agent: "Claude Code with Claude Opus 5.6: five separate readers, one model; differences settled with the source"
  sourceRef: "modeled-information-format/mif-rs/blob/5fa392c29bdf4dde348ab3aab84fef58629d885c/docs/runbooks/RELEASING.md, modeled-information-format/mif-rs/blob/3c7a94a2394b04f173f407b76fc4161e009f582e/.github/skills/release/SKILL.md"
---

# Audit `Cargo.lock`

Audit `Cargo.lock`. A draft taken from the sources.

## Relationships

- followed-by [Build every binary crate across 5 platforms](urn:mif:7c7d252f-98d2-5543-b737-27e955a2f2b8)
- activity-performed-by [Release workflow](urn:mif:50e12093-3dbe-5bfb-a885-9d481ad023b9)
- evidenced-by [SKILL.md, line 200](urn:mif:cf622936-d1aa-5976-91d3-e488e0ac4bc0)
- evidenced-by [RELEASING.md, line 238](urn:mif:e3c6e508-12b1-5fbc-8e9d-185c8e744512)
