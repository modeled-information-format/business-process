---
id: "5f4da9a0-75b2-589f-8465-ea0424296f53"
type: "procedural"
created: "2026-12-30T00:00:00Z"
modified: "2026-12-30T00:00:00Z"
title: "Create each subtask as a real GitHub sub-issue linked to its epic"
summary: "Create each subtask as a real GitHub sub-issue linked to its epic. A draft taken from the sources."
namespace: "_procedural/processes"
ontology:
  '@type': "OntologyReference"
  id: "business-process"
  version: "0.4.0"
entity:
  name: "Create each subtask as a real GitHub sub-issue linked to its epic"
  entity_type: "process-activity"
  entity_id: "MIF-ORG-RELEASE-A10"
  activity_type: "manual"
  display_order: 12
  known_ambiguities:
  - "That the release driver does this step rests on one general sentence in the runbook (line 29). The step itself names nobody"
  - "The sources do not say whether a person or a system does this. The activity_type is assumed"
  status: "draft"
  evidence_level: "quote-verified"
relationships:
- type: "followed-by"
  target: "urn:mif:270d3925-64a8-50b9-8432-4dc5e66a3b1b"
- type: "activity-performed-by"
  target: "urn:mif:76e9a451-decb-5fd7-a132-ee1d4fed9305"
- type: "evidenced-by"
  target: "urn:mif:71ffbc89-be9e-5f94-a3a5-d3aaf3ba0706"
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

# Create each subtask as a real GitHub sub-issue linked to its epic

Create each subtask as a real GitHub sub-issue linked to its epic. A draft taken from the sources.

## Relationships

- followed-by [Are the epic/subtask labels missing?](urn:mif:270d3925-64a8-50b9-8432-4dc5e66a3b1b)
- activity-performed-by [Release driver](urn:mif:76e9a451-decb-5fd7-a132-ee1d4fed9305)
- evidenced-by [release-runbook.md, line 77](urn:mif:71ffbc89-be9e-5f94-a3a5-d3aaf3ba0706)
- evidenced-by [release-runbook.md, line 29](urn:mif:2715b44b-3cb5-53c9-9204-2ffb33d1b27b)
