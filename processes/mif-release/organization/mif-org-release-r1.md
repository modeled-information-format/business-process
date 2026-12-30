---
id: "f28aa562-b99c-5fdd-9db3-cd0a3cc3a6fa"
type: "semantic"
created: "2026-12-30T00:00:00Z"
modified: "2026-12-30T00:00:00Z"
title: "Release gated on every phase"
summary: "A release shall not be published until every phase of the runbook is completed."
namespace: "_semantic/process-rules"
ontology:
  '@type': "OntologyReference"
  id: "business-process"
  version: "0.3.0"
entity:
  name: "Release gated on every phase"
  entity_type: "process-rule"
  entity_id: "MIF-ORG-RELEASE-R1"
  statements:
  - "A release shall not be published until every phase of the runbook is completed."
  constraint_type: "organizational"
  hardness: "hard"
  check_method: "not-checked"
  status: "proposed"
  evidence_level: "quote-verified"
relationships:
- type: "governs-work"
  target: "urn:mif:c30856ca-7d79-5f1c-86c1-411abae7e577"
- type: "evidenced-by"
  target: "urn:mif:0c2f4157-2aa5-5026-8dc9-03674e4dd66d"
temporal:
  validFrom: "2026-12-30T00:00:00Z"
  recordedAt: "2026-12-30T00:00:00Z"
provenance:
  sourceType: "agent_inferred"
  agent: "Claude Code with Claude Opus 5.6: five separate readers, one model; differences settled with the source"
  sourceRef: "modeled-information-format/.github/blob/b05e28bc3015b7649f9f3108c6071a26638dc511/docs/runbooks/release-runbook.md"
---

# Release gated on every phase

A release shall not be published until every phase of the runbook is completed.

## Relationships

- governs-work [Create the GitHub Release](urn:mif:c30856ca-7d79-5f1c-86c1-411abae7e577)
- evidenced-by [release-runbook.md, lines 14-15](urn:mif:0c2f4157-2aa5-5026-8dc9-03674e4dd66d)
