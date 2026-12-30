---
id: "1708e438-c432-5e1c-a5ef-8ca0b8f2bb3c"
type: "semantic"
created: "2026-12-30T00:00:00Z"
modified: "2026-12-30T00:00:00Z"
title: "Clean working tree"
summary: "The working tree shall be clean of tracked changes."
namespace: "_semantic/process-rules"
ontology:
  '@type': "OntologyReference"
  id: "business-process"
  version: "0.3.0"
entity:
  name: "Clean working tree"
  entity_type: "process-rule"
  entity_id: "MIF-RS-RELEASE-R6"
  statements:
  - "The working tree shall be clean of tracked changes."
  constraint_type: "technical-platform"
  hardness: "hard"
  check_method: "not-checked"
  status: "proposed"
  evidence_level: "quote-verified"
relationships:
- type: "governs-work"
  target: "urn:mif:79824e02-0f17-56fc-9381-4d0556a8a12c"
- type: "evidenced-by"
  target: "urn:mif:ce5f515a-9fc0-5df9-a580-09aae4846031"
temporal:
  validFrom: "2026-12-30T00:00:00Z"
  recordedAt: "2026-12-30T00:00:00Z"
provenance:
  sourceType: "agent_inferred"
  agent: "Claude Code with Claude Opus 5.6: five separate readers, one model; differences settled with the source"
  sourceRef: "modeled-information-format/mif-rs/blob/5fa392c29bdf4dde348ab3aab84fef58629d885c/docs/runbooks/RELEASING.md, modeled-information-format/mif-rs/blob/3c7a94a2394b04f173f407b76fc4161e009f582e/.github/skills/release/SKILL.md"
---

# Clean working tree

The working tree shall be clean of tracked changes.

## Relationships

- governs-work [Check out main and pull it](urn:mif:79824e02-0f17-56fc-9381-4d0556a8a12c)
- evidenced-by [SKILL.md, line 113](urn:mif:ce5f515a-9fc0-5df9-a580-09aae4846031)
