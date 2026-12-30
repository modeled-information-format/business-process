---
id: "ff140180-c4b6-5434-b9c3-867a84a0b1b6"
type: "procedural"
created: "2026-12-30T00:00:00Z"
modified: "2026-12-30T00:00:00Z"
title: "Confirm the build emits the schema mirror and a clean llms.txt"
summary: "Confirm the build emits the schema mirror and a clean llms.txt. A draft taken from the sources."
namespace: "_procedural/processes"
ontology:
  '@type': "OntologyReference"
  id: "business-process"
  version: "0.3.0"
entity:
  name: "Confirm the build emits the schema mirror and a clean llms.txt"
  entity_type: "process-activity"
  entity_id: "MIF-ORG-RELEASE-A30"
  activity_type: "manual"
  display_order: 37
  known_ambiguities:
  - "That the release driver does this step rests on one general sentence in the runbook (line 29). The step itself names nobody"
  - "The sources do not say whether a person or a system does this. The activity_type is assumed"
  status: "draft"
  evidence_level: "quote-verified"
relationships:
- type: "followed-by"
  target: "urn:mif:c28abbff-49d6-5d8e-851c-75bbc8660f37"
- type: "activity-performed-by"
  target: "urn:mif:76e9a451-decb-5fd7-a132-ee1d4fed9305"
- type: "evidenced-by"
  target: "urn:mif:f3bfb1e2-8974-5642-957e-05c983b44952"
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

# Confirm the build emits the schema mirror and a clean llms.txt

Confirm the build emits the schema mirror and a clean llms.txt. A draft taken from the sources.

## Relationships

- followed-by [Is the release state already on main?](urn:mif:c28abbff-49d6-5d8e-851c-75bbc8660f37)
- activity-performed-by [Release driver](urn:mif:76e9a451-decb-5fd7-a132-ee1d4fed9305)
- evidenced-by [release-runbook.md, line 119](urn:mif:f3bfb1e2-8974-5642-957e-05c983b44952)
- evidenced-by [release-runbook.md, line 29](urn:mif:2715b44b-3cb5-53c9-9204-2ffb33d1b27b)
