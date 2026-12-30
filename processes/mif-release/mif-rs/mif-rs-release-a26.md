---
id: "64ff2456-1cd6-527f-ae9c-c1d1e9be84b1"
type: "procedural"
created: "2026-12-30T00:00:00Z"
modified: "2026-12-30T00:00:00Z"
title: "Verify the conventional commit messages"
summary: "Verify the conventional commit messages. A draft taken from the sources."
namespace: "_procedural/processes"
ontology:
  '@type': "OntologyReference"
  id: "business-process"
  version: "0.3.0"
entity:
  name: "Verify the conventional commit messages"
  entity_type: "process-activity"
  entity_id: "MIF-RS-RELEASE-A26"
  activity_type: "manual"
  display_order: 38
  known_ambiguities:
  - "The sources do not say whether a person or a system does this. The activity_type is assumed"
  status: "draft"
  evidence_level: "quote-verified"
relationships:
- type: "followed-by"
  target: "urn:mif:25ff3943-36e0-5a88-889b-05c708e480fc"
- type: "activity-performed-by"
  target: "urn:mif:6cd4ea9c-6795-5793-baf5-58b7b718f62d"
- type: "evidenced-by"
  target: "urn:mif:b86616c6-4384-5e38-8edf-cda7e6fb1da8"
temporal:
  validFrom: "2026-12-30T00:00:00Z"
  recordedAt: "2026-12-30T00:00:00Z"
provenance:
  sourceType: "agent_inferred"
  agent: "Claude Code with Claude Opus 5.6: five separate readers, one model; differences settled with the source"
  sourceRef: "modeled-information-format/mif-rs/blob/5fa392c29bdf4dde348ab3aab84fef58629d885c/docs/runbooks/RELEASING.md, modeled-information-format/mif-rs/blob/3c7a94a2394b04f173f407b76fc4161e009f582e/.github/skills/release/SKILL.md"
---

# Verify the conventional commit messages

Verify the conventional commit messages. A draft taken from the sources.

## Relationships

- followed-by [Do breaking changes exist?](urn:mif:25ff3943-36e0-5a88-889b-05c708e480fc)
- activity-performed-by [Not stated in the sources](urn:mif:6cd4ea9c-6795-5793-baf5-58b7b718f62d)
- evidenced-by [RELEASING.md, line 166](urn:mif:b86616c6-4384-5e38-8edf-cda7e6fb1da8)
