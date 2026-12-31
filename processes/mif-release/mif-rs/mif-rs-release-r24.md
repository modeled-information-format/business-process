---
id: "a3092ba0-c749-50b5-8e06-5824180266b8"
type: "semantic"
created: "2026-12-30T00:00:00Z"
modified: "2026-12-30T00:00:00Z"
title: "Published versions skipped"
summary: "Crate versions that are already live shall be skipped, and this shall not count as an error."
namespace: "_semantic/process-rules"
ontology:
  '@type': "OntologyReference"
  id: "business-process"
  version: "0.4.0"
entity:
  name: "Published versions skipped"
  entity_type: "process-rule"
  entity_id: "MIF-RS-RELEASE-R24"
  statements:
  - "Crate versions that are already live shall be skipped, and this shall not count as an error."
  constraint_type: "technical-platform"
  hardness: "hard"
  check_method: "not-checked"
  status: "proposed"
  evidence_level: "quote-verified"
relationships:
- type: "governs-work"
  target: "urn:mif:b0101877-ff88-558c-b4b5-2ff9eb18554c"
- type: "governs-work"
  target: "urn:mif:ac29adf5-03ac-5c8e-9609-43da31c5feee"
- type: "evidenced-by"
  target: "urn:mif:87e27bdf-475d-58d7-b4e9-b5b3c9be4cdf"
temporal:
  validFrom: "2026-12-30T00:00:00Z"
  recordedAt: "2026-12-30T00:00:00Z"
provenance:
  sourceType: "agent_inferred"
  agent: "Claude Code with Claude Opus 5.6: five separate readers, one model; differences settled with the source"
  sourceRef: "modeled-information-format/mif-rs/blob/5fa392c29bdf4dde348ab3aab84fef58629d885c/docs/runbooks/RELEASING.md, modeled-information-format/mif-rs/blob/3c7a94a2394b04f173f407b76fc4161e009f582e/.github/skills/release/SKILL.md"
---

# Published versions skipped

Crate versions that are already live shall be skipped, and this shall not count as an error.

## Relationships

- governs-work [Resolve the unpublished members](urn:mif:b0101877-ff88-558c-b4b5-2ff9eb18554c)
- governs-work [Publish the crates to crates.io](urn:mif:ac29adf5-03ac-5c8e-9609-43da31c5feee)
- evidenced-by [SKILL.md, lines 207-208](urn:mif:87e27bdf-475d-58d7-b4e9-b5b3c9be4cdf)
