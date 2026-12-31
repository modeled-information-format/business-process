---
id: "2c71f95a-6bee-5f9e-ba01-66fd794cddeb"
type: "semantic"
created: "2026-12-30T00:00:00Z"
modified: "2026-12-30T00:00:00Z"
title: "Fail-closed verification"
summary: "Any missing or unverifiable attestation shall block the release."
namespace: "_semantic/process-rules"
ontology:
  '@type': "OntologyReference"
  id: "business-process"
  version: "0.4.0"
entity:
  name: "Fail-closed verification"
  entity_type: "process-rule"
  entity_id: "MIF-RS-RELEASE-R26"
  statements:
  - "Any missing or unverifiable attestation shall block the release."
  constraint_type: "security"
  hardness: "hard"
  check_method: "not-checked"
  status: "proposed"
  evidence_level: "quote-verified"
relationships:
- type: "governs-work"
  target: "urn:mif:350f1f8d-fc2b-5593-a922-993fba5aebcc"
- type: "governs-work"
  target: "urn:mif:e560cca7-5d81-5d71-a640-46f473eb06a1"
- type: "evidenced-by"
  target: "urn:mif:49ccff22-d9e4-593f-894a-4e7bfc5b438d"
- type: "evidenced-by"
  target: "urn:mif:0334279f-aed9-5c60-9bdc-1fe665c07c2f"
temporal:
  validFrom: "2026-12-30T00:00:00Z"
  recordedAt: "2026-12-30T00:00:00Z"
provenance:
  sourceType: "agent_inferred"
  agent: "Claude Code with Claude Opus 5.6: five separate readers, one model; differences settled with the source"
  sourceRef: "modeled-information-format/mif-rs/blob/5fa392c29bdf4dde348ab3aab84fef58629d885c/docs/runbooks/RELEASING.md, modeled-information-format/mif-rs/blob/3c7a94a2394b04f173f407b76fc4161e009f582e/.github/skills/release/SKILL.md"
---

# Fail-closed verification

Any missing or unverifiable attestation shall block the release.

## Relationships

- governs-work [Verify every attestation](urn:mif:350f1f8d-fc2b-5593-a922-993fba5aebcc)
- governs-work [Create the GitHub Release with auto-generated notes](urn:mif:e560cca7-5d81-5d71-a640-46f473eb06a1)
- evidenced-by [RELEASING.md, line 240](urn:mif:49ccff22-d9e4-593f-894a-4e7bfc5b438d)
- evidenced-by [RELEASING.md, line 241](urn:mif:0334279f-aed9-5c60-9bdc-1fe665c07c2f)
