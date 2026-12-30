---
id: "80ca91e5-ae96-5df2-890e-a1bcb72ac734"
type: "procedural"
created: "2026-12-30T00:00:00Z"
modified: "2026-12-30T00:00:00Z"
title: "Regenerate the tap formulae"
summary: "Regenerate the tap formulae. A draft taken from the sources."
namespace: "_procedural/processes"
ontology:
  '@type': "OntologyReference"
  id: "business-process"
  version: "0.2.0"
entity:
  name: "Regenerate the tap formulae"
  entity_type: "process-activity"
  entity_id: "MIF-RS-RELEASE-H6"
  activity_type: "service"
  display_order: 75
  log_names:
  - "Run the workflow Homebrew Package"
  status: "draft"
  evidence_level: "quote-verified"
relationships:
- type: "followed-by"
  target: "urn:mif:19b3065f-31a3-529e-8276-b65159f59426"
- type: "activity-performed-by"
  target: "urn:mif:8f472a00-e89e-5ef5-abb9-2db0488b87ba"
- type: "evidenced-by"
  target: "urn:mif:637f6304-95bd-54f6-8724-37a2951fd111"
- type: "evidenced-by"
  target: "urn:mif:c63c83b3-d0e9-57dc-b5a5-3735d6ffb4e9"
temporal:
  validFrom: "2026-12-30T00:00:00Z"
  recordedAt: "2026-12-30T00:00:00Z"
provenance:
  sourceType: "agent_inferred"
  agent: "Claude Code with Claude Opus 5.6: five separate readers, one model; differences settled with the source"
  sourceRef: "modeled-information-format/mif-rs/blob/5fa392c29bdf4dde348ab3aab84fef58629d885c/docs/runbooks/RELEASING.md, modeled-information-format/mif-rs/blob/3c7a94a2394b04f173f407b76fc4161e009f582e/.github/skills/release/SKILL.md"
---

# Regenerate the tap formulae

Regenerate the tap formulae. A draft taken from the sources.

## Relationships

- followed-by [Homebrew run or skipped](urn:mif:19b3065f-31a3-529e-8276-b65159f59426)
- activity-performed-by [Homebrew workflow](urn:mif:8f472a00-e89e-5ef5-abb9-2db0488b87ba)
- evidenced-by [RELEASING.md, line 207](urn:mif:637f6304-95bd-54f6-8724-37a2951fd111)
- evidenced-by [SKILL.md, line 240](urn:mif:c63c83b3-d0e9-57dc-b5a5-3735d6ffb4e9)
