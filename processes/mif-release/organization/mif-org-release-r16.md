---
id: "7c694538-1995-50ba-9d61-4e76b940f50a"
type: "semantic"
created: "2026-12-30T00:00:00Z"
modified: "2026-12-30T00:00:00Z"
title: "One epic per finding"
summary: "Every finding shall map to exactly one epic."
namespace: "_semantic/process-rules"
ontology:
  '@type': "OntologyReference"
  id: "business-process"
  version: "0.2.0"
entity:
  name: "One epic per finding"
  entity_type: "process-rule"
  entity_id: "MIF-ORG-RELEASE-R16"
  statements:
  - "Every finding shall map to exactly one epic."
  constraint_type: "organizational"
  hardness: "hard"
  check_method: "not-checked"
  status: "proposed"
  evidence_level: "quote-verified"
relationships:
- type: "governs-work"
  target: "urn:mif:cd639514-1a11-56bb-a757-754bab8a6176"
- type: "evidenced-by"
  target: "urn:mif:8bb9b670-7320-5613-bb33-4b58ec8a71fa"
temporal:
  validFrom: "2026-12-30T00:00:00Z"
  recordedAt: "2026-12-30T00:00:00Z"
provenance:
  sourceType: "agent_inferred"
  agent: "Claude Code with Claude Opus 5.6: five separate readers, one model; differences settled with the source"
  sourceRef: "modeled-information-format/.github/blob/b05e28bc3015b7649f9f3108c6071a26638dc511/docs/runbooks/release-runbook.md"
---

# One epic per finding

Every finding shall map to exactly one epic.

## Relationships

- governs-work [Group findings into epics](urn:mif:cd639514-1a11-56bb-a757-754bab8a6176)
- evidenced-by [release-runbook.md, lines 73-74](urn:mif:8bb9b670-7320-5613-bb33-4b58ec8a71fa)
