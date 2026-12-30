---
id: "16bb04eb-fef6-5819-a24e-68a575e4758a"
type: "procedural"
created: "2026-12-30T00:00:00Z"
modified: "2026-12-30T00:00:00Z"
title: "Confirm that HEAD is the release commit"
summary: "Confirm that HEAD is the release commit. A draft taken from the sources."
namespace: "_procedural/processes"
ontology:
  '@type': "OntologyReference"
  id: "business-process"
  version: "0.3.0"
entity:
  name: "Confirm that HEAD is the release commit"
  entity_type: "process-activity"
  entity_id: "MIF-RS-RELEASE-A37"
  activity_type: "service"
  display_order: 54
  known_ambiguities:
  - "That the /release skill does this step rests on one general sentence in RELEASING.md (lines 50-51). The step itself names nobody"
  status: "draft"
  evidence_level: "quote-verified"
relationships:
- type: "followed-by"
  target: "urn:mif:8e6de2e3-e8a7-55dd-8742-51b49ba44fb1"
- type: "activity-performed-by"
  target: "urn:mif:100b6046-3274-540a-a1a8-c910174342df"
- type: "evidenced-by"
  target: "urn:mif:a1dc53a6-9532-539a-a470-e70a5a5905d4"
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

# Confirm that HEAD is the release commit

Confirm that HEAD is the release commit. A draft taken from the sources.

## Relationships

- followed-by [Create the annotated tag on the merge commit](urn:mif:8e6de2e3-e8a7-55dd-8742-51b49ba44fb1)
- activity-performed-by [/release skill](urn:mif:100b6046-3274-540a-a1a8-c910174342df)
- evidenced-by [SKILL.md, line 172](urn:mif:a1dc53a6-9532-539a-a470-e70a5a5905d4)
- evidenced-by [RELEASING.md, lines 50-51](urn:mif:f720ef45-a411-5547-bb05-db84cdc44a88)
