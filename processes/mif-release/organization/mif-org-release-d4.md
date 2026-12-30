---
id: "e5d49107-bf89-5c6a-a48d-2818f315cbbb"
type: "procedural"
created: "2026-12-30T00:00:00Z"
modified: "2026-12-30T00:00:00Z"
title: "Is the release staged on a dedicated integration branch?"
summary: "Is the release staged on a dedicated integration branch? A draft taken from the sources."
namespace: "_procedural/processes"
ontology:
  '@type': "OntologyReference"
  id: "business-process"
  version: "0.2.0"
entity:
  name: "Is the release staged on a dedicated integration branch?"
  entity_type: "decision-point"
  entity_id: "MIF-ORG-RELEASE-D4"
  gateway_kind: "exclusive"
  direction: "split"
  question: "Is the release staged on a dedicated integration branch?"
  judgment_needed: false
  outcomes:
  - label: "Integration branch"
    target_id: "MIF-ORG-RELEASE-A19"
    condition: "The release is staged on a dedicated integration branch (a large/divergent release)"
  - label: "Main"
    target_id: "MIF-ORG-RELEASE-A20"
    is_default: true
  status: "draft"
  evidence_level: "quote-verified"
relationships:
- type: "followed-by"
  target: "urn:mif:d0a12af1-e17b-5cbb-bea5-767da445211d"
- type: "followed-by"
  target: "urn:mif:27428232-743c-5418-8c9a-b00baf514f1d"
- type: "evidenced-by"
  target: "urn:mif:37bcb704-de0d-5269-940f-bcd19a87eeba"
- type: "evidenced-by"
  target: "urn:mif:7e4c9562-391b-5bc8-9ef0-cba06c34eec6"
temporal:
  validFrom: "2026-12-30T00:00:00Z"
  recordedAt: "2026-12-30T00:00:00Z"
provenance:
  sourceType: "agent_inferred"
  agent: "Claude Code with Claude Opus 5.6: five separate readers, one model; differences settled with the source"
  sourceRef: "modeled-information-format/.github/blob/b05e28bc3015b7649f9f3108c6071a26638dc511/docs/runbooks/release-runbook.md"
---

# Is the release staged on a dedicated integration branch?

Is the release staged on a dedicated integration branch? A draft taken from the sources.

## Relationships

- followed-by [Target the integration branch](urn:mif:d0a12af1-e17b-5cbb-bea5-767da445211d)
- followed-by [Drive the reviews](urn:mif:27428232-743c-5418-8c9a-b00baf514f1d)
- evidenced-by [release-runbook.md, lines 107-108](urn:mif:37bcb704-de0d-5269-940f-bcd19a87eeba)
- evidenced-by [release-runbook.md, line 106](urn:mif:7e4c9562-391b-5bc8-9ef0-cba06c34eec6)
