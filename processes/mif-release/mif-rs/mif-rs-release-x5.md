---
id: "ad547586-2b65-5d83-86c7-df74e658068f"
type: "procedural"
created: "2026-12-30T00:00:00Z"
modified: "2026-12-30T00:00:00Z"
title: "First publish of a brand-new crate"
summary: "First publish of a brand-new crate. A draft taken from the sources."
namespace: "_procedural/processes"
ontology:
  '@type': "OntologyReference"
  id: "business-process"
  version: "0.4.0"
entity:
  name: "First publish of a brand-new crate"
  entity_type: "process-exception"
  entity_id: "MIF-RS-RELEASE-X5"
  exception_kind: "exception"
  sanctioned: "unknown"
  handling: "The first publish is done manually, in dependency order, before Trusted Publishing is added for the crate"
  status: "draft"
  evidence_level: "quote-verified"
relationships:
- type: "exception-of"
  target: "urn:mif:ac29adf5-03ac-5c8e-9609-43da31c5feee"
- type: "evidenced-by"
  target: "urn:mif:80dd6d91-026d-5834-a52d-eb8b10f00fe8"
temporal:
  validFrom: "2026-12-30T00:00:00Z"
  recordedAt: "2026-12-30T00:00:00Z"
provenance:
  sourceType: "agent_inferred"
  agent: "Claude Code with Claude Opus 5.6: five separate readers, one model; differences settled with the source"
  sourceRef: "modeled-information-format/mif-rs/blob/5fa392c29bdf4dde348ab3aab84fef58629d885c/docs/runbooks/RELEASING.md, modeled-information-format/mif-rs/blob/3c7a94a2394b04f173f407b76fc4161e009f582e/.github/skills/release/SKILL.md"
---

# First publish of a brand-new crate

First publish of a brand-new crate. A draft taken from the sources.

## Relationships

- exception-of [Publish the crates to crates.io](urn:mif:ac29adf5-03ac-5c8e-9609-43da31c5feee)
- evidenced-by [RELEASING.md, line 113](urn:mif:80dd6d91-026d-5834-a52d-eb8b10f00fe8)
