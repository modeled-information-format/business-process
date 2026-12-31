---
id: "a53e36cb-ff8d-5f49-8a84-826feccea9d6"
type: "semantic"
created: "2026-12-30T00:00:00Z"
modified: "2026-12-30T00:00:00Z"
title: "Limits on an integration branch"
summary: "A dedicated release/integration branch shall be used only to stage a large divergent release apart from `main`, and shall be ephemeral and pruned at cutover."
namespace: "_semantic/process-rules"
ontology:
  '@type': "OntologyReference"
  id: "business-process"
  version: "0.4.0"
entity:
  name: "Limits on an integration branch"
  entity_type: "process-rule"
  entity_id: "MIF-ORG-RELEASE-R15"
  statements:
  - "A dedicated release/integration branch shall be used only to stage a large divergent release apart from `main`, and shall be ephemeral and pruned at cutover."
  constraint_type: "organizational"
  hardness: "hard"
  check_method: "not-checked"
  status: "proposed"
  evidence_level: "quote-verified"
relationships:
- type: "governs-work"
  target: "urn:mif:d0a12af1-e17b-5cbb-bea5-767da445211d"
- type: "governs-work"
  target: "urn:mif:24488954-d5ed-54a6-97c9-8eba407517e6"
- type: "evidenced-by"
  target: "urn:mif:2766d904-835b-5e9b-b40b-56c351207d3f"
- type: "evidenced-by"
  target: "urn:mif:c4be6ad2-6964-5dbb-85ac-9711dd68a9f7"
temporal:
  validFrom: "2026-12-30T00:00:00Z"
  recordedAt: "2026-12-30T00:00:00Z"
provenance:
  sourceType: "agent_inferred"
  agent: "Claude Code with Claude Opus 5.6: five separate readers, one model; differences settled with the source"
  sourceRef: "modeled-information-format/.github/blob/b05e28bc3015b7649f9f3108c6071a26638dc511/docs/runbooks/release-runbook.md"
---

# Limits on an integration branch

A dedicated release/integration branch shall be used only to stage a large divergent release apart from `main`, and shall be ephemeral and pruned at cutover.

## Relationships

- governs-work [Target the integration branch](urn:mif:d0a12af1-e17b-5cbb-bea5-767da445211d)
- governs-work [Delete the integration branch](urn:mif:24488954-d5ed-54a6-97c9-8eba407517e6)
- evidenced-by [release-runbook.md, lines 48-49](urn:mif:2766d904-835b-5e9b-b40b-56c351207d3f)
- evidenced-by [release-runbook.md, lines 49-50](urn:mif:c4be6ad2-6964-5dbb-85ac-9711dd68a9f7)
