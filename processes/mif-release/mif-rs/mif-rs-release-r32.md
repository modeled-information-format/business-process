---
id: "1dada7c9-4589-5302-8e6c-d5e531ac3289"
type: "semantic"
created: "2026-12-30T00:00:00Z"
modified: "2026-12-30T00:00:00Z"
title: "Exit codes checked"
summary: "The verification shall check exit codes, not grepped output."
namespace: "_semantic/process-rules"
ontology:
  '@type': "OntologyReference"
  id: "business-process"
  version: "0.4.0"
entity:
  name: "Exit codes checked"
  entity_type: "process-rule"
  entity_id: "MIF-RS-RELEASE-R32"
  statements:
  - "The verification shall check exit codes, not grepped output."
  constraint_type: "technical-platform"
  hardness: "hard"
  check_method: "not-checked"
  status: "proposed"
  evidence_level: "quote-verified"
relationships:
- type: "governs-work"
  target: "urn:mif:22efea0e-61fd-5207-9ca1-ac4f2e7d3bb9"
- type: "governs-work"
  target: "urn:mif:09b97c86-31e6-50a2-930e-d35d804a3807"
- type: "governs-work"
  target: "urn:mif:8f5488c9-9eca-5609-a5e3-f1e9702188ff"
- type: "governs-work"
  target: "urn:mif:d1618605-fbcb-5854-8ef2-d3ad1df1ad0c"
- type: "governs-work"
  target: "urn:mif:6d3c23bc-88da-518d-8ac7-9d3f581f4432"
- type: "evidenced-by"
  target: "urn:mif:fc761d17-6ca4-5634-bc42-1414e91aefb9"
temporal:
  validFrom: "2026-12-30T00:00:00Z"
  recordedAt: "2026-12-30T00:00:00Z"
provenance:
  sourceType: "agent_inferred"
  agent: "Claude Code with Claude Opus 5.6: five separate readers, one model; differences settled with the source"
  sourceRef: "modeled-information-format/mif-rs/blob/5fa392c29bdf4dde348ab3aab84fef58629d885c/docs/runbooks/RELEASING.md, modeled-information-format/mif-rs/blob/3c7a94a2394b04f173f407b76fc4161e009f582e/.github/skills/release/SKILL.md"
---

# Exit codes checked

The verification shall check exit codes, not grepped output.

## Relationships

- governs-work [Verify the provenance of each binary](urn:mif:22efea0e-61fd-5207-9ca1-ac4f2e7d3bb9)
- governs-work [Verify the SBOM binding of each binary](urn:mif:09b97c86-31e6-50a2-930e-d35d804a3807)
- governs-work [Verify the checksums](urn:mif:8f5488c9-9eca-5609-a5e3-f1e9702188ff)
- governs-work [Verify the attestation of each crate](urn:mif:d1618605-fbcb-5854-8ef2-d3ad1df1ad0c)
- governs-work [Verify the attestation of each container image](urn:mif:6d3c23bc-88da-518d-8ac7-9d3f581f4432)
- evidenced-by [SKILL.md, line 311](urn:mif:fc761d17-6ca4-5634-bc42-1414e91aefb9)
