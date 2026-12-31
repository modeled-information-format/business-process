---
id: "70139e65-de59-521a-b1b6-d6cb6db7f1dd"
type: "semantic"
created: "2026-12-30T00:00:00Z"
modified: "2026-12-30T00:00:00Z"
title: "Scoped commit prefixes"
summary: "Commit messages shall use scoped prefixes for clarity."
namespace: "_semantic/process-rules"
ontology:
  '@type': "OntologyReference"
  id: "business-process"
  version: "0.4.0"
entity:
  name: "Scoped commit prefixes"
  entity_type: "process-rule"
  entity_id: "MIF-RS-RELEASE-R12"
  statements:
  - "Commit messages shall use scoped prefixes for clarity."
  constraint_type: "organizational"
  hardness: "soft"
  check_method: "not-checked"
  status: "proposed"
  evidence_level: "quote-verified"
relationships:
- type: "governs-work"
  target: "urn:mif:1e5ba63f-0b1c-55e8-a63c-67d438fafcdd"
- type: "evidenced-by"
  target: "urn:mif:2eb1f3eb-f48d-5869-ae1d-e819d6afbf40"
temporal:
  validFrom: "2026-12-30T00:00:00Z"
  recordedAt: "2026-12-30T00:00:00Z"
provenance:
  sourceType: "agent_inferred"
  agent: "Claude Code with Claude Opus 5.6: five separate readers, one model; differences settled with the source"
  sourceRef: "modeled-information-format/mif-rs/blob/5fa392c29bdf4dde348ab3aab84fef58629d885c/docs/runbooks/RELEASING.md, modeled-information-format/mif-rs/blob/3c7a94a2394b04f173f407b76fc4161e009f582e/.github/skills/release/SKILL.md"
---

# Scoped commit prefixes

Commit messages shall use scoped prefixes for clarity.

## Relationships

- governs-work [Release mif-rs](urn:mif:1e5ba63f-0b1c-55e8-a63c-67d438fafcdd)
- evidenced-by [RELEASING.md, line 433](urn:mif:2eb1f3eb-f48d-5869-ae1d-e819d6afbf40)
