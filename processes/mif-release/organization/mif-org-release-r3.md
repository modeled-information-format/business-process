---
id: "f782dfda-81f2-5794-b704-9c0c5d415c9d"
type: "semantic"
created: "2026-12-30T00:00:00Z"
modified: "2026-12-30T00:00:00Z"
title: "GitHub Actions pinned by SHA"
summary: "Every GitHub Action shall be pinned by SHA."
namespace: "_semantic/process-rules"
ontology:
  '@type': "OntologyReference"
  id: "business-process"
  version: "0.2.0"
entity:
  name: "GitHub Actions pinned by SHA"
  entity_type: "process-rule"
  entity_id: "MIF-ORG-RELEASE-R3"
  statements:
  - "Every GitHub Action shall be pinned by SHA."
  constraint_type: "security"
  hardness: "hard"
  check_method: "not-checked"
  status: "proposed"
  evidence_level: "quote-verified"
relationships:
- type: "governs-work"
  target: "urn:mif:9cc3a5e8-cad6-5728-9d20-6493ec895ea6"
- type: "evidenced-by"
  target: "urn:mif:f0fbb51a-db5d-51dd-99a5-d50da86a47cb"
temporal:
  validFrom: "2026-12-30T00:00:00Z"
  recordedAt: "2026-12-30T00:00:00Z"
provenance:
  sourceType: "agent_inferred"
  agent: "Claude Code with Claude Opus 5.6: five separate readers, one model; differences settled with the source"
  sourceRef: "modeled-information-format/.github/blob/b05e28bc3015b7649f9f3108c6071a26638dc511/docs/runbooks/release-runbook.md"
---

# GitHub Actions pinned by SHA

Every GitHub Action shall be pinned by SHA.

## Relationships

- governs-work [Audit-gated attested release](urn:mif:9cc3a5e8-cad6-5728-9d20-6493ec895ea6)
- evidenced-by [release-runbook.md, line 34](urn:mif:f0fbb51a-db5d-51dd-99a5-d50da86a47cb)
