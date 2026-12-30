---
id: "d387a2ac-27d7-57b5-8e54-87c702cd2470"
type: "procedural"
created: "2026-12-30T00:00:00Z"
modified: "2026-12-30T00:00:00Z"
title: "Bad artifact blocked"
summary: "Bad artifact blocked. A draft taken from the sources."
namespace: "_procedural/processes"
ontology:
  '@type': "OntologyReference"
  id: "business-process"
  version: "0.2.0"
entity:
  name: "Bad artifact blocked"
  entity_type: "process-exception"
  entity_id: "MIF-ORG-RELEASE-X4"
  exception_kind: "exception"
  sanctioned: "unknown"
  handling: "The fail-closed verify blocks the bad artifact from publishing"
  status: "draft"
  evidence_level: "quote-verified"
relationships:
- type: "exception-of"
  target: "urn:mif:2d63dac8-aeb8-5f95-82d6-bc45938c61b6"
- type: "evidenced-by"
  target: "urn:mif:294ece3d-2e1f-58c3-997c-22008c2ba3c4"
temporal:
  validFrom: "2026-12-30T00:00:00Z"
  recordedAt: "2026-12-30T00:00:00Z"
provenance:
  sourceType: "agent_inferred"
  agent: "Claude Code with Claude Opus 5.6: five separate readers, one model; differences settled with the source"
  sourceRef: "modeled-information-format/.github/blob/b05e28bc3015b7649f9f3108c6071a26638dc511/docs/runbooks/release-runbook.md"
---

# Bad artifact blocked

Bad artifact blocked. A draft taken from the sources.

## Relationships

- exception-of [Run the attested pipeline](urn:mif:2d63dac8-aeb8-5f95-82d6-bc45938c61b6)
- evidenced-by [release-runbook.md, line 146](urn:mif:294ece3d-2e1f-58c3-997c-22008c2ba3c4)
