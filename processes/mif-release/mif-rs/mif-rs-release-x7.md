---
id: "7d988072-1a28-5ac1-b82d-38e9d343be3b"
type: "procedural"
created: "2026-12-30T00:00:00Z"
modified: "2026-12-30T00:00:00Z"
title: "Crate version already exists"
summary: "Crate version already exists. A draft taken from the sources."
namespace: "_procedural/processes"
ontology:
  '@type': "OntologyReference"
  id: "business-process"
  version: "0.2.0"
entity:
  name: "Crate version already exists"
  entity_type: "process-exception"
  entity_id: "MIF-RS-RELEASE-X7"
  exception_kind: "exception"
  sanctioned: "unknown"
  handling: "Verify that the version is live, report, and move on"
  status: "draft"
  evidence_level: "quote-verified"
relationships:
- type: "exception-of"
  target: "urn:mif:ac29adf5-03ac-5c8e-9609-43da31c5feee"
- type: "evidenced-by"
  target: "urn:mif:5631cc89-8394-525a-8a1d-23c53f30c446"
- type: "evidenced-by"
  target: "urn:mif:7e50eeae-255b-590a-a050-1b2b882c0cc9"
temporal:
  validFrom: "2026-12-30T00:00:00Z"
  recordedAt: "2026-12-30T00:00:00Z"
provenance:
  sourceType: "agent_inferred"
  agent: "Claude Code with Claude Opus 5.6: five separate readers, one model; differences settled with the source"
  sourceRef: "modeled-information-format/mif-rs/blob/5fa392c29bdf4dde348ab3aab84fef58629d885c/docs/runbooks/RELEASING.md, modeled-information-format/mif-rs/blob/3c7a94a2394b04f173f407b76fc4161e009f582e/.github/skills/release/SKILL.md"
---

# Crate version already exists

Crate version already exists. A draft taken from the sources.

## Relationships

- exception-of [Publish the crates to crates.io](urn:mif:ac29adf5-03ac-5c8e-9609-43da31c5feee)
- evidenced-by [SKILL.md, line 251](urn:mif:5631cc89-8394-525a-8a1d-23c53f30c446)
- evidenced-by [SKILL.md, line 251](urn:mif:7e50eeae-255b-590a-a050-1b2b882c0cc9)
