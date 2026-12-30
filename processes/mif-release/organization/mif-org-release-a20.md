---
id: "27428232-743c-5418-8c9a-b00baf514f1d"
type: "procedural"
created: "2026-12-30T00:00:00Z"
modified: "2026-12-30T00:00:00Z"
title: "Drive the reviews"
summary: "Drive the reviews. A draft taken from the sources."
namespace: "_procedural/processes"
ontology:
  '@type': "OntologyReference"
  id: "business-process"
  version: "0.3.0"
entity:
  name: "Drive the reviews"
  entity_type: "process-activity"
  entity_id: "MIF-ORG-RELEASE-A20"
  activity_type: "manual"
  display_order: 25
  known_ambiguities:
  - "The sources do not say whether a person or a system does this. The activity_type is assumed"
  status: "draft"
  evidence_level: "quote-verified"
relationships:
- type: "followed-by"
  target: "urn:mif:b32535ee-dedc-5204-9a70-11ad3bab4b8c"
- type: "activity-performed-by"
  target: "urn:mif:76e9a451-decb-5fd7-a132-ee1d4fed9305"
- type: "evidenced-by"
  target: "urn:mif:e0bd648a-5fa0-5a65-ab5e-b7d0e9646b94"
- type: "evidenced-by"
  target: "urn:mif:e0aac3eb-82d8-556e-b0d1-f0fdc1051038"
temporal:
  validFrom: "2026-12-30T00:00:00Z"
  recordedAt: "2026-12-30T00:00:00Z"
provenance:
  sourceType: "agent_inferred"
  agent: "Claude Code with Claude Opus 5.6: five separate readers, one model; differences settled with the source"
  sourceRef: "modeled-information-format/.github/blob/b05e28bc3015b7649f9f3108c6071a26638dc511/docs/runbooks/release-runbook.md"
---

# Drive the reviews

Drive the reviews. A draft taken from the sources.

## Relationships

- followed-by [Is the finding a known false positive?](urn:mif:b32535ee-dedc-5204-9a70-11ad3bab4b8c)
- activity-performed-by [Release driver](urn:mif:76e9a451-decb-5fd7-a132-ee1d4fed9305)
- evidenced-by [release-runbook.md, line 29](urn:mif:e0bd648a-5fa0-5a65-ab5e-b7d0e9646b94)
- evidenced-by [release-runbook.md, line 110](urn:mif:e0aac3eb-82d8-556e-b0d1-f0fdc1051038)
