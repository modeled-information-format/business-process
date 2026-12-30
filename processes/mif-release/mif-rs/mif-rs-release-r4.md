---
id: "bbe3fd1e-ab74-52db-86dd-0025ccc06ec5"
type: "semantic"
created: "2026-12-30T00:00:00Z"
modified: "2026-12-30T00:00:00Z"
title: "One shared version"
summary: "Every publishable crate shall ship together at the same version number."
namespace: "_semantic/process-rules"
ontology:
  '@type': "OntologyReference"
  id: "business-process"
  version: "0.3.0"
entity:
  name: "One shared version"
  entity_type: "process-rule"
  entity_id: "MIF-RS-RELEASE-R4"
  statements:
  - "Every publishable crate shall ship together at the same version number."
  constraint_type: "organizational"
  hardness: "hard"
  check_method: "not-checked"
  status: "proposed"
  evidence_level: "quote-verified"
relationships:
- type: "governs-work"
  target: "urn:mif:84472e40-d878-5d01-98fa-5367fb9cb497"
- type: "governs-work"
  target: "urn:mif:ac29adf5-03ac-5c8e-9609-43da31c5feee"
- type: "evidenced-by"
  target: "urn:mif:e0ca4a89-73f1-58cf-bb0e-214c7941d8cf"
- type: "evidenced-by"
  target: "urn:mif:fda337f5-efab-5214-b40f-cc75aed256d4"
temporal:
  validFrom: "2026-12-30T00:00:00Z"
  recordedAt: "2026-12-30T00:00:00Z"
provenance:
  sourceType: "agent_inferred"
  agent: "Claude Code with Claude Opus 5.6: five separate readers, one model; differences settled with the source"
  sourceRef: "modeled-information-format/mif-rs/blob/5fa392c29bdf4dde348ab3aab84fef58629d885c/docs/runbooks/RELEASING.md, modeled-information-format/mif-rs/blob/3c7a94a2394b04f173f407b76fc4161e009f582e/.github/skills/release/SKILL.md"
---

# One shared version

Every publishable crate shall ship together at the same version number.

## Relationships

- governs-work [Update the workspace version in `Cargo.toml`](urn:mif:84472e40-d878-5d01-98fa-5367fb9cb497)
- governs-work [Publish the crates to crates.io](urn:mif:ac29adf5-03ac-5c8e-9609-43da31c5feee)
- evidenced-by [SKILL.md, lines 32-33](urn:mif:e0ca4a89-73f1-58cf-bb0e-214c7941d8cf)
- evidenced-by [RELEASING.md, line 58](urn:mif:fda337f5-efab-5214-b40f-cc75aed256d4)
