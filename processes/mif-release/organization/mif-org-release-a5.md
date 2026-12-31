---
id: "001ecd1b-329c-5a95-b261-f71538292125"
type: "procedural"
created: "2026-12-30T00:00:00Z"
modified: "2026-12-30T00:00:00Z"
title: "Downgrade or drop unconfirmed findings"
summary: "Downgrade or drop unconfirmed findings. A draft taken from the sources."
namespace: "_procedural/processes"
ontology:
  '@type': "OntologyReference"
  id: "business-process"
  version: "0.4.0"
entity:
  name: "Downgrade or drop unconfirmed findings"
  entity_type: "process-activity"
  entity_id: "MIF-ORG-RELEASE-A5"
  activity_type: "manual"
  display_order: 7
  known_ambiguities:
  - "That the release driver does this step rests on one general sentence in the runbook (line 29). The step itself names nobody"
  - "The sources do not say whether a person or a system does this. The activity_type is assumed"
  status: "draft"
  evidence_level: "quote-verified"
relationships:
- type: "followed-by"
  target: "urn:mif:5e6726fe-314f-5461-a705-7b2230278425"
- type: "activity-performed-by"
  target: "urn:mif:76e9a451-decb-5fd7-a132-ee1d4fed9305"
- type: "evidenced-by"
  target: "urn:mif:1b5edc51-d042-52ce-ae4a-a01619ecd28e"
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

# Downgrade or drop unconfirmed findings

Downgrade or drop unconfirmed findings. A draft taken from the sources.

## Relationships

- followed-by [Say which findings were corrected and why](urn:mif:5e6726fe-314f-5461-a705-7b2230278425)
- activity-performed-by [Release driver](urn:mif:76e9a451-decb-5fd7-a132-ee1d4fed9305)
- evidenced-by [release-runbook.md, line 64](urn:mif:1b5edc51-d042-52ce-ae4a-a01619ecd28e)
- evidenced-by [release-runbook.md, line 29](urn:mif:2715b44b-3cb5-53c9-9204-2ffb33d1b27b)
