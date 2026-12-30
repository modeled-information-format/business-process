---
id: "1c8eca72-b6ca-5af4-9fa3-581d69018b55"
type: "procedural"
created: "2026-12-30T00:00:00Z"
modified: "2026-12-30T00:00:00Z"
title: "Runbook wants all CI checks green, the skill the latest pipeline run"
summary: "Runbook wants all CI checks green, the skill the latest pipeline run. A draft taken from the sources."
namespace: "_procedural/processes"
ontology:
  '@type': "OntologyReference"
  id: "business-process"
  version: "0.3.0"
entity:
  name: "Runbook wants all CI checks green, the skill the latest pipeline run"
  entity_type: "process-exception"
  entity_id: "MIF-RS-RELEASE-X17"
  exception_kind: "exception"
  sanctioned: "unknown"
  handling: "RELEASING.md asks that all CI checks pass on `main`; the skill looks at the latest run of `pipeline.yml` only"
  status: "draft"
  evidence_level: "quote-verified"
relationships:
- type: "exception-of"
  target: "urn:mif:dcf8541a-fc64-5171-9786-76ad77ff5c27"
- type: "evidenced-by"
  target: "urn:mif:defbfa40-34c6-5805-aad4-f1dea5eeb95a"
- type: "evidenced-by"
  target: "urn:mif:5a60f129-173a-531d-8e47-e1d1c83e1603"
temporal:
  validFrom: "2026-12-30T00:00:00Z"
  recordedAt: "2026-12-30T00:00:00Z"
provenance:
  sourceType: "agent_inferred"
  agent: "Claude Code with Claude Opus 5.6: five separate readers, one model; differences settled with the source"
  sourceRef: "modeled-information-format/mif-rs/blob/5fa392c29bdf4dde348ab3aab84fef58629d885c/docs/runbooks/RELEASING.md, modeled-information-format/mif-rs/blob/3c7a94a2394b04f173f407b76fc4161e009f582e/.github/skills/release/SKILL.md"
---

# Runbook wants all CI checks green, the skill the latest pipeline run

Runbook wants all CI checks green, the skill the latest pipeline run. A draft taken from the sources.

## Relationships

- exception-of [Check that the latest pipeline run on main is green](urn:mif:dcf8541a-fc64-5171-9786-76ad77ff5c27)
- evidenced-by [RELEASING.md, line 136](urn:mif:defbfa40-34c6-5805-aad4-f1dea5eeb95a)
- evidenced-by [SKILL.md, lines 130-131](urn:mif:5a60f129-173a-531d-8e47-e1d1c83e1603)
