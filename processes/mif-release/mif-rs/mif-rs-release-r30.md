---
id: "b225b61a-c895-5a47-9e78-703173eeb1dd"
type: "semantic"
created: "2026-12-30T00:00:00Z"
modified: "2026-12-30T00:00:00Z"
title: "One Trivy scan only"
summary: "The Trivy scan shall run once, against the first resolved bin only, and missing runs for the other bins shall not be treated as a bug."
namespace: "_semantic/process-rules"
ontology:
  '@type': "OntologyReference"
  id: "business-process"
  version: "0.4.0"
entity:
  name: "One Trivy scan only"
  entity_type: "process-rule"
  entity_id: "MIF-RS-RELEASE-R30"
  statements:
  - "The Trivy scan shall run once, against the first resolved bin only, and missing runs for the other bins shall not be treated as a bug."
  constraint_type: "technical-platform"
  hardness: "hard"
  check_method: "not-checked"
  status: "proposed"
  evidence_level: "quote-verified"
relationships:
- type: "governs-work"
  target: "urn:mif:f02444ed-9aaa-5d74-a80f-5982a874f522"
- type: "evidenced-by"
  target: "urn:mif:26f76177-3b0e-50a0-8374-86946974d31a"
- type: "evidenced-by"
  target: "urn:mif:8c8ae662-8655-5fc6-811c-16c1042c30d0"
temporal:
  validFrom: "2026-12-30T00:00:00Z"
  recordedAt: "2026-12-30T00:00:00Z"
provenance:
  sourceType: "agent_inferred"
  agent: "Claude Code with Claude Opus 5.6: five separate readers, one model; differences settled with the source"
  sourceRef: "modeled-information-format/mif-rs/blob/5fa392c29bdf4dde348ab3aab84fef58629d885c/docs/runbooks/RELEASING.md, modeled-information-format/mif-rs/blob/3c7a94a2394b04f173f407b76fc4161e009f582e/.github/skills/release/SKILL.md"
---

# One Trivy scan only

The Trivy scan shall run once, against the first resolved bin only, and missing runs for the other bins shall not be treated as a bug.

## Relationships

- governs-work [Scan the image of the first resolved bin](urn:mif:f02444ed-9aaa-5d74-a80f-5982a874f522)
- evidenced-by [SKILL.md, lines 218-219](urn:mif:26f76177-3b0e-50a0-8374-86946974d31a)
- evidenced-by [SKILL.md, line 223](urn:mif:8c8ae662-8655-5fc6-811c-16c1042c30d0)
