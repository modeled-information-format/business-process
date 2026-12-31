---
id: "1fa69954-e252-5828-86a0-b4d7d1a429d7"
type: "semantic"
created: "2026-12-30T00:00:00Z"
modified: "2026-12-30T00:00:00Z"
title: "Yank names the crate"
summary: "A yank shall name the crate with `-p`."
namespace: "_semantic/process-rules"
ontology:
  '@type': "OntologyReference"
  id: "business-process"
  version: "0.4.0"
entity:
  name: "Yank names the crate"
  entity_type: "process-rule"
  entity_id: "MIF-RS-RELEASE-R38"
  statements:
  - "A yank shall name the crate with `-p`."
  constraint_type: "technical-platform"
  hardness: "hard"
  check_method: "not-checked"
  status: "proposed"
  evidence_level: "quote-verified"
relationships:
- type: "governs-work"
  target: "urn:mif:fd5a1414-21e8-5d84-9fd5-a3790fac909e"
- type: "governs-work"
  target: "urn:mif:b8ce22fc-cdea-50fa-be63-09401ec6f0f2"
- type: "evidenced-by"
  target: "urn:mif:bb6637a4-87fb-57fd-a594-b93df8088c23"
temporal:
  validFrom: "2026-12-30T00:00:00Z"
  recordedAt: "2026-12-30T00:00:00Z"
provenance:
  sourceType: "agent_inferred"
  agent: "Claude Code with Claude Opus 5.6: five separate readers, one model; differences settled with the source"
  sourceRef: "modeled-information-format/mif-rs/blob/5fa392c29bdf4dde348ab3aab84fef58629d885c/docs/runbooks/RELEASING.md, modeled-information-format/mif-rs/blob/3c7a94a2394b04f173f407b76fc4161e009f582e/.github/skills/release/SKILL.md"
---

# Yank names the crate

A yank shall name the crate with `-p`.

## Relationships

- governs-work [Yank the version](urn:mif:fd5a1414-21e8-5d84-9fd5-a3790fac909e)
- governs-work [Yank the bad version from each affected crate](urn:mif:b8ce22fc-cdea-50fa-be63-09401ec6f0f2)
- evidenced-by [RELEASING.md, line 333](urn:mif:bb6637a4-87fb-57fd-a594-b93df8088c23)
