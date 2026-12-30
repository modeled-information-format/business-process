---
id: "08a40687-bcc8-53db-b5da-69230b43e49d"
type: "semantic"
created: "2026-12-30T00:00:00Z"
modified: "2026-12-30T00:00:00Z"
title: "Lock file never edited by hand"
summary: "`Cargo.lock` shall never be edited by hand."
namespace: "_semantic/process-rules"
ontology:
  '@type': "OntologyReference"
  id: "business-process"
  version: "0.3.0"
entity:
  name: "Lock file never edited by hand"
  entity_type: "process-rule"
  entity_id: "MIF-RS-RELEASE-R10"
  statements:
  - "`Cargo.lock` shall never be edited by hand."
  constraint_type: "technical-platform"
  hardness: "hard"
  check_method: "not-checked"
  status: "proposed"
  evidence_level: "quote-verified"
relationships:
- type: "governs-work"
  target: "urn:mif:9d4df583-ab90-5196-a96f-323cfc8283c1"
- type: "evidenced-by"
  target: "urn:mif:cc876b64-3869-53c1-9181-23bac53be771"
- type: "evidenced-by"
  target: "urn:mif:60c6348e-95e6-53ad-8a84-4d087dd01743"
temporal:
  validFrom: "2026-12-30T00:00:00Z"
  recordedAt: "2026-12-30T00:00:00Z"
provenance:
  sourceType: "agent_inferred"
  agent: "Claude Code with Claude Opus 5.6: five separate readers, one model; differences settled with the source"
  sourceRef: "modeled-information-format/mif-rs/blob/5fa392c29bdf4dde348ab3aab84fef58629d885c/docs/runbooks/RELEASING.md, modeled-information-format/mif-rs/blob/3c7a94a2394b04f173f407b76fc4161e009f582e/.github/skills/release/SKILL.md"
---

# Lock file never edited by hand

`Cargo.lock` shall never be edited by hand.

## Relationships

- governs-work [Regenerate `Cargo.lock`](urn:mif:9d4df583-ab90-5196-a96f-323cfc8283c1)
- evidenced-by [SKILL.md, line 143](urn:mif:cc876b64-3869-53c1-9181-23bac53be771)
- evidenced-by [RELEASING.md, line 172](urn:mif:60c6348e-95e6-53ad-8a84-4d087dd01743)
