---
id: "270d3925-64a8-50b9-8432-4dc5e66a3b1b"
type: "procedural"
created: "2026-12-30T00:00:00Z"
modified: "2026-12-30T00:00:00Z"
title: "Are the epic/subtask labels missing?"
summary: "Are the epic/subtask labels missing? A draft taken from the sources."
namespace: "_procedural/processes"
ontology:
  '@type': "OntologyReference"
  id: "business-process"
  version: "0.4.0"
entity:
  name: "Are the epic/subtask labels missing?"
  entity_type: "decision-point"
  entity_id: "MIF-ORG-RELEASE-D2"
  gateway_kind: "exclusive"
  direction: "split"
  question: "Are the epic/subtask labels missing?"
  judgment_needed: false
  outcomes:
  - label: "Missing"
    target_id: "MIF-ORG-RELEASE-A11"
    condition: "The `epic`/`subtask` labels are missing"
  - label: "Not missing"
    target_id: "MIF-ORG-RELEASE-A12"
    is_default: true
  status: "draft"
  evidence_level: "quote-verified"
relationships:
- type: "followed-by"
  target: "urn:mif:23a05ba0-a410-534b-8314-abffeb13d100"
- type: "followed-by"
  target: "urn:mif:0529a3f7-666a-535e-890f-8cf47e2920a3"
- type: "evidenced-by"
  target: "urn:mif:932f9ac2-abab-50e4-a695-245e552ef201"
temporal:
  validFrom: "2026-12-30T00:00:00Z"
  recordedAt: "2026-12-30T00:00:00Z"
provenance:
  sourceType: "agent_inferred"
  agent: "Claude Code with Claude Opus 5.6: five separate readers, one model; differences settled with the source"
  sourceRef: "modeled-information-format/.github/blob/b05e28bc3015b7649f9f3108c6071a26638dc511/docs/runbooks/release-runbook.md"
---

# Are the epic/subtask labels missing?

Are the epic/subtask labels missing? A draft taken from the sources.

## Relationships

- followed-by [Create the epic/subtask labels](urn:mif:23a05ba0-a410-534b-8314-abffeb13d100)
- followed-by [Make maintainer decisions their own sub-issues](urn:mif:0529a3f7-666a-535e-890f-8cf47e2920a3)
- evidenced-by [release-runbook.md, line 80](urn:mif:932f9ac2-abab-50e4-a695-245e552ef201)
