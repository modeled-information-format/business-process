---
id: "13b67182-98db-5357-bb9a-849a484a5036"
type: "procedural"
created: "2026-12-30T00:00:00Z"
modified: "2026-12-30T00:00:00Z"
title: "Push the hotfix tag"
summary: "Push the hotfix tag. A draft taken from the sources."
namespace: "_procedural/processes"
ontology:
  '@type': "OntologyReference"
  id: "business-process"
  version: "0.3.0"
entity:
  name: "Push the hotfix tag"
  entity_type: "process-activity"
  entity_id: "MIF-RS-RELEASE-L11"
  activity_type: "manual"
  display_order: 141
  known_ambiguities:
  - "The sources do not say whether a person or a system does this. The activity_type is assumed"
  status: "draft"
  evidence_level: "quote-verified"
relationships:
- type: "followed-by"
  target: "urn:mif:4790017f-30ac-5411-8c38-e3aa4137eaba"
- type: "activity-performed-by"
  target: "urn:mif:6cd4ea9c-6795-5793-baf5-58b7b718f62d"
- type: "evidenced-by"
  target: "urn:mif:a9261989-143c-5fe1-a535-0ac248c62b2b"
temporal:
  validFrom: "2026-12-30T00:00:00Z"
  recordedAt: "2026-12-30T00:00:00Z"
provenance:
  sourceType: "agent_inferred"
  agent: "Claude Code with Claude Opus 5.6: five separate readers, one model; differences settled with the source"
  sourceRef: "modeled-information-format/mif-rs/blob/5fa392c29bdf4dde348ab3aab84fef58629d885c/docs/runbooks/RELEASING.md, modeled-information-format/mif-rs/blob/3c7a94a2394b04f173f407b76fc4161e009f582e/.github/skills/release/SKILL.md"
---

# Push the hotfix tag

Push the hotfix tag. A draft taken from the sources.

## Relationships

- followed-by [Was the bad version on crates.io?](urn:mif:4790017f-30ac-5411-8c38-e3aa4137eaba)
- activity-performed-by [Not stated in the sources](urn:mif:6cd4ea9c-6795-5793-baf5-58b7b718f62d)
- evidenced-by [RELEASING.md, line 397](urn:mif:a9261989-143c-5fe1-a535-0ac248c62b2b)
