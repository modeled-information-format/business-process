---
id: "c69cf4fe-7351-5efb-aa5f-915564a25622"
type: "procedural"
created: "2026-12-30T00:00:00Z"
modified: "2026-12-30T00:00:00Z"
title: "Was an integration branch used?"
summary: "Was an integration branch used? A draft taken from the sources."
namespace: "_procedural/processes"
ontology:
  '@type': "OntologyReference"
  id: "business-process"
  version: "0.4.0"
entity:
  name: "Was an integration branch used?"
  entity_type: "decision-point"
  entity_id: "MIF-ORG-RELEASE-D10"
  gateway_kind: "exclusive"
  direction: "split"
  question: "Was an integration branch used?"
  judgment_needed: false
  outcomes:
  - label: "Integration branch"
    target_id: "MIF-ORG-RELEASE-A40"
    condition: "The integration-branch exception applies"
  - label: "GitHub Flow"
    target_id: "MIF-ORG-RELEASE-E3"
    condition: "GitHub Flow branches are already deleted on merge"
  status: "draft"
  evidence_level: "quote-verified"
relationships:
- type: "followed-by"
  target: "urn:mif:24488954-d5ed-54a6-97c9-8eba407517e6"
- type: "followed-by"
  target: "urn:mif:58c2ddb8-24fa-5319-b76d-4ca1aeb9885d"
- type: "evidenced-by"
  target: "urn:mif:e7565d5f-bc9f-5e7a-8b5c-cda6541f67e1"
temporal:
  validFrom: "2026-12-30T00:00:00Z"
  recordedAt: "2026-12-30T00:00:00Z"
provenance:
  sourceType: "agent_inferred"
  agent: "Claude Code with Claude Opus 5.6: five separate readers, one model; differences settled with the source"
  sourceRef: "modeled-information-format/.github/blob/b05e28bc3015b7649f9f3108c6071a26638dc511/docs/runbooks/release-runbook.md"
---

# Was an integration branch used?

Was an integration branch used? A draft taken from the sources.

## Relationships

- followed-by [Delete the integration branch](urn:mif:24488954-d5ed-54a6-97c9-8eba407517e6)
- followed-by [The release is published and verified](urn:mif:58c2ddb8-24fa-5319-b76d-4ca1aeb9885d)
- evidenced-by [release-runbook.md, lines 139-140](urn:mif:e7565d5f-bc9f-5e7a-8b5c-cda6541f67e1)
