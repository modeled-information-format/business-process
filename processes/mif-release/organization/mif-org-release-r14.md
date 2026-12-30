---
id: "fc3009dc-32ee-5339-afb4-4607b8527f55"
type: "semantic"
created: "2026-12-30T00:00:00Z"
modified: "2026-12-30T00:00:00Z"
title: "No long-lived branches and no back-merge"
summary: "There shall be no long-lived branches and no back-merge."
namespace: "_semantic/process-rules"
ontology:
  '@type': "OntologyReference"
  id: "business-process"
  version: "0.3.0"
entity:
  name: "No long-lived branches and no back-merge"
  entity_type: "process-rule"
  entity_id: "MIF-ORG-RELEASE-R14"
  statements:
  - "There shall be no long-lived branches and no back-merge."
  constraint_type: "organizational"
  hardness: "hard"
  check_method: "not-checked"
  status: "proposed"
  evidence_level: "quote-verified"
relationships:
- type: "governs-work"
  target: "urn:mif:9cc3a5e8-cad6-5728-9d20-6493ec895ea6"
- type: "evidenced-by"
  target: "urn:mif:0579303d-0530-5ae0-9c99-b20cb3821c98"
- type: "evidenced-by"
  target: "urn:mif:7adf03e0-5fd8-513e-b4c0-b51e34c1f644"
temporal:
  validFrom: "2026-12-30T00:00:00Z"
  recordedAt: "2026-12-30T00:00:00Z"
provenance:
  sourceType: "agent_inferred"
  agent: "Claude Code with Claude Opus 5.6: five separate readers, one model; differences settled with the source"
  sourceRef: "modeled-information-format/.github/blob/b05e28bc3015b7649f9f3108c6071a26638dc511/docs/runbooks/release-runbook.md"
---

# No long-lived branches and no back-merge

There shall be no long-lived branches and no back-merge.

## Relationships

- governs-work [Audit-gated attested release](urn:mif:9cc3a5e8-cad6-5728-9d20-6493ec895ea6)
- evidenced-by [release-runbook.md, line 47](urn:mif:0579303d-0530-5ae0-9c99-b20cb3821c98)
- evidenced-by [release-runbook.md, line 141](urn:mif:7adf03e0-5fd8-513e-b4c0-b51e34c1f644)
