---
id: "a8d9fea3-4ab0-5431-8d44-34e76d5e0f5f"
type: "procedural"
created: "2026-12-30T00:00:00Z"
modified: "2026-12-30T00:00:00Z"
title: "Check that the release assets are attached"
summary: "Check that the release assets are attached. A draft taken from the sources."
namespace: "_procedural/processes"
ontology:
  '@type': "OntologyReference"
  id: "business-process"
  version: "0.2.0"
entity:
  name: "Check that the release assets are attached"
  entity_type: "process-activity"
  entity_id: "MIF-RS-RELEASE-V2"
  activity_type: "manual"
  display_order: 95
  known_ambiguities:
  - "The sources do not say whether a person or a system does this. The activity_type is assumed"
  status: "draft"
  evidence_level: "quote-verified"
relationships:
- type: "followed-by"
  target: "urn:mif:194ae195-18ae-5867-addb-04b4f237c76a"
- type: "activity-performed-by"
  target: "urn:mif:6cd4ea9c-6795-5793-baf5-58b7b718f62d"
- type: "evidenced-by"
  target: "urn:mif:96b06064-ac49-5e46-beb4-ff6cab34da73"
- type: "evidenced-by"
  target: "urn:mif:94b275aa-5d17-5d7d-96ad-d47d003baa68"
temporal:
  validFrom: "2026-12-30T00:00:00Z"
  recordedAt: "2026-12-30T00:00:00Z"
provenance:
  sourceType: "agent_inferred"
  agent: "Claude Code with Claude Opus 5.6: five separate readers, one model; differences settled with the source"
  sourceRef: "modeled-information-format/mif-rs/blob/5fa392c29bdf4dde348ab3aab84fef58629d885c/docs/runbooks/RELEASING.md, modeled-information-format/mif-rs/blob/3c7a94a2394b04f173f407b76fc4161e009f582e/.github/skills/release/SKILL.md"
---

# Check that the release assets are attached

Check that the release assets are attached. A draft taken from the sources.

## Relationships

- followed-by [Resolve the binary list for the verification](urn:mif:194ae195-18ae-5867-addb-04b4f237c76a)
- activity-performed-by [Not stated in the sources](urn:mif:6cd4ea9c-6795-5793-baf5-58b7b718f62d)
- evidenced-by [RELEASING.md, line 256](urn:mif:96b06064-ac49-5e46-beb4-ff6cab34da73)
- evidenced-by [RELEASING.md, lines 259-260](urn:mif:94b275aa-5d17-5d7d-96ad-d47d003baa68)
