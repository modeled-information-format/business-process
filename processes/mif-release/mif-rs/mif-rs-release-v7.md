---
id: "8f5488c9-9eca-5609-a5e3-f1e9702188ff"
type: "procedural"
created: "2026-12-30T00:00:00Z"
modified: "2026-12-30T00:00:00Z"
title: "Verify the checksums"
summary: "Verify the checksums. A draft taken from the sources."
namespace: "_procedural/processes"
ontology:
  '@type': "OntologyReference"
  id: "business-process"
  version: "0.3.0"
entity:
  name: "Verify the checksums"
  entity_type: "process-activity"
  entity_id: "MIF-RS-RELEASE-V7"
  activity_type: "service"
  display_order: 100
  known_ambiguities:
  - "That the /release skill does this step rests on one general sentence in RELEASING.md (lines 50-51). The step itself names nobody"
  status: "draft"
  evidence_level: "quote-verified"
relationships:
- type: "followed-by"
  target: "urn:mif:26cf1da6-cb74-52c1-adca-d36f49f0dace"
- type: "activity-performed-by"
  target: "urn:mif:100b6046-3274-540a-a1a8-c910174342df"
- type: "evidenced-by"
  target: "urn:mif:84fe79ae-a077-50eb-837c-b6fb70a699ec"
- type: "evidenced-by"
  target: "urn:mif:84bb5ea2-8e3a-5252-b50d-44a50c85d8be"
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

# Verify the checksums

Verify the checksums. A draft taken from the sources.

## Relationships

- followed-by [Check that the release notes are generated correctly](urn:mif:26cf1da6-cb74-52c1-adca-d36f49f0dace)
- activity-performed-by [/release skill](urn:mif:100b6046-3274-540a-a1a8-c910174342df)
- evidenced-by [SKILL.md, line 285](urn:mif:84fe79ae-a077-50eb-837c-b6fb70a699ec)
- evidenced-by [RELEASING.md, line 275](urn:mif:84bb5ea2-8e3a-5252-b50d-44a50c85d8be)
- evidenced-by [RELEASING.md, lines 50-51](urn:mif:f720ef45-a411-5547-bb05-db84cdc44a88)
