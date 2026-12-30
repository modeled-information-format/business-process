---
id: "f05db885-04f5-505c-88d7-a7d44a63e02f"
type: "procedural"
created: "2026-12-30T00:00:00Z"
modified: "2026-12-30T00:00:00Z"
title: "Run the final un-ticketed sweep"
summary: "Run the final un-ticketed sweep. A draft taken from the sources."
namespace: "_procedural/processes"
ontology:
  '@type': "OntologyReference"
  id: "business-process"
  version: "0.3.0"
entity:
  name: "Run the final un-ticketed sweep"
  entity_type: "process-activity"
  entity_id: "MIF-ORG-RELEASE-A26"
  activity_type: "manual"
  display_order: 33
  known_ambiguities:
  - "That the release driver does this step rests on one general sentence in the runbook (line 29). The step itself names nobody"
  - "The sources do not say whether a person or a system does this. The activity_type is assumed"
  status: "draft"
  evidence_level: "quote-verified"
relationships:
- type: "followed-by"
  target: "urn:mif:963393ea-f656-58a6-82d3-14a13b92e6fa"
- type: "activity-performed-by"
  target: "urn:mif:76e9a451-decb-5fd7-a132-ee1d4fed9305"
- type: "evidenced-by"
  target: "urn:mif:b2335fe8-bd7c-54f9-8e63-8f08518576fb"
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

# Run the final un-ticketed sweep

Run the final un-ticketed sweep. A draft taken from the sources.

## Relationships

- followed-by [Give the go for the cutover](urn:mif:963393ea-f656-58a6-82d3-14a13b92e6fa)
- activity-performed-by [Release driver](urn:mif:76e9a451-decb-5fd7-a132-ee1d4fed9305)
- evidenced-by [release-runbook.md, line 113](urn:mif:b2335fe8-bd7c-54f9-8e63-8f08518576fb)
- evidenced-by [release-runbook.md, line 29](urn:mif:2715b44b-3cb5-53c9-9204-2ffb33d1b27b)
