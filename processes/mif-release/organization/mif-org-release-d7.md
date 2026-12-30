---
id: "c28abbff-49d6-5d8e-851c-75bbc8660f37"
type: "procedural"
created: "2026-12-30T00:00:00Z"
modified: "2026-12-30T00:00:00Z"
title: "Is the release state already on main?"
summary: "Is the release state already on main? A draft taken from the sources."
namespace: "_procedural/processes"
ontology:
  '@type': "OntologyReference"
  id: "business-process"
  version: "0.3.0"
entity:
  name: "Is the release state already on main?"
  entity_type: "decision-point"
  entity_id: "MIF-ORG-RELEASE-D7"
  gateway_kind: "exclusive"
  direction: "split"
  question: "Is the release state already on main?"
  judgment_needed: false
  outcomes:
  - label: "GitHub Flow"
    target_id: "MIF-ORG-RELEASE-A32"
    condition: "Under GitHub Flow the epic PRs already merged to `main`"
  - label: "Integration branch"
    target_id: "MIF-ORG-RELEASE-A31"
    condition: "The integration-branch exception applies"
  status: "draft"
  evidence_level: "quote-verified"
relationships:
- type: "followed-by"
  target: "urn:mif:58a63e98-d270-5bb7-b3e6-1c216a771c19"
- type: "followed-by"
  target: "urn:mif:6010ba2e-e9c5-5ee9-b8a3-d7807acb9036"
- type: "evidenced-by"
  target: "urn:mif:3b0543ea-d261-5faa-be8d-b909efca88ee"
- type: "evidenced-by"
  target: "urn:mif:0c99ec17-904a-56d1-a47d-1e8ff8902db7"
temporal:
  validFrom: "2026-12-30T00:00:00Z"
  recordedAt: "2026-12-30T00:00:00Z"
provenance:
  sourceType: "agent_inferred"
  agent: "Claude Code with Claude Opus 5.6: five separate readers, one model; differences settled with the source"
  sourceRef: "modeled-information-format/.github/blob/b05e28bc3015b7649f9f3108c6071a26638dc511/docs/runbooks/release-runbook.md"
---

# Is the release state already on main?

Is the release state already on main? A draft taken from the sources.

## Relationships

- followed-by [Deploy the site](urn:mif:58a63e98-d270-5bb7-b3e6-1c216a771c19)
- followed-by [Merge the integration branch to main via PR with a merge commit](urn:mif:6010ba2e-e9c5-5ee9-b8a3-d7807acb9036)
- evidenced-by [release-runbook.md, lines 120-121](urn:mif:3b0543ea-d261-5faa-be8d-b909efca88ee)
- evidenced-by [release-runbook.md, lines 121-122](urn:mif:0c99ec17-904a-56d1-a47d-1e8ff8902db7)
