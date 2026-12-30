---
id: "2b553ba6-cd41-52a9-88f3-d5568308abcb"
type: "semantic"
created: "2026-12-30T00:00:00Z"
modified: "2026-12-30T00:00:00Z"
title: "Names never hardcoded"
summary: "Package, binary and repository names shall never be hardcoded."
namespace: "_semantic/process-rules"
ontology:
  '@type': "OntologyReference"
  id: "business-process"
  version: "0.3.0"
entity:
  name: "Names never hardcoded"
  entity_type: "process-rule"
  entity_id: "MIF-RS-RELEASE-R5"
  statements:
  - "Package, binary and repository names shall never be hardcoded."
  constraint_type: "technical-platform"
  hardness: "hard"
  check_method: "not-checked"
  status: "proposed"
  evidence_level: "quote-verified"
relationships:
- type: "governs-work"
  target: "urn:mif:1e5ba63f-0b1c-55e8-a63c-67d438fafcdd"
- type: "evidenced-by"
  target: "urn:mif:32c3aa92-666a-54d8-b96e-7c1e5adc5189"
temporal:
  validFrom: "2026-12-30T00:00:00Z"
  recordedAt: "2026-12-30T00:00:00Z"
provenance:
  sourceType: "agent_inferred"
  agent: "Claude Code with Claude Opus 5.6: five separate readers, one model; differences settled with the source"
  sourceRef: "modeled-information-format/mif-rs/blob/5fa392c29bdf4dde348ab3aab84fef58629d885c/docs/runbooks/RELEASING.md, modeled-information-format/mif-rs/blob/3c7a94a2394b04f173f407b76fc4161e009f582e/.github/skills/release/SKILL.md"
---

# Names never hardcoded

Package, binary and repository names shall never be hardcoded.

## Relationships

- governs-work [Release mif-rs](urn:mif:1e5ba63f-0b1c-55e8-a63c-67d438fafcdd)
- evidenced-by [SKILL.md, line 33](urn:mif:32c3aa92-666a-54d8-b96e-7c1e5adc5189)
