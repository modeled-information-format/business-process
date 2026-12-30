---
id: "0f9584ce-fd6d-5c5c-8de1-06ae61ad9754"
type: "procedural"
created: "2026-12-30T00:00:00Z"
modified: "2026-12-30T00:00:00Z"
title: "Dispatch the Homebrew workflow manually"
summary: "Dispatch the Homebrew workflow manually. A draft taken from the sources."
namespace: "_procedural/processes"
ontology:
  '@type': "OntologyReference"
  id: "business-process"
  version: "0.3.0"
entity:
  name: "Dispatch the Homebrew workflow manually"
  entity_type: "process-activity"
  entity_id: "MIF-RS-RELEASE-H4"
  activity_type: "service"
  display_order: 73
  known_ambiguities:
  - "That the /release skill does this step rests on one general sentence in RELEASING.md (lines 50-51). The step itself names nobody"
  status: "draft"
  evidence_level: "quote-verified"
relationships:
- type: "followed-by"
  target: "urn:mif:e6ff77d0-a13a-5bab-84ea-c3e971473720"
- type: "activity-performed-by"
  target: "urn:mif:100b6046-3274-540a-a1a8-c910174342df"
- type: "evidenced-by"
  target: "urn:mif:1f665d5e-d3f5-56d8-8916-72a5fb903b40"
- type: "evidenced-by"
  target: "urn:mif:f720ef45-a411-5547-bb05-db84cdc44a88"
temporal:
  validFrom: "2026-12-30T00:00:00Z"
  recordedAt: "2026-12-30T00:00:00Z"
provenance:
  sourceType: "agent_inferred"
  agent: "Claude Code with Claude Opus 5.6: five separate readers, one model; differences settled with the source"
  sourceRef: "modeled-information-format/mif-rs/blob/5fa392c29bdf4dde348ab3aab84fef58629d885c/docs/runbooks/RELEASING.md, modeled-information-format/mif-rs/blob/3c7a94a2394b04f173f407b76fc4161e009f582e/.github/skills/release/SKILL.md"
---

# Dispatch the Homebrew workflow manually

Dispatch the Homebrew workflow manually. A draft taken from the sources.

## Relationships

- followed-by [Investigate the trigger](urn:mif:e6ff77d0-a13a-5bab-84ea-c3e971473720)
- activity-performed-by [/release skill](urn:mif:100b6046-3274-540a-a1a8-c910174342df)
- evidenced-by [SKILL.md, line 242](urn:mif:1f665d5e-d3f5-56d8-8916-72a5fb903b40)
- evidenced-by [RELEASING.md, lines 50-51](urn:mif:f720ef45-a411-5547-bb05-db84cdc44a88)
