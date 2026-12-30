---
id: "d0d5d4bc-0390-5248-acf3-21f73fe8477f"
type: "procedural"
created: "2026-12-30T00:00:00Z"
modified: "2026-12-30T00:00:00Z"
title: "Check the Homebrew run and the version in the tap formula"
summary: "Check the Homebrew run and the version in the tap formula. A draft taken from the sources."
namespace: "_procedural/processes"
ontology:
  '@type': "OntologyReference"
  id: "business-process"
  version: "0.3.0"
entity:
  name: "Check the Homebrew run and the version in the tap formula"
  entity_type: "process-activity"
  entity_id: "MIF-RS-RELEASE-V14"
  activity_type: "manual"
  display_order: 108
  known_ambiguities:
  - "The sources do not say whether a person or a system does this. The activity_type is assumed"
  status: "draft"
  evidence_level: "quote-verified"
relationships:
- type: "followed-by"
  target: "urn:mif:6cbd2f42-09b4-5f42-88ea-8847abcac962"
- type: "activity-performed-by"
  target: "urn:mif:6cd4ea9c-6795-5793-baf5-58b7b718f62d"
- type: "evidenced-by"
  target: "urn:mif:d4ad2464-1a0a-512a-b749-484ad2ee48d8"
temporal:
  validFrom: "2026-12-30T00:00:00Z"
  recordedAt: "2026-12-30T00:00:00Z"
provenance:
  sourceType: "agent_inferred"
  agent: "Claude Code with Claude Opus 5.6: five separate readers, one model; differences settled with the source"
  sourceRef: "modeled-information-format/mif-rs/blob/5fa392c29bdf4dde348ab3aab84fef58629d885c/docs/runbooks/RELEASING.md, modeled-information-format/mif-rs/blob/3c7a94a2394b04f173f407b76fc4161e009f582e/.github/skills/release/SKILL.md"
---

# Check the Homebrew run and the version in the tap formula

Check the Homebrew run and the version in the tap formula. A draft taken from the sources.

## Relationships

- followed-by [Install each binary crate on at least one platform](urn:mif:6cbd2f42-09b4-5f42-88ea-8847abcac962)
- activity-performed-by [Not stated in the sources](urn:mif:6cd4ea9c-6795-5793-baf5-58b7b718f62d)
- evidenced-by [RELEASING.md, lines 299-300](urn:mif:d4ad2464-1a0a-512a-b749-484ad2ee48d8)
