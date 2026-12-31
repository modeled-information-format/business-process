---
id: "21a819c4-b73a-5c04-b2af-2913edcf7c7e"
type: "semantic"
created: "2026-12-30T00:00:00Z"
modified: "2026-12-30T00:00:00Z"
title: "User-Agent for crates.io"
summary: "Requests to crates.io shall carry a User-Agent."
namespace: "_semantic/process-rules"
ontology:
  '@type': "OntologyReference"
  id: "business-process"
  version: "0.4.0"
entity:
  name: "User-Agent for crates.io"
  entity_type: "process-rule"
  entity_id: "MIF-RS-RELEASE-R35"
  statements:
  - "Requests to crates.io shall carry a User-Agent."
  constraint_type: "technical-platform"
  hardness: "hard"
  check_method: "not-checked"
  status: "proposed"
  evidence_level: "quote-verified"
relationships:
- type: "governs-work"
  target: "urn:mif:4893b5cb-23f2-5205-975e-b158ce58b69c"
- type: "governs-work"
  target: "urn:mif:e11172c0-50ae-5fd2-ba6d-b0fd690cd743"
- type: "evidenced-by"
  target: "urn:mif:091c3463-bfae-5d04-a7cb-a26b39073a5e"
temporal:
  validFrom: "2026-12-30T00:00:00Z"
  recordedAt: "2026-12-30T00:00:00Z"
provenance:
  sourceType: "agent_inferred"
  agent: "Claude Code with Claude Opus 5.6: five separate readers, one model; differences settled with the source"
  sourceRef: "modeled-information-format/mif-rs/blob/5fa392c29bdf4dde348ab3aab84fef58629d885c/docs/runbooks/RELEASING.md, modeled-information-format/mif-rs/blob/3c7a94a2394b04f173f407b76fc4161e009f582e/.github/skills/release/SKILL.md"
---

# User-Agent for crates.io

Requests to crates.io shall carry a User-Agent.

## Relationships

- governs-work [Download each published crate](urn:mif:4893b5cb-23f2-5205-975e-b158ce58b69c)
- governs-work [Check the version of each crate on crates.io](urn:mif:e11172c0-50ae-5fd2-ba6d-b0fd690cd743)
- evidenced-by [SKILL.md, line 287](urn:mif:091c3463-bfae-5d04-a7cb-a26b39073a5e)
