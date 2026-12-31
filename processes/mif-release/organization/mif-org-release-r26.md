---
id: "a2801133-ee2f-5e77-8162-1ee9f73a427b"
type: "semantic"
created: "2026-12-30T00:00:00Z"
modified: "2026-12-30T00:00:00Z"
title: "Epic sized as one reviewable PR"
summary: "Each epic shall be sized as one reviewable PR."
namespace: "_semantic/process-rules"
ontology:
  '@type': "OntologyReference"
  id: "business-process"
  version: "0.4.0"
entity:
  name: "Epic sized as one reviewable PR"
  entity_type: "process-rule"
  entity_id: "MIF-ORG-RELEASE-R26"
  statements:
  - "Each epic shall be sized as one reviewable PR."
  constraint_type: "organizational"
  hardness: "hard"
  check_method: "not-checked"
  status: "proposed"
  evidence_level: "quote-verified"
relationships:
- type: "governs-work"
  target: "urn:mif:cd639514-1a11-56bb-a757-754bab8a6176"
- type: "evidenced-by"
  target: "urn:mif:a0de5876-25d7-5c23-b2af-1b24c1a179f3"
temporal:
  validFrom: "2026-12-30T00:00:00Z"
  recordedAt: "2026-12-30T00:00:00Z"
provenance:
  sourceType: "agent_inferred"
  agent: "Claude Code with Claude Opus 5.6: five separate readers, one model; differences settled with the source"
  sourceRef: "modeled-information-format/.github/blob/b05e28bc3015b7649f9f3108c6071a26638dc511/docs/runbooks/release-runbook.md"
---

# Epic sized as one reviewable PR

Each epic shall be sized as one reviewable PR.

## Relationships

- governs-work [Group findings into epics](urn:mif:cd639514-1a11-56bb-a757-754bab8a6176)
- evidenced-by [release-runbook.md, line 73](urn:mif:a0de5876-25d7-5c23-b2af-1b24c1a179f3)
