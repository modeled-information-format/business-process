---
id: "aa340382-62b0-55b7-a8ef-dfba6739a4fa"
type: "procedural"
created: "2026-12-30T00:00:00Z"
modified: "2026-12-30T00:00:00Z"
title: "Run the full suite on the PR"
summary: "Run the full suite on the PR. A draft taken from the sources."
namespace: "_procedural/processes"
ontology:
  '@type': "OntologyReference"
  id: "business-process"
  version: "0.3.0"
entity:
  name: "Run the full suite on the PR"
  entity_type: "process-activity"
  entity_id: "MIF-RS-RELEASE-A31"
  activity_type: "service"
  display_order: 44
  status: "draft"
  evidence_level: "quote-verified"
relationships:
- type: "followed-by"
  target: "urn:mif:b5bc685a-d3d4-5ec3-a435-4b51bad59932"
- type: "activity-performed-by"
  target: "urn:mif:34f42260-ecbb-51e4-b339-9c2b44a0683d"
- type: "evidenced-by"
  target: "urn:mif:d113d4e7-876d-5b23-bafe-2f0324dab164"
temporal:
  validFrom: "2026-12-30T00:00:00Z"
  recordedAt: "2026-12-30T00:00:00Z"
provenance:
  sourceType: "agent_inferred"
  agent: "Claude Code with Claude Opus 5.6: five separate readers, one model; differences settled with the source"
  sourceRef: "modeled-information-format/mif-rs/blob/5fa392c29bdf4dde348ab3aab84fef58629d885c/docs/runbooks/RELEASING.md, modeled-information-format/mif-rs/blob/3c7a94a2394b04f173f407b76fc4161e009f582e/.github/skills/release/SKILL.md"
---

# Run the full suite on the PR

Run the full suite on the PR. A draft taken from the sources.

## Relationships

- followed-by [Monitor the PR](urn:mif:b5bc685a-d3d4-5ec3-a435-4b51bad59932)
- activity-performed-by [PR's CI](urn:mif:34f42260-ecbb-51e4-b339-9c2b44a0683d)
- evidenced-by [SKILL.md, lines 149-150](urn:mif:d113d4e7-876d-5b23-bafe-2f0324dab164)
