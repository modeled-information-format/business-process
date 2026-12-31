---
id: "073f1237-3c40-529a-bab1-8dcd1d13f154"
type: "semantic"
created: "2026-12-30T00:00:00Z"
modified: "2026-12-30T00:00:00Z"
title: "Both dependency gates kept"
summary: "Both the cargo-deny gate and the audit gate shall be kept."
namespace: "_semantic/process-rules"
ontology:
  '@type': "OntologyReference"
  id: "business-process"
  version: "0.4.0"
entity:
  name: "Both dependency gates kept"
  entity_type: "process-rule"
  entity_id: "MIF-RS-RELEASE-R28"
  statements:
  - "Both the cargo-deny gate and the audit gate shall be kept."
  constraint_type: "security"
  hardness: "hard"
  check_method: "not-checked"
  status: "proposed"
  evidence_level: "quote-verified"
relationships:
- type: "governs-work"
  target: "urn:mif:f3caba6a-c649-596e-8d39-557b39609247"
- type: "evidenced-by"
  target: "urn:mif:d3ddcb61-d177-5a37-92f1-4a21331a8a12"
temporal:
  validFrom: "2026-12-30T00:00:00Z"
  recordedAt: "2026-12-30T00:00:00Z"
provenance:
  sourceType: "agent_inferred"
  agent: "Claude Code with Claude Opus 5.6: five separate readers, one model; differences settled with the source"
  sourceRef: "modeled-information-format/mif-rs/blob/5fa392c29bdf4dde348ab3aab84fef58629d885c/docs/runbooks/RELEASING.md, modeled-information-format/mif-rs/blob/3c7a94a2394b04f173f407b76fc4161e009f582e/.github/skills/release/SKILL.md"
---

# Both dependency gates kept

Both the cargo-deny gate and the audit gate shall be kept.

## Relationships

- governs-work [Audit `Cargo.lock`](urn:mif:f3caba6a-c649-596e-8d39-557b39609247)
- evidenced-by [SKILL.md, line 254](urn:mif:d3ddcb61-d177-5a37-92f1-4a21331a8a12)
