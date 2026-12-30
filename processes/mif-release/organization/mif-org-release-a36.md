---
id: "c30856ca-7d79-5f1c-86c1-411abae7e577"
type: "procedural"
created: "2026-12-30T00:00:00Z"
modified: "2026-12-30T00:00:00Z"
title: "Create the GitHub Release"
summary: "Create the GitHub Release. A draft taken from the sources."
namespace: "_procedural/processes"
ontology:
  '@type': "OntologyReference"
  id: "business-process"
  version: "0.3.0"
entity:
  name: "Create the GitHub Release"
  entity_type: "process-activity"
  entity_id: "MIF-ORG-RELEASE-A36"
  activity_type: "manual"
  display_order: 44
  log_names:
  - "Publish the release"
  known_ambiguities:
  - "That the release driver does this step rests on one general sentence in the runbook (line 29). The step itself names nobody"
  - "The sources do not say whether a person or a system does this. The activity_type is assumed"
  status: "draft"
  evidence_level: "quote-verified"
relationships:
- type: "followed-by"
  target: "urn:mif:2d63dac8-aeb8-5f95-82d6-bc45938c61b6"
- type: "activity-performed-by"
  target: "urn:mif:76e9a451-decb-5fd7-a132-ee1d4fed9305"
- type: "evidenced-by"
  target: "urn:mif:71c3c4ad-7b71-5d5b-8f11-0a21095f73bc"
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

# Create the GitHub Release

Create the GitHub Release. A draft taken from the sources.

## Relationships

- followed-by [Run the attested pipeline](urn:mif:2d63dac8-aeb8-5f95-82d6-bc45938c61b6)
- activity-performed-by [Release driver](urn:mif:76e9a451-decb-5fd7-a132-ee1d4fed9305)
- evidenced-by [release-runbook.md, line 129](urn:mif:71c3c4ad-7b71-5d5b-8f11-0a21095f73bc)
- evidenced-by [release-runbook.md, line 29](urn:mif:2715b44b-3cb5-53c9-9204-2ffb33d1b27b)
