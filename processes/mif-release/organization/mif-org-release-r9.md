---
id: "1012f33c-8255-53e3-9503-e5a61102dbae"
type: "semantic"
created: "2026-12-30T00:00:00Z"
modified: "2026-12-30T00:00:00Z"
title: "Every review thread resolved"
summary: "Every review thread shall be resolved, and a rejected known false positive shall not be left open."
namespace: "_semantic/process-rules"
ontology:
  '@type': "OntologyReference"
  id: "business-process"
  version: "0.2.0"
entity:
  name: "Every review thread resolved"
  entity_type: "process-rule"
  entity_id: "MIF-ORG-RELEASE-R9"
  statements:
  - "Every review thread shall be resolved, and a rejected known false positive shall not be left open."
  constraint_type: "organizational"
  hardness: "hard"
  check_method: "not-checked"
  status: "proposed"
  evidence_level: "quote-verified"
relationships:
- type: "governs-work"
  target: "urn:mif:e566903c-78d3-51f9-936c-0f152df7f006"
- type: "evidenced-by"
  target: "urn:mif:c9b7b330-89d8-506d-9f8d-df83cd2dd56c"
- type: "evidenced-by"
  target: "urn:mif:f8d4ef84-ca79-5fa2-8250-787cedbc3b9d"
temporal:
  validFrom: "2026-12-30T00:00:00Z"
  recordedAt: "2026-12-30T00:00:00Z"
provenance:
  sourceType: "agent_inferred"
  agent: "Claude Code with Claude Opus 5.6: five separate readers, one model; differences settled with the source"
  sourceRef: "modeled-information-format/.github/blob/b05e28bc3015b7649f9f3108c6071a26638dc511/docs/runbooks/release-runbook.md"
---

# Every review thread resolved

Every review thread shall be resolved, and a rejected known false positive shall not be left open.

## Relationships

- governs-work [Resolve the review thread](urn:mif:e566903c-78d3-51f9-936c-0f152df7f006)
- evidenced-by [release-runbook.md, line 40](urn:mif:c9b7b330-89d8-506d-9f8d-df83cd2dd56c)
- evidenced-by [release-runbook.md, line 41](urn:mif:f8d4ef84-ca79-5fa2-8250-787cedbc3b9d)
