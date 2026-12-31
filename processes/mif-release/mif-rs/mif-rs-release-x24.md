---
id: "08678a16-9c43-5c0d-b59f-7ba225dd251f"
type: "procedural"
created: "2026-12-30T00:00:00Z"
modified: "2026-12-30T00:00:00Z"
title: "Skill starts over at a phase that stops because of the tag"
summary: "Skill starts over at a phase that stops because of the tag. A draft taken from the sources."
namespace: "_procedural/processes"
ontology:
  '@type': "OntologyReference"
  id: "business-process"
  version: "0.4.0"
entity:
  name: "Skill starts over at a phase that stops because of the tag"
  entity_type: "process-exception"
  entity_id: "MIF-RS-RELEASE-X24"
  exception_kind: "exception"
  sanctioned: "unknown"
  handling: "After a failed audit the release starts over at Phase 0. The audit runs only after the tag was pushed, and Phase 0 stops if the tag exists"
  status: "draft"
  evidence_level: "quote-verified"
relationships:
- type: "exception-of"
  target: "urn:mif:f3caba6a-c649-596e-8d39-557b39609247"
- type: "evidenced-by"
  target: "urn:mif:9d74f36d-82b0-5e3d-b42a-0cfe5d14fe6f"
- type: "evidenced-by"
  target: "urn:mif:c1cfe801-2cc7-56b7-99c5-5bf7bb4c23d0"
temporal:
  validFrom: "2026-12-30T00:00:00Z"
  recordedAt: "2026-12-30T00:00:00Z"
provenance:
  sourceType: "agent_inferred"
  agent: "Claude Code with Claude Opus 5.6: five separate readers, one model; differences settled with the source"
  sourceRef: "modeled-information-format/mif-rs/blob/5fa392c29bdf4dde348ab3aab84fef58629d885c/docs/runbooks/RELEASING.md, modeled-information-format/mif-rs/blob/3c7a94a2394b04f173f407b76fc4161e009f582e/.github/skills/release/SKILL.md"
---

# Skill starts over at a phase that stops because of the tag

Skill starts over at a phase that stops because of the tag. A draft taken from the sources.

## Relationships

- exception-of [Audit `Cargo.lock`](urn:mif:f3caba6a-c649-596e-8d39-557b39609247)
- evidenced-by [SKILL.md, line 254](urn:mif:9d74f36d-82b0-5e3d-b42a-0cfe5d14fe6f)
- evidenced-by [SKILL.md, line 126](urn:mif:c1cfe801-2cc7-56b7-99c5-5bf7bb4c23d0)
