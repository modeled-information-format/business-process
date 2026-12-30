---
id: "d61e5c1c-c26f-508c-85d9-d8c09224e290"
type: "procedural"
created: "2026-12-30T00:00:00Z"
modified: "2026-12-30T00:00:00Z"
title: "Update the example versions in `SECURITY.md`"
summary: "Update the example versions in `SECURITY.md`. A draft taken from the sources."
namespace: "_procedural/processes"
ontology:
  '@type': "OntologyReference"
  id: "business-process"
  version: "0.2.0"
entity:
  name: "Update the example versions in `SECURITY.md`"
  entity_type: "process-activity"
  entity_id: "MIF-RS-RELEASE-A21"
  activity_type: "service"
  display_order: 32
  known_ambiguities:
  - "That the /release skill does this step rests on one general sentence in RELEASING.md (lines 50-51). The step itself names nobody"
  status: "draft"
  evidence_level: "quote-verified"
relationships:
- type: "followed-by"
  target: "urn:mif:c8712adc-ab04-5b7b-9a9a-967933fbe835"
- type: "activity-performed-by"
  target: "urn:mif:100b6046-3274-540a-a1a8-c910174342df"
- type: "evidenced-by"
  target: "urn:mif:8b5b5437-e5fa-568d-bf2b-0973b5980d59"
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

# Update the example versions in `SECURITY.md`

Update the example versions in `SECURITY.md`. A draft taken from the sources.

## Relationships

- followed-by [Is `CITATION.cff` present?](urn:mif:c8712adc-ab04-5b7b-9a9a-967933fbe835)
- activity-performed-by [/release skill](urn:mif:100b6046-3274-540a-a1a8-c910174342df)
- evidenced-by [SKILL.md, line 145](urn:mif:8b5b5437-e5fa-568d-bf2b-0973b5980d59)
- evidenced-by [RELEASING.md, lines 50-51](urn:mif:f720ef45-a411-5547-bb05-db84cdc44a88)
