---
id: "f0893955-f612-5d18-8841-fb9aa1ff8c87"
type: "procedural"
created: "2026-12-30T00:00:00Z"
modified: "2026-12-30T00:00:00Z"
title: "No Trusted Publishing config found"
summary: "No Trusted Publishing config found. A draft taken from the sources."
namespace: "_procedural/processes"
ontology:
  '@type': "OntologyReference"
  id: "business-process"
  version: "0.4.0"
entity:
  name: "No Trusted Publishing config found"
  entity_type: "process-exception"
  entity_id: "MIF-RS-RELEASE-X6"
  exception_kind: "exception"
  sanctioned: "unknown"
  handling: "Set up Trusted Publishing on crates.io for that crate, then run `gh workflow run publish.yml --ref v<X.Y.Z>`"
  status: "draft"
  evidence_level: "quote-verified"
relationships:
- type: "exception-of"
  target: "urn:mif:2e032910-c12e-5814-8c90-d362047d6f10"
- type: "evidenced-by"
  target: "urn:mif:401f5496-a1b2-5326-bbf3-d1522c292efb"
- type: "evidenced-by"
  target: "urn:mif:7bac9a58-d48d-593d-ad06-444c6eb8d771"
temporal:
  validFrom: "2026-12-30T00:00:00Z"
  recordedAt: "2026-12-30T00:00:00Z"
provenance:
  sourceType: "agent_inferred"
  agent: "Claude Code with Claude Opus 5.6: five separate readers, one model; differences settled with the source"
  sourceRef: "modeled-information-format/mif-rs/blob/5fa392c29bdf4dde348ab3aab84fef58629d885c/docs/runbooks/RELEASING.md, modeled-information-format/mif-rs/blob/3c7a94a2394b04f173f407b76fc4161e009f582e/.github/skills/release/SKILL.md"
---

# No Trusted Publishing config found

No Trusted Publishing config found. A draft taken from the sources.

## Relationships

- exception-of [Authenticate with Trusted Publishing](urn:mif:2e032910-c12e-5814-8c90-d362047d6f10)
- evidenced-by [SKILL.md, line 250](urn:mif:401f5496-a1b2-5326-bbf3-d1522c292efb)
- evidenced-by [SKILL.md, line 250](urn:mif:7bac9a58-d48d-593d-ad06-444c6eb8d771)
