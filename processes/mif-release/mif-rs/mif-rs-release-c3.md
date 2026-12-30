---
id: "b0101877-ff88-558c-b4b5-2ff9eb18554c"
type: "procedural"
created: "2026-12-30T00:00:00Z"
modified: "2026-12-30T00:00:00Z"
title: "Resolve the unpublished members"
summary: "Resolve the unpublished members. A draft taken from the sources."
namespace: "_procedural/processes"
ontology:
  '@type': "OntologyReference"
  id: "business-process"
  version: "0.2.0"
entity:
  name: "Resolve the unpublished members"
  entity_type: "process-activity"
  entity_id: "MIF-RS-RELEASE-C3"
  activity_type: "service"
  display_order: 79
  status: "draft"
  evidence_level: "quote-verified"
relationships:
- type: "followed-by"
  target: "urn:mif:ac29adf5-03ac-5c8e-9609-43da31c5feee"
- type: "activity-performed-by"
  target: "urn:mif:71233afd-8ed2-5389-bb03-69d699d2653f"
- type: "evidenced-by"
  target: "urn:mif:580733b9-d0ba-5575-b9c7-a88b84954701"
temporal:
  validFrom: "2026-12-30T00:00:00Z"
  recordedAt: "2026-12-30T00:00:00Z"
provenance:
  sourceType: "agent_inferred"
  agent: "Claude Code with Claude Opus 5.6: five separate readers, one model; differences settled with the source"
  sourceRef: "modeled-information-format/mif-rs/blob/5fa392c29bdf4dde348ab3aab84fef58629d885c/docs/runbooks/RELEASING.md, modeled-information-format/mif-rs/blob/3c7a94a2394b04f173f407b76fc4161e009f582e/.github/skills/release/SKILL.md"
---

# Resolve the unpublished members

Resolve the unpublished members. A draft taken from the sources.

## Relationships

- followed-by [Publish the crates to crates.io](urn:mif:ac29adf5-03ac-5c8e-9609-43da31c5feee)
- activity-performed-by [Publish workflow](urn:mif:71233afd-8ed2-5389-bb03-69d699d2653f)
- evidenced-by [SKILL.md, line 206](urn:mif:580733b9-d0ba-5575-b9c7-a88b84954701)
