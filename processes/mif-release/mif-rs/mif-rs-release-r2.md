---
id: "db54f954-c0cd-5afd-af26-0632b2a5e3dd"
type: "semantic"
created: "2026-12-30T00:00:00Z"
modified: "2026-12-30T00:00:00Z"
title: "No improvised release"
summary: "The release process shall not be improvised from memory."
namespace: "_semantic/process-rules"
ontology:
  '@type': "OntologyReference"
  id: "business-process"
  version: "0.2.0"
entity:
  name: "No improvised release"
  entity_type: "process-rule"
  entity_id: "MIF-RS-RELEASE-R2"
  statements:
  - "The release process shall not be improvised from memory."
  constraint_type: "organizational"
  hardness: "hard"
  check_method: "not-checked"
  status: "proposed"
  evidence_level: "quote-verified"
relationships:
- type: "governs-work"
  target: "urn:mif:1e5ba63f-0b1c-55e8-a63c-67d438fafcdd"
- type: "evidenced-by"
  target: "urn:mif:4ad6565e-27b6-555f-a38d-864cf7f29841"
temporal:
  validFrom: "2026-12-30T00:00:00Z"
  recordedAt: "2026-12-30T00:00:00Z"
provenance:
  sourceType: "agent_inferred"
  agent: "Claude Code with Claude Opus 5.6: five separate readers, one model; differences settled with the source"
  sourceRef: "modeled-information-format/mif-rs/blob/5fa392c29bdf4dde348ab3aab84fef58629d885c/docs/runbooks/RELEASING.md, modeled-information-format/mif-rs/blob/3c7a94a2394b04f173f407b76fc4161e009f582e/.github/skills/release/SKILL.md"
---

# No improvised release

The release process shall not be improvised from memory.

## Relationships

- governs-work [Release mif-rs](urn:mif:1e5ba63f-0b1c-55e8-a63c-67d438fafcdd)
- evidenced-by [SKILL.md, lines 15-16](urn:mif:4ad6565e-27b6-555f-a38d-864cf7f29841)
