---
id: "ac29adf5-03ac-5c8e-9609-43da31c5feee"
type: "procedural"
created: "2026-12-30T00:00:00Z"
modified: "2026-12-30T00:00:00Z"
title: "Publish the crates to crates.io"
summary: "Publish the crates to crates.io. A draft taken from the sources."
namespace: "_procedural/processes"
ontology:
  '@type': "OntologyReference"
  id: "business-process"
  version: "0.3.0"
entity:
  name: "Publish the crates to crates.io"
  entity_type: "process-activity"
  entity_id: "MIF-RS-RELEASE-C4"
  activity_type: "service"
  display_order: 80
  log_names:
  - "Run the workflow Publish to crates.io"
  status: "draft"
  evidence_level: "quote-verified"
relationships:
- type: "followed-by"
  target: "urn:mif:a8a63405-72e2-535a-ab11-f5d4b3efbb4c"
- type: "activity-performed-by"
  target: "urn:mif:71233afd-8ed2-5389-bb03-69d699d2653f"
- type: "evidenced-by"
  target: "urn:mif:394874e9-c098-591b-929e-6725db335562"
- type: "evidenced-by"
  target: "urn:mif:0f5cf8ae-b1d6-5c7f-b12b-8cca1c9e8d77"
temporal:
  validFrom: "2026-12-30T00:00:00Z"
  recordedAt: "2026-12-30T00:00:00Z"
provenance:
  sourceType: "agent_inferred"
  agent: "Claude Code with Claude Opus 5.6: five separate readers, one model; differences settled with the source"
  sourceRef: "modeled-information-format/mif-rs/blob/5fa392c29bdf4dde348ab3aab84fef58629d885c/docs/runbooks/RELEASING.md, modeled-information-format/mif-rs/blob/3c7a94a2394b04f173f407b76fc4161e009f582e/.github/skills/release/SKILL.md"
---

# Publish the crates to crates.io

Publish the crates to crates.io. A draft taken from the sources.

## Relationships

- followed-by [Download each registry-served crate](urn:mif:a8a63405-72e2-535a-ab11-f5d4b3efbb4c)
- activity-performed-by [Publish workflow](urn:mif:71233afd-8ed2-5389-bb03-69d699d2653f)
- evidenced-by [RELEASING.md, line 203](urn:mif:394874e9-c098-591b-929e-6725db335562)
- evidenced-by [SKILL.md, line 208](urn:mif:0f5cf8ae-b1d6-5c7f-b12b-8cca1c9e8d77)
