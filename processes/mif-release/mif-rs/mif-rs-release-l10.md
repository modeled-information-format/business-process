---
id: "122245b8-cb8a-53eb-953f-47a44911cc6f"
type: "procedural"
created: "2026-12-30T00:00:00Z"
modified: "2026-12-30T00:00:00Z"
title: "Create the annotated hotfix tag"
summary: "Create the annotated hotfix tag. A draft taken from the sources."
namespace: "_procedural/processes"
ontology:
  '@type': "OntologyReference"
  id: "business-process"
  version: "0.2.0"
entity:
  name: "Create the annotated hotfix tag"
  entity_type: "process-activity"
  entity_id: "MIF-RS-RELEASE-L10"
  activity_type: "manual"
  display_order: 140
  known_ambiguities:
  - "The sources do not say whether a person or a system does this. The activity_type is assumed"
  status: "draft"
  evidence_level: "quote-verified"
relationships:
- type: "followed-by"
  target: "urn:mif:13b67182-98db-5357-bb9a-849a484a5036"
- type: "activity-performed-by"
  target: "urn:mif:6cd4ea9c-6795-5793-baf5-58b7b718f62d"
- type: "evidenced-by"
  target: "urn:mif:84dfaf73-bda2-5b02-8eec-1bc35f235fa4"
temporal:
  validFrom: "2026-12-30T00:00:00Z"
  recordedAt: "2026-12-30T00:00:00Z"
provenance:
  sourceType: "agent_inferred"
  agent: "Claude Code with Claude Opus 5.6: five separate readers, one model; differences settled with the source"
  sourceRef: "modeled-information-format/mif-rs/blob/5fa392c29bdf4dde348ab3aab84fef58629d885c/docs/runbooks/RELEASING.md, modeled-information-format/mif-rs/blob/3c7a94a2394b04f173f407b76fc4161e009f582e/.github/skills/release/SKILL.md"
---

# Create the annotated hotfix tag

Create the annotated hotfix tag. A draft taken from the sources.

## Relationships

- followed-by [Push the hotfix tag](urn:mif:13b67182-98db-5357-bb9a-849a484a5036)
- activity-performed-by [Not stated in the sources](urn:mif:6cd4ea9c-6795-5793-baf5-58b7b718f62d)
- evidenced-by [RELEASING.md, line 396](urn:mif:84dfaf73-bda2-5b02-8eec-1bc35f235fa4)
