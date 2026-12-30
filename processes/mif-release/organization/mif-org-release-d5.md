---
id: "b32535ee-dedc-5204-9a70-11ad3bab4b8c"
type: "procedural"
created: "2026-12-30T00:00:00Z"
modified: "2026-12-30T00:00:00Z"
title: "Is the finding a known false positive?"
summary: "Is the finding a known false positive? A draft taken from the sources."
namespace: "_procedural/processes"
ontology:
  '@type': "OntologyReference"
  id: "business-process"
  version: "0.2.0"
entity:
  name: "Is the finding a known false positive?"
  entity_type: "decision-point"
  entity_id: "MIF-ORG-RELEASE-D5"
  gateway_kind: "exclusive"
  direction: "split"
  question: "Is the finding a known false positive?"
  judgment_needed: false
  outcomes:
  - label: "Known false positive"
    target_id: "MIF-ORG-RELEASE-A21"
    condition: "The finding is a known false positive"
  - label: "Other finding"
    target_id: "MIF-ORG-RELEASE-A22"
    is_default: true
  status: "draft"
  evidence_level: "quote-verified"
relationships:
- type: "followed-by"
  target: "urn:mif:9d668837-dd55-5e18-8342-1776d6e021ab"
- type: "followed-by"
  target: "urn:mif:e566903c-78d3-51f9-936c-0f152df7f006"
- type: "evidenced-by"
  target: "urn:mif:799d9959-8fa2-5e9f-8d6c-6acbcba86cef"
temporal:
  validFrom: "2026-12-30T00:00:00Z"
  recordedAt: "2026-12-30T00:00:00Z"
provenance:
  sourceType: "agent_inferred"
  agent: "Claude Code with Claude Opus 5.6: five separate readers, one model; differences settled with the source"
  sourceRef: "modeled-information-format/.github/blob/b05e28bc3015b7649f9f3108c6071a26638dc511/docs/runbooks/release-runbook.md"
---

# Is the finding a known false positive?

Is the finding a known false positive? A draft taken from the sources.

## Relationships

- followed-by [Reject the known false positive with a written rationale](urn:mif:9d668837-dd55-5e18-8342-1776d6e021ab)
- followed-by [Resolve the review thread](urn:mif:e566903c-78d3-51f9-936c-0f152df7f006)
- evidenced-by [release-runbook.md, lines 110-111](urn:mif:799d9959-8fa2-5e9f-8d6c-6acbcba86cef)
