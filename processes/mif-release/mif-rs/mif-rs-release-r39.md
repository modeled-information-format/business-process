---
id: "83efea5d-6373-59fd-879b-0d45fdbfbbd7"
type: "semantic"
created: "2026-12-30T00:00:00Z"
modified: "2026-12-30T00:00:00Z"
title: "Access of the Homebrew tap token"
summary: "The optional `HOMEBREW_TAP_TOKEN` shall be a fine-grained PAT with write access to `{owner}/homebrew-tap`."
namespace: "_semantic/process-rules"
ontology:
  '@type': "OntologyReference"
  id: "business-process"
  version: "0.3.0"
entity:
  name: "Access of the Homebrew tap token"
  entity_type: "process-rule"
  entity_id: "MIF-RS-RELEASE-R39"
  statements:
  - "The optional `HOMEBREW_TAP_TOKEN` shall be a fine-grained PAT with write access to `{owner}/homebrew-tap`."
  constraint_type: "security"
  hardness: "hard"
  check_method: "not-checked"
  status: "proposed"
  evidence_level: "quote-verified"
relationships:
- type: "governs-work"
  target: "urn:mif:80ca91e5-ae96-5df2-890e-a1bcb72ac734"
- type: "evidenced-by"
  target: "urn:mif:0549d935-ac4e-5dfb-98e4-64f896fdd342"
temporal:
  validFrom: "2026-12-30T00:00:00Z"
  recordedAt: "2026-12-30T00:00:00Z"
provenance:
  sourceType: "agent_inferred"
  agent: "Claude Code with Claude Opus 5.6: five separate readers, one model; differences settled with the source"
  sourceRef: "modeled-information-format/mif-rs/blob/5fa392c29bdf4dde348ab3aab84fef58629d885c/docs/runbooks/RELEASING.md, modeled-information-format/mif-rs/blob/3c7a94a2394b04f173f407b76fc4161e009f582e/.github/skills/release/SKILL.md"
---

# Access of the Homebrew tap token

The optional `HOMEBREW_TAP_TOKEN` shall be a fine-grained PAT with write access to `{owner}/homebrew-tap`.

## Relationships

- governs-work [Regenerate the tap formulae](urn:mif:80ca91e5-ae96-5df2-890e-a1bcb72ac734)
- evidenced-by [RELEASING.md, line 114](urn:mif:0549d935-ac4e-5dfb-98e4-64f896fdd342)
