---
id: "25180d06-84bf-544e-aa42-85b31e59464e"
type: "procedural"
created: "2026-12-30T00:00:00Z"
modified: "2026-12-30T00:00:00Z"
title: "Failure of one crate blocks later crates"
summary: "Failure of one crate blocks later crates. A draft taken from the sources."
namespace: "_procedural/processes"
ontology:
  '@type': "OntologyReference"
  id: "business-process"
  version: "0.3.0"
entity:
  name: "Failure of one crate blocks later crates"
  entity_type: "process-exception"
  entity_id: "MIF-RS-RELEASE-X8"
  exception_kind: "exception"
  sanctioned: "unknown"
  handling: "The other crates' channels are not blocked, but anything published after it in the dependency order is"
  status: "draft"
  evidence_level: "quote-verified"
relationships:
- type: "exception-of"
  target: "urn:mif:ac29adf5-03ac-5c8e-9609-43da31c5feee"
- type: "evidenced-by"
  target: "urn:mif:58a2b481-ddd9-5b83-99a6-c9e01a88dee9"
temporal:
  validFrom: "2026-12-30T00:00:00Z"
  recordedAt: "2026-12-30T00:00:00Z"
provenance:
  sourceType: "agent_inferred"
  agent: "Claude Code with Claude Opus 5.6: five separate readers, one model; differences settled with the source"
  sourceRef: "modeled-information-format/mif-rs/blob/5fa392c29bdf4dde348ab3aab84fef58629d885c/docs/runbooks/RELEASING.md, modeled-information-format/mif-rs/blob/3c7a94a2394b04f173f407b76fc4161e009f582e/.github/skills/release/SKILL.md"
---

# Failure of one crate blocks later crates

Failure of one crate blocks later crates. A draft taken from the sources.

## Relationships

- exception-of [Publish the crates to crates.io](urn:mif:ac29adf5-03ac-5c8e-9609-43da31c5feee)
- evidenced-by [RELEASING.md, lines 465-467](urn:mif:58a2b481-ddd9-5b83-99a6-c9e01a88dee9)
