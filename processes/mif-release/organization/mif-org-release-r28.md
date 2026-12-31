---
id: "60018b01-03e9-5710-8e90-247707e3f61e"
type: "semantic"
created: "2026-12-30T00:00:00Z"
modified: "2026-12-30T00:00:00Z"
title: "Workplan is the single source of truth"
summary: "The release tracking epic shall be the single source of truth for the cutover."
namespace: "_semantic/process-rules"
ontology:
  '@type': "OntologyReference"
  id: "business-process"
  version: "0.4.0"
entity:
  name: "Workplan is the single source of truth"
  entity_type: "process-rule"
  entity_id: "MIF-ORG-RELEASE-R28"
  statements:
  - "The release tracking epic shall be the single source of truth for the cutover."
  constraint_type: "data"
  hardness: "hard"
  check_method: "not-checked"
  status: "proposed"
  evidence_level: "quote-verified"
relationships:
- type: "governs-work"
  target: "urn:mif:854e04a7-b13e-56bc-b818-7a060e53fbce"
- type: "evidenced-by"
  target: "urn:mif:00851d4c-9f4b-5eee-aefb-36202a86f5d5"
temporal:
  validFrom: "2026-12-30T00:00:00Z"
  recordedAt: "2026-12-30T00:00:00Z"
provenance:
  sourceType: "agent_inferred"
  agent: "Claude Code with Claude Opus 5.6: five separate readers, one model; differences settled with the source"
  sourceRef: "modeled-information-format/.github/blob/b05e28bc3015b7649f9f3108c6071a26638dc511/docs/runbooks/release-runbook.md"
---

# Workplan is the single source of truth

The release tracking epic shall be the single source of truth for the cutover.

## Relationships

- governs-work [Create the release tracking epic](urn:mif:854e04a7-b13e-56bc-b818-7a060e53fbce)
- evidenced-by [release-runbook.md, line 96](urn:mif:00851d4c-9f4b-5eee-aefb-36202a86f5d5)
