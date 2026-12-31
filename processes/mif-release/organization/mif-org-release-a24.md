---
id: "73c6e05e-b2c8-5024-9859-a18ad88561f6"
type: "procedural"
created: "2026-12-30T00:00:00Z"
modified: "2026-12-30T00:00:00Z"
title: "Close the epic's sub-issues"
summary: "Close the epic's sub-issues. A draft taken from the sources."
namespace: "_procedural/processes"
ontology:
  '@type': "OntologyReference"
  id: "business-process"
  version: "0.4.0"
entity:
  name: "Close the epic's sub-issues"
  entity_type: "process-activity"
  entity_id: "MIF-ORG-RELEASE-A24"
  activity_type: "manual"
  display_order: 30
  known_ambiguities:
  - "The sources do not say whether a person or a system does this. The activity_type is assumed"
  status: "draft"
  evidence_level: "quote-verified"
relationships:
- type: "followed-by"
  target: "urn:mif:6a2c1547-21ba-5085-87cc-62d6791dab15"
- type: "activity-performed-by"
  target: "urn:mif:bb86b658-b8db-5908-9ae1-1228254ac460"
- type: "evidenced-by"
  target: "urn:mif:47727bdf-4c4a-591f-883b-21b0677aef76"
temporal:
  validFrom: "2026-12-30T00:00:00Z"
  recordedAt: "2026-12-30T00:00:00Z"
provenance:
  sourceType: "agent_inferred"
  agent: "Claude Code with Claude Opus 5.6: five separate readers, one model; differences settled with the source"
  sourceRef: "modeled-information-format/.github/blob/b05e28bc3015b7649f9f3108c6071a26638dc511/docs/runbooks/release-runbook.md"
---

# Close the epic's sub-issues

Close the epic's sub-issues. A draft taken from the sources.

## Relationships

- followed-by [Delete the branch on merge](urn:mif:6a2c1547-21ba-5085-87cc-62d6791dab15)
- activity-performed-by [Not stated in the sources](urn:mif:bb86b658-b8db-5908-9ae1-1228254ac460)
- evidenced-by [release-runbook.md, lines 106-107](urn:mif:47727bdf-4c4a-591f-883b-21b0677aef76)
