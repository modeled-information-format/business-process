---
id: "609f703f-d21d-5974-9b18-7fccef167c81"
type: "procedural"
created: "2026-12-30T00:00:00Z"
modified: "2026-12-30T00:00:00Z"
title: "Confirm VERSION.json"
summary: "Confirm VERSION.json. A draft taken from the sources."
namespace: "_procedural/processes"
ontology:
  '@type': "OntologyReference"
  id: "business-process"
  version: "0.4.0"
entity:
  name: "Confirm VERSION.json"
  entity_type: "process-activity"
  entity_id: "MIF-ORG-RELEASE-A29"
  activity_type: "manual"
  display_order: 36
  known_ambiguities:
  - "That the release driver does this step rests on one general sentence in the runbook (line 29). The step itself names nobody"
  - "The sources do not say whether a person or a system does this. The activity_type is assumed"
  status: "draft"
  evidence_level: "quote-verified"
relationships:
- type: "followed-by"
  target: "urn:mif:ff140180-c4b6-5434-b9c3-867a84a0b1b6"
- type: "activity-performed-by"
  target: "urn:mif:76e9a451-decb-5fd7-a132-ee1d4fed9305"
- type: "evidenced-by"
  target: "urn:mif:c62fac43-d325-5ad8-8f69-d5cf7e83870c"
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

# Confirm VERSION.json

Confirm VERSION.json. A draft taken from the sources.

## Relationships

- followed-by [Confirm the build emits the schema mirror and a clean llms.txt](urn:mif:ff140180-c4b6-5434-b9c3-867a84a0b1b6)
- activity-performed-by [Release driver](urn:mif:76e9a451-decb-5fd7-a132-ee1d4fed9305)
- evidenced-by [release-runbook.md, line 118](urn:mif:c62fac43-d325-5ad8-8f69-d5cf7e83870c)
- evidenced-by [release-runbook.md, line 29](urn:mif:2715b44b-3cb5-53c9-9204-2ffb33d1b27b)
