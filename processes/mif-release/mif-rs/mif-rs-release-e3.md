---
id: "6d54f6db-0709-538d-9d61-ee1143672692"
type: "procedural"
created: "2026-12-30T00:00:00Z"
modified: "2026-12-30T00:00:00Z"
title: "A critical bug or security issue is found"
summary: "A critical bug or security issue is found. A draft taken from the sources."
namespace: "_procedural/processes"
ontology:
  '@type': "OntologyReference"
  id: "business-process"
  version: "0.2.0"
entity:
  name: "A critical bug or security issue is found"
  entity_type: "process-event"
  entity_id: "MIF-RS-RELEASE-E3"
  event_position: "start"
  status: "draft"
  evidence_level: "quote-verified"
relationships:
- type: "followed-by"
  target: "urn:mif:88b25ac9-43f3-565d-9800-1115b415a6b2"
- type: "evidenced-by"
  target: "urn:mif:de73480c-6e41-5454-b53a-dbdf557bde93"
temporal:
  validFrom: "2026-12-30T00:00:00Z"
  recordedAt: "2026-12-30T00:00:00Z"
provenance:
  sourceType: "agent_inferred"
  agent: "Claude Code with Claude Opus 5.6: five separate readers, one model; differences settled with the source"
  sourceRef: "modeled-information-format/mif-rs/blob/5fa392c29bdf4dde348ab3aab84fef58629d885c/docs/runbooks/RELEASING.md, modeled-information-format/mif-rs/blob/3c7a94a2394b04f173f407b76fc4161e009f582e/.github/skills/release/SKILL.md"
---

# A critical bug or security issue is found

A critical bug or security issue is found. A draft taken from the sources.

## Relationships

- followed-by [Create a hotfix branch](urn:mif:88b25ac9-43f3-565d-9800-1115b415a6b2)
- evidenced-by [RELEASING.md, line 360](urn:mif:de73480c-6e41-5454-b53a-dbdf557bde93)
