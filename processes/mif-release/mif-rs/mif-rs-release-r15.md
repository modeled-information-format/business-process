---
id: "7ae7fb61-223e-56cc-94f1-cfa0babdeea6"
type: "semantic"
created: "2026-12-30T00:00:00Z"
modified: "2026-12-30T00:00:00Z"
title: "Required status checks"
summary: "`CI Checks / All Checks Pass` and `pin-check / pin-check` shall pass before a merge to main."
namespace: "_semantic/process-rules"
ontology:
  '@type': "OntologyReference"
  id: "business-process"
  version: "0.3.0"
entity:
  name: "Required status checks"
  entity_type: "process-rule"
  entity_id: "MIF-RS-RELEASE-R15"
  statements:
  - "`CI Checks / All Checks Pass` and `pin-check / pin-check` shall pass before a merge to main."
  constraint_type: "organizational"
  hardness: "hard"
  check_method: "not-checked"
  status: "proposed"
  evidence_level: "quote-verified"
relationships:
- type: "governs-work"
  target: "urn:mif:a5c13fec-f06a-5445-8aed-e97d7aa15d94"
- type: "evidenced-by"
  target: "urn:mif:2c0cbdc3-3024-5337-b78f-b8b4a5c10c02"
temporal:
  validFrom: "2026-12-30T00:00:00Z"
  recordedAt: "2026-12-30T00:00:00Z"
provenance:
  sourceType: "agent_inferred"
  agent: "Claude Code with Claude Opus 5.6: five separate readers, one model; differences settled with the source"
  sourceRef: "modeled-information-format/mif-rs/blob/5fa392c29bdf4dde348ab3aab84fef58629d885c/docs/runbooks/RELEASING.md, modeled-information-format/mif-rs/blob/3c7a94a2394b04f173f407b76fc4161e009f582e/.github/skills/release/SKILL.md"
---

# Required status checks

`CI Checks / All Checks Pass` and `pin-check / pin-check` shall pass before a merge to main.

## Relationships

- governs-work [Merge the PR](urn:mif:a5c13fec-f06a-5445-8aed-e97d7aa15d94)
- evidenced-by [SKILL.md, lines 159-160](urn:mif:2c0cbdc3-3024-5337-b78f-b8b4a5c10c02)
