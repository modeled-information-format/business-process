---
id: "3674b490-3081-5785-a270-6625998f0b14"
type: "procedural"
created: "2026-12-30T00:00:00Z"
modified: "2026-12-30T00:00:00Z"
title: "Make the choice"
summary: "Make the choice. A draft taken from the sources."
namespace: "_procedural/processes"
ontology:
  '@type': "OntologyReference"
  id: "business-process"
  version: "0.2.0"
entity:
  name: "Make the choice"
  entity_type: "process-activity"
  entity_id: "MIF-ORG-RELEASE-A15"
  activity_type: "manual"
  display_order: 19
  known_ambiguities:
  - "The draft does not say whether the person works in a system. The activity_type is manual either way"
  status: "draft"
  evidence_level: "quote-verified"
relationships:
- type: "followed-by"
  target: "urn:mif:6a11761b-eb79-5f0e-92e6-aa8ddc94a027"
- type: "activity-performed-by"
  target: "urn:mif:3e693c85-856d-5f00-a40b-e4897c0d3ffd"
- type: "evidenced-by"
  target: "urn:mif:b88d65e8-0451-5405-b648-92072bfd4e32"
- type: "evidenced-by"
  target: "urn:mif:b55a7c9e-4fc2-531b-ad22-bfde94e5ab16"
temporal:
  validFrom: "2026-12-30T00:00:00Z"
  recordedAt: "2026-12-30T00:00:00Z"
provenance:
  sourceType: "agent_inferred"
  agent: "Claude Code with Claude Opus 5.6: five separate readers, one model; differences settled with the source"
  sourceRef: "modeled-information-format/.github/blob/b05e28bc3015b7649f9f3108c6071a26638dc511/docs/runbooks/release-runbook.md"
---

# Make the choice

Make the choice. A draft taken from the sources.

## Relationships

- followed-by [Record each answer on its decision sub-issue and in the release workplan issue](urn:mif:6a11761b-eb79-5f0e-92e6-aa8ddc94a027)
- activity-performed-by [Maintainer](urn:mif:3e693c85-856d-5f00-a40b-e4897c0d3ffd)
- evidenced-by [release-runbook.md, line 87](urn:mif:b88d65e8-0451-5405-b648-92072bfd4e32)
- evidenced-by [release-runbook.md, line 28](urn:mif:b55a7c9e-4fc2-531b-ad22-bfde94e5ab16)
