---
id: "dfa9b9c7-b228-557a-b3c2-f761778d19b1"
type: "procedural"
created: "2026-12-30T00:00:00Z"
modified: "2026-12-30T00:00:00Z"
title: "Runbook wants a MAJOR bump for breaking changes and allows them in a MINOR bump"
summary: "Runbook wants a MAJOR bump for breaking changes and allows them in a MINOR bump. A draft taken from the sources."
namespace: "_procedural/processes"
ontology:
  '@type': "OntologyReference"
  id: "business-process"
  version: "0.4.0"
entity:
  name: "Runbook wants a MAJOR bump for breaking changes and allows them in a MINOR bump"
  entity_type: "process-exception"
  entity_id: "MIF-RS-RELEASE-X1"
  exception_kind: "exception"
  sanctioned: "unknown"
  handling: "The checklist asks to confirm a MAJOR bump; the pre-1.0 policy lets MINOR bumps include breaking changes while on `0.x.y`. The skill objects only if the user asked for a patch, so it lets a MINOR bump pass too"
  status: "draft"
  evidence_level: "quote-verified"
relationships:
- type: "exception-of"
  target: "urn:mif:8d9b451b-2320-5b38-932e-0a10961d51b7"
- type: "evidenced-by"
  target: "urn:mif:765c214b-505f-5bdb-b8df-344eef2c775f"
- type: "evidenced-by"
  target: "urn:mif:60ec0e9d-923f-55d0-8e78-1697cf9d4790"
- type: "evidenced-by"
  target: "urn:mif:933e0ea5-937c-527d-b1ff-a6eb4a146a1d"
temporal:
  validFrom: "2026-12-30T00:00:00Z"
  recordedAt: "2026-12-30T00:00:00Z"
provenance:
  sourceType: "agent_inferred"
  agent: "Claude Code with Claude Opus 5.6: five separate readers, one model; differences settled with the source"
  sourceRef: "modeled-information-format/mif-rs/blob/5fa392c29bdf4dde348ab3aab84fef58629d885c/docs/runbooks/RELEASING.md, modeled-information-format/mif-rs/blob/3c7a94a2394b04f173f407b76fc4161e009f582e/.github/skills/release/SKILL.md"
---

# Runbook wants a MAJOR bump for breaking changes and allows them in a MINOR bump

Runbook wants a MAJOR bump for breaking changes and allows them in a MINOR bump. A draft taken from the sources.

## Relationships

- exception-of [Confirm a MAJOR version bump and `BREAKING CHANGE:` in commit bodies](urn:mif:8d9b451b-2320-5b38-932e-0a10961d51b7)
- evidenced-by [RELEASING.md, line 168](urn:mif:765c214b-505f-5bdb-b8df-344eef2c775f)
- evidenced-by [RELEASING.md, lines 68-69](urn:mif:60ec0e9d-923f-55d0-8e78-1697cf9d4790)
- evidenced-by [SKILL.md, lines 132-133](urn:mif:933e0ea5-937c-527d-b1ff-a6eb4a146a1d)
