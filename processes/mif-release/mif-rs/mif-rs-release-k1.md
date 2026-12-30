---
id: "8592dd1a-a80a-5c1b-a8a7-8f6becd42beb"
type: "procedural"
created: "2026-12-30T00:00:00Z"
modified: "2026-12-30T00:00:00Z"
title: "Delete the GitHub Release"
summary: "Delete the GitHub Release. A draft taken from the sources."
namespace: "_procedural/processes"
ontology:
  '@type': "OntologyReference"
  id: "business-process"
  version: "0.2.0"
entity:
  name: "Delete the GitHub Release"
  entity_type: "process-activity"
  entity_id: "MIF-RS-RELEASE-K1"
  activity_type: "manual"
  display_order: 119
  known_ambiguities:
  - "The sources do not say whether a person or a system does this. The activity_type is assumed"
  status: "draft"
  evidence_level: "quote-verified"
relationships:
- type: "followed-by"
  target: "urn:mif:ad29c3d9-2cc7-5a1b-be24-a4ac5b8e5ffd"
- type: "activity-performed-by"
  target: "urn:mif:6cd4ea9c-6795-5793-baf5-58b7b718f62d"
- type: "evidenced-by"
  target: "urn:mif:d1c51afd-8638-5dcf-8d99-9a41e80e4b44"
temporal:
  validFrom: "2026-12-30T00:00:00Z"
  recordedAt: "2026-12-30T00:00:00Z"
provenance:
  sourceType: "agent_inferred"
  agent: "Claude Code with Claude Opus 5.6: five separate readers, one model; differences settled with the source"
  sourceRef: "modeled-information-format/mif-rs/blob/5fa392c29bdf4dde348ab3aab84fef58629d885c/docs/runbooks/RELEASING.md, modeled-information-format/mif-rs/blob/3c7a94a2394b04f173f407b76fc4161e009f582e/.github/skills/release/SKILL.md"
---

# Delete the GitHub Release

Delete the GitHub Release. A draft taken from the sources.

## Relationships

- followed-by [Delete the remote tag](urn:mif:ad29c3d9-2cc7-5a1b-be24-a4ac5b8e5ffd)
- activity-performed-by [Not stated in the sources](urn:mif:6cd4ea9c-6795-5793-baf5-58b7b718f62d)
- evidenced-by [RELEASING.md, line 323](urn:mif:d1c51afd-8638-5dcf-8d99-9a41e80e4b44)
