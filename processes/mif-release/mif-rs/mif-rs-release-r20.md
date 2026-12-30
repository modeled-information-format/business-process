---
id: "948ae408-ad1d-5234-a390-93b2de528e74"
type: "semantic"
created: "2026-12-30T00:00:00Z"
modified: "2026-12-30T00:00:00Z"
title: "Trusted Publishing for every crate"
summary: "Trusted Publishing shall be configured for all 12 crates, and verified per crate on crates.io rather than inferred from publication status."
namespace: "_semantic/process-rules"
ontology:
  '@type': "OntologyReference"
  id: "business-process"
  version: "0.2.0"
entity:
  name: "Trusted Publishing for every crate"
  entity_type: "process-rule"
  entity_id: "MIF-RS-RELEASE-R20"
  statements:
  - "Trusted Publishing shall be configured for all 12 crates, and verified per crate on crates.io rather than inferred from publication status."
  constraint_type: "security"
  hardness: "soft"
  check_method: "not-checked"
  status: "proposed"
  evidence_level: "quote-verified"
relationships:
- type: "governs-work"
  target: "urn:mif:2e032910-c12e-5814-8c90-d362047d6f10"
- type: "evidenced-by"
  target: "urn:mif:6130b2a1-2efb-5a72-8a49-c7d86e74595e"
- type: "evidenced-by"
  target: "urn:mif:5b7ebbd9-5e3b-57ea-8cc6-5f13ee92aeaf"
temporal:
  validFrom: "2026-12-30T00:00:00Z"
  recordedAt: "2026-12-30T00:00:00Z"
provenance:
  sourceType: "agent_inferred"
  agent: "Claude Code with Claude Opus 5.6: five separate readers, one model; differences settled with the source"
  sourceRef: "modeled-information-format/mif-rs/blob/5fa392c29bdf4dde348ab3aab84fef58629d885c/docs/runbooks/RELEASING.md, modeled-information-format/mif-rs/blob/3c7a94a2394b04f173f407b76fc4161e009f582e/.github/skills/release/SKILL.md"
---

# Trusted Publishing for every crate

Trusted Publishing shall be configured for all 12 crates, and verified per crate on crates.io rather than inferred from publication status.

## Relationships

- governs-work [Authenticate with Trusted Publishing](urn:mif:2e032910-c12e-5814-8c90-d362047d6f10)
- evidenced-by [RELEASING.md, line 113](urn:mif:6130b2a1-2efb-5a72-8a49-c7d86e74595e)
- evidenced-by [RELEASING.md, line 113](urn:mif:5b7ebbd9-5e3b-57ea-8cc6-5f13ee92aeaf)
