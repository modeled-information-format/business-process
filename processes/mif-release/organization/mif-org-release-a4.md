---
id: "d2633793-c443-5cec-9e70-533bef840ed4"
type: "procedural"
created: "2026-12-30T00:00:00Z"
modified: "2026-12-30T00:00:00Z"
title: "Verify findings against ground truth"
summary: "Verify findings against ground truth. A draft taken from the sources."
namespace: "_procedural/processes"
ontology:
  '@type': "OntologyReference"
  id: "business-process"
  version: "0.4.0"
entity:
  name: "Verify findings against ground truth"
  entity_type: "process-activity"
  entity_id: "MIF-ORG-RELEASE-A4"
  activity_type: "manual"
  display_order: 5
  known_ambiguities:
  - "That the release driver does this step rests on one general sentence in the runbook (line 29). The step itself names nobody"
  - "The sources do not say whether a person or a system does this. The activity_type is assumed"
  status: "draft"
  evidence_level: "quote-verified"
relationships:
- type: "followed-by"
  target: "urn:mif:dd073182-adae-5838-963f-145d89fc4ac3"
- type: "activity-performed-by"
  target: "urn:mif:76e9a451-decb-5fd7-a132-ee1d4fed9305"
- type: "evidenced-by"
  target: "urn:mif:c396ba1c-9fcf-50f2-b237-a5895d32a9b7"
- type: "evidenced-by"
  target: "urn:mif:b3c1293d-e0cc-5433-86a2-f243062da8bc"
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

# Verify findings against ground truth

Verify findings against ground truth. A draft taken from the sources.

## Relationships

- followed-by [Is the finding confirmed?](urn:mif:dd073182-adae-5838-963f-145d89fc4ac3)
- activity-performed-by [Release driver](urn:mif:76e9a451-decb-5fd7-a132-ee1d4fed9305)
- evidenced-by [release-runbook.md, line 59](urn:mif:c396ba1c-9fcf-50f2-b237-a5895d32a9b7)
- evidenced-by [release-runbook.md, lines 60-61](urn:mif:b3c1293d-e0cc-5433-86a2-f243062da8bc)
- evidenced-by [release-runbook.md, line 29](urn:mif:2715b44b-3cb5-53c9-9204-2ffb33d1b27b)
