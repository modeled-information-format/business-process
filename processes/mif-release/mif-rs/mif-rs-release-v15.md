---
id: "af0315c9-da35-5dd7-a8f0-3523f5e417ce"
type: "procedural"
created: "2026-12-30T00:00:00Z"
modified: "2026-12-30T00:00:00Z"
title: "Mark the Homebrew item skipped"
summary: "Mark the Homebrew item skipped. A draft taken from the sources."
namespace: "_procedural/processes"
ontology:
  '@type': "OntologyReference"
  id: "business-process"
  version: "0.3.0"
entity:
  name: "Mark the Homebrew item skipped"
  entity_type: "process-activity"
  entity_id: "MIF-RS-RELEASE-V15"
  activity_type: "manual"
  display_order: 109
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
  target: "urn:mif:fe642729-0ae6-5773-ab40-e0809d8c3fed"
temporal:
  validFrom: "2026-12-30T00:00:00Z"
  recordedAt: "2026-12-30T00:00:00Z"
provenance:
  sourceType: "agent_inferred"
  agent: "Claude Code with Claude Opus 5.6: five separate readers, one model; differences settled with the source"
  sourceRef: "modeled-information-format/mif-rs/blob/5fa392c29bdf4dde348ab3aab84fef58629d885c/docs/runbooks/RELEASING.md, modeled-information-format/mif-rs/blob/3c7a94a2394b04f173f407b76fc4161e009f582e/.github/skills/release/SKILL.md"
---

# Mark the Homebrew item skipped

Mark the Homebrew item skipped. A draft taken from the sources.

## Relationships

- followed-by [Install each binary crate on at least one platform](urn:mif:6cbd2f42-09b4-5f42-88ea-8847abcac962)
- activity-performed-by [Not stated in the sources](urn:mif:6cd4ea9c-6795-5793-baf5-58b7b718f62d)
- evidenced-by [RELEASING.md, lines 302-303](urn:mif:fe642729-0ae6-5773-ab40-e0809d8c3fed)
