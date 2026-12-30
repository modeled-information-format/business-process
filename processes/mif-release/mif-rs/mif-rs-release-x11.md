---
id: "a8ac603d-ab63-5893-b09d-5954a70d4c33"
type: "procedural"
created: "2026-12-30T00:00:00Z"
modified: "2026-12-30T00:00:00Z"
title: "Cargo Audit job fails"
summary: "Cargo Audit job fails. A draft taken from the sources."
namespace: "_procedural/processes"
ontology:
  '@type': "OntologyReference"
  id: "business-process"
  version: "0.2.0"
entity:
  name: "Cargo Audit job fails"
  entity_type: "process-exception"
  entity_id: "MIF-RS-RELEASE-X11"
  exception_kind: "rework"
  sanctioned: "unknown"
  handling: "Fix the dependency via a normal PR, then start the release over at Phase 0"
  status: "draft"
  evidence_level: "quote-verified"
relationships:
- type: "exception-of"
  target: "urn:mif:f3caba6a-c649-596e-8d39-557b39609247"
- type: "evidenced-by"
  target: "urn:mif:d78a0370-578a-521d-aa69-4a00ac875f64"
- type: "evidenced-by"
  target: "urn:mif:d7430024-2e57-5216-85cb-86d3a19b1462"
temporal:
  validFrom: "2026-12-30T00:00:00Z"
  recordedAt: "2026-12-30T00:00:00Z"
provenance:
  sourceType: "agent_inferred"
  agent: "Claude Code with Claude Opus 5.6: five separate readers, one model; differences settled with the source"
  sourceRef: "modeled-information-format/mif-rs/blob/5fa392c29bdf4dde348ab3aab84fef58629d885c/docs/runbooks/RELEASING.md, modeled-information-format/mif-rs/blob/3c7a94a2394b04f173f407b76fc4161e009f582e/.github/skills/release/SKILL.md"
---

# Cargo Audit job fails

Cargo Audit job fails. A draft taken from the sources.

## Relationships

- exception-of [Audit `Cargo.lock`](urn:mif:f3caba6a-c649-596e-8d39-557b39609247)
- evidenced-by [SKILL.md, line 254](urn:mif:d78a0370-578a-521d-aa69-4a00ac875f64)
- evidenced-by [SKILL.md, line 254](urn:mif:d7430024-2e57-5216-85cb-86d3a19b1462)
