---
id: "a212a784-f8f8-5e0f-942b-c1ddd93d3466"
type: "procedural"
created: "2026-12-30T00:00:00Z"
modified: "2026-12-30T00:00:00Z"
title: "Bump the workspace version for the hotfix"
summary: "Bump the workspace version for the hotfix. A draft taken from the sources."
namespace: "_procedural/processes"
ontology:
  '@type': "OntologyReference"
  id: "business-process"
  version: "0.4.0"
entity:
  name: "Bump the workspace version for the hotfix"
  entity_type: "process-activity"
  entity_id: "MIF-RS-RELEASE-L4"
  activity_type: "manual"
  display_order: 134
  known_ambiguities:
  - "The sources do not say whether a person or a system does this. The activity_type is assumed"
  status: "draft"
  evidence_level: "quote-verified"
relationships:
- type: "followed-by"
  target: "urn:mif:3d1d1268-5f9e-5453-8d8e-9b712e892a01"
- type: "activity-performed-by"
  target: "urn:mif:6cd4ea9c-6795-5793-baf5-58b7b718f62d"
- type: "evidenced-by"
  target: "urn:mif:91cab90a-015d-55a1-b609-73e9a325eabc"
- type: "evidenced-by"
  target: "urn:mif:0a8ffcc1-0f81-529f-9576-025324bae8c7"
temporal:
  validFrom: "2026-12-30T00:00:00Z"
  recordedAt: "2026-12-30T00:00:00Z"
provenance:
  sourceType: "agent_inferred"
  agent: "Claude Code with Claude Opus 5.6: five separate readers, one model; differences settled with the source"
  sourceRef: "modeled-information-format/mif-rs/blob/5fa392c29bdf4dde348ab3aab84fef58629d885c/docs/runbooks/RELEASING.md, modeled-information-format/mif-rs/blob/3c7a94a2394b04f173f407b76fc4161e009f582e/.github/skills/release/SKILL.md"
---

# Bump the workspace version for the hotfix

Bump the workspace version for the hotfix. A draft taken from the sources.

## Relationships

- followed-by [Bump the 8 workspace dependency version pins for the hotfix](urn:mif:3d1d1268-5f9e-5453-8d8e-9b712e892a01)
- activity-performed-by [Not stated in the sources](urn:mif:6cd4ea9c-6795-5793-baf5-58b7b718f62d)
- evidenced-by [RELEASING.md, line 375](urn:mif:91cab90a-015d-55a1-b609-73e9a325eabc)
- evidenced-by [RELEASING.md, lines 377-378](urn:mif:0a8ffcc1-0f81-529f-9576-025324bae8c7)
