---
id: "4790017f-30ac-5411-8c38-e3aa4137eaba"
type: "procedural"
created: "2026-12-30T00:00:00Z"
modified: "2026-12-30T00:00:00Z"
title: "Was the bad version on crates.io?"
summary: "Was the bad version on crates.io? A draft taken from the sources."
namespace: "_procedural/processes"
ontology:
  '@type': "OntologyReference"
  id: "business-process"
  version: "0.4.0"
entity:
  name: "Was the bad version on crates.io?"
  entity_type: "decision-point"
  entity_id: "MIF-RS-RELEASE-D20"
  gateway_kind: "exclusive"
  direction: "split"
  question: "Was the bad version on crates.io?"
  judgment_needed: false
  outcomes:
  - label: "Yes"
    target_id: "MIF-RS-RELEASE-L12"
    condition: "The bad version was on crates.io"
  - label: "No"
    target_id: "MIF-RS-RELEASE-P1"
    is_default: true
  status: "draft"
  evidence_level: "quote-verified"
relationships:
- type: "followed-by"
  target: "urn:mif:b8ce22fc-cdea-50fa-be63-09401ec6f0f2"
- type: "followed-by"
  target: "urn:mif:84114d1c-f1e4-5a16-8182-7594ca234637"
- type: "evidenced-by"
  target: "urn:mif:22aa7b97-130b-58ed-8622-d90562041b6c"
temporal:
  validFrom: "2026-12-30T00:00:00Z"
  recordedAt: "2026-12-30T00:00:00Z"
provenance:
  sourceType: "agent_inferred"
  agent: "Claude Code with Claude Opus 5.6: five separate readers, one model; differences settled with the source"
  sourceRef: "modeled-information-format/mif-rs/blob/5fa392c29bdf4dde348ab3aab84fef58629d885c/docs/runbooks/RELEASING.md, modeled-information-format/mif-rs/blob/3c7a94a2394b04f173f407b76fc4161e009f582e/.github/skills/release/SKILL.md"
---

# Was the bad version on crates.io?

Was the bad version on crates.io? A draft taken from the sources.

## Relationships

- followed-by [Yank the bad version from each affected crate](urn:mif:b8ce22fc-cdea-50fa-be63-09401ec6f0f2)
- followed-by [The tag push triggers the workflows](urn:mif:84114d1c-f1e4-5a16-8182-7594ca234637)
- evidenced-by [RELEASING.md, line 400](urn:mif:22aa7b97-130b-58ed-8622-d90562041b6c)
