---
id: "91f55bee-d191-57a5-9dc6-428f2ecf2bc9"
type: "semantic"
created: "2026-12-30T00:00:00Z"
modified: "2026-12-30T00:00:00Z"
title: "Open decisions block their epic's PR"
summary: "The PR of an epic shall not be finalized while a decision of that epic is open; an open decision shall not block the audit."
namespace: "_semantic/process-rules"
ontology:
  '@type': "OntologyReference"
  id: "business-process"
  version: "0.3.0"
entity:
  name: "Open decisions block their epic's PR"
  entity_type: "process-rule"
  entity_id: "MIF-ORG-RELEASE-R19"
  statements:
  - "The PR of an epic shall not be finalized while a decision of that epic is open; an open decision shall not block the audit."
  constraint_type: "organizational"
  hardness: "hard"
  check_method: "not-checked"
  status: "proposed"
  evidence_level: "quote-verified"
relationships:
- type: "governs-work"
  target: "urn:mif:ed0afc2a-4989-5ced-84fa-5177b29ec783"
- type: "evidenced-by"
  target: "urn:mif:fa49a38d-473b-5ecd-b310-74ad3abf59e4"
temporal:
  validFrom: "2026-12-30T00:00:00Z"
  recordedAt: "2026-12-30T00:00:00Z"
provenance:
  sourceType: "agent_inferred"
  agent: "Claude Code with Claude Opus 5.6: five separate readers, one model; differences settled with the source"
  sourceRef: "modeled-information-format/.github/blob/b05e28bc3015b7649f9f3108c6071a26638dc511/docs/runbooks/release-runbook.md"
---

# Open decisions block their epic's PR

The PR of an epic shall not be finalized while a decision of that epic is open; an open decision shall not block the audit.

## Relationships

- governs-work [Merge the epic's PR](urn:mif:ed0afc2a-4989-5ced-84fa-5177b29ec783)
- evidenced-by [release-runbook.md, line 92](urn:mif:fa49a38d-473b-5ecd-b310-74ad3abf59e4)
