---
id: "96e59603-5b4f-5d5c-9cf0-44b864942600"
type: "procedural"
created: "2026-12-30T00:00:00Z"
modified: "2026-12-30T00:00:00Z"
title: "Bump the version component"
summary: "Bump the version component. A draft taken from the sources."
namespace: "_procedural/processes"
ontology:
  '@type': "OntologyReference"
  id: "business-process"
  version: "0.3.0"
entity:
  name: "Bump the version component"
  entity_type: "process-activity"
  entity_id: "MIF-RS-RELEASE-A6"
  activity_type: "service"
  display_order: 11
  known_ambiguities:
  - "That the /release skill does this step rests on one general sentence in RELEASING.md (lines 50-51). The step itself names nobody"
  status: "draft"
  evidence_level: "quote-verified"
relationships:
- type: "followed-by"
  target: "urn:mif:5ee0749d-560a-52f1-bb3b-1321b8ab4137"
- type: "activity-performed-by"
  target: "urn:mif:100b6046-3274-540a-a1a8-c910174342df"
- type: "evidenced-by"
  target: "urn:mif:8fb63ee1-b95f-5fa6-9ae5-85e609dbe25a"
- type: "evidenced-by"
  target: "urn:mif:a6afb7d3-d5f0-5b2f-b1df-b5c97dcc4a8d"
- type: "evidenced-by"
  target: "urn:mif:f720ef45-a411-5547-bb05-db84cdc44a88"
temporal:
  validFrom: "2026-12-30T00:00:00Z"
  recordedAt: "2026-12-30T00:00:00Z"
provenance:
  sourceType: "agent_inferred"
  agent: "Claude Code with Claude Opus 5.6: five separate readers, one model; differences settled with the source"
  sourceRef: "modeled-information-format/mif-rs/blob/5fa392c29bdf4dde348ab3aab84fef58629d885c/docs/runbooks/RELEASING.md, modeled-information-format/mif-rs/blob/3c7a94a2394b04f173f407b76fc4161e009f582e/.github/skills/release/SKILL.md"
---

# Bump the version component

Bump the version component. A draft taken from the sources.

## Relationships

- followed-by [State the resolved version in the first progress message](urn:mif:5ee0749d-560a-52f1-bb3b-1321b8ab4137)
- activity-performed-by [/release skill](urn:mif:100b6046-3274-540a-a1a8-c910174342df)
- evidenced-by [SKILL.md, line 117](urn:mif:8fb63ee1-b95f-5fa6-9ae5-85e609dbe25a)
- evidenced-by [SKILL.md, line 118](urn:mif:a6afb7d3-d5f0-5b2f-b1df-b5c97dcc4a8d)
- evidenced-by [RELEASING.md, lines 50-51](urn:mif:f720ef45-a411-5547-bb05-db84cdc44a88)
