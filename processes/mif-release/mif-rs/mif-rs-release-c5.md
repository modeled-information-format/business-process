---
id: "a8a63405-72e2-535a-ab11-f5d4b3efbb4c"
type: "procedural"
created: "2026-12-30T00:00:00Z"
modified: "2026-12-30T00:00:00Z"
title: "Download each registry-served crate"
summary: "Download each registry-served crate. A draft taken from the sources."
namespace: "_procedural/processes"
ontology:
  '@type': "OntologyReference"
  id: "business-process"
  version: "0.4.0"
entity:
  name: "Download each registry-served crate"
  entity_type: "process-activity"
  entity_id: "MIF-RS-RELEASE-C5"
  activity_type: "service"
  display_order: 81
  status: "draft"
  evidence_level: "quote-verified"
relationships:
- type: "followed-by"
  target: "urn:mif:5eb8c599-ca7f-505b-bf7a-ae5fca03a588"
- type: "activity-performed-by"
  target: "urn:mif:71233afd-8ed2-5389-bb03-69d699d2653f"
- type: "evidenced-by"
  target: "urn:mif:0caa6d1b-a8b7-5b6c-bd7f-30be6a46f41b"
- type: "evidenced-by"
  target: "urn:mif:98e80c55-63cb-5662-872b-418231bdc1de"
temporal:
  validFrom: "2026-12-30T00:00:00Z"
  recordedAt: "2026-12-30T00:00:00Z"
provenance:
  sourceType: "agent_inferred"
  agent: "Claude Code with Claude Opus 5.6: five separate readers, one model; differences settled with the source"
  sourceRef: "modeled-information-format/mif-rs/blob/5fa392c29bdf4dde348ab3aab84fef58629d885c/docs/runbooks/RELEASING.md, modeled-information-format/mif-rs/blob/3c7a94a2394b04f173f407b76fc4161e009f582e/.github/skills/release/SKILL.md"
---

# Download each registry-served crate

Download each registry-served crate. A draft taken from the sources.

## Relationships

- followed-by [Compare each crate with the local package](urn:mif:5eb8c599-ca7f-505b-bf7a-ae5fca03a588)
- activity-performed-by [Publish workflow](urn:mif:71233afd-8ed2-5389-bb03-69d699d2653f)
- evidenced-by [RELEASING.md, line 203](urn:mif:0caa6d1b-a8b7-5b6c-bd7f-30be6a46f41b)
- evidenced-by [SKILL.md, line 209](urn:mif:98e80c55-63cb-5662-872b-418231bdc1de)
