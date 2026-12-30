---
id: "38740ec1-7346-5956-9e36-f6807402fb08"
type: "semantic"
created: "2026-12-30T00:00:00Z"
modified: "2026-12-30T00:00:00Z"
title: "Unpublishable crates left out"
summary: "A crate with `publish = false` shall be excluded from `cargo publish --workspace` and from Homebrew updates."
namespace: "_semantic/process-rules"
ontology:
  '@type': "OntologyReference"
  id: "business-process"
  version: "0.2.0"
entity:
  name: "Unpublishable crates left out"
  entity_type: "process-rule"
  entity_id: "MIF-RS-RELEASE-R22"
  statements:
  - "A crate with `publish = false` shall be excluded from `cargo publish --workspace` and from Homebrew updates."
  constraint_type: "technical-platform"
  hardness: "hard"
  check_method: "not-checked"
  status: "proposed"
  evidence_level: "quote-verified"
relationships:
- type: "governs-work"
  target: "urn:mif:ac29adf5-03ac-5c8e-9609-43da31c5feee"
- type: "governs-work"
  target: "urn:mif:80ca91e5-ae96-5df2-890e-a1bcb72ac734"
- type: "evidenced-by"
  target: "urn:mif:ad34a923-5e43-5e07-9383-f58d518f19e9"
temporal:
  validFrom: "2026-12-30T00:00:00Z"
  recordedAt: "2026-12-30T00:00:00Z"
provenance:
  sourceType: "agent_inferred"
  agent: "Claude Code with Claude Opus 5.6: five separate readers, one model; differences settled with the source"
  sourceRef: "modeled-information-format/mif-rs/blob/5fa392c29bdf4dde348ab3aab84fef58629d885c/docs/runbooks/RELEASING.md, modeled-information-format/mif-rs/blob/3c7a94a2394b04f173f407b76fc4161e009f582e/.github/skills/release/SKILL.md"
---

# Unpublishable crates left out

A crate with `publish = false` shall be excluded from `cargo publish --workspace` and from Homebrew updates.

## Relationships

- governs-work [Publish the crates to crates.io](urn:mif:ac29adf5-03ac-5c8e-9609-43da31c5feee)
- governs-work [Regenerate the tap formulae](urn:mif:80ca91e5-ae96-5df2-890e-a1bcb72ac734)
- evidenced-by [SKILL.md, lines 94-95](urn:mif:ad34a923-5e43-5e07-9383-f58d518f19e9)
