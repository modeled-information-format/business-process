---
id: "eea4f777-2ec3-5950-9da6-5c663b04e638"
type: "procedural"
created: "2026-12-30T00:00:00Z"
modified: "2026-12-30T00:00:00Z"
title: "Runbook names two places for the version, the skill five files"
summary: "Runbook names two places for the version, the skill five files. A draft taken from the sources."
namespace: "_procedural/processes"
ontology:
  '@type': "OntologyReference"
  id: "business-process"
  version: "0.3.0"
entity:
  name: "Runbook names two places for the version, the skill five files"
  entity_type: "process-exception"
  entity_id: "MIF-RS-RELEASE-X21"
  exception_kind: "exception"
  sanctioned: "unknown"
  handling: "The runbook names two places, both in the root `Cargo.toml`. The skill lists five files, and says that a missing one ships inconsistent metadata"
  status: "draft"
  evidence_level: "quote-verified"
relationships:
- type: "exception-of"
  target: "urn:mif:84472e40-d878-5d01-98fa-5367fb9cb497"
- type: "evidenced-by"
  target: "urn:mif:3a40dc42-3fa9-584d-a341-7a5b7e1a7f01"
- type: "evidenced-by"
  target: "urn:mif:e18c0238-8dd8-51f7-9473-fcccc55cdcdf"
temporal:
  validFrom: "2026-12-30T00:00:00Z"
  recordedAt: "2026-12-30T00:00:00Z"
provenance:
  sourceType: "agent_inferred"
  agent: "Claude Code with Claude Opus 5.6: five separate readers, one model; differences settled with the source"
  sourceRef: "modeled-information-format/mif-rs/blob/5fa392c29bdf4dde348ab3aab84fef58629d885c/docs/runbooks/RELEASING.md, modeled-information-format/mif-rs/blob/3c7a94a2394b04f173f407b76fc4161e009f582e/.github/skills/release/SKILL.md"
---

# Runbook names two places for the version, the skill five files

Runbook names two places for the version, the skill five files. A draft taken from the sources.

## Relationships

- exception-of [Update the workspace version in `Cargo.toml`](urn:mif:84472e40-d878-5d01-98fa-5367fb9cb497)
- evidenced-by [RELEASING.md, line 87](urn:mif:3a40dc42-3fa9-584d-a341-7a5b7e1a7f01)
- evidenced-by [SKILL.md, lines 137-138](urn:mif:e18c0238-8dd8-51f7-9473-fcccc55cdcdf)
