---
id: "6a2c1547-21ba-5085-87cc-62d6791dab15"
type: "procedural"
created: "2026-12-30T00:00:00Z"
modified: "2026-12-30T00:00:00Z"
title: "Delete the branch on merge"
summary: "Delete the branch on merge. A draft taken from the sources."
namespace: "_procedural/processes"
ontology:
  '@type': "OntologyReference"
  id: "business-process"
  version: "0.3.0"
entity:
  name: "Delete the branch on merge"
  entity_type: "process-activity"
  entity_id: "MIF-ORG-RELEASE-A25"
  activity_type: "manual"
  display_order: 31
  known_ambiguities:
  - "The sources do not say whether a person or a system does this. The activity_type is assumed"
  status: "draft"
  evidence_level: "quote-verified"
relationships:
- type: "followed-by"
  target: "urn:mif:904ee414-a217-5b75-a3e2-046232521ac4"
- type: "activity-performed-by"
  target: "urn:mif:bb86b658-b8db-5908-9ae1-1228254ac460"
- type: "evidenced-by"
  target: "urn:mif:518d6d0c-03f1-56f3-af19-0edbb09981a1"
- type: "evidenced-by"
  target: "urn:mif:f92e0143-88fe-5477-bc63-4edd2768a3b4"
temporal:
  validFrom: "2026-12-30T00:00:00Z"
  recordedAt: "2026-12-30T00:00:00Z"
provenance:
  sourceType: "agent_inferred"
  agent: "Claude Code with Claude Opus 5.6: five separate readers, one model; differences settled with the source"
  sourceRef: "modeled-information-format/.github/blob/b05e28bc3015b7649f9f3108c6071a26638dc511/docs/runbooks/release-runbook.md"
---

# Delete the branch on merge

Delete the branch on merge. A draft taken from the sources.

## Relationships

- followed-by [Is there a final un-ticketed sweep?](urn:mif:904ee414-a217-5b75-a3e2-046232521ac4)
- activity-performed-by [Not stated in the sources](urn:mif:bb86b658-b8db-5908-9ae1-1228254ac460)
- evidenced-by [release-runbook.md, line 107](urn:mif:518d6d0c-03f1-56f3-af19-0edbb09981a1)
- evidenced-by [release-runbook.md, line 139](urn:mif:f92e0143-88fe-5477-bc63-4edd2768a3b4)
