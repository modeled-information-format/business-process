---
id: "d9271274-c6f9-55ea-b9d6-428ca4c4991a"
type: "semantic"
created: "2026-12-30T00:00:00Z"
modified: "2026-12-30T00:00:00Z"
title: "Use of the v prefix"
summary: "The `v` shall be stripped for file edits and kept for the tag."
namespace: "_semantic/process-rules"
ontology:
  '@type': "OntologyReference"
  id: "business-process"
  version: "0.4.0"
entity:
  name: "Use of the v prefix"
  entity_type: "process-rule"
  entity_id: "MIF-RS-RELEASE-R7"
  statements:
  - "The `v` shall be stripped for file edits and kept for the tag."
  constraint_type: "technical-platform"
  hardness: "hard"
  check_method: "not-checked"
  status: "proposed"
  evidence_level: "quote-verified"
relationships:
- type: "governs-work"
  target: "urn:mif:84472e40-d878-5d01-98fa-5367fb9cb497"
- type: "governs-work"
  target: "urn:mif:6d660727-6020-529b-9c8e-8b202d225673"
- type: "governs-work"
  target: "urn:mif:bc82b28d-4275-5a0d-b557-e3dfd2fe0a8e"
- type: "governs-work"
  target: "urn:mif:d61e5c1c-c26f-508c-85d9-d8c09224e290"
- type: "governs-work"
  target: "urn:mif:4a3980c8-ee3d-5165-9a58-aee9387daff2"
- type: "governs-work"
  target: "urn:mif:8e6de2e3-e8a7-55dd-8742-51b49ba44fb1"
- type: "evidenced-by"
  target: "urn:mif:1461d0f1-7ee4-5da1-a345-9dafe54dc718"
temporal:
  validFrom: "2026-12-30T00:00:00Z"
  recordedAt: "2026-12-30T00:00:00Z"
provenance:
  sourceType: "agent_inferred"
  agent: "Claude Code with Claude Opus 5.6: five separate readers, one model; differences settled with the source"
  sourceRef: "modeled-information-format/mif-rs/blob/5fa392c29bdf4dde348ab3aab84fef58629d885c/docs/runbooks/RELEASING.md, modeled-information-format/mif-rs/blob/3c7a94a2394b04f173f407b76fc4161e009f582e/.github/skills/release/SKILL.md"
---

# Use of the v prefix

The `v` shall be stripped for file edits and kept for the tag.

## Relationships

- governs-work [Update the workspace version in `Cargo.toml`](urn:mif:84472e40-d878-5d01-98fa-5367fb9cb497)
- governs-work [Bump the version in the 8 workspace dependency entries](urn:mif:6d660727-6020-529b-9c8e-8b202d225673)
- governs-work [Insert the new version heading in `CHANGELOG.md`](urn:mif:bc82b28d-4275-5a0d-b557-e3dfd2fe0a8e)
- governs-work [Update the example versions in `SECURITY.md`](urn:mif:d61e5c1c-c26f-508c-85d9-d8c09224e290)
- governs-work [Update the version and the release date in `CITATION.cff`](urn:mif:4a3980c8-ee3d-5165-9a58-aee9387daff2)
- governs-work [Create the annotated tag on the merge commit](urn:mif:8e6de2e3-e8a7-55dd-8742-51b49ba44fb1)
- evidenced-by [SKILL.md, line 122](urn:mif:1461d0f1-7ee4-5da1-a345-9dafe54dc718)
