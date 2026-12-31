---
id: "8373cfe9-2183-5498-b37c-7f1b05b6d211"
type: "procedural"
created: "2026-12-30T00:00:00Z"
modified: "2026-12-30T00:00:00Z"
title: "Site rolled back"
summary: "Site rolled back. A draft taken from the sources."
namespace: "_procedural/processes"
ontology:
  '@type': "OntologyReference"
  id: "business-process"
  version: "0.4.0"
entity:
  name: "Site rolled back"
  entity_type: "process-exception"
  entity_id: "MIF-ORG-RELEASE-X2"
  exception_kind: "exception"
  sanctioned: "unknown"
  handling: "Revert the cutover merge on `main`, which re-deploys the prior state"
  status: "draft"
  evidence_level: "quote-verified"
relationships:
- type: "exception-of"
  target: "urn:mif:58a63e98-d270-5bb7-b3e6-1c216a771c19"
- type: "evidenced-by"
  target: "urn:mif:60360a21-fe46-5379-867c-100b0876cb4c"
temporal:
  validFrom: "2026-12-30T00:00:00Z"
  recordedAt: "2026-12-30T00:00:00Z"
provenance:
  sourceType: "agent_inferred"
  agent: "Claude Code with Claude Opus 5.6: five separate readers, one model; differences settled with the source"
  sourceRef: "modeled-information-format/.github/blob/b05e28bc3015b7649f9f3108c6071a26638dc511/docs/runbooks/release-runbook.md"
---

# Site rolled back

Site rolled back. A draft taken from the sources.

## Relationships

- exception-of [Deploy the site](urn:mif:58a63e98-d270-5bb7-b3e6-1c216a771c19)
- evidenced-by [release-runbook.md, line 145](urn:mif:60360a21-fe46-5379-867c-100b0876cb4c)
