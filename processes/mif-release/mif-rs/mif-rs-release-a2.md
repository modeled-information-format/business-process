---
id: "87c19d7b-c45c-5bf1-a8b8-8a87b9df5b42"
type: "procedural"
created: "2026-12-30T00:00:00Z"
modified: "2026-12-30T00:00:00Z"
title: "Resolve the package list, the binary list and the owner/repo"
summary: "Resolve the package list, the binary list and the owner/repo. A draft taken from the sources."
namespace: "_procedural/processes"
ontology:
  '@type': "OntologyReference"
  id: "business-process"
  version: "0.4.0"
entity:
  name: "Resolve the package list, the binary list and the owner/repo"
  entity_type: "process-activity"
  entity_id: "MIF-RS-RELEASE-A2"
  activity_type: "service"
  display_order: 5
  known_ambiguities:
  - "That the /release skill does this step rests on one general sentence in RELEASING.md (lines 50-51). The step itself names nobody"
  status: "draft"
  evidence_level: "quote-verified"
relationships:
- type: "followed-by"
  target: "urn:mif:a65832fb-53f7-53d7-b43e-103baa20f668"
- type: "activity-performed-by"
  target: "urn:mif:100b6046-3274-540a-a1a8-c910174342df"
- type: "evidenced-by"
  target: "urn:mif:c7116622-3a1e-5fa6-91b6-fac52bbf1706"
- type: "evidenced-by"
  target: "urn:mif:5e94b9ac-5601-58c8-aba5-f5218ccfe040"
- type: "evidenced-by"
  target: "urn:mif:7b921fe7-4ea1-5ad4-963d-9e66e1ed4078"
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

# Resolve the package list, the binary list and the owner/repo

Resolve the package list, the binary list and the owner/repo. A draft taken from the sources.

## Relationships

- followed-by [Check the current publish state](urn:mif:a65832fb-53f7-53d7-b43e-103baa20f668)
- activity-performed-by [/release skill](urn:mif:100b6046-3274-540a-a1a8-c910174342df)
- evidenced-by [SKILL.md, lines 34-35](urn:mif:c7116622-3a1e-5fa6-91b6-fac52bbf1706)
- evidenced-by [SKILL.md, line 36](urn:mif:5e94b9ac-5601-58c8-aba5-f5218ccfe040)
- evidenced-by [SKILL.md, lines 38-39](urn:mif:7b921fe7-4ea1-5ad4-963d-9e66e1ed4078)
- evidenced-by [RELEASING.md, lines 50-51](urn:mif:f720ef45-a411-5547-bb05-db84cdc44a88)
