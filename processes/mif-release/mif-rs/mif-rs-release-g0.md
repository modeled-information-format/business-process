---
id: "20f42be4-1672-570c-a243-ddfed1784c86"
type: "procedural"
created: "2026-12-30T00:00:00Z"
modified: "2026-12-30T00:00:00Z"
title: "Does any member have a `[[bin]]` target?"
summary: "Does any member have a `[[bin]]` target? A draft taken from the sources."
namespace: "_procedural/processes"
ontology:
  '@type': "OntologyReference"
  id: "business-process"
  version: "0.2.0"
entity:
  name: "Does any member have a `[[bin]]` target?"
  entity_type: "decision-point"
  entity_id: "MIF-RS-RELEASE-G0"
  gateway_kind: "exclusive"
  direction: "split"
  question: "Does any member have a `[[bin]]` target?"
  judgment_needed: false
  outcomes:
  - label: "Yes"
    target_id: "MIF-RS-RELEASE-G1"
    condition: "Any member has a `[[bin]]` target"
  - label: "No"
    target_id: "MIF-RS-RELEASE-GM"
    is_default: true
  status: "draft"
  evidence_level: "quote-verified"
relationships:
- type: "followed-by"
  target: "urn:mif:1a066564-4df3-550e-8660-e57363de862b"
- type: "followed-by"
  target: "urn:mif:c76e7045-e8f3-5ddd-ab13-79c4a81cc40c"
- type: "evidenced-by"
  target: "urn:mif:bac02b8c-8692-5d91-96bb-efbc3947036d"
- type: "evidenced-by"
  target: "urn:mif:d61767a2-60bd-5e44-af43-df983dac2bf1"
temporal:
  validFrom: "2026-12-30T00:00:00Z"
  recordedAt: "2026-12-30T00:00:00Z"
provenance:
  sourceType: "agent_inferred"
  agent: "Claude Code with Claude Opus 5.6: five separate readers, one model; differences settled with the source"
  sourceRef: "modeled-information-format/mif-rs/blob/5fa392c29bdf4dde348ab3aab84fef58629d885c/docs/runbooks/RELEASING.md, modeled-information-format/mif-rs/blob/3c7a94a2394b04f173f407b76fc4161e009f582e/.github/skills/release/SKILL.md"
---

# Does any member have a `[[bin]]` target?

Does any member have a `[[bin]]` target? A draft taken from the sources.

## Relationships

- followed-by [Build and push one container image per binary crate](urn:mif:1a066564-4df3-550e-8660-e57363de862b)
- followed-by [Container chain finished or not run](urn:mif:c76e7045-e8f3-5ddd-ab13-79c4a81cc40c)
- evidenced-by [SKILL.md, lines 100-101](urn:mif:bac02b8c-8692-5d91-96bb-efbc3947036d)
- evidenced-by [SKILL.md, line 101](urn:mif:d61767a2-60bd-5e44-af43-df983dac2bf1)
