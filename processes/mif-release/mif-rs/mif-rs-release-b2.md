---
id: "7eaae753-eddb-5d3a-8280-998477ff84e2"
type: "procedural"
created: "2026-12-30T00:00:00Z"
modified: "2026-12-30T00:00:00Z"
title: "Run the tests"
summary: "Run the tests. A draft taken from the sources."
namespace: "_procedural/processes"
ontology:
  '@type': "OntologyReference"
  id: "business-process"
  version: "0.2.0"
entity:
  name: "Run the tests"
  entity_type: "process-activity"
  entity_id: "MIF-RS-RELEASE-B2"
  activity_type: "service"
  display_order: 59
  status: "draft"
  evidence_level: "quote-verified"
relationships:
- type: "followed-by"
  target: "urn:mif:f3caba6a-c649-596e-8d39-557b39609247"
- type: "activity-performed-by"
  target: "urn:mif:50e12093-3dbe-5bfb-a885-9d481ad023b9"
- type: "evidenced-by"
  target: "urn:mif:9c747ee9-af26-5400-a7fc-78e59de330a0"
- type: "evidenced-by"
  target: "urn:mif:083fec5a-121a-502c-b3b7-36ff816f3dd8"
temporal:
  validFrom: "2026-12-30T00:00:00Z"
  recordedAt: "2026-12-30T00:00:00Z"
provenance:
  sourceType: "agent_inferred"
  agent: "Claude Code with Claude Opus 5.6: five separate readers, one model; differences settled with the source"
  sourceRef: "modeled-information-format/mif-rs/blob/5fa392c29bdf4dde348ab3aab84fef58629d885c/docs/runbooks/RELEASING.md, modeled-information-format/mif-rs/blob/3c7a94a2394b04f173f407b76fc4161e009f582e/.github/skills/release/SKILL.md"
---

# Run the tests

Run the tests. A draft taken from the sources.

## Relationships

- followed-by [Audit `Cargo.lock`](urn:mif:f3caba6a-c649-596e-8d39-557b39609247)
- activity-performed-by [Release workflow](urn:mif:50e12093-3dbe-5bfb-a885-9d481ad023b9)
- evidenced-by [SKILL.md, lines 187-188](urn:mif:9c747ee9-af26-5400-a7fc-78e59de330a0)
- evidenced-by [RELEASING.md, line 238](urn:mif:083fec5a-121a-502c-b3b7-36ff816f3dd8)
