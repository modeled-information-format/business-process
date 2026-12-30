---
id: "9227e535-1fb2-5b96-ab2f-dbf642d89476"
type: "semantic"
created: "2026-12-30T00:00:00Z"
modified: "2026-12-30T00:00:00Z"
title: "Release skill preferred"
summary: "Releases shall preferably be made with the `/release` skill."
namespace: "_semantic/process-rules"
ontology:
  '@type': "OntologyReference"
  id: "business-process"
  version: "0.3.0"
entity:
  name: "Release skill preferred"
  entity_type: "process-rule"
  entity_id: "MIF-RS-RELEASE-R1"
  statements:
  - "Releases shall preferably be made with the `/release` skill."
  constraint_type: "organizational"
  hardness: "soft"
  check_method: "not-checked"
  status: "proposed"
  evidence_level: "quote-verified"
relationships:
- type: "governs-work"
  target: "urn:mif:1e5ba63f-0b1c-55e8-a63c-67d438fafcdd"
- type: "evidenced-by"
  target: "urn:mif:0c4cacfb-b95b-5b12-a768-04ad8c721e66"
temporal:
  validFrom: "2026-12-30T00:00:00Z"
  recordedAt: "2026-12-30T00:00:00Z"
provenance:
  sourceType: "agent_inferred"
  agent: "Claude Code with Claude Opus 5.6: five separate readers, one model; differences settled with the source"
  sourceRef: "modeled-information-format/mif-rs/blob/5fa392c29bdf4dde348ab3aab84fef58629d885c/docs/runbooks/RELEASING.md, modeled-information-format/mif-rs/blob/3c7a94a2394b04f173f407b76fc4161e009f582e/.github/skills/release/SKILL.md"
---

# Release skill preferred

Releases shall preferably be made with the `/release` skill.

## Relationships

- governs-work [Release mif-rs](urn:mif:1e5ba63f-0b1c-55e8-a63c-67d438fafcdd)
- evidenced-by [RELEASING.md, line 50](urn:mif:0c4cacfb-b95b-5b12-a768-04ad8c721e66)
