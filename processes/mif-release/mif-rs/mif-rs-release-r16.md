---
id: "bcea0308-7612-59c6-b87a-74f7ca726b5e"
type: "semantic"
created: "2026-12-30T00:00:00Z"
modified: "2026-12-30T00:00:00Z"
title: "Aggregate gate guard"
summary: "The PR shall be monitored with the aggregate-gate guard, not with a naive all-non-pending check."
namespace: "_semantic/process-rules"
ontology:
  '@type': "OntologyReference"
  id: "business-process"
  version: "0.2.0"
entity:
  name: "Aggregate gate guard"
  entity_type: "process-rule"
  entity_id: "MIF-RS-RELEASE-R16"
  statements:
  - "The PR shall be monitored with the aggregate-gate guard, not with a naive all-non-pending check."
  constraint_type: "technical-platform"
  hardness: "hard"
  check_method: "not-checked"
  status: "proposed"
  evidence_level: "quote-verified"
relationships:
- type: "governs-work"
  target: "urn:mif:b5bc685a-d3d4-5ec3-a435-4b51bad59932"
- type: "evidenced-by"
  target: "urn:mif:fbca84b9-ba56-5435-b20d-7ace116d4e01"
temporal:
  validFrom: "2026-12-30T00:00:00Z"
  recordedAt: "2026-12-30T00:00:00Z"
provenance:
  sourceType: "agent_inferred"
  agent: "Claude Code with Claude Opus 5.6: five separate readers, one model; differences settled with the source"
  sourceRef: "modeled-information-format/mif-rs/blob/5fa392c29bdf4dde348ab3aab84fef58629d885c/docs/runbooks/RELEASING.md, modeled-information-format/mif-rs/blob/3c7a94a2394b04f173f407b76fc4161e009f582e/.github/skills/release/SKILL.md"
---

# Aggregate gate guard

The PR shall be monitored with the aggregate-gate guard, not with a naive all-non-pending check.

## Relationships

- governs-work [Monitor the PR](urn:mif:b5bc685a-d3d4-5ec3-a435-4b51bad59932)
- evidenced-by [SKILL.md, lines 160-161](urn:mif:fbca84b9-ba56-5435-b20d-7ace116d4e01)
