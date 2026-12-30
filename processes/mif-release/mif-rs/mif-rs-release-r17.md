---
id: "92c9be32-c268-5d36-a9e0-4d9ff4db4eaa"
type: "semantic"
created: "2026-12-30T00:00:00Z"
modified: "2026-12-30T00:00:00Z"
title: "No new release run on an existing tag"
summary: "`release.yml` shall never be run again against an existing tag."
namespace: "_semantic/process-rules"
ontology:
  '@type': "OntologyReference"
  id: "business-process"
  version: "0.2.0"
entity:
  name: "No new release run on an existing tag"
  entity_type: "process-rule"
  entity_id: "MIF-RS-RELEASE-R17"
  statements:
  - "`release.yml` shall never be run again against an existing tag."
  constraint_type: "security"
  hardness: "hard"
  check_method: "not-checked"
  status: "proposed"
  evidence_level: "quote-verified"
relationships:
- type: "governs-work"
  target: "urn:mif:3a406a93-59a2-5d71-afb5-28c394154741"
- type: "evidenced-by"
  target: "urn:mif:5e8454c9-78c9-58aa-a6b1-cd36a71145a4"
- type: "evidenced-by"
  target: "urn:mif:3bb74908-5266-57c6-805c-37fae65b61f0"
temporal:
  validFrom: "2026-12-30T00:00:00Z"
  recordedAt: "2026-12-30T00:00:00Z"
provenance:
  sourceType: "agent_inferred"
  agent: "Claude Code with Claude Opus 5.6: five separate readers, one model; differences settled with the source"
  sourceRef: "modeled-information-format/mif-rs/blob/5fa392c29bdf4dde348ab3aab84fef58629d885c/docs/runbooks/RELEASING.md, modeled-information-format/mif-rs/blob/3c7a94a2394b04f173f407b76fc4161e009f582e/.github/skills/release/SKILL.md"
---

# No new release run on an existing tag

`release.yml` shall never be run again against an existing tag.

## Relationships

- governs-work [Resolve the project metadata](urn:mif:3a406a93-59a2-5d71-afb5-28c394154741)
- evidenced-by [SKILL.md, line 189](urn:mif:5e8454c9-78c9-58aa-a6b1-cd36a71145a4)
- evidenced-by [RELEASING.md, line 212](urn:mif:3bb74908-5266-57c6-805c-37fae65b61f0)
