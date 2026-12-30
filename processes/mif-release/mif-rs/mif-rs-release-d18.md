---
id: "631677f5-1a0f-5928-9050-757907a902a0"
type: "procedural"
created: "2026-12-30T00:00:00Z"
modified: "2026-12-30T00:00:00Z"
title: "What is rolled back?"
summary: "What is rolled back? A draft taken from the sources."
namespace: "_procedural/processes"
ontology:
  '@type': "OntologyReference"
  id: "business-process"
  version: "0.2.0"
entity:
  name: "What is rolled back?"
  entity_type: "decision-point"
  entity_id: "MIF-RS-RELEASE-D18"
  gateway_kind: "exclusive"
  direction: "split"
  question: "What is rolled back?"
  judgment_needed: false
  outcomes:
  - label: "GitHub Release"
    target_id: "MIF-RS-RELEASE-K1"
    condition: "A GitHub Release is rolled back"
  - label: "crates.io publish"
    target_id: "MIF-RS-RELEASE-D19"
    condition: "A crates.io publish is rolled back"
  - label: "Container image"
    target_id: "MIF-RS-RELEASE-K5"
    condition: "The container image is rolled back"
  status: "draft"
  evidence_level: "quote-verified"
relationships:
- type: "followed-by"
  target: "urn:mif:8592dd1a-a80a-5c1b-a8a7-8f6becd42beb"
- type: "followed-by"
  target: "urn:mif:8ebbf889-d9b4-53fd-a968-d1ab0b987e3f"
- type: "followed-by"
  target: "urn:mif:6278b5df-c7a2-5fea-a502-2f4e0a6c7e09"
- type: "evidenced-by"
  target: "urn:mif:f84a3707-d904-5f34-8a89-9bb6a9786d22"
- type: "evidenced-by"
  target: "urn:mif:1ae70da7-8699-5362-90aa-eddbd19bf15e"
- type: "evidenced-by"
  target: "urn:mif:4d1839e0-bdab-58dd-a925-f25f5f77725d"
temporal:
  validFrom: "2026-12-30T00:00:00Z"
  recordedAt: "2026-12-30T00:00:00Z"
provenance:
  sourceType: "agent_inferred"
  agent: "Claude Code with Claude Opus 5.6: five separate readers, one model; differences settled with the source"
  sourceRef: "modeled-information-format/mif-rs/blob/5fa392c29bdf4dde348ab3aab84fef58629d885c/docs/runbooks/RELEASING.md, modeled-information-format/mif-rs/blob/3c7a94a2394b04f173f407b76fc4161e009f582e/.github/skills/release/SKILL.md"
---

# What is rolled back?

What is rolled back? A draft taken from the sources.

## Relationships

- followed-by [Delete the GitHub Release](urn:mif:8592dd1a-a80a-5c1b-a8a7-8f6becd42beb)
- followed-by [Which option is taken for the affected crate?](urn:mif:8ebbf889-d9b4-53fd-a968-d1ab0b987e3f)
- followed-by [Point users to a previous version](urn:mif:6278b5df-c7a2-5fea-a502-2f4e0a6c7e09)
- evidenced-by [RELEASING.md, line 320](urn:mif:f84a3707-d904-5f34-8a89-9bb6a9786d22)
- evidenced-by [RELEASING.md, line 328](urn:mif:1ae70da7-8699-5362-90aa-eddbd19bf15e)
- evidenced-by [RELEASING.md, line 340](urn:mif:4d1839e0-bdab-58dd-a925-f25f5f77725d)
