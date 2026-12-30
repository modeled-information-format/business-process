---
id: "bc82b28d-4275-5a0d-b557-e3dfd2fe0a8e"
type: "procedural"
created: "2026-12-30T00:00:00Z"
modified: "2026-12-30T00:00:00Z"
title: "Insert the new version heading in `CHANGELOG.md`"
summary: "Insert the new version heading in `CHANGELOG.md`. A draft taken from the sources."
namespace: "_procedural/processes"
ontology:
  '@type': "OntologyReference"
  id: "business-process"
  version: "0.2.0"
entity:
  name: "Insert the new version heading in `CHANGELOG.md`"
  entity_type: "process-activity"
  entity_id: "MIF-RS-RELEASE-A19"
  activity_type: "service"
  display_order: 30
  known_ambiguities:
  - "That the /release skill does this step rests on one general sentence in RELEASING.md (lines 50-51). The step itself names nobody"
  status: "draft"
  evidence_level: "quote-verified"
relationships:
- type: "followed-by"
  target: "urn:mif:d016dea8-0b87-5391-907d-0b9e419f4331"
- type: "activity-performed-by"
  target: "urn:mif:100b6046-3274-540a-a1a8-c910174342df"
- type: "evidenced-by"
  target: "urn:mif:5c74d8e5-10e3-5c6e-87d5-355ef733e4e4"
- type: "evidenced-by"
  target: "urn:mif:f3061f71-ab49-53cc-b184-80845e3261e0"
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

# Insert the new version heading in `CHANGELOG.md`

Insert the new version heading in `CHANGELOG.md`. A draft taken from the sources.

## Relationships

- followed-by [Update the compare links in `CHANGELOG.md`](urn:mif:d016dea8-0b87-5391-907d-0b9e419f4331)
- activity-performed-by [/release skill](urn:mif:100b6046-3274-540a-a1a8-c910174342df)
- evidenced-by [SKILL.md, line 144](urn:mif:5c74d8e5-10e3-5c6e-87d5-355ef733e4e4)
- evidenced-by [RELEASING.md, lines 415-416](urn:mif:f3061f71-ab49-53cc-b184-80845e3261e0)
- evidenced-by [RELEASING.md, lines 50-51](urn:mif:f720ef45-a411-5547-bb05-db84cdc44a88)
