---
id: "e11172c0-50ae-5fd2-ba6d-b0fd690cd743"
type: "procedural"
created: "2026-12-30T00:00:00Z"
modified: "2026-12-30T00:00:00Z"
title: "Check the version of each crate on crates.io"
summary: "Check the version of each crate on crates.io. A draft taken from the sources."
namespace: "_procedural/processes"
ontology:
  '@type': "OntologyReference"
  id: "business-process"
  version: "0.3.0"
entity:
  name: "Check the version of each crate on crates.io"
  entity_type: "process-activity"
  entity_id: "MIF-RS-RELEASE-V11"
  activity_type: "service"
  display_order: 104
  known_ambiguities:
  - "That the /release skill does this step rests on one general sentence in RELEASING.md (lines 50-51). The step itself names nobody"
  status: "draft"
  evidence_level: "quote-verified"
relationships:
- type: "followed-by"
  target: "urn:mif:a0ae7c9e-90e4-5630-a406-65bc1b57423a"
- type: "activity-performed-by"
  target: "urn:mif:100b6046-3274-540a-a1a8-c910174342df"
- type: "evidenced-by"
  target: "urn:mif:25a64b4a-387f-5164-99e9-45252b3305f5"
- type: "evidenced-by"
  target: "urn:mif:95734831-0939-53a2-ae7d-7cd25e879a38"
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

# Check the version of each crate on crates.io

Check the version of each crate on crates.io. A draft taken from the sources.

## Relationships

- followed-by [Check that the container images are pushed](urn:mif:a0ae7c9e-90e4-5630-a406-65bc1b57423a)
- activity-performed-by [/release skill](urn:mif:100b6046-3274-540a-a1a8-c910174342df)
- evidenced-by [SKILL.md, line 295](urn:mif:25a64b4a-387f-5164-99e9-45252b3305f5)
- evidenced-by [RELEASING.md, line 285](urn:mif:95734831-0939-53a2-ae7d-7cd25e879a38)
- evidenced-by [RELEASING.md, lines 50-51](urn:mif:f720ef45-a411-5547-bb05-db84cdc44a88)
