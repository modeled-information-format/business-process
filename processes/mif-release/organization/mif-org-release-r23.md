---
id: "3568128d-4fe1-5a20-bd47-7047aa106c40"
type: "semantic"
created: "2026-12-30T00:00:00Z"
modified: "2026-12-30T00:00:00Z"
title: "Conflicts resolved in favor of the integration branch"
summary: "Conflicts in the cutover merge shall be resolved in favor of the integration branch."
namespace: "_semantic/process-rules"
ontology:
  '@type': "OntologyReference"
  id: "business-process"
  version: "0.4.0"
entity:
  name: "Conflicts resolved in favor of the integration branch"
  entity_type: "process-rule"
  entity_id: "MIF-ORG-RELEASE-R23"
  statements:
  - "Conflicts in the cutover merge shall be resolved in favor of the integration branch."
  constraint_type: "organizational"
  hardness: "hard"
  check_method: "not-checked"
  status: "proposed"
  evidence_level: "quote-verified"
relationships:
- type: "governs-work"
  target: "urn:mif:6010ba2e-e9c5-5ee9-b8a3-d7807acb9036"
- type: "evidenced-by"
  target: "urn:mif:84c9a446-760b-52a5-a515-cbfd9eb5031e"
temporal:
  validFrom: "2026-12-30T00:00:00Z"
  recordedAt: "2026-12-30T00:00:00Z"
provenance:
  sourceType: "agent_inferred"
  agent: "Claude Code with Claude Opus 5.6: five separate readers, one model; differences settled with the source"
  sourceRef: "modeled-information-format/.github/blob/b05e28bc3015b7649f9f3108c6071a26638dc511/docs/runbooks/release-runbook.md"
---

# Conflicts resolved in favor of the integration branch

Conflicts in the cutover merge shall be resolved in favor of the integration branch.

## Relationships

- governs-work [Merge the integration branch to main via PR with a merge commit](urn:mif:6010ba2e-e9c5-5ee9-b8a3-d7807acb9036)
- evidenced-by [release-runbook.md, lines 124-125](urn:mif:84c9a446-760b-52a5-a515-cbfd9eb5031e)
