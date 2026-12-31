---
id: "a65832fb-53f7-53d7-b43e-103baa20f668"
type: "procedural"
created: "2026-12-30T00:00:00Z"
modified: "2026-12-30T00:00:00Z"
title: "Check the current publish state"
summary: "Check the current publish state. A draft taken from the sources."
namespace: "_procedural/processes"
ontology:
  '@type': "OntologyReference"
  id: "business-process"
  version: "0.4.0"
entity:
  name: "Check the current publish state"
  entity_type: "process-activity"
  entity_id: "MIF-RS-RELEASE-A3"
  activity_type: "service"
  display_order: 6
  known_ambiguities:
  - "That the /release skill does this step rests on one general sentence in RELEASING.md (lines 50-51). The step itself names nobody"
  status: "draft"
  evidence_level: "quote-verified"
relationships:
- type: "followed-by"
  target: "urn:mif:37ef052a-a8cb-585b-92db-7f4c214d8e22"
- type: "activity-performed-by"
  target: "urn:mif:100b6046-3274-540a-a1a8-c910174342df"
- type: "evidenced-by"
  target: "urn:mif:c7ad9073-8638-5ed7-9958-aac86ead62e0"
- type: "evidenced-by"
  target: "urn:mif:9ee413b2-aaef-53d3-b421-7882725f9f88"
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

# Check the current publish state

Check the current publish state. A draft taken from the sources.

## Relationships

- followed-by [Does a crate you expect to ship show `publishable: false`?](urn:mif:37ef052a-a8cb-585b-92db-7f4c214d8e22)
- activity-performed-by [/release skill](urn:mif:100b6046-3274-540a-a1a8-c910174342df)
- evidenced-by [SKILL.md, line 104](urn:mif:c7ad9073-8638-5ed7-9958-aac86ead62e0)
- evidenced-by [RELEASING.md, line 99](urn:mif:9ee413b2-aaef-53d3-b421-7882725f9f88)
- evidenced-by [RELEASING.md, lines 50-51](urn:mif:f720ef45-a411-5547-bb05-db84cdc44a88)
