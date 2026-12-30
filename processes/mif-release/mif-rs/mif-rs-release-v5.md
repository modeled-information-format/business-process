---
id: "22efea0e-61fd-5207-9ca1-ac4f2e7d3bb9"
type: "procedural"
created: "2026-12-30T00:00:00Z"
modified: "2026-12-30T00:00:00Z"
title: "Verify the provenance of each binary"
summary: "Verify the provenance of each binary. A draft taken from the sources."
namespace: "_procedural/processes"
ontology:
  '@type': "OntologyReference"
  id: "business-process"
  version: "0.2.0"
entity:
  name: "Verify the provenance of each binary"
  entity_type: "process-activity"
  entity_id: "MIF-RS-RELEASE-V5"
  activity_type: "service"
  display_order: 98
  known_ambiguities:
  - "That the /release skill does this step rests on one general sentence in RELEASING.md (lines 50-51). The step itself names nobody"
  status: "draft"
  evidence_level: "quote-verified"
relationships:
- type: "followed-by"
  target: "urn:mif:09b97c86-31e6-50a2-930e-d35d804a3807"
- type: "activity-performed-by"
  target: "urn:mif:100b6046-3274-540a-a1a8-c910174342df"
- type: "evidenced-by"
  target: "urn:mif:4c180f2a-5987-5e7b-a6d4-21b5a03c958e"
- type: "evidenced-by"
  target: "urn:mif:d2ec32d8-ccee-520e-8678-dc32d79232ec"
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

# Verify the provenance of each binary

Verify the provenance of each binary. A draft taken from the sources.

## Relationships

- followed-by [Verify the SBOM binding of each binary](urn:mif:09b97c86-31e6-50a2-930e-d35d804a3807)
- activity-performed-by [/release skill](urn:mif:100b6046-3274-540a-a1a8-c910174342df)
- evidenced-by [SKILL.md, line 280](urn:mif:4c180f2a-5987-5e7b-a6d4-21b5a03c958e)
- evidenced-by [RELEASING.md, line 264](urn:mif:d2ec32d8-ccee-520e-8678-dc32d79232ec)
- evidenced-by [RELEASING.md, lines 50-51](urn:mif:f720ef45-a411-5547-bb05-db84cdc44a88)
