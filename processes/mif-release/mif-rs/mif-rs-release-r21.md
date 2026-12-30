---
id: "98809f5e-9960-5fb6-82f0-61b17d52af43"
type: "semantic"
created: "2026-12-30T00:00:00Z"
modified: "2026-12-30T00:00:00Z"
title: "Workflow permissions for packages"
summary: "The workflow permissions for GitHub Packages shall be \"Read and write permissions\"."
namespace: "_semantic/process-rules"
ontology:
  '@type': "OntologyReference"
  id: "business-process"
  version: "0.3.0"
entity:
  name: "Workflow permissions for packages"
  entity_type: "process-rule"
  entity_id: "MIF-RS-RELEASE-R21"
  statements:
  - "The workflow permissions for GitHub Packages shall be \"Read and write permissions\"."
  constraint_type: "technical-platform"
  hardness: "hard"
  check_method: "not-checked"
  status: "proposed"
  evidence_level: "quote-verified"
relationships:
- type: "governs-work"
  target: "urn:mif:1a066564-4df3-550e-8660-e57363de862b"
- type: "evidenced-by"
  target: "urn:mif:90b4bc70-5149-507a-a553-51eac476b9bd"
temporal:
  validFrom: "2026-12-30T00:00:00Z"
  recordedAt: "2026-12-30T00:00:00Z"
provenance:
  sourceType: "agent_inferred"
  agent: "Claude Code with Claude Opus 5.6: five separate readers, one model; differences settled with the source"
  sourceRef: "modeled-information-format/mif-rs/blob/5fa392c29bdf4dde348ab3aab84fef58629d885c/docs/runbooks/RELEASING.md, modeled-information-format/mif-rs/blob/3c7a94a2394b04f173f407b76fc4161e009f582e/.github/skills/release/SKILL.md"
---

# Workflow permissions for packages

The workflow permissions for GitHub Packages shall be "Read and write permissions".

## Relationships

- governs-work [Build and push one container image per binary crate](urn:mif:1a066564-4df3-550e-8660-e57363de862b)
- evidenced-by [RELEASING.md, lines 127-128](urn:mif:90b4bc70-5149-507a-a553-51eac476b9bd)
