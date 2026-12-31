---
id: "67240d78-6c34-5df4-a6c5-466bb9cd8432"
type: "semantic"
created: "2026-12-30T00:00:00Z"
modified: "2026-12-30T00:00:00Z"
title: "Breaking changes documented"
summary: "Breaking changes shall be documented in commit messages with `BREAKING CHANGE:` in the body."
namespace: "_semantic/process-rules"
ontology:
  '@type': "OntologyReference"
  id: "business-process"
  version: "0.4.0"
entity:
  name: "Breaking changes documented"
  entity_type: "process-rule"
  entity_id: "MIF-RS-RELEASE-R9"
  statements:
  - "Breaking changes shall be documented in commit messages with `BREAKING CHANGE:` in the body."
  constraint_type: "organizational"
  hardness: "soft"
  check_method: "not-checked"
  status: "proposed"
  evidence_level: "quote-verified"
relationships:
- type: "governs-work"
  target: "urn:mif:1e5ba63f-0b1c-55e8-a63c-67d438fafcdd"
- type: "evidenced-by"
  target: "urn:mif:a443f176-2379-5034-ac36-7fe7cf712306"
- type: "evidenced-by"
  target: "urn:mif:d1853f87-4cdd-5084-a052-8c3781c90aff"
temporal:
  validFrom: "2026-12-30T00:00:00Z"
  recordedAt: "2026-12-30T00:00:00Z"
provenance:
  sourceType: "agent_inferred"
  agent: "Claude Code with Claude Opus 5.6: five separate readers, one model; differences settled with the source"
  sourceRef: "modeled-information-format/mif-rs/blob/5fa392c29bdf4dde348ab3aab84fef58629d885c/docs/runbooks/RELEASING.md, modeled-information-format/mif-rs/blob/3c7a94a2394b04f173f407b76fc4161e009f582e/.github/skills/release/SKILL.md"
---

# Breaking changes documented

Breaking changes shall be documented in commit messages with `BREAKING CHANGE:` in the body.

## Relationships

- governs-work [Release mif-rs](urn:mif:1e5ba63f-0b1c-55e8-a63c-67d438fafcdd)
- evidenced-by [RELEASING.md, line 69](urn:mif:a443f176-2379-5034-ac36-7fe7cf712306)
- evidenced-by [RELEASING.md, line 434](urn:mif:d1853f87-4cdd-5084-a052-8c3781c90aff)
