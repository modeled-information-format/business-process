---
id: "8009012d-67e7-501f-9e3c-430f04464032"
type: "semantic"
created: "2026-12-30T00:00:00Z"
modified: "2026-12-30T00:00:00Z"
title: "Signer flag for container images"
summary: "Container images shall be verified with `--signer-workflow`."
namespace: "_semantic/process-rules"
ontology:
  '@type': "OntologyReference"
  id: "business-process"
  version: "0.3.0"
entity:
  name: "Signer flag for container images"
  entity_type: "process-rule"
  entity_id: "MIF-RS-RELEASE-R34"
  statements:
  - "Container images shall be verified with `--signer-workflow`."
  constraint_type: "security"
  hardness: "hard"
  check_method: "not-checked"
  status: "proposed"
  evidence_level: "quote-verified"
relationships:
- type: "governs-work"
  target: "urn:mif:6d3c23bc-88da-518d-8ac7-9d3f581f4432"
- type: "evidenced-by"
  target: "urn:mif:c18f7015-157e-5115-8a39-cc3dc3921e11"
temporal:
  validFrom: "2026-12-30T00:00:00Z"
  recordedAt: "2026-12-30T00:00:00Z"
provenance:
  sourceType: "agent_inferred"
  agent: "Claude Code with Claude Opus 5.6: five separate readers, one model; differences settled with the source"
  sourceRef: "modeled-information-format/mif-rs/blob/5fa392c29bdf4dde348ab3aab84fef58629d885c/docs/runbooks/RELEASING.md, modeled-information-format/mif-rs/blob/3c7a94a2394b04f173f407b76fc4161e009f582e/.github/skills/release/SKILL.md"
---

# Signer flag for container images

Container images shall be verified with `--signer-workflow`.

## Relationships

- governs-work [Verify the attestation of each container image](urn:mif:6d3c23bc-88da-518d-8ac7-9d3f581f4432)
- evidenced-by [SKILL.md, lines 314-315](urn:mif:c18f7015-157e-5115-8a39-cc3dc3921e11)
