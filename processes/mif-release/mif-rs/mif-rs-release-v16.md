---
id: "6cbd2f42-09b4-5f42-88ea-8847abcac962"
type: "procedural"
created: "2026-12-30T00:00:00Z"
modified: "2026-12-30T00:00:00Z"
title: "Install each binary crate on at least one platform"
summary: "Install each binary crate on at least one platform. A draft taken from the sources."
namespace: "_procedural/processes"
ontology:
  '@type': "OntologyReference"
  id: "business-process"
  version: "0.2.0"
entity:
  name: "Install each binary crate on at least one platform"
  entity_type: "process-activity"
  entity_id: "MIF-RS-RELEASE-V16"
  activity_type: "manual"
  display_order: 110
  known_ambiguities:
  - "The sources do not say whether a person or a system does this. The activity_type is assumed"
  status: "draft"
  evidence_level: "quote-verified"
relationships:
- type: "followed-by"
  target: "urn:mif:c3fa67d7-7fa0-5eb7-b3f5-e8fc086b08a3"
- type: "activity-performed-by"
  target: "urn:mif:6cd4ea9c-6795-5793-baf5-58b7b718f62d"
- type: "evidenced-by"
  target: "urn:mif:6cafbfed-211d-5853-bbe3-c9f4a26c365e"
temporal:
  validFrom: "2026-12-30T00:00:00Z"
  recordedAt: "2026-12-30T00:00:00Z"
provenance:
  sourceType: "agent_inferred"
  agent: "Claude Code with Claude Opus 5.6: five separate readers, one model; differences settled with the source"
  sourceRef: "modeled-information-format/mif-rs/blob/5fa392c29bdf4dde348ab3aab84fef58629d885c/docs/runbooks/RELEASING.md, modeled-information-format/mif-rs/blob/3c7a94a2394b04f173f407b76fc4161e009f582e/.github/skills/release/SKILL.md"
---

# Install each binary crate on at least one platform

Install each binary crate on at least one platform. A draft taken from the sources.

## Relationships

- followed-by [Test each installed binary crate](urn:mif:c3fa67d7-7fa0-5eb7-b3f5-e8fc086b08a3)
- activity-performed-by [Not stated in the sources](urn:mif:6cd4ea9c-6795-5793-baf5-58b7b718f62d)
- evidenced-by [RELEASING.md, line 304](urn:mif:6cafbfed-211d-5853-bbe3-c9f4a26c365e)
