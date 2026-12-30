---
id: "65c50216-9994-5b8e-b209-880a40ef130a"
type: "procedural"
created: "2026-12-30T00:00:00Z"
modified: "2026-12-30T00:00:00Z"
title: "Is the Homebrew chain armed?"
summary: "Is the Homebrew chain armed? A draft taken from the sources."
namespace: "_procedural/processes"
ontology:
  '@type': "OntologyReference"
  id: "business-process"
  version: "0.3.0"
entity:
  name: "Is the Homebrew chain armed?"
  entity_type: "decision-point"
  entity_id: "MIF-RS-RELEASE-D14"
  gateway_kind: "exclusive"
  direction: "split"
  question: "Is the Homebrew chain armed?"
  judgment_needed: false
  outcomes:
  - label: "Yes"
    target_id: "MIF-RS-RELEASE-W2"
    condition: "The workflow is enabled and the tap repo exists"
  - label: "No"
    target_id: "MIF-RS-RELEASE-H3"
    condition: "Either check fails"
  status: "draft"
  evidence_level: "quote-verified"
relationships:
- type: "followed-by"
  target: "urn:mif:c78e75b6-3e7d-52b5-93f9-d0d4ef30183c"
- type: "followed-by"
  target: "urn:mif:9fbed31d-92a8-5b77-a5fc-e797bb9c4bd4"
- type: "evidenced-by"
  target: "urn:mif:55b8d651-d6a8-5471-a36d-bdbd98ebd660"
- type: "evidenced-by"
  target: "urn:mif:67f02f00-0d0f-5b83-afd5-ef6e03a87a81"
- type: "evidenced-by"
  target: "urn:mif:c0111316-2a8a-584c-9df4-e38a1291813e"
temporal:
  validFrom: "2026-12-30T00:00:00Z"
  recordedAt: "2026-12-30T00:00:00Z"
provenance:
  sourceType: "agent_inferred"
  agent: "Claude Code with Claude Opus 5.6: five separate readers, one model; differences settled with the source"
  sourceRef: "modeled-information-format/mif-rs/blob/5fa392c29bdf4dde348ab3aab84fef58629d885c/docs/runbooks/RELEASING.md, modeled-information-format/mif-rs/blob/3c7a94a2394b04f173f407b76fc4161e009f582e/.github/skills/release/SKILL.md"
---

# Is the Homebrew chain armed?

Is the Homebrew chain armed? A draft taken from the sources.

## Relationships

- followed-by [Wait a few minutes for the Homebrew run](urn:mif:c78e75b6-3e7d-52b5-93f9-d0d4ef30183c)
- followed-by [Record that Homebrew is skipped](urn:mif:9fbed31d-92a8-5b77-a5fc-e797bb9c4bd4)
- evidenced-by [SKILL.md, line 225](urn:mif:55b8d651-d6a8-5471-a36d-bdbd98ebd660)
- evidenced-by [SKILL.md, line 232](urn:mif:67f02f00-0d0f-5b83-afd5-ef6e03a87a81)
- evidenced-by [RELEASING.md, line 208](urn:mif:c0111316-2a8a-584c-9df4-e38a1291813e)
