---
id: "bc3c2454-424d-5212-b739-e023b0ae4742"
type: "semantic"
created: "2026-12-30T00:00:00Z"
modified: "2026-12-30T00:00:00Z"
title: "Verification on another machine"
summary: "The verification shall run from the local machine, in a scratch directory, independent of the pipeline."
namespace: "_semantic/process-rules"
ontology:
  '@type': "OntologyReference"
  id: "business-process"
  version: "0.2.0"
entity:
  name: "Verification on another machine"
  entity_type: "process-rule"
  entity_id: "MIF-RS-RELEASE-R31"
  statements:
  - "The verification shall run from the local machine, in a scratch directory, independent of the pipeline."
  constraint_type: "security"
  hardness: "hard"
  check_method: "not-checked"
  status: "proposed"
  evidence_level: "quote-verified"
relationships:
- type: "governs-work"
  target: "urn:mif:22604e10-e706-55a2-a042-12496e35c6d5"
- type: "governs-work"
  target: "urn:mif:22efea0e-61fd-5207-9ca1-ac4f2e7d3bb9"
- type: "governs-work"
  target: "urn:mif:09b97c86-31e6-50a2-930e-d35d804a3807"
- type: "governs-work"
  target: "urn:mif:8f5488c9-9eca-5609-a5e3-f1e9702188ff"
- type: "governs-work"
  target: "urn:mif:4893b5cb-23f2-5205-975e-b158ce58b69c"
- type: "governs-work"
  target: "urn:mif:d1618605-fbcb-5854-8ef2-d3ad1df1ad0c"
- type: "governs-work"
  target: "urn:mif:e11172c0-50ae-5fd2-ba6d-b0fd690cd743"
- type: "governs-work"
  target: "urn:mif:6d3c23bc-88da-518d-8ac7-9d3f581f4432"
- type: "evidenced-by"
  target: "urn:mif:d85523db-18be-56ab-ae49-6c2b47f4ed18"
- type: "evidenced-by"
  target: "urn:mif:fe83049d-0ad6-51d3-807e-5e1d174dfae3"
temporal:
  validFrom: "2026-12-30T00:00:00Z"
  recordedAt: "2026-12-30T00:00:00Z"
provenance:
  sourceType: "agent_inferred"
  agent: "Claude Code with Claude Opus 5.6: five separate readers, one model; differences settled with the source"
  sourceRef: "modeled-information-format/mif-rs/blob/5fa392c29bdf4dde348ab3aab84fef58629d885c/docs/runbooks/RELEASING.md, modeled-information-format/mif-rs/blob/3c7a94a2394b04f173f407b76fc4161e009f582e/.github/skills/release/SKILL.md"
---

# Verification on another machine

The verification shall run from the local machine, in a scratch directory, independent of the pipeline.

## Relationships

- governs-work [Download the release assets](urn:mif:22604e10-e706-55a2-a042-12496e35c6d5)
- governs-work [Verify the provenance of each binary](urn:mif:22efea0e-61fd-5207-9ca1-ac4f2e7d3bb9)
- governs-work [Verify the SBOM binding of each binary](urn:mif:09b97c86-31e6-50a2-930e-d35d804a3807)
- governs-work [Verify the checksums](urn:mif:8f5488c9-9eca-5609-a5e3-f1e9702188ff)
- governs-work [Download each published crate](urn:mif:4893b5cb-23f2-5205-975e-b158ce58b69c)
- governs-work [Verify the attestation of each crate](urn:mif:d1618605-fbcb-5854-8ef2-d3ad1df1ad0c)
- governs-work [Check the version of each crate on crates.io](urn:mif:e11172c0-50ae-5fd2-ba6d-b0fd690cd743)
- governs-work [Verify the attestation of each container image](urn:mif:6d3c23bc-88da-518d-8ac7-9d3f581f4432)
- evidenced-by [SKILL.md, lines 261-262](urn:mif:d85523db-18be-56ab-ae49-6c2b47f4ed18)
- evidenced-by [RELEASING.md, line 264](urn:mif:fe83049d-0ad6-51d3-807e-5e1d174dfae3)
