---
id: "0529a3f7-666a-535e-890f-8cf47e2920a3"
type: "procedural"
created: "2026-12-30T00:00:00Z"
modified: "2026-12-30T00:00:00Z"
title: "Make maintainer decisions their own sub-issues"
summary: "Make maintainer decisions their own sub-issues. A draft taken from the sources."
namespace: "_procedural/processes"
ontology:
  '@type': "OntologyReference"
  id: "business-process"
  version: "0.3.0"
entity:
  name: "Make maintainer decisions their own sub-issues"
  entity_type: "process-activity"
  entity_id: "MIF-ORG-RELEASE-A12"
  activity_type: "manual"
  display_order: 15
  known_ambiguities:
  - "That the release driver does this step rests on one general sentence in the runbook (line 29). The step itself names nobody"
  - "The sources do not say whether a person or a system does this. The activity_type is assumed"
  status: "draft"
  evidence_level: "quote-verified"
relationships:
- type: "followed-by"
  target: "urn:mif:e2de6702-b17e-5af8-a7e8-459152cf9365"
- type: "activity-performed-by"
  target: "urn:mif:76e9a451-decb-5fd7-a132-ee1d4fed9305"
- type: "evidenced-by"
  target: "urn:mif:ee358aec-22eb-5b6e-8aee-83fec1e8e864"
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

# Make maintainer decisions their own sub-issues

Make maintainer decisions their own sub-issues. A draft taken from the sources.

## Relationships

- followed-by [Does a mechanical, cross-cutting cleanup run un-ticketed?](urn:mif:e2de6702-b17e-5af8-a7e8-459152cf9365)
- activity-performed-by [Release driver](urn:mif:76e9a451-decb-5fd7-a132-ee1d4fed9305)
- evidenced-by [release-runbook.md, line 81](urn:mif:ee358aec-22eb-5b6e-8aee-83fec1e8e864)
- evidenced-by [release-runbook.md, line 29](urn:mif:2715b44b-3cb5-53c9-9204-2ffb33d1b27b)
