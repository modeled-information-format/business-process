---
id: "ba09a3f1-aa19-5e6f-8743-50808df488b1"
type: "semantic"
created: "2026-12-30T00:00:00Z"
modified: "2026-12-30T00:00:00Z"
title: "No signer flag for binaries and crates"
summary: "Binaries and crates shall be verified without the `--signer-workflow` flag."
namespace: "_semantic/process-rules"
ontology:
  '@type': "OntologyReference"
  id: "business-process"
  version: "0.3.0"
entity:
  name: "No signer flag for binaries and crates"
  entity_type: "process-rule"
  entity_id: "MIF-RS-RELEASE-R33"
  statements:
  - "Binaries and crates shall be verified without the `--signer-workflow` flag."
  constraint_type: "security"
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
  target: "urn:mif:d1618605-fbcb-5854-8ef2-d3ad1df1ad0c"
- type: "evidenced-by"
  target: "urn:mif:4f1acf49-ccf6-5a43-8cfe-de144040d9dc"
temporal:
  validFrom: "2026-12-30T00:00:00Z"
  recordedAt: "2026-12-30T00:00:00Z"
provenance:
  sourceType: "agent_inferred"
  agent: "Claude Code with Claude Opus 5.6: five separate readers, one model; differences settled with the source"
  sourceRef: "modeled-information-format/mif-rs/blob/5fa392c29bdf4dde348ab3aab84fef58629d885c/docs/runbooks/RELEASING.md, modeled-information-format/mif-rs/blob/3c7a94a2394b04f173f407b76fc4161e009f582e/.github/skills/release/SKILL.md"
---

# No signer flag for binaries and crates

Binaries and crates shall be verified without the `--signer-workflow` flag.

## Relationships

- governs-work [Verify the provenance of each binary](urn:mif:22efea0e-61fd-5207-9ca1-ac4f2e7d3bb9)
- governs-work [Verify the SBOM binding of each binary](urn:mif:09b97c86-31e6-50a2-930e-d35d804a3807)
- governs-work [Verify the attestation of each crate](urn:mif:d1618605-fbcb-5854-8ef2-d3ad1df1ad0c)
- evidenced-by [SKILL.md, line 313](urn:mif:4f1acf49-ccf6-5a43-8cfe-de144040d9dc)
