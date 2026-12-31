---
id: "ae789476-9370-53eb-8642-f312034b37cd"
type: "procedural"
created: "2026-12-30T00:00:00Z"
modified: "2026-12-30T00:00:00Z"
title: "Does a requested patch contain breaking changes or an MSRV bump?"
summary: "Does a requested patch contain breaking changes or an MSRV bump? A draft taken from the sources."
namespace: "_procedural/processes"
ontology:
  '@type': "OntologyReference"
  id: "business-process"
  version: "0.4.0"
entity:
  name: "Does a requested patch contain breaking changes or an MSRV bump?"
  entity_type: "decision-point"
  entity_id: "MIF-RS-RELEASE-D9"
  gateway_kind: "exclusive"
  direction: "split"
  question: "Does a requested patch contain breaking changes or an MSRV bump?"
  judgment_needed: false
  outcomes:
  - label: "Yes"
    target_id: "MIF-RS-RELEASE-A14"
    condition: "Unreleased contains breaking changes or an MSRV bump and the user asked for a patch"
  - label: "No"
    target_id: "MIF-RS-RELEASE-A15"
    is_default: true
  status: "draft"
  evidence_level: "quote-verified"
relationships:
- type: "followed-by"
  target: "urn:mif:3d46cf97-474d-549c-96e2-ec9d0a80562d"
- type: "followed-by"
  target: "urn:mif:9e8e2563-dfa0-5e73-aa7c-032a3b473301"
- type: "evidenced-by"
  target: "urn:mif:599c5c0a-6462-5116-9269-1fba05887233"
temporal:
  validFrom: "2026-12-30T00:00:00Z"
  recordedAt: "2026-12-30T00:00:00Z"
provenance:
  sourceType: "agent_inferred"
  agent: "Claude Code with Claude Opus 5.6: five separate readers, one model; differences settled with the source"
  sourceRef: "modeled-information-format/mif-rs/blob/5fa392c29bdf4dde348ab3aab84fef58629d885c/docs/runbooks/RELEASING.md, modeled-information-format/mif-rs/blob/3c7a94a2394b04f173f407b76fc4161e009f582e/.github/skills/release/SKILL.md"
---

# Does a requested patch contain breaking changes or an MSRV bump?

Does a requested patch contain breaking changes or an MSRV bump? A draft taken from the sources.

## Relationships

- followed-by [Raise the version mismatch](urn:mif:3d46cf97-474d-549c-96e2-ec9d0a80562d)
- followed-by [Branch off main](urn:mif:9e8e2563-dfa0-5e73-aa7c-032a3b473301)
- evidenced-by [SKILL.md, line 132](urn:mif:599c5c0a-6462-5116-9269-1fba05887233)
