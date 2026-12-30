---
id: "81235143-a669-5fb0-9a35-6fdfcda7b034"
type: "procedural"
created: "2026-12-30T00:00:00Z"
modified: "2026-12-30T00:00:00Z"
title: "Push main"
summary: "Push main. A draft taken from the sources."
namespace: "_procedural/processes"
ontology:
  '@type': "OntologyReference"
  id: "business-process"
  version: "0.2.0"
entity:
  name: "Push main"
  entity_type: "process-activity"
  entity_id: "MIF-RS-RELEASE-L9"
  activity_type: "manual"
  display_order: 139
  known_ambiguities:
  - "The sources do not say whether a person or a system does this. The activity_type is assumed"
  status: "draft"
  evidence_level: "quote-verified"
relationships:
- type: "followed-by"
  target: "urn:mif:122245b8-cb8a-53eb-953f-47a44911cc6f"
- type: "activity-performed-by"
  target: "urn:mif:6cd4ea9c-6795-5793-baf5-58b7b718f62d"
- type: "evidenced-by"
  target: "urn:mif:165c0765-557f-5851-a4ce-654af18794e7"
temporal:
  validFrom: "2026-12-30T00:00:00Z"
  recordedAt: "2026-12-30T00:00:00Z"
provenance:
  sourceType: "agent_inferred"
  agent: "Claude Code with Claude Opus 5.6: five separate readers, one model; differences settled with the source"
  sourceRef: "modeled-information-format/mif-rs/blob/5fa392c29bdf4dde348ab3aab84fef58629d885c/docs/runbooks/RELEASING.md, modeled-information-format/mif-rs/blob/3c7a94a2394b04f173f407b76fc4161e009f582e/.github/skills/release/SKILL.md"
---

# Push main

Push main. A draft taken from the sources.

## Relationships

- followed-by [Create the annotated hotfix tag](urn:mif:122245b8-cb8a-53eb-953f-47a44911cc6f)
- activity-performed-by [Not stated in the sources](urn:mif:6cd4ea9c-6795-5793-baf5-58b7b718f62d)
- evidenced-by [RELEASING.md, line 394](urn:mif:165c0765-557f-5851-a4ce-654af18794e7)
