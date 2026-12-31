---
id: "3ef4fb6c-b77b-5e7f-a3ec-fe638c60e60a"
type: "procedural"
created: "2026-12-30T00:00:00Z"
modified: "2026-12-30T00:00:00Z"
title: "Verify independently from a clean checkout"
summary: "Verify independently from a clean checkout. A draft taken from the sources."
namespace: "_procedural/processes"
ontology:
  '@type': "OntologyReference"
  id: "business-process"
  version: "0.4.0"
entity:
  name: "Verify independently from a clean checkout"
  entity_type: "process-activity"
  entity_id: "MIF-ORG-RELEASE-A39"
  activity_type: "manual"
  display_order: 48
  known_ambiguities:
  - "That the release driver does this step rests on one general sentence in the runbook (line 29). The step itself names nobody"
  - "The sources do not say whether a person or a system does this. The activity_type is assumed"
  status: "draft"
  evidence_level: "quote-verified"
relationships:
- type: "followed-by"
  target: "urn:mif:c69cf4fe-7351-5efb-aa5f-915564a25622"
- type: "activity-performed-by"
  target: "urn:mif:76e9a451-decb-5fd7-a132-ee1d4fed9305"
- type: "evidenced-by"
  target: "urn:mif:b5215bdd-d2d3-5e7f-96df-2da1e98c2d76"
- type: "evidenced-by"
  target: "urn:mif:6b5fc7bb-6bb0-5203-bc44-b80158170c41"
- type: "evidenced-by"
  target: "urn:mif:2715b44b-3cb5-53c9-9204-2ffb33d1b27b"
temporal:
  validFrom: "2026-12-30T00:00:00Z"
  recordedAt: "2026-12-30T00:00:00Z"
provenance:
  sourceType: "agent_inferred"
  agent: "Claude Code with Claude Opus 5.6: five separate readers, one model; differences settled with the source"
  sourceRef: "modeled-information-format/.github/blob/b05e28bc3015b7649f9f3108c6071a26638dc511/docs/runbooks/release-runbook.md"
---

# Verify independently from a clean checkout

Verify independently from a clean checkout. A draft taken from the sources.

## Relationships

- followed-by [Was an integration branch used?](urn:mif:c69cf4fe-7351-5efb-aa5f-915564a25622)
- activity-performed-by [Release driver](urn:mif:76e9a451-decb-5fd7-a132-ee1d4fed9305)
- evidenced-by [release-runbook.md, line 133](urn:mif:b5215bdd-d2d3-5e7f-96df-2da1e98c2d76)
- evidenced-by [release-runbook.md, line 137](urn:mif:6b5fc7bb-6bb0-5203-bc44-b80158170c41)
- evidenced-by [release-runbook.md, line 29](urn:mif:2715b44b-3cb5-53c9-9204-2ffb33d1b27b)
