---
id: "7704611f-e8b1-5033-a6fa-0b53b7fdfff0"
type: "procedural"
created: "2026-12-30T00:00:00Z"
modified: "2026-12-30T00:00:00Z"
title: "Crate sha256 mismatch"
summary: "Crate sha256 mismatch. A draft taken from the sources."
namespace: "_procedural/processes"
ontology:
  '@type': "OntologyReference"
  id: "business-process"
  version: "0.3.0"
entity:
  name: "Crate sha256 mismatch"
  entity_type: "process-exception"
  entity_id: "MIF-RS-RELEASE-X10"
  exception_kind: "exception"
  sanctioned: "unknown"
  handling: "Hard stop: do not attest, investigate before anything else, and report which crates mismatched"
  status: "draft"
  evidence_level: "quote-verified"
relationships:
- type: "exception-of"
  target: "urn:mif:5eb8c599-ca7f-505b-bf7a-ae5fca03a588"
- type: "evidenced-by"
  target: "urn:mif:d40e113c-942c-53ec-8cc3-7207f78822f2"
- type: "evidenced-by"
  target: "urn:mif:9b357734-f5ec-5dab-bd2d-1fde53d4fb06"
temporal:
  validFrom: "2026-12-30T00:00:00Z"
  recordedAt: "2026-12-30T00:00:00Z"
provenance:
  sourceType: "agent_inferred"
  agent: "Claude Code with Claude Opus 5.6: five separate readers, one model; differences settled with the source"
  sourceRef: "modeled-information-format/mif-rs/blob/5fa392c29bdf4dde348ab3aab84fef58629d885c/docs/runbooks/RELEASING.md, modeled-information-format/mif-rs/blob/3c7a94a2394b04f173f407b76fc4161e009f582e/.github/skills/release/SKILL.md"
---

# Crate sha256 mismatch

Crate sha256 mismatch. A draft taken from the sources.

## Relationships

- exception-of [Compare each crate with the local package](urn:mif:5eb8c599-ca7f-505b-bf7a-ae5fca03a588)
- evidenced-by [SKILL.md, line 253](urn:mif:d40e113c-942c-53ec-8cc3-7207f78822f2)
- evidenced-by [SKILL.md, line 253](urn:mif:9b357734-f5ec-5dab-bd2d-1fde53d4fb06)
