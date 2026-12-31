---
id: "e7887925-7985-52c0-9385-19cee5643a23"
type: "semantic"
created: "2026-12-30T00:00:00Z"
modified: "2026-12-30T00:00:00Z"
title: "pin-check stays required"
summary: "The `pin-check` check shall stay required."
namespace: "_semantic/process-rules"
ontology:
  '@type': "OntologyReference"
  id: "business-process"
  version: "0.4.0"
entity:
  name: "pin-check stays required"
  entity_type: "process-rule"
  entity_id: "MIF-ORG-RELEASE-R4"
  statements:
  - "The `pin-check` check shall stay required."
  constraint_type: "security"
  hardness: "hard"
  check_method: "not-checked"
  status: "proposed"
  evidence_level: "quote-verified"
relationships:
- type: "governs-work"
  target: "urn:mif:9cc3a5e8-cad6-5728-9d20-6493ec895ea6"
- type: "evidenced-by"
  target: "urn:mif:be5babc1-0ecc-5439-a48a-04f9c2b72466"
temporal:
  validFrom: "2026-12-30T00:00:00Z"
  recordedAt: "2026-12-30T00:00:00Z"
provenance:
  sourceType: "agent_inferred"
  agent: "Claude Code with Claude Opus 5.6: five separate readers, one model; differences settled with the source"
  sourceRef: "modeled-information-format/.github/blob/b05e28bc3015b7649f9f3108c6071a26638dc511/docs/runbooks/release-runbook.md"
---

# pin-check stays required

The `pin-check` check shall stay required.

## Relationships

- governs-work [Audit-gated attested release](urn:mif:9cc3a5e8-cad6-5728-9d20-6493ec895ea6)
- evidenced-by [release-runbook.md, line 34](urn:mif:be5babc1-0ecc-5439-a48a-04f9c2b72466)
