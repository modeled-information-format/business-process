---
id: "ed0afc2a-4989-5ced-84fa-5177b29ec783"
type: "procedural"
created: "2026-12-30T00:00:00Z"
modified: "2026-12-30T00:00:00Z"
title: "Merge the epic's PR"
summary: "Merge the epic's PR. A draft taken from the sources."
namespace: "_procedural/processes"
ontology:
  '@type': "OntologyReference"
  id: "business-process"
  version: "0.2.0"
entity:
  name: "Merge the epic's PR"
  entity_type: "process-activity"
  entity_id: "MIF-ORG-RELEASE-A23"
  activity_type: "manual"
  display_order: 29
  known_ambiguities:
  - "The sources do not say whether a person or a system does this. The activity_type is assumed"
  status: "draft"
  evidence_level: "quote-verified"
relationships:
- type: "followed-by"
  target: "urn:mif:73c6e05e-b2c8-5024-9859-a18ad88561f6"
- type: "activity-performed-by"
  target: "urn:mif:bb86b658-b8db-5908-9ae1-1228254ac460"
- type: "evidenced-by"
  target: "urn:mif:423e65c1-6e39-5ae7-95f8-091e50df20f9"
- type: "evidenced-by"
  target: "urn:mif:bd43e8f6-ac25-5f87-88ec-357927d48d8a"
temporal:
  validFrom: "2026-12-30T00:00:00Z"
  recordedAt: "2026-12-30T00:00:00Z"
provenance:
  sourceType: "agent_inferred"
  agent: "Claude Code with Claude Opus 5.6: five separate readers, one model; differences settled with the source"
  sourceRef: "modeled-information-format/.github/blob/b05e28bc3015b7649f9f3108c6071a26638dc511/docs/runbooks/release-runbook.md"
---

# Merge the epic's PR

Merge the epic's PR. A draft taken from the sources.

## Relationships

- followed-by [Close the epic's sub-issues](urn:mif:73c6e05e-b2c8-5024-9859-a18ad88561f6)
- activity-performed-by [Not stated in the sources](urn:mif:bb86b658-b8db-5908-9ae1-1228254ac460)
- evidenced-by [release-runbook.md, line 46](urn:mif:423e65c1-6e39-5ae7-95f8-091e50df20f9)
- evidenced-by [release-runbook.md, line 113](urn:mif:bd43e8f6-ac25-5f87-88ec-357927d48d8a)
