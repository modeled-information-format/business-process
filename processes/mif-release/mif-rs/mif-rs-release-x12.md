---
id: "f0697839-fd89-59a0-9611-b3c4b2b165fd"
type: "procedural"
created: "2026-12-30T00:00:00Z"
modified: "2026-12-30T00:00:00Z"
title: "A build leg fails"
summary: "A build leg fails. A draft taken from the sources."
namespace: "_procedural/processes"
ontology:
  '@type': "OntologyReference"
  id: "business-process"
  version: "0.2.0"
entity:
  name: "A build leg fails"
  entity_type: "process-exception"
  entity_id: "MIF-RS-RELEASE-X12"
  exception_kind: "exception"
  sanctioned: "unknown"
  handling: "Report which specific (bin, platform) cell failed"
  status: "draft"
  evidence_level: "quote-verified"
relationships:
- type: "exception-of"
  target: "urn:mif:7c7d252f-98d2-5543-b737-27e955a2f2b8"
- type: "evidenced-by"
  target: "urn:mif:faafeb1f-d310-53b5-88e3-2e6215bd8995"
- type: "evidenced-by"
  target: "urn:mif:d0d7b3b1-33ca-5033-ab80-bf75503f37a6"
temporal:
  validFrom: "2026-12-30T00:00:00Z"
  recordedAt: "2026-12-30T00:00:00Z"
provenance:
  sourceType: "agent_inferred"
  agent: "Claude Code with Claude Opus 5.6: five separate readers, one model; differences settled with the source"
  sourceRef: "modeled-information-format/mif-rs/blob/5fa392c29bdf4dde348ab3aab84fef58629d885c/docs/runbooks/RELEASING.md, modeled-information-format/mif-rs/blob/3c7a94a2394b04f173f407b76fc4161e009f582e/.github/skills/release/SKILL.md"
---

# A build leg fails

A build leg fails. A draft taken from the sources.

## Relationships

- exception-of [Build every binary crate across 5 platforms](urn:mif:7c7d252f-98d2-5543-b737-27e955a2f2b8)
- evidenced-by [SKILL.md, line 255](urn:mif:faafeb1f-d310-53b5-88e3-2e6215bd8995)
- evidenced-by [SKILL.md, line 255](urn:mif:d0d7b3b1-33ca-5033-ab80-bf75503f37a6)
