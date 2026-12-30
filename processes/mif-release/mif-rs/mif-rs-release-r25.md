---
id: "cfa0f98b-16c3-58c7-9c4b-7858d967afd3"
type: "semantic"
created: "2026-12-30T00:00:00Z"
modified: "2026-12-30T00:00:00Z"
title: "Dependency order"
summary: "The crates shall be published in dependency order."
namespace: "_semantic/process-rules"
ontology:
  '@type': "OntologyReference"
  id: "business-process"
  version: "0.2.0"
entity:
  name: "Dependency order"
  entity_type: "process-rule"
  entity_id: "MIF-RS-RELEASE-R25"
  statements:
  - "The crates shall be published in dependency order."
  constraint_type: "technical-platform"
  hardness: "hard"
  check_method: "not-checked"
  status: "proposed"
  evidence_level: "quote-verified"
relationships:
- type: "governs-work"
  target: "urn:mif:ac29adf5-03ac-5c8e-9609-43da31c5feee"
- type: "evidenced-by"
  target: "urn:mif:694ae44f-feef-57c3-a401-10bb5c80fb71"
temporal:
  validFrom: "2026-12-30T00:00:00Z"
  recordedAt: "2026-12-30T00:00:00Z"
provenance:
  sourceType: "agent_inferred"
  agent: "Claude Code with Claude Opus 5.6: five separate readers, one model; differences settled with the source"
  sourceRef: "modeled-information-format/mif-rs/blob/5fa392c29bdf4dde348ab3aab84fef58629d885c/docs/runbooks/RELEASING.md, modeled-information-format/mif-rs/blob/3c7a94a2394b04f173f407b76fc4161e009f582e/.github/skills/release/SKILL.md"
---

# Dependency order

The crates shall be published in dependency order.

## Relationships

- governs-work [Publish the crates to crates.io](urn:mif:ac29adf5-03ac-5c8e-9609-43da31c5feee)
- evidenced-by [RELEASING.md, line 203](urn:mif:694ae44f-feef-57c3-a401-10bb5c80fb71)
