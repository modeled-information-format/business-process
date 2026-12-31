---
id: "bc6587f9-db2b-58b6-87c3-d674a4d9f047"
type: "semantic"
created: "2026-12-30T00:00:00Z"
modified: "2026-12-30T00:00:00Z"
title: "No checkbox list as a subtask"
summary: "A markdown checkbox list shall not be substituted for a subtask."
namespace: "_semantic/process-rules"
ontology:
  '@type': "OntologyReference"
  id: "business-process"
  version: "0.4.0"
entity:
  name: "No checkbox list as a subtask"
  entity_type: "process-rule"
  entity_id: "MIF-ORG-RELEASE-R18"
  statements:
  - "A markdown checkbox list shall not be substituted for a subtask."
  constraint_type: "organizational"
  hardness: "hard"
  check_method: "not-checked"
  status: "proposed"
  evidence_level: "quote-verified"
relationships:
- type: "governs-work"
  target: "urn:mif:5f4da9a0-75b2-589f-8465-ea0424296f53"
- type: "evidenced-by"
  target: "urn:mif:ac51e618-87ad-5cbb-a179-74c87cec17c5"
temporal:
  validFrom: "2026-12-30T00:00:00Z"
  recordedAt: "2026-12-30T00:00:00Z"
provenance:
  sourceType: "agent_inferred"
  agent: "Claude Code with Claude Opus 5.6: five separate readers, one model; differences settled with the source"
  sourceRef: "modeled-information-format/.github/blob/b05e28bc3015b7649f9f3108c6071a26638dc511/docs/runbooks/release-runbook.md"
---

# No checkbox list as a subtask

A markdown checkbox list shall not be substituted for a subtask.

## Relationships

- governs-work [Create each subtask as a real GitHub sub-issue linked to its epic](urn:mif:5f4da9a0-75b2-589f-8465-ea0424296f53)
- evidenced-by [release-runbook.md, lines 79-80](urn:mif:ac51e618-87ad-5cbb-a179-74c87cec17c5)
