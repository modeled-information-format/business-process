---
id: "f02444ed-9aaa-5d74-a80f-5982a874f522"
type: "procedural"
created: "2026-12-30T00:00:00Z"
modified: "2026-12-30T00:00:00Z"
title: "Scan the image of the first resolved bin"
summary: "Scan the image of the first resolved bin. A draft taken from the sources."
namespace: "_procedural/processes"
ontology:
  '@type': "OntologyReference"
  id: "business-process"
  version: "0.3.0"
entity:
  name: "Scan the image of the first resolved bin"
  entity_type: "process-activity"
  entity_id: "MIF-RS-RELEASE-G4"
  activity_type: "service"
  display_order: 88
  status: "draft"
  evidence_level: "quote-verified"
relationships:
- type: "followed-by"
  target: "urn:mif:c76e7045-e8f3-5ddd-ab13-79c4a81cc40c"
- type: "activity-performed-by"
  target: "urn:mif:d039775f-c9c6-576a-97d7-06473e49c823"
- type: "evidenced-by"
  target: "urn:mif:95933a28-f044-58e0-8c89-f21d21d277e9"
- type: "evidenced-by"
  target: "urn:mif:26f76177-3b0e-50a0-8374-86946974d31a"
temporal:
  validFrom: "2026-12-30T00:00:00Z"
  recordedAt: "2026-12-30T00:00:00Z"
provenance:
  sourceType: "agent_inferred"
  agent: "Claude Code with Claude Opus 5.6: five separate readers, one model; differences settled with the source"
  sourceRef: "modeled-information-format/mif-rs/blob/5fa392c29bdf4dde348ab3aab84fef58629d885c/docs/runbooks/RELEASING.md, modeled-information-format/mif-rs/blob/3c7a94a2394b04f173f407b76fc4161e009f582e/.github/skills/release/SKILL.md"
---

# Scan the image of the first resolved bin

Scan the image of the first resolved bin. A draft taken from the sources.

## Relationships

- followed-by [Container chain finished or not run](urn:mif:c76e7045-e8f3-5ddd-ab13-79c4a81cc40c)
- activity-performed-by [Pipeline workflow](urn:mif:d039775f-c9c6-576a-97d7-06473e49c823)
- evidenced-by [SKILL.md, line 217](urn:mif:95933a28-f044-58e0-8c89-f21d21d277e9)
- evidenced-by [SKILL.md, lines 218-219](urn:mif:26f76177-3b0e-50a0-8374-86946974d31a)
