---
id: "910af840-3aa8-5933-bb42-76e5ee40e5b2"
type: "procedural"
created: "2026-12-30T00:00:00Z"
modified: "2026-12-30T00:00:00Z"
title: "Produce the audit report"
summary: "Produce the audit report. A draft taken from the sources."
namespace: "_procedural/processes"
ontology:
  '@type': "OntologyReference"
  id: "business-process"
  version: "0.3.0"
entity:
  name: "Produce the audit report"
  entity_type: "process-activity"
  entity_id: "MIF-ORG-RELEASE-A7"
  activity_type: "manual"
  display_order: 9
  known_ambiguities:
  - "That the release driver does this step rests on one general sentence in the runbook (line 29). The step itself names nobody"
  - "The sources do not say whether a person or a system does this. The activity_type is assumed"
  status: "draft"
  evidence_level: "quote-verified"
relationships:
- type: "followed-by"
  target: "urn:mif:cd639514-1a11-56bb-a757-754bab8a6176"
- type: "activity-performed-by"
  target: "urn:mif:76e9a451-decb-5fd7-a132-ee1d4fed9305"
- type: "evidenced-by"
  target: "urn:mif:1917a10c-468a-57b6-a5de-f732ca92a59a"
- type: "evidenced-by"
  target: "urn:mif:44ac467e-3087-584a-bb5d-3593fce46ce9"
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

# Produce the audit report

Produce the audit report. A draft taken from the sources.

## Relationships

- followed-by [Group findings into epics](urn:mif:cd639514-1a11-56bb-a757-754bab8a6176)
- activity-performed-by [Release driver](urn:mif:76e9a451-decb-5fd7-a132-ee1d4fed9305)
- evidenced-by [release-runbook.md, lines 66-67](urn:mif:1917a10c-468a-57b6-a5de-f732ca92a59a)
- evidenced-by [release-runbook.md, line 54](urn:mif:44ac467e-3087-584a-bb5d-3593fce46ce9)
- evidenced-by [release-runbook.md, line 29](urn:mif:2715b44b-3cb5-53c9-9204-2ffb33d1b27b)
