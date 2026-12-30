---
id: "dba5cfe4-6b41-5bba-b920-1236c1ee9be3"
type: "semantic"
created: "2026-12-30T00:00:00Z"
modified: "2026-12-30T00:00:00Z"
title: "GitHub Flow"
summary: "Work shall happen on short-lived branches off `main`, merged via PR and deleted."
namespace: "_semantic/process-rules"
ontology:
  '@type': "OntologyReference"
  id: "business-process"
  version: "0.2.0"
entity:
  name: "GitHub Flow"
  entity_type: "process-rule"
  entity_id: "MIF-ORG-RELEASE-R13"
  statements:
  - "Work shall happen on short-lived branches off `main`, merged via PR and deleted."
  constraint_type: "organizational"
  hardness: "hard"
  check_method: "not-checked"
  status: "proposed"
  evidence_level: "quote-verified"
relationships:
- type: "governs-work"
  target: "urn:mif:9cc3a5e8-cad6-5728-9d20-6493ec895ea6"
- type: "evidenced-by"
  target: "urn:mif:1e96163e-2c81-5f17-9919-f50f43bded69"
temporal:
  validFrom: "2026-12-30T00:00:00Z"
  recordedAt: "2026-12-30T00:00:00Z"
provenance:
  sourceType: "agent_inferred"
  agent: "Claude Code with Claude Opus 5.6: five separate readers, one model; differences settled with the source"
  sourceRef: "modeled-information-format/.github/blob/b05e28bc3015b7649f9f3108c6071a26638dc511/docs/runbooks/release-runbook.md"
---

# GitHub Flow

Work shall happen on short-lived branches off `main`, merged via PR and deleted.

## Relationships

- governs-work [Audit-gated attested release](urn:mif:9cc3a5e8-cad6-5728-9d20-6493ec895ea6)
- evidenced-by [release-runbook.md, lines 45-46](urn:mif:1e96163e-2c81-5f17-9919-f50f43bded69)
