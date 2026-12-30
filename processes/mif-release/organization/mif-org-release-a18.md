---
id: "cadf317e-c3f9-5b48-ab00-68967b523d03"
type: "procedural"
created: "2026-12-30T00:00:00Z"
modified: "2026-12-30T00:00:00Z"
title: "Open one short-lived branch and one PR per epic"
summary: "Open one short-lived branch and one PR per epic. A draft taken from the sources."
namespace: "_procedural/processes"
ontology:
  '@type': "OntologyReference"
  id: "business-process"
  version: "0.3.0"
entity:
  name: "Open one short-lived branch and one PR per epic"
  entity_type: "process-activity"
  entity_id: "MIF-ORG-RELEASE-A18"
  activity_type: "manual"
  display_order: 22
  known_ambiguities:
  - "That the release driver does this step rests on one general sentence in the runbook (line 29). The step itself names nobody"
  - "The sources do not say whether a person or a system does this. The activity_type is assumed"
  status: "draft"
  evidence_level: "quote-verified"
relationships:
- type: "followed-by"
  target: "urn:mif:e5d49107-bf89-5c6a-a48d-2818f315cbbb"
- type: "activity-performed-by"
  target: "urn:mif:76e9a451-decb-5fd7-a132-ee1d4fed9305"
- type: "evidenced-by"
  target: "urn:mif:d6dbb444-d0cf-5908-9551-6c69edfe1919"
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

# Open one short-lived branch and one PR per epic

Open one short-lived branch and one PR per epic. A draft taken from the sources.

## Relationships

- followed-by [Is the release staged on a dedicated integration branch?](urn:mif:e5d49107-bf89-5c6a-a48d-2818f315cbbb)
- activity-performed-by [Release driver](urn:mif:76e9a451-decb-5fd7-a132-ee1d4fed9305)
- evidenced-by [release-runbook.md, line 106](urn:mif:d6dbb444-d0cf-5908-9551-6c69edfe1919)
- evidenced-by [release-runbook.md, line 29](urn:mif:2715b44b-3cb5-53c9-9204-2ffb33d1b27b)
