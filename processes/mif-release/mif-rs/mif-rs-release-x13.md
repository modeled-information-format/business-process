---
id: "695bb6be-144e-51f3-85f5-3481a421c32e"
type: "procedural"
created: "2026-12-30T00:00:00Z"
modified: "2026-12-30T00:00:00Z"
title: "Release event did not trigger Homebrew"
summary: "Release event did not trigger Homebrew. A draft taken from the sources."
namespace: "_procedural/processes"
ontology:
  '@type': "OntologyReference"
  id: "business-process"
  version: "0.3.0"
entity:
  name: "Release event did not trigger Homebrew"
  entity_type: "process-exception"
  entity_id: "MIF-RS-RELEASE-X13"
  exception_kind: "exception"
  sanctioned: "unknown"
  handling: "The `workflow_run` trigger handles this"
  status: "draft"
  evidence_level: "quote-verified"
relationships:
- type: "exception-of"
  target: "urn:mif:c78e75b6-3e7d-52b5-93f9-d0d4ef30183c"
- type: "evidenced-by"
  target: "urn:mif:e8e9e32b-85bc-55f6-83a4-434889515eab"
- type: "evidenced-by"
  target: "urn:mif:e37b14ce-a805-5f32-a4c2-7448f46d89e7"
temporal:
  validFrom: "2026-12-30T00:00:00Z"
  recordedAt: "2026-12-30T00:00:00Z"
provenance:
  sourceType: "agent_inferred"
  agent: "Claude Code with Claude Opus 5.6: five separate readers, one model; differences settled with the source"
  sourceRef: "modeled-information-format/mif-rs/blob/5fa392c29bdf4dde348ab3aab84fef58629d885c/docs/runbooks/RELEASING.md, modeled-information-format/mif-rs/blob/3c7a94a2394b04f173f407b76fc4161e009f582e/.github/skills/release/SKILL.md"
---

# Release event did not trigger Homebrew

Release event did not trigger Homebrew. A draft taken from the sources.

## Relationships

- exception-of [Wait a few minutes for the Homebrew run](urn:mif:c78e75b6-3e7d-52b5-93f9-d0d4ef30183c)
- evidenced-by [SKILL.md, line 256](urn:mif:e8e9e32b-85bc-55f6-83a4-434889515eab)
- evidenced-by [SKILL.md, line 256](urn:mif:e37b14ce-a805-5f32-a4c2-7448f46d89e7)
