---
id: "08ca9850-8cce-5e1c-b675-c02d6c88d9b5"
type: "semantic"
created: "2026-12-30T00:00:00Z"
modified: "2026-12-30T00:00:00Z"
title: "Content of the final report"
summary: "The final report shall give the version, merge commit, tag, status per channel, verification results, and anything from the failure playbook that fired."
namespace: "_semantic/process-rules"
ontology:
  '@type': "OntologyReference"
  id: "business-process"
  version: "0.2.0"
entity:
  name: "Content of the final report"
  entity_type: "process-rule"
  entity_id: "MIF-RS-RELEASE-R41"
  statements:
  - "The final report shall give the version, merge commit, tag, status per channel, verification results, and anything from the failure playbook that fired."
  constraint_type: "organizational"
  hardness: "hard"
  check_method: "not-checked"
  status: "proposed"
  evidence_level: "quote-verified"
relationships:
- type: "governs-work"
  target: "urn:mif:f673142c-5ba1-528c-a906-b04afd87bade"
- type: "evidenced-by"
  target: "urn:mif:00e10c19-d285-521e-9157-0a9a5854b4bb"
- type: "evidenced-by"
  target: "urn:mif:c6ec5e49-d1f5-5421-ab20-fb576ed75ff1"
temporal:
  validFrom: "2026-12-30T00:00:00Z"
  recordedAt: "2026-12-30T00:00:00Z"
provenance:
  sourceType: "agent_inferred"
  agent: "Claude Code with Claude Opus 5.6: five separate readers, one model; differences settled with the source"
  sourceRef: "modeled-information-format/mif-rs/blob/5fa392c29bdf4dde348ab3aab84fef58629d885c/docs/runbooks/RELEASING.md, modeled-information-format/mif-rs/blob/3c7a94a2394b04f173f407b76fc4161e009f582e/.github/skills/release/SKILL.md"
---

# Content of the final report

The final report shall give the version, merge commit, tag, status per channel, verification results, and anything from the failure playbook that fired.

## Relationships

- governs-work [Summarize the release for the user](urn:mif:f673142c-5ba1-528c-a906-b04afd87bade)
- evidenced-by [SKILL.md, line 319](urn:mif:00e10c19-d285-521e-9157-0a9a5854b4bb)
- evidenced-by [SKILL.md, lines 323-324](urn:mif:c6ec5e49-d1f5-5421-ab20-fb576ed75ff1)
