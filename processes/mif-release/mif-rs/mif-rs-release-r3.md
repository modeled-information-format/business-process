---
id: "25f26e22-66e3-5cf2-a44a-f5253b9f5709"
type: "semantic"
created: "2026-12-30T00:00:00Z"
modified: "2026-12-30T00:00:00Z"
title: "No way past a failure"
summary: "Every phase shall end with a verification, and nobody shall proceed past a failure: it shall be fixed, or the release stopped and reported."
namespace: "_semantic/process-rules"
ontology:
  '@type': "OntologyReference"
  id: "business-process"
  version: "0.4.0"
entity:
  name: "No way past a failure"
  entity_type: "process-rule"
  entity_id: "MIF-RS-RELEASE-R3"
  statements:
  - "Every phase shall end with a verification, and nobody shall proceed past a failure: it shall be fixed, or the release stopped and reported."
  constraint_type: "organizational"
  hardness: "hard"
  check_method: "not-checked"
  status: "proposed"
  evidence_level: "quote-verified"
relationships:
- type: "governs-work"
  target: "urn:mif:1e5ba63f-0b1c-55e8-a63c-67d438fafcdd"
- type: "evidenced-by"
  target: "urn:mif:84ea5ec5-4a68-500f-a554-1802a86d1029"
temporal:
  validFrom: "2026-12-30T00:00:00Z"
  recordedAt: "2026-12-30T00:00:00Z"
provenance:
  sourceType: "agent_inferred"
  agent: "Claude Code with Claude Opus 5.6: five separate readers, one model; differences settled with the source"
  sourceRef: "modeled-information-format/mif-rs/blob/5fa392c29bdf4dde348ab3aab84fef58629d885c/docs/runbooks/RELEASING.md, modeled-information-format/mif-rs/blob/3c7a94a2394b04f173f407b76fc4161e009f582e/.github/skills/release/SKILL.md"
---

# No way past a failure

Every phase shall end with a verification, and nobody shall proceed past a failure: it shall be fixed, or the release stopped and reported.

## Relationships

- governs-work [Release mif-rs](urn:mif:1e5ba63f-0b1c-55e8-a63c-67d438fafcdd)
- evidenced-by [SKILL.md, lines 25-26](urn:mif:84ea5ec5-4a68-500f-a554-1802a86d1029)
