---
id: "1be142b7-2c9f-539a-b2f6-208cf205c74f"
type: "procedural"
created: "2026-12-30T00:00:00Z"
modified: "2026-12-30T00:00:00Z"
title: "Hotfix reaches main without a PR"
summary: "Hotfix reaches main without a PR. A draft taken from the sources."
namespace: "_procedural/processes"
ontology:
  '@type': "OntologyReference"
  id: "business-process"
  version: "0.2.0"
entity:
  name: "Hotfix reaches main without a PR"
  entity_type: "process-exception"
  entity_id: "MIF-RS-RELEASE-X20"
  exception_kind: "exception"
  sanctioned: "unknown"
  handling: "The hotfix branch is merged locally and main is pushed; the skill names required status checks on main and merges by PR"
  status: "draft"
  evidence_level: "quote-verified"
relationships:
- type: "exception-of"
  target: "urn:mif:9ff44d8c-c995-54e5-b79b-8825d3230fba"
- type: "evidenced-by"
  target: "urn:mif:66884377-1903-5cdb-b84b-0b0e12c01f0c"
- type: "evidenced-by"
  target: "urn:mif:2c0cbdc3-3024-5337-b78f-b8b4a5c10c02"
temporal:
  validFrom: "2026-12-30T00:00:00Z"
  recordedAt: "2026-12-30T00:00:00Z"
provenance:
  sourceType: "agent_inferred"
  agent: "Claude Code with Claude Opus 5.6: five separate readers, one model; differences settled with the source"
  sourceRef: "modeled-information-format/mif-rs/blob/5fa392c29bdf4dde348ab3aab84fef58629d885c/docs/runbooks/RELEASING.md, modeled-information-format/mif-rs/blob/3c7a94a2394b04f173f407b76fc4161e009f582e/.github/skills/release/SKILL.md"
---

# Hotfix reaches main without a PR

Hotfix reaches main without a PR. A draft taken from the sources.

## Relationships

- exception-of [Merge the hotfix branch into main](urn:mif:9ff44d8c-c995-54e5-b79b-8825d3230fba)
- evidenced-by [RELEASING.md, lines 393-394](urn:mif:66884377-1903-5cdb-b84b-0b0e12c01f0c)
- evidenced-by [SKILL.md, lines 159-160](urn:mif:2c0cbdc3-3024-5337-b78f-b8b4a5c10c02)
