---
id: "6a11761b-eb79-5f0e-92e6-aa8ddc94a027"
type: "procedural"
created: "2026-12-30T00:00:00Z"
modified: "2026-12-30T00:00:00Z"
title: "Record each answer on its decision sub-issue and in the release workplan issue"
summary: "Record each answer on its decision sub-issue and in the release workplan issue. A draft taken from the sources."
namespace: "_procedural/processes"
ontology:
  '@type': "OntologyReference"
  id: "business-process"
  version: "0.2.0"
entity:
  name: "Record each answer on its decision sub-issue and in the release workplan issue"
  entity_type: "process-activity"
  entity_id: "MIF-ORG-RELEASE-A16"
  activity_type: "manual"
  display_order: 20
  known_ambiguities:
  - "That the release driver does this step rests on one general sentence in the runbook (line 29). The step itself names nobody"
  - "The sources do not say whether a person or a system does this. The activity_type is assumed"
  status: "draft"
  evidence_level: "quote-verified"
relationships:
- type: "followed-by"
  target: "urn:mif:854e04a7-b13e-56bc-b818-7a060e53fbce"
- type: "activity-performed-by"
  target: "urn:mif:76e9a451-decb-5fd7-a132-ee1d4fed9305"
- type: "evidenced-by"
  target: "urn:mif:84e742e9-e797-570b-8bc7-48081b8c7105"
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

# Record each answer on its decision sub-issue and in the release workplan issue

Record each answer on its decision sub-issue and in the release workplan issue. A draft taken from the sources.

## Relationships

- followed-by [Create the release tracking epic](urn:mif:854e04a7-b13e-56bc-b818-7a060e53fbce)
- activity-performed-by [Release driver](urn:mif:76e9a451-decb-5fd7-a132-ee1d4fed9305)
- evidenced-by [release-runbook.md, lines 90-91](urn:mif:84e742e9-e797-570b-8bc7-48081b8c7105)
- evidenced-by [release-runbook.md, line 29](urn:mif:2715b44b-3cb5-53c9-9204-2ffb33d1b27b)
