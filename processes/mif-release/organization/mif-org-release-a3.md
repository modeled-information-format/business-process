---
id: "a133ba60-9de2-5dc1-9ca8-0ba8a800f4a8"
type: "procedural"
created: "2026-12-30T00:00:00Z"
modified: "2026-12-30T00:00:00Z"
title: "Return structured findings"
summary: "Return structured findings. A draft taken from the sources."
namespace: "_procedural/processes"
ontology:
  '@type': "OntologyReference"
  id: "business-process"
  version: "0.2.0"
entity:
  name: "Return structured findings"
  entity_type: "process-activity"
  entity_id: "MIF-ORG-RELEASE-A3"
  activity_type: "manual"
  display_order: 4
  known_ambiguities:
  - "The sources do not say whether a person or a system does this. The activity_type is assumed"
  status: "draft"
  evidence_level: "quote-verified"
relationships:
- type: "followed-by"
  target: "urn:mif:d2633793-c443-5cec-9e70-533bef840ed4"
- type: "activity-performed-by"
  target: "urn:mif:508a5bc4-e369-512e-a7df-4c8dceb6a72f"
- type: "evidenced-by"
  target: "urn:mif:9dfff333-ab7e-5666-910f-954104f80316"
temporal:
  validFrom: "2026-12-30T00:00:00Z"
  recordedAt: "2026-12-30T00:00:00Z"
provenance:
  sourceType: "agent_inferred"
  agent: "Claude Code with Claude Opus 5.6: five separate readers, one model; differences settled with the source"
  sourceRef: "modeled-information-format/.github/blob/b05e28bc3015b7649f9f3108c6071a26638dc511/docs/runbooks/release-runbook.md"
---

# Return structured findings

Return structured findings. A draft taken from the sources.

## Relationships

- followed-by [Verify findings against ground truth](urn:mif:d2633793-c443-5cec-9e70-533bef840ed4)
- activity-performed-by [Auditor](urn:mif:508a5bc4-e369-512e-a7df-4c8dceb6a72f)
- evidenced-by [release-runbook.md, lines 57-58](urn:mif:9dfff333-ab7e-5666-910f-954104f80316)
