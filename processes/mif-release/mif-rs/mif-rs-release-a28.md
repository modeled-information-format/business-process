---
id: "ea7d5232-f5c3-562f-8bcc-156d01e0064d"
type: "procedural"
created: "2026-12-30T00:00:00Z"
modified: "2026-12-30T00:00:00Z"
title: "Commit the release prep"
summary: "Commit the release prep. A draft taken from the sources."
namespace: "_procedural/processes"
ontology:
  '@type': "OntologyReference"
  id: "business-process"
  version: "0.4.0"
entity:
  name: "Commit the release prep"
  entity_type: "process-activity"
  entity_id: "MIF-RS-RELEASE-A28"
  activity_type: "service"
  display_order: 41
  known_ambiguities:
  - "That the /release skill does this step rests on one general sentence in RELEASING.md (lines 50-51). The step itself names nobody"
  status: "draft"
  evidence_level: "quote-verified"
relationships:
- type: "followed-by"
  target: "urn:mif:c70e5a0d-cad1-5b04-a3dd-c511e3b84786"
- type: "activity-performed-by"
  target: "urn:mif:100b6046-3274-540a-a1a8-c910174342df"
- type: "evidenced-by"
  target: "urn:mif:7a04ca4b-e184-544a-bc18-01c8247f61f5"
- type: "evidenced-by"
  target: "urn:mif:10bfaa05-471f-5d13-a339-92a249f33602"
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

# Commit the release prep

Commit the release prep. A draft taken from the sources.

## Relationships

- followed-by [Push the release branch](urn:mif:c70e5a0d-cad1-5b04-a3dd-c511e3b84786)
- activity-performed-by [/release skill](urn:mif:100b6046-3274-540a-a1a8-c910174342df)
- evidenced-by [SKILL.md, line 154](urn:mif:7a04ca4b-e184-544a-bc18-01c8247f61f5)
- evidenced-by [RELEASING.md, line 170](urn:mif:10bfaa05-471f-5d13-a339-92a249f33602)
- evidenced-by [RELEASING.md, lines 50-51](urn:mif:f720ef45-a411-5547-bb05-db84cdc44a88)
