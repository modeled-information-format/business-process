---
id: "d016dea8-0b87-5391-907d-0b9e419f4331"
type: "procedural"
created: "2026-12-30T00:00:00Z"
modified: "2026-12-30T00:00:00Z"
title: "Update the compare links in `CHANGELOG.md`"
summary: "Update the compare links in `CHANGELOG.md`. A draft taken from the sources."
namespace: "_procedural/processes"
ontology:
  '@type': "OntologyReference"
  id: "business-process"
  version: "0.4.0"
entity:
  name: "Update the compare links in `CHANGELOG.md`"
  entity_type: "process-activity"
  entity_id: "MIF-RS-RELEASE-A20"
  activity_type: "service"
  display_order: 31
  known_ambiguities:
  - "That the /release skill does this step rests on one general sentence in RELEASING.md (lines 50-51). The step itself names nobody"
  status: "draft"
  evidence_level: "quote-verified"
relationships:
- type: "followed-by"
  target: "urn:mif:d61e5c1c-c26f-508c-85d9-d8c09224e290"
- type: "activity-performed-by"
  target: "urn:mif:100b6046-3274-540a-a1a8-c910174342df"
- type: "evidenced-by"
  target: "urn:mif:70c17706-f8a7-5faa-90d8-435edfa70742"
- type: "evidenced-by"
  target: "urn:mif:aef9ee0f-7ed9-5444-923b-35eb0fb528de"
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

# Update the compare links in `CHANGELOG.md`

Update the compare links in `CHANGELOG.md`. A draft taken from the sources.

## Relationships

- followed-by [Update the example versions in `SECURITY.md`](urn:mif:d61e5c1c-c26f-508c-85d9-d8c09224e290)
- activity-performed-by [/release skill](urn:mif:100b6046-3274-540a-a1a8-c910174342df)
- evidenced-by [SKILL.md, line 144](urn:mif:70c17706-f8a7-5faa-90d8-435edfa70742)
- evidenced-by [RELEASING.md, lines 416-417](urn:mif:aef9ee0f-7ed9-5444-923b-35eb0fb528de)
- evidenced-by [RELEASING.md, lines 50-51](urn:mif:f720ef45-a411-5547-bb05-db84cdc44a88)
