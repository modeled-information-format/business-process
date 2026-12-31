---
id: "c8712adc-ab04-5b7b-9a9a-967933fbe835"
type: "procedural"
created: "2026-12-30T00:00:00Z"
modified: "2026-12-30T00:00:00Z"
title: "Is `CITATION.cff` present?"
summary: "Is `CITATION.cff` present? A draft taken from the sources."
namespace: "_procedural/processes"
ontology:
  '@type': "OntologyReference"
  id: "business-process"
  version: "0.4.0"
entity:
  name: "Is `CITATION.cff` present?"
  entity_type: "decision-point"
  entity_id: "MIF-RS-RELEASE-D10"
  gateway_kind: "exclusive"
  direction: "split"
  question: "Is `CITATION.cff` present?"
  judgment_needed: false
  outcomes:
  - label: "Yes"
    target_id: "MIF-RS-RELEASE-A22"
    condition: "`CITATION.cff` is present"
  - label: "No"
    target_id: "MIF-RS-RELEASE-A23"
    is_default: true
  status: "draft"
  evidence_level: "quote-verified"
relationships:
- type: "followed-by"
  target: "urn:mif:4a3980c8-ee3d-5165-9a58-aee9387daff2"
- type: "followed-by"
  target: "urn:mif:5120f727-f347-591d-bb50-3e1e43a15c17"
- type: "evidenced-by"
  target: "urn:mif:ba296633-7005-5b35-b1d1-434e5d6e5abb"
temporal:
  validFrom: "2026-12-30T00:00:00Z"
  recordedAt: "2026-12-30T00:00:00Z"
provenance:
  sourceType: "agent_inferred"
  agent: "Claude Code with Claude Opus 5.6: five separate readers, one model; differences settled with the source"
  sourceRef: "modeled-information-format/mif-rs/blob/5fa392c29bdf4dde348ab3aab84fef58629d885c/docs/runbooks/RELEASING.md, modeled-information-format/mif-rs/blob/3c7a94a2394b04f173f407b76fc4161e009f582e/.github/skills/release/SKILL.md"
---

# Is `CITATION.cff` present?

Is `CITATION.cff` present? A draft taken from the sources.

## Relationships

- followed-by [Update the version and the release date in `CITATION.cff`](urn:mif:4a3980c8-ee3d-5165-9a58-aee9387daff2)
- followed-by [Validate locally](urn:mif:5120f727-f347-591d-bb50-3e1e43a15c17)
- evidenced-by [SKILL.md, line 146](urn:mif:ba296633-7005-5b35-b1d1-434e5d6e5abb)
