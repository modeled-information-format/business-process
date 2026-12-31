---
id: "17a6e10c-700d-5a96-8f9c-ed0db6c8badb"
type: "procedural"
created: "2026-12-30T00:00:00Z"
modified: "2026-12-30T00:00:00Z"
title: "Tag is wrong"
summary: "Tag is wrong. A draft taken from the sources."
namespace: "_procedural/processes"
ontology:
  '@type': "OntologyReference"
  id: "business-process"
  version: "0.4.0"
entity:
  name: "Tag is wrong"
  entity_type: "process-exception"
  entity_id: "MIF-ORG-RELEASE-X3"
  exception_kind: "rework"
  sanctioned: "unknown"
  handling: "Delete the tag/release and re-cut"
  status: "draft"
  evidence_level: "quote-verified"
relationships:
- type: "exception-of"
  target: "urn:mif:2fcce89f-cc71-5d6c-9bd4-0a2a9365b41d"
- type: "evidenced-by"
  target: "urn:mif:1a69274b-6aaa-5cea-b29c-e01893d1d43a"
temporal:
  validFrom: "2026-12-30T00:00:00Z"
  recordedAt: "2026-12-30T00:00:00Z"
provenance:
  sourceType: "agent_inferred"
  agent: "Claude Code with Claude Opus 5.6: five separate readers, one model; differences settled with the source"
  sourceRef: "modeled-information-format/.github/blob/b05e28bc3015b7649f9f3108c6071a26638dc511/docs/runbooks/release-runbook.md"
---

# Tag is wrong

Tag is wrong. A draft taken from the sources.

## Relationships

- exception-of [Tag the version](urn:mif:2fcce89f-cc71-5d6c-9bd4-0a2a9365b41d)
- evidenced-by [release-runbook.md, lines 146-147](urn:mif:1a69274b-6aaa-5cea-b29c-e01893d1d43a)
