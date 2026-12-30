---
id: "0a8f5cb3-9a59-5724-8212-88f28bb9ba9c"
type: "semantic"
created: "2026-12-30T00:00:00Z"
modified: "2026-12-30T00:00:00Z"
title: "No attestation after a mismatch"
summary: "A crate shall not be attested when its sha256 does not match."
namespace: "_semantic/process-rules"
ontology:
  '@type': "OntologyReference"
  id: "business-process"
  version: "0.3.0"
entity:
  name: "No attestation after a mismatch"
  entity_type: "process-rule"
  entity_id: "MIF-RS-RELEASE-R44"
  statements:
  - "A crate shall not be attested when its sha256 does not match."
  constraint_type: "security"
  hardness: "hard"
  check_method: "not-checked"
  status: "proposed"
  evidence_level: "quote-verified"
relationships:
- type: "governs-work"
  target: "urn:mif:1a1c70e1-c0d8-5f77-ab71-1d4f185b3444"
- type: "evidenced-by"
  target: "urn:mif:a0058b38-e364-57b9-bb0b-db87eecebf94"
temporal:
  validFrom: "2026-12-30T00:00:00Z"
  recordedAt: "2026-12-30T00:00:00Z"
provenance:
  sourceType: "agent_inferred"
  agent: "Claude Code with Claude Opus 5.6: five separate readers, one model; differences settled with the source"
  sourceRef: "modeled-information-format/mif-rs/blob/5fa392c29bdf4dde348ab3aab84fef58629d885c/docs/runbooks/RELEASING.md, modeled-information-format/mif-rs/blob/3c7a94a2394b04f173f407b76fc4161e009f582e/.github/skills/release/SKILL.md"
---

# No attestation after a mismatch

A crate shall not be attested when its sha256 does not match.

## Relationships

- governs-work [Attest the crate provenance](urn:mif:1a1c70e1-c0d8-5f77-ab71-1d4f185b3444)
- evidenced-by [SKILL.md, line 253](urn:mif:a0058b38-e364-57b9-bb0b-db87eecebf94)
