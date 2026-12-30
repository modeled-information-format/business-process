---
id: "ef40e799-6b24-5aa4-8083-c9cba4c29c64"
type: "procedural"
created: "2026-12-30T00:00:00Z"
modified: "2026-12-30T00:00:00Z"
title: "Review `CHANGELOG.md` and recent commits"
summary: "Review `CHANGELOG.md` and recent commits. A draft taken from the sources."
namespace: "_procedural/processes"
ontology:
  '@type': "OntologyReference"
  id: "business-process"
  version: "0.3.0"
entity:
  name: "Review `CHANGELOG.md` and recent commits"
  entity_type: "process-activity"
  entity_id: "MIF-RS-RELEASE-A25"
  activity_type: "manual"
  display_order: 37
  known_ambiguities:
  - "The sources do not say whether a person or a system does this. The activity_type is assumed"
  status: "draft"
  evidence_level: "quote-verified"
relationships:
- type: "followed-by"
  target: "urn:mif:64ff2456-1cd6-527f-ae9c-c1d1e9be84b1"
- type: "activity-performed-by"
  target: "urn:mif:6cd4ea9c-6795-5793-baf5-58b7b718f62d"
- type: "evidenced-by"
  target: "urn:mif:f953bf96-1406-5b30-b491-ab19d6b49c35"
temporal:
  validFrom: "2026-12-30T00:00:00Z"
  recordedAt: "2026-12-30T00:00:00Z"
provenance:
  sourceType: "agent_inferred"
  agent: "Claude Code with Claude Opus 5.6: five separate readers, one model; differences settled with the source"
  sourceRef: "modeled-information-format/mif-rs/blob/5fa392c29bdf4dde348ab3aab84fef58629d885c/docs/runbooks/RELEASING.md, modeled-information-format/mif-rs/blob/3c7a94a2394b04f173f407b76fc4161e009f582e/.github/skills/release/SKILL.md"
---

# Review `CHANGELOG.md` and recent commits

Review `CHANGELOG.md` and recent commits. A draft taken from the sources.

## Relationships

- followed-by [Verify the conventional commit messages](urn:mif:64ff2456-1cd6-527f-ae9c-c1d1e9be84b1)
- activity-performed-by [Not stated in the sources](urn:mif:6cd4ea9c-6795-5793-baf5-58b7b718f62d)
- evidenced-by [RELEASING.md, line 162](urn:mif:f953bf96-1406-5b30-b491-ab19d6b49c35)
