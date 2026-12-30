---
id: "372d65c4-3965-5244-a9f5-e7925e3e69a7"
type: "semantic"
created: "2026-12-30T00:00:00Z"
modified: "2026-12-30T00:00:00Z"
title: "No tool-attribution lines"
summary: "Commit messages and artifacts shall carry no tool-attribution lines."
namespace: "_semantic/process-rules"
ontology:
  '@type': "OntologyReference"
  id: "business-process"
  version: "0.2.0"
entity:
  name: "No tool-attribution lines"
  entity_type: "process-rule"
  entity_id: "MIF-ORG-RELEASE-R11"
  statements:
  - "Commit messages and artifacts shall carry no tool-attribution lines."
  constraint_type: "organizational"
  hardness: "hard"
  check_method: "not-checked"
  status: "proposed"
  evidence_level: "quote-verified"
relationships:
- type: "governs-work"
  target: "urn:mif:9cc3a5e8-cad6-5728-9d20-6493ec895ea6"
- type: "evidenced-by"
  target: "urn:mif:f965f9f0-cea8-5fc2-add0-47651b7eae4d"
temporal:
  validFrom: "2026-12-30T00:00:00Z"
  recordedAt: "2026-12-30T00:00:00Z"
provenance:
  sourceType: "agent_inferred"
  agent: "Claude Code with Claude Opus 5.6: five separate readers, one model; differences settled with the source"
  sourceRef: "modeled-information-format/.github/blob/b05e28bc3015b7649f9f3108c6071a26638dc511/docs/runbooks/release-runbook.md"
---

# No tool-attribution lines

Commit messages and artifacts shall carry no tool-attribution lines.

## Relationships

- governs-work [Audit-gated attested release](urn:mif:9cc3a5e8-cad6-5728-9d20-6493ec895ea6)
- evidenced-by [release-runbook.md, line 43](urn:mif:f965f9f0-cea8-5fc2-add0-47651b7eae4d)
