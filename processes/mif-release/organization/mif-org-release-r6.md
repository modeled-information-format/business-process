---
id: "d90f4bea-a93a-565e-8a4c-9cef04ae9a85"
type: "semantic"
created: "2026-12-30T00:00:00Z"
modified: "2026-12-30T00:00:00Z"
title: "Red non-required check dealt with first"
summary: "When a non-required check is red, its root cause shall be fixed or a tracked follow-up shall be filed before the work proceeds."
namespace: "_semantic/process-rules"
ontology:
  '@type': "OntologyReference"
  id: "business-process"
  version: "0.4.0"
entity:
  name: "Red non-required check dealt with first"
  entity_type: "process-rule"
  entity_id: "MIF-ORG-RELEASE-R6"
  statements:
  - "When a non-required check is red, its root cause shall be fixed or a tracked follow-up shall be filed before the work proceeds."
  constraint_type: "organizational"
  hardness: "hard"
  check_method: "not-checked"
  status: "proposed"
  evidence_level: "quote-verified"
relationships:
- type: "governs-work"
  target: "urn:mif:9cc3a5e8-cad6-5728-9d20-6493ec895ea6"
- type: "evidenced-by"
  target: "urn:mif:4455bc77-3291-5f02-9549-e4710c43d61d"
temporal:
  validFrom: "2026-12-30T00:00:00Z"
  recordedAt: "2026-12-30T00:00:00Z"
provenance:
  sourceType: "agent_inferred"
  agent: "Claude Code with Claude Opus 5.6: five separate readers, one model; differences settled with the source"
  sourceRef: "modeled-information-format/.github/blob/b05e28bc3015b7649f9f3108c6071a26638dc511/docs/runbooks/release-runbook.md"
---

# Red non-required check dealt with first

When a non-required check is red, its root cause shall be fixed or a tracked follow-up shall be filed before the work proceeds.

## Relationships

- governs-work [Audit-gated attested release](urn:mif:9cc3a5e8-cad6-5728-9d20-6493ec895ea6)
- evidenced-by [release-runbook.md, lines 36-37](urn:mif:4455bc77-3291-5f02-9549-e4710c43d61d)
