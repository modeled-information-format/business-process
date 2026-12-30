---
id: "26cf1da6-cb74-52c1-adca-d36f49f0dace"
type: "procedural"
created: "2026-12-30T00:00:00Z"
modified: "2026-12-30T00:00:00Z"
title: "Check that the release notes are generated correctly"
summary: "Check that the release notes are generated correctly. A draft taken from the sources."
namespace: "_procedural/processes"
ontology:
  '@type': "OntologyReference"
  id: "business-process"
  version: "0.3.0"
entity:
  name: "Check that the release notes are generated correctly"
  entity_type: "process-activity"
  entity_id: "MIF-RS-RELEASE-V8"
  activity_type: "manual"
  display_order: 101
  known_ambiguities:
  - "The sources do not say whether a person or a system does this. The activity_type is assumed"
  status: "draft"
  evidence_level: "quote-verified"
relationships:
- type: "followed-by"
  target: "urn:mif:4893b5cb-23f2-5205-975e-b158ce58b69c"
- type: "activity-performed-by"
  target: "urn:mif:6cd4ea9c-6795-5793-baf5-58b7b718f62d"
- type: "evidenced-by"
  target: "urn:mif:c154b47c-4612-5a51-9b63-fc3a20e54245"
temporal:
  validFrom: "2026-12-30T00:00:00Z"
  recordedAt: "2026-12-30T00:00:00Z"
provenance:
  sourceType: "agent_inferred"
  agent: "Claude Code with Claude Opus 5.6: five separate readers, one model; differences settled with the source"
  sourceRef: "modeled-information-format/mif-rs/blob/5fa392c29bdf4dde348ab3aab84fef58629d885c/docs/runbooks/RELEASING.md, modeled-information-format/mif-rs/blob/3c7a94a2394b04f173f407b76fc4161e009f582e/.github/skills/release/SKILL.md"
---

# Check that the release notes are generated correctly

Check that the release notes are generated correctly. A draft taken from the sources.

## Relationships

- followed-by [Download each published crate](urn:mif:4893b5cb-23f2-5205-975e-b158ce58b69c)
- activity-performed-by [Not stated in the sources](urn:mif:6cd4ea9c-6795-5793-baf5-58b7b718f62d)
- evidenced-by [RELEASING.md, line 277](urn:mif:c154b47c-4612-5a51-9b63-fc3a20e54245)
