---
id: "9e1c40d1-ad71-5df4-9f5c-6f6a1e25fbc6"
type: "semantic"
created: "2026-12-30T00:00:00Z"
modified: "2026-12-30T00:00:00Z"
title: "Default features"
summary: "Binaries shall be built with default features."
namespace: "_semantic/process-rules"
ontology:
  '@type': "OntologyReference"
  id: "business-process"
  version: "0.3.0"
entity:
  name: "Default features"
  entity_type: "process-rule"
  entity_id: "MIF-RS-RELEASE-R27"
  statements:
  - "Binaries shall be built with default features."
  constraint_type: "technical-platform"
  hardness: "hard"
  check_method: "not-checked"
  status: "proposed"
  evidence_level: "quote-verified"
relationships:
- type: "governs-work"
  target: "urn:mif:7c7d252f-98d2-5543-b737-27e955a2f2b8"
- type: "evidenced-by"
  target: "urn:mif:c81786b6-940a-5141-ba47-303916e30935"
temporal:
  validFrom: "2026-12-30T00:00:00Z"
  recordedAt: "2026-12-30T00:00:00Z"
provenance:
  sourceType: "agent_inferred"
  agent: "Claude Code with Claude Opus 5.6: five separate readers, one model; differences settled with the source"
  sourceRef: "modeled-information-format/mif-rs/blob/5fa392c29bdf4dde348ab3aab84fef58629d885c/docs/runbooks/RELEASING.md, modeled-information-format/mif-rs/blob/3c7a94a2394b04f173f407b76fc4161e009f582e/.github/skills/release/SKILL.md"
---

# Default features

Binaries shall be built with default features.

## Relationships

- governs-work [Build every binary crate across 5 platforms](urn:mif:7c7d252f-98d2-5543-b737-27e955a2f2b8)
- evidenced-by [SKILL.md, line 255](urn:mif:c81786b6-940a-5141-ba47-303916e30935)
