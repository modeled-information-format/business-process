---
id: "4a395a76-10ec-55a7-9a1c-3fadd29b9d2b"
type: "semantic"
created: "2026-12-30T00:00:00Z"
modified: "2026-12-30T00:00:00Z"
title: "Release gated on the prerequisite epics"
summary: "The release shall be gated on the prerequisite epics, per the gating decision."
namespace: "_semantic/process-rules"
ontology:
  '@type': "OntologyReference"
  id: "business-process"
  version: "0.3.0"
entity:
  name: "Release gated on the prerequisite epics"
  entity_type: "process-rule"
  entity_id: "MIF-ORG-RELEASE-R20"
  statements:
  - "The release shall be gated on the prerequisite epics, per the gating decision."
  constraint_type: "organizational"
  hardness: "hard"
  check_method: "not-checked"
  status: "proposed"
  evidence_level: "quote-verified"
relationships:
- type: "governs-work"
  target: "urn:mif:c30856ca-7d79-5f1c-86c1-411abae7e577"
- type: "evidenced-by"
  target: "urn:mif:25ef63f1-7284-552a-8a83-80577ad8e505"
temporal:
  validFrom: "2026-12-30T00:00:00Z"
  recordedAt: "2026-12-30T00:00:00Z"
provenance:
  sourceType: "agent_inferred"
  agent: "Claude Code with Claude Opus 5.6: five separate readers, one model; differences settled with the source"
  sourceRef: "modeled-information-format/.github/blob/b05e28bc3015b7649f9f3108c6071a26638dc511/docs/runbooks/release-runbook.md"
---

# Release gated on the prerequisite epics

The release shall be gated on the prerequisite epics, per the gating decision.

## Relationships

- governs-work [Create the GitHub Release](urn:mif:c30856ca-7d79-5f1c-86c1-411abae7e577)
- evidenced-by [release-runbook.md, line 98](urn:mif:25ef63f1-7284-552a-8a83-80577ad8e505)
