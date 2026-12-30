---
id: "09b97c86-31e6-50a2-930e-d35d804a3807"
type: "procedural"
created: "2026-12-30T00:00:00Z"
modified: "2026-12-30T00:00:00Z"
title: "Verify the SBOM binding of each binary"
summary: "Verify the SBOM binding of each binary. A draft taken from the sources."
namespace: "_procedural/processes"
ontology:
  '@type': "OntologyReference"
  id: "business-process"
  version: "0.2.0"
entity:
  name: "Verify the SBOM binding of each binary"
  entity_type: "process-activity"
  entity_id: "MIF-RS-RELEASE-V6"
  activity_type: "service"
  display_order: 99
  known_ambiguities:
  - "That the /release skill does this step rests on one general sentence in RELEASING.md (lines 50-51). The step itself names nobody"
  status: "draft"
  evidence_level: "quote-verified"
relationships:
- type: "followed-by"
  target: "urn:mif:8f5488c9-9eca-5609-a5e3-f1e9702188ff"
- type: "activity-performed-by"
  target: "urn:mif:100b6046-3274-540a-a1a8-c910174342df"
- type: "evidenced-by"
  target: "urn:mif:f2c56370-68e7-5d75-ac9a-4d103ccd032e"
- type: "evidenced-by"
  target: "urn:mif:d55c6fd7-fcce-5597-b615-ecee16ef6637"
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

# Verify the SBOM binding of each binary

Verify the SBOM binding of each binary. A draft taken from the sources.

## Relationships

- followed-by [Verify the checksums](urn:mif:8f5488c9-9eca-5609-a5e3-f1e9702188ff)
- activity-performed-by [/release skill](urn:mif:100b6046-3274-540a-a1a8-c910174342df)
- evidenced-by [SKILL.md, line 282](urn:mif:f2c56370-68e7-5d75-ac9a-4d103ccd032e)
- evidenced-by [RELEASING.md, line 273](urn:mif:d55c6fd7-fcce-5597-b615-ecee16ef6637)
- evidenced-by [RELEASING.md, lines 50-51](urn:mif:f720ef45-a411-5547-bb05-db84cdc44a88)
