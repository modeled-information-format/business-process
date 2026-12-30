---
id: "50bc4ff1-6d17-59c0-a77d-dfe368db04f8"
type: "procedural"
created: "2026-12-30T00:00:00Z"
modified: "2026-12-30T00:00:00Z"
title: "Verify the live site, the served schema mirror, and a clean llms.txt"
summary: "Verify the live site, the served schema mirror, and a clean llms.txt. A draft taken from the sources."
namespace: "_procedural/processes"
ontology:
  '@type': "OntologyReference"
  id: "business-process"
  version: "0.2.0"
entity:
  name: "Verify the live site, the served schema mirror, and a clean llms.txt"
  entity_type: "process-activity"
  entity_id: "MIF-ORG-RELEASE-A33"
  activity_type: "manual"
  display_order: 41
  known_ambiguities:
  - "That the release driver does this step rests on one general sentence in the runbook (line 29). The step itself names nobody"
  - "The sources do not say whether a person or a system does this. The activity_type is assumed"
  status: "draft"
  evidence_level: "quote-verified"
relationships:
- type: "followed-by"
  target: "urn:mif:f6fcccaa-618f-5a99-854a-05f71a16f976"
- type: "activity-performed-by"
  target: "urn:mif:76e9a451-decb-5fd7-a132-ee1d4fed9305"
- type: "evidenced-by"
  target: "urn:mif:b794ebe6-ad8b-5b48-be4f-26de04aeb3b9"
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

# Verify the live site, the served schema mirror, and a clean llms.txt

Verify the live site, the served schema mirror, and a clean llms.txt. A draft taken from the sources.

## Relationships

- followed-by [Apply the status flip](urn:mif:f6fcccaa-618f-5a99-854a-05f71a16f976)
- activity-performed-by [Release driver](urn:mif:76e9a451-decb-5fd7-a132-ee1d4fed9305)
- evidenced-by [release-runbook.md, line 127](urn:mif:b794ebe6-ad8b-5b48-be4f-26de04aeb3b9)
- evidenced-by [release-runbook.md, line 29](urn:mif:2715b44b-3cb5-53c9-9204-2ffb33d1b27b)
