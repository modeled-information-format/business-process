---
id: "dedcbd9c-47de-50fb-97e7-bc2d5dba3bdb"
type: "procedural"
created: "2026-12-30T00:00:00Z"
modified: "2026-12-30T00:00:00Z"
title: "Push the tag"
summary: "Push the tag. A draft taken from the sources."
namespace: "_procedural/processes"
ontology:
  '@type': "OntologyReference"
  id: "business-process"
  version: "0.2.0"
entity:
  name: "Push the tag"
  entity_type: "process-activity"
  entity_id: "MIF-RS-RELEASE-A39"
  activity_type: "service"
  display_order: 56
  known_ambiguities:
  - "That the /release skill does this step rests on one general sentence in RELEASING.md (lines 50-51). The step itself names nobody"
  status: "draft"
  evidence_level: "quote-verified"
relationships:
- type: "followed-by"
  target: "urn:mif:84114d1c-f1e4-5a16-8182-7594ca234637"
- type: "activity-performed-by"
  target: "urn:mif:100b6046-3274-540a-a1a8-c910174342df"
- type: "evidenced-by"
  target: "urn:mif:85ad551d-1fcb-5379-a52a-b7dcba29c021"
- type: "evidenced-by"
  target: "urn:mif:13332283-3dc1-5d04-a957-6fa4cc61a47e"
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

# Push the tag

Push the tag. A draft taken from the sources.

## Relationships

- followed-by [The tag push triggers the workflows](urn:mif:84114d1c-f1e4-5a16-8182-7594ca234637)
- activity-performed-by [/release skill](urn:mif:100b6046-3274-540a-a1a8-c910174342df)
- evidenced-by [SKILL.md, line 176](urn:mif:85ad551d-1fcb-5379-a52a-b7dcba29c021)
- evidenced-by [RELEASING.md, line 188](urn:mif:13332283-3dc1-5d04-a957-6fa4cc61a47e)
- evidenced-by [RELEASING.md, lines 50-51](urn:mif:f720ef45-a411-5547-bb05-db84cdc44a88)
