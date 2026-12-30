---
id: "2e6f222d-cbc0-5829-9d31-91908233df3d"
type: "semantic"
created: "2026-12-30T00:00:00Z"
modified: "2026-12-30T00:00:00Z"
title: "By-design fixtures and clean files excluded"
summary: "By-design fixtures and clean files shall be excluded from the epics."
namespace: "_semantic/process-rules"
ontology:
  '@type': "OntologyReference"
  id: "business-process"
  version: "0.3.0"
entity:
  name: "By-design fixtures and clean files excluded"
  entity_type: "process-rule"
  entity_id: "MIF-ORG-RELEASE-R17"
  statements:
  - "By-design fixtures and clean files shall be excluded from the epics."
  constraint_type: "organizational"
  hardness: "hard"
  check_method: "not-checked"
  status: "proposed"
  evidence_level: "quote-verified"
relationships:
- type: "governs-work"
  target: "urn:mif:cd639514-1a11-56bb-a757-754bab8a6176"
- type: "evidenced-by"
  target: "urn:mif:dc61d097-2908-5d14-b75d-1f59f2cf4ead"
temporal:
  validFrom: "2026-12-30T00:00:00Z"
  recordedAt: "2026-12-30T00:00:00Z"
provenance:
  sourceType: "agent_inferred"
  agent: "Claude Code with Claude Opus 5.6: five separate readers, one model; differences settled with the source"
  sourceRef: "modeled-information-format/.github/blob/b05e28bc3015b7649f9f3108c6071a26638dc511/docs/runbooks/release-runbook.md"
---

# By-design fixtures and clean files excluded

By-design fixtures and clean files shall be excluded from the epics.

## Relationships

- governs-work [Group findings into epics](urn:mif:cd639514-1a11-56bb-a757-754bab8a6176)
- evidenced-by [release-runbook.md, line 74](urn:mif:dc61d097-2908-5d14-b75d-1f59f2cf4ead)
