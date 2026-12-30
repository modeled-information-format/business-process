---
id: "b486369a-2bc9-5d24-8368-c774f1aeda8e"
type: "procedural"
created: "2026-12-30T00:00:00Z"
modified: "2026-12-30T00:00:00Z"
title: "Are the required checks green?"
summary: "Are the required checks green? A draft taken from the sources."
namespace: "_procedural/processes"
ontology:
  '@type': "OntologyReference"
  id: "business-process"
  version: "0.3.0"
entity:
  name: "Are the required checks green?"
  entity_type: "decision-point"
  entity_id: "MIF-RS-RELEASE-D12"
  gateway_kind: "exclusive"
  direction: "split"
  question: "Are the required checks green?"
  judgment_needed: false
  outcomes:
  - label: "Yes"
    target_id: "MIF-RS-RELEASE-A33"
    condition: "The checks are green"
  - label: "No"
    target_id: "MIF-RS-RELEASE-D13"
    is_default: true
  status: "draft"
  evidence_level: "quote-verified"
relationships:
- type: "followed-by"
  target: "urn:mif:a5c13fec-f06a-5445-8aed-e97d7aa15d94"
- type: "followed-by"
  target: "urn:mif:76890563-bb68-52cd-8b02-bf0b4eece1a6"
- type: "evidenced-by"
  target: "urn:mif:6c5b2067-03a2-58c4-be9b-ab4c56d33096"
- type: "evidenced-by"
  target: "urn:mif:53c7bc8d-4c0d-5951-a92d-5fc8c562ca6d"
temporal:
  validFrom: "2026-12-30T00:00:00Z"
  recordedAt: "2026-12-30T00:00:00Z"
provenance:
  sourceType: "agent_inferred"
  agent: "Claude Code with Claude Opus 5.6: five separate readers, one model; differences settled with the source"
  sourceRef: "modeled-information-format/mif-rs/blob/5fa392c29bdf4dde348ab3aab84fef58629d885c/docs/runbooks/RELEASING.md, modeled-information-format/mif-rs/blob/3c7a94a2394b04f173f407b76fc4161e009f582e/.github/skills/release/SKILL.md"
---

# Are the required checks green?

Are the required checks green? A draft taken from the sources.

## Relationships

- followed-by [Merge the PR](urn:mif:a5c13fec-f06a-5445-8aed-e97d7aa15d94)
- followed-by [Is the failure fixed, or does the release stop?](urn:mif:76890563-bb68-52cd-8b02-bf0b4eece1a6)
- evidenced-by [SKILL.md, line 171](urn:mif:6c5b2067-03a2-58c4-be9b-ab4c56d33096)
- evidenced-by [SKILL.md, line 159](urn:mif:53c7bc8d-4c0d-5951-a92d-5fc8c562ca6d)
