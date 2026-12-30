---
id: "bffd6ced-488e-56f7-907e-ce78788b5394"
type: "procedural"
created: "2026-12-30T00:00:00Z"
modified: "2026-12-30T00:00:00Z"
title: "Runbook and skill differ on when a release is done"
summary: "Runbook and skill differ on when a release is done. A draft taken from the sources."
namespace: "_procedural/processes"
ontology:
  '@type': "OntologyReference"
  id: "business-process"
  version: "0.2.0"
entity:
  name: "Runbook and skill differ on when a release is done"
  entity_type: "process-exception"
  entity_id: "MIF-RS-RELEASE-X23"
  exception_kind: "exception"
  sanctioned: "unknown"
  handling: "For the skill, the check of the attestations is the acceptance test. For the runbook, a release is complete when every checkbox passes, also the test installation, which the skill does not have"
  status: "draft"
  evidence_level: "quote-verified"
relationships:
- type: "exception-of"
  target: "urn:mif:f673142c-5ba1-528c-a906-b04afd87bade"
- type: "evidenced-by"
  target: "urn:mif:4883da2d-9046-5d4f-a32c-d1991646aa92"
- type: "evidenced-by"
  target: "urn:mif:6cafbfed-211d-5853-bbe3-c9f4a26c365e"
- type: "evidenced-by"
  target: "urn:mif:e4e01fcb-ada2-568d-8c21-5ceee546244c"
temporal:
  validFrom: "2026-12-30T00:00:00Z"
  recordedAt: "2026-12-30T00:00:00Z"
provenance:
  sourceType: "agent_inferred"
  agent: "Claude Code with Claude Opus 5.6: five separate readers, one model; differences settled with the source"
  sourceRef: "modeled-information-format/mif-rs/blob/5fa392c29bdf4dde348ab3aab84fef58629d885c/docs/runbooks/RELEASING.md, modeled-information-format/mif-rs/blob/3c7a94a2394b04f173f407b76fc4161e009f582e/.github/skills/release/SKILL.md"
---

# Runbook and skill differ on when a release is done

Runbook and skill differ on when a release is done. A draft taken from the sources.

## Relationships

- exception-of [Summarize the release for the user](urn:mif:f673142c-5ba1-528c-a906-b04afd87bade)
- evidenced-by [RELEASING.md, lines 496-497](urn:mif:4883da2d-9046-5d4f-a32c-d1991646aa92)
- evidenced-by [RELEASING.md, line 304](urn:mif:6cafbfed-211d-5853-bbe3-c9f4a26c365e)
- evidenced-by [SKILL.md, line 261](urn:mif:e4e01fcb-ada2-568d-8c21-5ceee546244c)
