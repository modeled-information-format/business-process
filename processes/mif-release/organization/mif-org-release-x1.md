---
id: "4d073173-d150-5825-810a-54e08cbec8e8"
type: "procedural"
created: "2026-12-30T00:00:00Z"
modified: "2026-12-30T00:00:00Z"
title: "Release staged on an integration branch"
summary: "Release staged on an integration branch. A draft taken from the sources."
namespace: "_procedural/processes"
ontology:
  '@type': "OntologyReference"
  id: "business-process"
  version: "0.2.0"
entity:
  name: "Release staged on an integration branch"
  entity_type: "process-exception"
  entity_id: "MIF-ORG-RELEASE-X1"
  exception_kind: "exception"
  sanctioned: "unknown"
  handling: "The epic PRs target the integration branch, which is merged to `main` and pruned at cutover"
  status: "draft"
  evidence_level: "quote-verified"
relationships:
- type: "exception-of"
  target: "urn:mif:cadf317e-c3f9-5b48-ab00-68967b523d03"
- type: "handled-by-activity"
  target: "urn:mif:d0a12af1-e17b-5cbb-bea5-767da445211d"
- type: "evidenced-by"
  target: "urn:mif:5f0dfef0-d63a-57f8-802f-be40c0e0258a"
- type: "evidenced-by"
  target: "urn:mif:35b7c273-2542-592c-a799-d14d6b7eaa32"
temporal:
  validFrom: "2026-12-30T00:00:00Z"
  recordedAt: "2026-12-30T00:00:00Z"
provenance:
  sourceType: "agent_inferred"
  agent: "Claude Code with Claude Opus 5.6: five separate readers, one model; differences settled with the source"
  sourceRef: "modeled-information-format/.github/blob/b05e28bc3015b7649f9f3108c6071a26638dc511/docs/runbooks/release-runbook.md"
---

# Release staged on an integration branch

Release staged on an integration branch. A draft taken from the sources.

## Relationships

- exception-of [Open one short-lived branch and one PR per epic](urn:mif:cadf317e-c3f9-5b48-ab00-68967b523d03)
- handled-by-activity [Target the integration branch](urn:mif:d0a12af1-e17b-5cbb-bea5-767da445211d)
- evidenced-by [release-runbook.md, lines 47-48](urn:mif:5f0dfef0-d63a-57f8-802f-be40c0e0258a)
- evidenced-by [release-runbook.md, lines 107-109](urn:mif:35b7c273-2542-592c-a799-d14d6b7eaa32)
