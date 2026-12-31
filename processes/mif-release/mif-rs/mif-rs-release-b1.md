---
id: "3a406a93-59a2-5d71-afb5-28c394154741"
type: "procedural"
created: "2026-12-30T00:00:00Z"
modified: "2026-12-30T00:00:00Z"
title: "Resolve the project metadata"
summary: "Resolve the project metadata. A draft taken from the sources."
namespace: "_procedural/processes"
ontology:
  '@type': "OntologyReference"
  id: "business-process"
  version: "0.4.0"
entity:
  name: "Resolve the project metadata"
  entity_type: "process-activity"
  entity_id: "MIF-RS-RELEASE-B1"
  activity_type: "service"
  display_order: 58
  status: "draft"
  evidence_level: "quote-verified"
relationships:
- type: "followed-by"
  target: "urn:mif:7eaae753-eddb-5d3a-8280-998477ff84e2"
- type: "activity-performed-by"
  target: "urn:mif:50e12093-3dbe-5bfb-a885-9d481ad023b9"
- type: "evidenced-by"
  target: "urn:mif:a3ff8580-2eae-511f-8bc4-5c61016cff36"
temporal:
  validFrom: "2026-12-30T00:00:00Z"
  recordedAt: "2026-12-30T00:00:00Z"
provenance:
  sourceType: "agent_inferred"
  agent: "Claude Code with Claude Opus 5.6: five separate readers, one model; differences settled with the source"
  sourceRef: "modeled-information-format/mif-rs/blob/5fa392c29bdf4dde348ab3aab84fef58629d885c/docs/runbooks/RELEASING.md, modeled-information-format/mif-rs/blob/3c7a94a2394b04f173f407b76fc4161e009f582e/.github/skills/release/SKILL.md"
---

# Resolve the project metadata

Resolve the project metadata. A draft taken from the sources.

## Relationships

- followed-by [Run the tests](urn:mif:7eaae753-eddb-5d3a-8280-998477ff84e2)
- activity-performed-by [Release workflow](urn:mif:50e12093-3dbe-5bfb-a885-9d481ad023b9)
- evidenced-by [SKILL.md, line 199](urn:mif:a3ff8580-2eae-511f-8bc4-5c61016cff36)
