---
id: "6e6163fb-5aee-5473-9a90-854f6c23c7a8"
type: "procedural"
created: "2026-12-30T00:00:00Z"
modified: "2026-12-30T00:00:00Z"
title: "Apply the release-status decision"
summary: "Apply the release-status decision. A draft taken from the sources."
namespace: "_procedural/processes"
ontology:
  '@type': "OntologyReference"
  id: "business-process"
  version: "0.3.0"
entity:
  name: "Apply the release-status decision"
  entity_type: "process-activity"
  entity_id: "MIF-ORG-RELEASE-A28"
  activity_type: "manual"
  display_order: 35
  known_ambiguities:
  - "That the release driver does this step rests on one general sentence in the runbook (line 29). The step itself names nobody"
  - "The sources do not say whether a person or a system does this. The activity_type is assumed"
  status: "draft"
  evidence_level: "quote-verified"
relationships:
- type: "followed-by"
  target: "urn:mif:609f703f-d21d-5974-9b18-7fccef167c81"
- type: "activity-performed-by"
  target: "urn:mif:76e9a451-decb-5fd7-a132-ee1d4fed9305"
- type: "evidenced-by"
  target: "urn:mif:fe6e3d7e-51cc-5aa9-a127-16cb1c002d81"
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

# Apply the release-status decision

Apply the release-status decision. A draft taken from the sources.

## Relationships

- followed-by [Confirm VERSION.json](urn:mif:609f703f-d21d-5974-9b18-7fccef167c81)
- activity-performed-by [Release driver](urn:mif:76e9a451-decb-5fd7-a132-ee1d4fed9305)
- evidenced-by [release-runbook.md, lines 117-118](urn:mif:fe6e3d7e-51cc-5aa9-a127-16cb1c002d81)
- evidenced-by [release-runbook.md, line 29](urn:mif:2715b44b-3cb5-53c9-9204-2ffb33d1b27b)
