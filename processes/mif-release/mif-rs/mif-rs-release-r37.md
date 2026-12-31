---
id: "c44e4212-c5dc-5df1-840b-f5da3c4c2898"
type: "semantic"
created: "2026-12-30T00:00:00Z"
modified: "2026-12-30T00:00:00Z"
title: "Images immutable by tag"
summary: "GHCR images shall be immutable by tag."
namespace: "_semantic/process-rules"
ontology:
  '@type': "OntologyReference"
  id: "business-process"
  version: "0.4.0"
entity:
  name: "Images immutable by tag"
  entity_type: "process-rule"
  entity_id: "MIF-RS-RELEASE-R37"
  statements:
  - "GHCR images shall be immutable by tag."
  constraint_type: "technical-platform"
  hardness: "hard"
  check_method: "not-checked"
  status: "proposed"
  evidence_level: "quote-verified"
relationships:
- type: "governs-work"
  target: "urn:mif:6278b5df-c7a2-5fea-a502-2f4e0a6c7e09"
- type: "governs-work"
  target: "urn:mif:5a76088f-31ac-5c18-a8f2-f2e07107fe6e"
- type: "governs-work"
  target: "urn:mif:0c6be3ff-eead-57e7-9afc-56bc1e3a10c1"
- type: "evidenced-by"
  target: "urn:mif:b44e9217-9f2d-5367-9dc8-7b6ed833462f"
temporal:
  validFrom: "2026-12-30T00:00:00Z"
  recordedAt: "2026-12-30T00:00:00Z"
provenance:
  sourceType: "agent_inferred"
  agent: "Claude Code with Claude Opus 5.6: five separate readers, one model; differences settled with the source"
  sourceRef: "modeled-information-format/mif-rs/blob/5fa392c29bdf4dde348ab3aab84fef58629d885c/docs/runbooks/RELEASING.md, modeled-information-format/mif-rs/blob/3c7a94a2394b04f173f407b76fc4161e009f582e/.github/skills/release/SKILL.md"
---

# Images immutable by tag

GHCR images shall be immutable by tag.

## Relationships

- governs-work [Point users to a previous version](urn:mif:6278b5df-c7a2-5fea-a502-2f4e0a6c7e09)
- governs-work [Delete the package version](urn:mif:5a76088f-31ac-5c18-a8f2-f2e07107fe6e)
- governs-work [Re-tag `latest` to the previous good version](urn:mif:0c6be3ff-eead-57e7-9afc-56bc1e3a10c1)
- evidenced-by [RELEASING.md, line 342](urn:mif:b44e9217-9f2d-5367-9dc8-7b6ed833462f)
