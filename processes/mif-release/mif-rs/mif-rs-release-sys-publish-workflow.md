---
id: "71233afd-8ed2-5389-bb03-69d699d2653f"
type: "semantic"
created: "2026-12-30T00:00:00Z"
modified: "2026-12-30T00:00:00Z"
title: "Publish workflow"
summary: "Publish workflow. A draft taken from the sources."
namespace: "_semantic/entities"
ontology:
  '@type': "OntologyReference"
  id: "business-process"
  version: "0.2.0"
entity:
  name: "Publish workflow"
  entity_type: "component"
  entity_id: "MIF-RS-RELEASE-SYS-publish-workflow"
  responsibility: "Run the pre-publish checks; Authenticate with Trusted Publishing; Resolve the unpublished members; Publish the crates to crates.io; Download each registry-served crate; Compare each crate with the local package; Attest the crate provenance"
temporal:
  validFrom: "2026-12-30T00:00:00Z"
  recordedAt: "2026-12-30T00:00:00Z"
provenance:
  sourceType: "agent_inferred"
  agent: "Claude Code with Claude Opus 5.6: five separate readers, one model; differences settled with the source"
  sourceRef: "modeled-information-format/mif-rs/blob/5fa392c29bdf4dde348ab3aab84fef58629d885c/docs/runbooks/RELEASING.md, modeled-information-format/mif-rs/blob/3c7a94a2394b04f173f407b76fc4161e009f582e/.github/skills/release/SKILL.md"
---

# Publish workflow

Publish workflow. A draft taken from the sources.
