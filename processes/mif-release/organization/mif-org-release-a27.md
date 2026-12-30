---
id: "963393ea-f656-58a6-82d3-14a13b92e6fa"
type: "procedural"
created: "2026-12-30T00:00:00Z"
modified: "2026-12-30T00:00:00Z"
title: "Give the go for the cutover"
summary: "Give the go for the cutover. A draft taken from the sources."
namespace: "_procedural/processes"
ontology:
  '@type': "OntologyReference"
  id: "business-process"
  version: "0.3.0"
entity:
  name: "Give the go for the cutover"
  entity_type: "process-activity"
  entity_id: "MIF-ORG-RELEASE-A27"
  activity_type: "manual"
  display_order: 34
  known_ambiguities:
  - "The draft does not say whether the person works in a system. The activity_type is manual either way"
  status: "draft"
  evidence_level: "quote-verified"
relationships:
- type: "followed-by"
  target: "urn:mif:6e6163fb-5aee-5473-9a90-854f6c23c7a8"
- type: "activity-performed-by"
  target: "urn:mif:3e693c85-856d-5f00-a40b-e4897c0d3ffd"
- type: "evidenced-by"
  target: "urn:mif:7c5b142f-c23b-5cc2-8cc1-25354798f072"
- type: "evidenced-by"
  target: "urn:mif:0cea1c96-20dc-5ee0-b41e-7cfbde1be94f"
temporal:
  validFrom: "2026-12-30T00:00:00Z"
  recordedAt: "2026-12-30T00:00:00Z"
provenance:
  sourceType: "agent_inferred"
  agent: "Claude Code with Claude Opus 5.6: five separate readers, one model; differences settled with the source"
  sourceRef: "modeled-information-format/.github/blob/b05e28bc3015b7649f9f3108c6071a26638dc511/docs/runbooks/release-runbook.md"
---

# Give the go for the cutover

Give the go for the cutover. A draft taken from the sources.

## Relationships

- followed-by [Apply the release-status decision](urn:mif:6e6163fb-5aee-5473-9a90-854f6c23c7a8)
- activity-performed-by [Maintainer](urn:mif:3e693c85-856d-5f00-a40b-e4897c0d3ffd)
- evidenced-by [release-runbook.md, line 115](urn:mif:7c5b142f-c23b-5cc2-8cc1-25354798f072)
- evidenced-by [release-runbook.md, line 28](urn:mif:0cea1c96-20dc-5ee0-b41e-7cfbde1be94f)
