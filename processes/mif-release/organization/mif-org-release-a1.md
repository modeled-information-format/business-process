---
id: "b6c2a207-10bc-50f2-afb0-97956724fd2b"
type: "procedural"
created: "2026-12-30T00:00:00Z"
modified: "2026-12-30T00:00:00Z"
title: "Inventory the surface"
summary: "Inventory the surface. A draft taken from the sources."
namespace: "_procedural/processes"
ontology:
  '@type': "OntologyReference"
  id: "business-process"
  version: "0.4.0"
entity:
  name: "Inventory the surface"
  entity_type: "process-activity"
  entity_id: "MIF-ORG-RELEASE-A1"
  activity_type: "manual"
  display_order: 2
  known_ambiguities:
  - "That the release driver does this step rests on one general sentence in the runbook (line 29). The step itself names nobody"
  - "The sources do not say whether a person or a system does this. The activity_type is assumed"
  status: "draft"
  evidence_level: "quote-verified"
relationships:
- type: "followed-by"
  target: "urn:mif:f269cd75-7fb5-5685-bc58-c7bb58ffc823"
- type: "activity-performed-by"
  target: "urn:mif:76e9a451-decb-5fd7-a132-ee1d4fed9305"
- type: "evidenced-by"
  target: "urn:mif:e4beb27a-9e0d-5152-9a5c-4b0acb66f71c"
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

# Inventory the surface

Inventory the surface. A draft taken from the sources.

## Relationships

- followed-by [Fan out parallel auditors over logical buckets](urn:mif:f269cd75-7fb5-5685-bc58-c7bb58ffc823)
- activity-performed-by [Release driver](urn:mif:76e9a451-decb-5fd7-a132-ee1d4fed9305)
- evidenced-by [release-runbook.md, line 56](urn:mif:e4beb27a-9e0d-5152-9a5c-4b0acb66f71c)
- evidenced-by [release-runbook.md, line 29](urn:mif:2715b44b-3cb5-53c9-9204-2ffb33d1b27b)
