---
id: "0de7b05f-a15c-5ebf-990a-98baa7e7d74e"
type: "semantic"
created: "2026-12-30T00:00:00Z"
modified: "2026-12-30T00:00:00Z"
title: "Semantic versioning"
summary: "A breaking API change in any published crate shall bump MAJOR, a backward-compatible new feature MINOR, and a backward-compatible bug fix PATCH."
namespace: "_semantic/process-rules"
ontology:
  '@type': "OntologyReference"
  id: "business-process"
  version: "0.2.0"
entity:
  name: "Semantic versioning"
  entity_type: "process-rule"
  entity_id: "MIF-RS-RELEASE-R8"
  statements:
  - "A breaking API change in any published crate shall bump MAJOR, a backward-compatible new feature MINOR, and a backward-compatible bug fix PATCH."
  constraint_type: "organizational"
  hardness: "hard"
  check_method: "not-checked"
  status: "proposed"
  evidence_level: "quote-verified"
relationships:
- type: "governs-work"
  target: "urn:mif:2398d54a-170c-5d65-b4a5-a96f311803de"
- type: "governs-work"
  target: "urn:mif:84472e40-d878-5d01-98fa-5367fb9cb497"
- type: "evidenced-by"
  target: "urn:mif:bb3b678e-8f05-5774-adf5-73c0fd01f5f7"
- type: "evidenced-by"
  target: "urn:mif:b67ba6d0-9310-5cbc-9c77-1ce9303375fc"
- type: "evidenced-by"
  target: "urn:mif:97c07dd6-8125-5343-bc4f-6fadf1b92a70"
- type: "evidenced-by"
  target: "urn:mif:7d070aeb-982a-5133-9d74-28af0cb7d0a8"
temporal:
  validFrom: "2026-12-30T00:00:00Z"
  recordedAt: "2026-12-30T00:00:00Z"
provenance:
  sourceType: "agent_inferred"
  agent: "Claude Code with Claude Opus 5.6: five separate readers, one model; differences settled with the source"
  sourceRef: "modeled-information-format/mif-rs/blob/5fa392c29bdf4dde348ab3aab84fef58629d885c/docs/runbooks/RELEASING.md, modeled-information-format/mif-rs/blob/3c7a94a2394b04f173f407b76fc4161e009f582e/.github/skills/release/SKILL.md"
---

# Semantic versioning

A breaking API change in any published crate shall bump MAJOR, a backward-compatible new feature MINOR, and a backward-compatible bug fix PATCH.

## Relationships

- governs-work [What is the argument?](urn:mif:2398d54a-170c-5d65-b4a5-a96f311803de)
- governs-work [Update the workspace version in `Cargo.toml`](urn:mif:84472e40-d878-5d01-98fa-5367fb9cb497)
- evidenced-by [RELEASING.md, lines 59-60](urn:mif:bb3b678e-8f05-5774-adf5-73c0fd01f5f7)
- evidenced-by [RELEASING.md, line 64](urn:mif:b67ba6d0-9310-5cbc-9c77-1ce9303375fc)
- evidenced-by [RELEASING.md, line 65](urn:mif:97c07dd6-8125-5343-bc4f-6fadf1b92a70)
- evidenced-by [RELEASING.md, line 66](urn:mif:7d070aeb-982a-5133-9d74-28af0cb7d0a8)
