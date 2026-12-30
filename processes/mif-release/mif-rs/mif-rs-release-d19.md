---
id: "8ebbf889-d9b4-53fd-a968-d1ab0b987e3f"
type: "procedural"
created: "2026-12-30T00:00:00Z"
modified: "2026-12-30T00:00:00Z"
title: "Which option is taken for the affected crate?"
summary: "Which option is taken for the affected crate? A draft taken from the sources."
namespace: "_procedural/processes"
ontology:
  '@type': "OntologyReference"
  id: "business-process"
  version: "0.3.0"
entity:
  name: "Which option is taken for the affected crate?"
  entity_type: "decision-point"
  entity_id: "MIF-RS-RELEASE-D19"
  gateway_kind: "exclusive"
  direction: "split"
  question: "Which option is taken for the affected crate?"
  judgment_needed: true
  outcomes:
  - label: "Yank the version"
    target_id: "MIF-RS-RELEASE-K4"
  - label: "Publish a fix"
    target_id: "MIF-RS-RELEASE-L1"
  status: "draft"
  evidence_level: "quote-verified"
relationships:
- type: "followed-by"
  target: "urn:mif:fd5a1414-21e8-5d84-9fd5-a3790fac909e"
- type: "followed-by"
  target: "urn:mif:88b25ac9-43f3-565d-9800-1115b415a6b2"
- type: "evidenced-by"
  target: "urn:mif:ff6280f7-0f62-592f-8a14-d07847bd84de"
- type: "evidenced-by"
  target: "urn:mif:3222b630-2f10-585c-89dd-54b587b8be15"
- type: "evidenced-by"
  target: "urn:mif:2fad6c76-c791-5923-b59e-92a72e07a961"
temporal:
  validFrom: "2026-12-30T00:00:00Z"
  recordedAt: "2026-12-30T00:00:00Z"
provenance:
  sourceType: "agent_inferred"
  agent: "Claude Code with Claude Opus 5.6: five separate readers, one model; differences settled with the source"
  sourceRef: "modeled-information-format/mif-rs/blob/5fa392c29bdf4dde348ab3aab84fef58629d885c/docs/runbooks/RELEASING.md, modeled-information-format/mif-rs/blob/3c7a94a2394b04f173f407b76fc4161e009f582e/.github/skills/release/SKILL.md"
---

# Which option is taken for the affected crate?

Which option is taken for the affected crate? A draft taken from the sources.

## Relationships

- followed-by [Yank the version](urn:mif:fd5a1414-21e8-5d84-9fd5-a3790fac909e)
- followed-by [Create a hotfix branch](urn:mif:88b25ac9-43f3-565d-9800-1115b415a6b2)
- evidenced-by [RELEASING.md, line 330](urn:mif:ff6280f7-0f62-592f-8a14-d07847bd84de)
- evidenced-by [RELEASING.md, line 332](urn:mif:3222b630-2f10-585c-89dd-54b587b8be15)
- evidenced-by [RELEASING.md, line 337](urn:mif:2fad6c76-c791-5923-b59e-92a72e07a961)
