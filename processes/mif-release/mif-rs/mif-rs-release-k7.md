---
id: "0c6be3ff-eead-57e7-9afc-56bc1e3a10c1"
type: "procedural"
created: "2026-12-30T00:00:00Z"
modified: "2026-12-30T00:00:00Z"
title: "Re-tag `latest` to the previous good version"
summary: "Re-tag `latest` to the previous good version. A draft taken from the sources."
namespace: "_procedural/processes"
ontology:
  '@type': "OntologyReference"
  id: "business-process"
  version: "0.4.0"
entity:
  name: "Re-tag `latest` to the previous good version"
  entity_type: "process-activity"
  entity_id: "MIF-RS-RELEASE-K7"
  activity_type: "manual"
  display_order: 128
  known_ambiguities:
  - "The sources do not say whether a person or a system does this. The activity_type is assumed"
  status: "draft"
  evidence_level: "quote-verified"
relationships:
- type: "followed-by"
  target: "urn:mif:a14f8621-ffde-52a6-937b-bdcb176e5dcb"
- type: "activity-performed-by"
  target: "urn:mif:6cd4ea9c-6795-5793-baf5-58b7b718f62d"
- type: "evidenced-by"
  target: "urn:mif:298dd61e-a66d-5cbb-a562-5a506687d7f7"
temporal:
  validFrom: "2026-12-30T00:00:00Z"
  recordedAt: "2026-12-30T00:00:00Z"
provenance:
  sourceType: "agent_inferred"
  agent: "Claude Code with Claude Opus 5.6: five separate readers, one model; differences settled with the source"
  sourceRef: "modeled-information-format/mif-rs/blob/5fa392c29bdf4dde348ab3aab84fef58629d885c/docs/runbooks/RELEASING.md, modeled-information-format/mif-rs/blob/3c7a94a2394b04f173f407b76fc4161e009f582e/.github/skills/release/SKILL.md"
---

# Re-tag `latest` to the previous good version

Re-tag `latest` to the previous good version. A draft taken from the sources.

## Relationships

- followed-by [Container image rolled back](urn:mif:a14f8621-ffde-52a6-937b-bdcb176e5dcb)
- activity-performed-by [Not stated in the sources](urn:mif:6cd4ea9c-6795-5793-baf5-58b7b718f62d)
- evidenced-by [RELEASING.md, line 353](urn:mif:298dd61e-a66d-5cbb-a562-5a506687d7f7)
