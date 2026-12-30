---
id: "6010ba2e-e9c5-5ee9-b8a3-d7807acb9036"
type: "procedural"
created: "2026-12-30T00:00:00Z"
modified: "2026-12-30T00:00:00Z"
title: "Merge the integration branch to main via PR with a merge commit"
summary: "Merge the integration branch to main via PR with a merge commit. A draft taken from the sources."
namespace: "_procedural/processes"
ontology:
  '@type': "OntologyReference"
  id: "business-process"
  version: "0.3.0"
entity:
  name: "Merge the integration branch to main via PR with a merge commit"
  entity_type: "process-activity"
  entity_id: "MIF-ORG-RELEASE-A31"
  activity_type: "manual"
  display_order: 39
  known_ambiguities:
  - "That the release driver does this step rests on one general sentence in the runbook (line 29). The step itself names nobody"
  - "The sources do not say whether a person or a system does this. The activity_type is assumed"
  status: "draft"
  evidence_level: "quote-verified"
relationships:
- type: "followed-by"
  target: "urn:mif:58a63e98-d270-5bb7-b3e6-1c216a771c19"
- type: "activity-performed-by"
  target: "urn:mif:76e9a451-decb-5fd7-a132-ee1d4fed9305"
- type: "evidenced-by"
  target: "urn:mif:90bd15d9-cf00-5194-b08b-48cdb546fce8"
- type: "evidenced-by"
  target: "urn:mif:2715b44b-3cb5-53c9-9204-2ffb33d1b27b"
temporal:
  validFrom: "2026-12-30T00:00:00Z"
  recordedAt: "2026-12-30T00:00:00Z"
provenance:
  sourceType: "agent_inferred"
  agent: "Claude Code with Claude Opus 5.6: five separate readers, one model; differences settled with the source"
  sourceRef: "modeled-information-format/.github/blob/b05e28bc3015b7649f9f3108c6071a26638dc511/docs/runbooks/release-runbook.md"
---

# Merge the integration branch to main via PR with a merge commit

Merge the integration branch to main via PR with a merge commit. A draft taken from the sources.

## Relationships

- followed-by [Deploy the site](urn:mif:58a63e98-d270-5bb7-b3e6-1c216a771c19)
- activity-performed-by [Release driver](urn:mif:76e9a451-decb-5fd7-a132-ee1d4fed9305)
- evidenced-by [release-runbook.md, lines 122-123](urn:mif:90bd15d9-cf00-5194-b08b-48cdb546fce8)
- evidenced-by [release-runbook.md, line 29](urn:mif:2715b44b-3cb5-53c9-9204-2ffb33d1b27b)
