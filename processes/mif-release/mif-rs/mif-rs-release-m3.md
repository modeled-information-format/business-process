---
id: "023c8690-f4ae-5453-a446-1dcd96aae63d"
type: "procedural"
created: "2026-12-30T00:00:00Z"
modified: "2026-12-30T00:00:00Z"
title: "Report the step conclusions of the publish run and the skipped crates"
summary: "Report the step conclusions of the publish run and the skipped crates. A draft taken from the sources."
namespace: "_procedural/processes"
ontology:
  '@type': "OntologyReference"
  id: "business-process"
  version: "0.4.0"
entity:
  name: "Report the step conclusions of the publish run and the skipped crates"
  entity_type: "process-activity"
  entity_id: "MIF-RS-RELEASE-M3"
  activity_type: "service"
  display_order: 92
  known_ambiguities:
  - "That the /release skill does this step rests on one general sentence in RELEASING.md (lines 50-51). The step itself names nobody"
  status: "draft"
  evidence_level: "quote-verified"
relationships:
- type: "followed-by"
  target: "urn:mif:c9b594cb-901c-5391-82d7-6a1df0f0cdda"
- type: "activity-performed-by"
  target: "urn:mif:100b6046-3274-540a-a1a8-c910174342df"
- type: "evidenced-by"
  target: "urn:mif:56f6e01b-6c98-57fc-8b10-7cc658d6c6be"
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

# Report the step conclusions of the publish run and the skipped crates

Report the step conclusions of the publish run and the skipped crates. A draft taken from the sources.

## Relationships

- followed-by [All workflows are complete](urn:mif:c9b594cb-901c-5391-82d7-6a1df0f0cdda)
- activity-performed-by [/release skill](urn:mif:100b6046-3274-540a-a1a8-c910174342df)
- evidenced-by [SKILL.md, lines 211-212](urn:mif:56f6e01b-6c98-57fc-8b10-7cc658d6c6be)
- evidenced-by [RELEASING.md, lines 50-51](urn:mif:f720ef45-a411-5547-bb05-db84cdc44a88)
