---
id: "50e12093-3dbe-5bfb-a885-9d481ad023b9"
type: "semantic"
created: "2026-12-30T00:00:00Z"
modified: "2026-12-30T00:00:00Z"
title: "Release workflow"
summary: "Release workflow. A draft taken from the sources."
namespace: "_semantic/entities"
ontology:
  '@type': "OntologyReference"
  id: "business-process"
  version: "0.2.0"
entity:
  name: "Release workflow"
  entity_type: "component"
  entity_id: "MIF-RS-RELEASE-SYS-release-workflow"
  responsibility: "Resolve the project metadata; Run the tests; Audit `Cargo.lock`; Build every binary crate across 5 platforms; Attest the build provenance; Generate the SBOM; Attest the SBOM; Verify every attestation; Create the GitHub Release with auto-generated notes"
temporal:
  validFrom: "2026-12-30T00:00:00Z"
  recordedAt: "2026-12-30T00:00:00Z"
provenance:
  sourceType: "agent_inferred"
  agent: "Claude Code with Claude Opus 5.6: five separate readers, one model; differences settled with the source"
  sourceRef: "modeled-information-format/mif-rs/blob/5fa392c29bdf4dde348ab3aab84fef58629d885c/docs/runbooks/RELEASING.md, modeled-information-format/mif-rs/blob/3c7a94a2394b04f173f407b76fc4161e009f582e/.github/skills/release/SKILL.md"
---

# Release workflow

Release workflow. A draft taken from the sources.
