---
id: "8d9b451b-2320-5b38-932e-0a10961d51b7"
type: "procedural"
created: "2026-12-30T00:00:00Z"
modified: "2026-12-30T00:00:00Z"
title: "Confirm a MAJOR version bump and `BREAKING CHANGE:` in commit bodies"
summary: "Confirm a MAJOR version bump and `BREAKING CHANGE:` in commit bodies. A draft taken from the sources."
namespace: "_procedural/processes"
ontology:
  '@type': "OntologyReference"
  id: "business-process"
  version: "0.2.0"
entity:
  name: "Confirm a MAJOR version bump and `BREAKING CHANGE:` in commit bodies"
  entity_type: "process-activity"
  entity_id: "MIF-RS-RELEASE-A27"
  activity_type: "manual"
  display_order: 40
  known_ambiguities:
  - "The sources do not say whether a person or a system does this. The activity_type is assumed"
  status: "draft"
  evidence_level: "quote-verified"
relationships:
- type: "followed-by"
  target: "urn:mif:ea7d5232-f5c3-562f-8bcc-156d01e0064d"
- type: "activity-performed-by"
  target: "urn:mif:6cd4ea9c-6795-5793-baf5-58b7b718f62d"
- type: "evidenced-by"
  target: "urn:mif:432907fa-67cb-5b06-abaf-b2aea2ce3200"
temporal:
  validFrom: "2026-12-30T00:00:00Z"
  recordedAt: "2026-12-30T00:00:00Z"
provenance:
  sourceType: "agent_inferred"
  agent: "Claude Code with Claude Opus 5.6: five separate readers, one model; differences settled with the source"
  sourceRef: "modeled-information-format/mif-rs/blob/5fa392c29bdf4dde348ab3aab84fef58629d885c/docs/runbooks/RELEASING.md, modeled-information-format/mif-rs/blob/3c7a94a2394b04f173f407b76fc4161e009f582e/.github/skills/release/SKILL.md"
---

# Confirm a MAJOR version bump and `BREAKING CHANGE:` in commit bodies

Confirm a MAJOR version bump and `BREAKING CHANGE:` in commit bodies. A draft taken from the sources.

## Relationships

- followed-by [Commit the release prep](urn:mif:ea7d5232-f5c3-562f-8bcc-156d01e0064d)
- activity-performed-by [Not stated in the sources](urn:mif:6cd4ea9c-6795-5793-baf5-58b7b718f62d)
- evidenced-by [RELEASING.md, lines 168-169](urn:mif:432907fa-67cb-5b06-abaf-b2aea2ce3200)
