---
id: "4a3980c8-ee3d-5165-9a58-aee9387daff2"
type: "procedural"
created: "2026-12-30T00:00:00Z"
modified: "2026-12-30T00:00:00Z"
title: "Update the version and the release date in `CITATION.cff`"
summary: "Update the version and the release date in `CITATION.cff`. A draft taken from the sources."
namespace: "_procedural/processes"
ontology:
  '@type': "OntologyReference"
  id: "business-process"
  version: "0.4.0"
entity:
  name: "Update the version and the release date in `CITATION.cff`"
  entity_type: "process-activity"
  entity_id: "MIF-RS-RELEASE-A22"
  activity_type: "service"
  display_order: 34
  known_ambiguities:
  - "That the /release skill does this step rests on one general sentence in RELEASING.md (lines 50-51). The step itself names nobody"
  status: "draft"
  evidence_level: "quote-verified"
relationships:
- type: "followed-by"
  target: "urn:mif:5120f727-f347-591d-bb50-3e1e43a15c17"
- type: "activity-performed-by"
  target: "urn:mif:100b6046-3274-540a-a1a8-c910174342df"
- type: "evidenced-by"
  target: "urn:mif:ae9f1b66-040b-5add-a587-c97c5b8541d1"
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

# Update the version and the release date in `CITATION.cff`

Update the version and the release date in `CITATION.cff`. A draft taken from the sources.

## Relationships

- followed-by [Validate locally](urn:mif:5120f727-f347-591d-bb50-3e1e43a15c17)
- activity-performed-by [/release skill](urn:mif:100b6046-3274-540a-a1a8-c910174342df)
- evidenced-by [SKILL.md, line 146](urn:mif:ae9f1b66-040b-5add-a587-c97c5b8541d1)
- evidenced-by [RELEASING.md, lines 50-51](urn:mif:f720ef45-a411-5547-bb05-db84cdc44a88)
