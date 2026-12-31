---
id: "5a4c6ca8-e1fd-522d-9ed9-dee8be173931"
type: "semantic"
created: "2026-12-30T00:00:00Z"
modified: "2026-12-30T00:00:00Z"
title: "Release environment gate"
summary: "`publish.yml`, `release.yml` and `package-homebrew.yml` shall gate on the `release` GitHub Environment."
namespace: "_semantic/process-rules"
ontology:
  '@type': "OntologyReference"
  id: "business-process"
  version: "0.4.0"
entity:
  name: "Release environment gate"
  entity_type: "process-rule"
  entity_id: "MIF-RS-RELEASE-R18"
  statements:
  - "`publish.yml`, `release.yml` and `package-homebrew.yml` shall gate on the `release` GitHub Environment."
  constraint_type: "security"
  hardness: "hard"
  check_method: "not-checked"
  status: "proposed"
  evidence_level: "quote-verified"
relationships:
- type: "governs-work"
  target: "urn:mif:3a406a93-59a2-5d71-afb5-28c394154741"
- type: "governs-work"
  target: "urn:mif:b3e6c827-f93d-5d62-be38-4fe9997f046d"
- type: "governs-work"
  target: "urn:mif:80ca91e5-ae96-5df2-890e-a1bcb72ac734"
- type: "evidenced-by"
  target: "urn:mif:a4b77480-6477-57de-8143-a0e2457bb98c"
temporal:
  validFrom: "2026-12-30T00:00:00Z"
  recordedAt: "2026-12-30T00:00:00Z"
provenance:
  sourceType: "agent_inferred"
  agent: "Claude Code with Claude Opus 5.6: five separate readers, one model; differences settled with the source"
  sourceRef: "modeled-information-format/mif-rs/blob/5fa392c29bdf4dde348ab3aab84fef58629d885c/docs/runbooks/RELEASING.md, modeled-information-format/mif-rs/blob/3c7a94a2394b04f173f407b76fc4161e009f582e/.github/skills/release/SKILL.md"
---

# Release environment gate

`publish.yml`, `release.yml` and `package-homebrew.yml` shall gate on the `release` GitHub Environment.

## Relationships

- governs-work [Resolve the project metadata](urn:mif:3a406a93-59a2-5d71-afb5-28c394154741)
- governs-work [Run the pre-publish checks](urn:mif:b3e6c827-f93d-5d62-be38-4fe9997f046d)
- governs-work [Regenerate the tap formulae](urn:mif:80ca91e5-ae96-5df2-890e-a1bcb72ac734)
- evidenced-by [RELEASING.md, lines 120-121](urn:mif:a4b77480-6477-57de-8143-a0e2457bb98c)
