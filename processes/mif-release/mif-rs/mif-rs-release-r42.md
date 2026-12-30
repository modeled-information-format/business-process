---
id: "1587a4cc-7aaf-5515-8230-73f6e2727964"
type: "semantic"
created: "2026-12-30T00:00:00Z"
modified: "2026-12-30T00:00:00Z"
title: "All version locations updated"
summary: "All version locations shall be updated."
namespace: "_semantic/process-rules"
ontology:
  '@type': "OntologyReference"
  id: "business-process"
  version: "0.2.0"
entity:
  name: "All version locations updated"
  entity_type: "process-rule"
  entity_id: "MIF-RS-RELEASE-R42"
  statements:
  - "All version locations shall be updated."
  constraint_type: "data"
  hardness: "hard"
  check_method: "not-checked"
  status: "proposed"
  evidence_level: "quote-verified"
relationships:
- type: "governs-work"
  target: "urn:mif:84472e40-d878-5d01-98fa-5367fb9cb497"
- type: "governs-work"
  target: "urn:mif:9d4df583-ab90-5196-a96f-323cfc8283c1"
- type: "governs-work"
  target: "urn:mif:bc82b28d-4275-5a0d-b557-e3dfd2fe0a8e"
- type: "governs-work"
  target: "urn:mif:d016dea8-0b87-5391-907d-0b9e419f4331"
- type: "governs-work"
  target: "urn:mif:d61e5c1c-c26f-508c-85d9-d8c09224e290"
- type: "governs-work"
  target: "urn:mif:4a3980c8-ee3d-5165-9a58-aee9387daff2"
- type: "evidenced-by"
  target: "urn:mif:e18c0238-8dd8-51f7-9473-fcccc55cdcdf"
temporal:
  validFrom: "2026-12-30T00:00:00Z"
  recordedAt: "2026-12-30T00:00:00Z"
provenance:
  sourceType: "agent_inferred"
  agent: "Claude Code with Claude Opus 5.6: five separate readers, one model; differences settled with the source"
  sourceRef: "modeled-information-format/mif-rs/blob/5fa392c29bdf4dde348ab3aab84fef58629d885c/docs/runbooks/RELEASING.md, modeled-information-format/mif-rs/blob/3c7a94a2394b04f173f407b76fc4161e009f582e/.github/skills/release/SKILL.md"
---

# All version locations updated

All version locations shall be updated.

## Relationships

- governs-work [Update the workspace version in `Cargo.toml`](urn:mif:84472e40-d878-5d01-98fa-5367fb9cb497)
- governs-work [Regenerate `Cargo.lock`](urn:mif:9d4df583-ab90-5196-a96f-323cfc8283c1)
- governs-work [Insert the new version heading in `CHANGELOG.md`](urn:mif:bc82b28d-4275-5a0d-b557-e3dfd2fe0a8e)
- governs-work [Update the compare links in `CHANGELOG.md`](urn:mif:d016dea8-0b87-5391-907d-0b9e419f4331)
- governs-work [Update the example versions in `SECURITY.md`](urn:mif:d61e5c1c-c26f-508c-85d9-d8c09224e290)
- governs-work [Update the version and the release date in `CITATION.cff`](urn:mif:4a3980c8-ee3d-5165-9a58-aee9387daff2)
- evidenced-by [SKILL.md, lines 137-138](urn:mif:e18c0238-8dd8-51f7-9473-fcccc55cdcdf)
