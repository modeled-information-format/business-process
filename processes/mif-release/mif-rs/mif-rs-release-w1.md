---
id: "4b3112b9-b2ff-54e0-a5a7-d49c12965641"
type: "procedural"
created: "2026-12-30T00:00:00Z"
modified: "2026-12-30T00:00:00Z"
title: "Wait until the aggregate gate has reported and nothing is pending"
summary: "Wait until the aggregate gate has reported and nothing is pending. A draft taken from the sources."
namespace: "_procedural/processes"
ontology:
  '@type': "OntologyReference"
  id: "business-process"
  version: "0.2.0"
entity:
  name: "Wait until the aggregate gate has reported and nothing is pending"
  entity_type: "process-event"
  entity_id: "MIF-RS-RELEASE-W1"
  event_position: "intermediate"
  status: "draft"
  evidence_level: "quote-verified"
relationships:
- type: "followed-by"
  target: "urn:mif:b486369a-2bc9-5d24-8368-c774f1aeda8e"
- type: "evidenced-by"
  target: "urn:mif:f4092c2f-4fdf-5639-86da-718b73c9f76a"
temporal:
  validFrom: "2026-12-30T00:00:00Z"
  recordedAt: "2026-12-30T00:00:00Z"
provenance:
  sourceType: "agent_inferred"
  agent: "Claude Code with Claude Opus 5.6: five separate readers, one model; differences settled with the source"
  sourceRef: "modeled-information-format/mif-rs/blob/5fa392c29bdf4dde348ab3aab84fef58629d885c/docs/runbooks/RELEASING.md, modeled-information-format/mif-rs/blob/3c7a94a2394b04f173f407b76fc4161e009f582e/.github/skills/release/SKILL.md"
---

# Wait until the aggregate gate has reported and nothing is pending

Wait until the aggregate gate has reported and nothing is pending. A draft taken from the sources.

## Relationships

- followed-by [Are the required checks green?](urn:mif:b486369a-2bc9-5d24-8368-c774f1aeda8e)
- evidenced-by [SKILL.md, lines 164-165](urn:mif:f4092c2f-4fdf-5639-86da-718b73c9f76a)
