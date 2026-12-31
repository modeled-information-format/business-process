---
id: "dcf8541a-fc64-5171-9786-76ad77ff5c27"
type: "procedural"
created: "2026-12-30T00:00:00Z"
modified: "2026-12-30T00:00:00Z"
title: "Check that the latest pipeline run on main is green"
summary: "Check that the latest pipeline run on main is green. A draft taken from the sources."
namespace: "_procedural/processes"
ontology:
  '@type': "OntologyReference"
  id: "business-process"
  version: "0.4.0"
entity:
  name: "Check that the latest pipeline run on main is green"
  entity_type: "process-activity"
  entity_id: "MIF-RS-RELEASE-A13"
  activity_type: "service"
  display_order: 21
  known_ambiguities:
  - "That the /release skill does this step rests on one general sentence in RELEASING.md (lines 50-51). The step itself names nobody"
  status: "draft"
  evidence_level: "quote-verified"
relationships:
- type: "followed-by"
  target: "urn:mif:a39beef1-7f9b-53b3-b9c4-ae5d220dca9b"
- type: "activity-performed-by"
  target: "urn:mif:100b6046-3274-540a-a1a8-c910174342df"
- type: "evidenced-by"
  target: "urn:mif:514e42e8-fb67-581c-a72f-d4f31ef3203a"
- type: "evidenced-by"
  target: "urn:mif:defbfa40-34c6-5805-aad4-f1dea5eeb95a"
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

# Check that the latest pipeline run on main is green

Check that the latest pipeline run on main is green. A draft taken from the sources.

## Relationships

- followed-by [Is the latest pipeline run on main green?](urn:mif:a39beef1-7f9b-53b3-b9c4-ae5d220dca9b)
- activity-performed-by [/release skill](urn:mif:100b6046-3274-540a-a1a8-c910174342df)
- evidenced-by [SKILL.md, line 130](urn:mif:514e42e8-fb67-581c-a72f-d4f31ef3203a)
- evidenced-by [RELEASING.md, line 136](urn:mif:defbfa40-34c6-5805-aad4-f1dea5eeb95a)
- evidenced-by [RELEASING.md, lines 50-51](urn:mif:f720ef45-a411-5547-bb05-db84cdc44a88)
