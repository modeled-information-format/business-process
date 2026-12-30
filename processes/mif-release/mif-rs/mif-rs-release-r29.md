---
id: "e62cfcc6-bd55-5e3c-ba74-eb1125b3d251"
type: "semantic"
created: "2026-12-30T00:00:00Z"
modified: "2026-12-30T00:00:00Z"
title: "No Homebrew run forced"
summary: "While the Homebrew chain is not armed, nobody shall wait for a Homebrew run or dispatch one."
namespace: "_semantic/process-rules"
ontology:
  '@type': "OntologyReference"
  id: "business-process"
  version: "0.3.0"
entity:
  name: "No Homebrew run forced"
  entity_type: "process-rule"
  entity_id: "MIF-RS-RELEASE-R29"
  statements:
  - "While the Homebrew chain is not armed, nobody shall wait for a Homebrew run or dispatch one."
  constraint_type: "technical-platform"
  hardness: "hard"
  check_method: "not-checked"
  status: "proposed"
  evidence_level: "quote-verified"
relationships:
- type: "governs-work"
  target: "urn:mif:9fbed31d-92a8-5b77-a5fc-e797bb9c4bd4"
- type: "evidenced-by"
  target: "urn:mif:2e4dd1ee-2b41-5321-99e3-8f2c74d89c20"
temporal:
  validFrom: "2026-12-30T00:00:00Z"
  recordedAt: "2026-12-30T00:00:00Z"
provenance:
  sourceType: "agent_inferred"
  agent: "Claude Code with Claude Opus 5.6: five separate readers, one model; differences settled with the source"
  sourceRef: "modeled-information-format/mif-rs/blob/5fa392c29bdf4dde348ab3aab84fef58629d885c/docs/runbooks/RELEASING.md, modeled-information-format/mif-rs/blob/3c7a94a2394b04f173f407b76fc4161e009f582e/.github/skills/release/SKILL.md"
---

# No Homebrew run forced

While the Homebrew chain is not armed, nobody shall wait for a Homebrew run or dispatch one.

## Relationships

- governs-work [Record that Homebrew is skipped](urn:mif:9fbed31d-92a8-5b77-a5fc-e797bb9c4bd4)
- evidenced-by [SKILL.md, line 234](urn:mif:2e4dd1ee-2b41-5321-99e3-8f2c74d89c20)
