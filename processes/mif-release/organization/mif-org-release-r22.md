---
id: "1d92ed17-1244-5266-b9bd-9fb6cb73b9c9"
type: "semantic"
created: "2026-12-30T00:00:00Z"
modified: "2026-12-30T00:00:00Z"
title: "No squash or rebase for the cutover"
summary: "The cutover merge shall never be a squash or a rebase."
namespace: "_semantic/process-rules"
ontology:
  '@type': "OntologyReference"
  id: "business-process"
  version: "0.2.0"
entity:
  name: "No squash or rebase for the cutover"
  entity_type: "process-rule"
  entity_id: "MIF-ORG-RELEASE-R22"
  statements:
  - "The cutover merge shall never be a squash or a rebase."
  constraint_type: "organizational"
  hardness: "hard"
  check_method: "not-checked"
  status: "proposed"
  evidence_level: "quote-verified"
relationships:
- type: "governs-work"
  target: "urn:mif:6010ba2e-e9c5-5ee9-b8a3-d7807acb9036"
- type: "evidenced-by"
  target: "urn:mif:51c74ee4-b792-5fba-a32e-08bc95062b7d"
temporal:
  validFrom: "2026-12-30T00:00:00Z"
  recordedAt: "2026-12-30T00:00:00Z"
provenance:
  sourceType: "agent_inferred"
  agent: "Claude Code with Claude Opus 5.6: five separate readers, one model; differences settled with the source"
  sourceRef: "modeled-information-format/.github/blob/b05e28bc3015b7649f9f3108c6071a26638dc511/docs/runbooks/release-runbook.md"
---

# No squash or rebase for the cutover

The cutover merge shall never be a squash or a rebase.

## Relationships

- governs-work [Merge the integration branch to main via PR with a merge commit](urn:mif:6010ba2e-e9c5-5ee9-b8a3-d7807acb9036)
- evidenced-by [release-runbook.md, line 123](urn:mif:51c74ee4-b792-5fba-a32e-08bc95062b7d)
