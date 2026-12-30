---
id: "215e497b-fae8-5874-a106-6fde85c83483"
type: "procedural"
created: "2026-12-30T00:00:00Z"
modified: "2026-12-30T00:00:00Z"
title: "The user asks for a release"
summary: "The user asks for a release. A draft taken from the sources."
namespace: "_procedural/processes"
ontology:
  '@type': "OntologyReference"
  id: "business-process"
  version: "0.2.0"
entity:
  name: "The user asks for a release"
  entity_type: "process-event"
  entity_id: "MIF-RS-RELEASE-E1"
  event_position: "start"
  status: "draft"
  evidence_level: "quote-verified"
relationships:
- type: "followed-by"
  target: "urn:mif:81966bae-19ec-5952-a0ea-c2e91ff55690"
- type: "evidenced-by"
  target: "urn:mif:210790e4-71ec-5f14-8164-f00db2aeb1b2"
temporal:
  validFrom: "2026-12-30T00:00:00Z"
  recordedAt: "2026-12-30T00:00:00Z"
provenance:
  sourceType: "agent_inferred"
  agent: "Claude Code with Claude Opus 5.6: five separate readers, one model; differences settled with the source"
  sourceRef: "modeled-information-format/mif-rs/blob/5fa392c29bdf4dde348ab3aab84fef58629d885c/docs/runbooks/RELEASING.md, modeled-information-format/mif-rs/blob/3c7a94a2394b04f173f407b76fc4161e009f582e/.github/skills/release/SKILL.md"
---

# The user asks for a release

The user asks for a release. A draft taken from the sources.

## Relationships

- followed-by [Is the skill invoked with no argument or for help?](urn:mif:81966bae-19ec-5952-a0ea-c2e91ff55690)
- evidenced-by [SKILL.md, lines 11-12](urn:mif:210790e4-71ec-5f14-8164-f00db2aeb1b2)
