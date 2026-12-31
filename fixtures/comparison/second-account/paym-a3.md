---
id: 0554bada-9624-5c60-ab00-362b975e1d6f
type: procedural
created: '2026-12-30T09:00:00Z'
modified: '2026-12-30T09:00:00Z'
title: Check the bank details
summary: "The clerk calls the supplier."
namespace: _procedural/processes
ontology:
  '@type': OntologyReference
  id: business-process
  version: 0.4.0
entity:
  name: Check the bank details
  entity_type: process-activity
  entity_id: PAYM-A3
  activity_type: manual
  display_order: 3
  status: draft
  evidence_level: quote-verified
relationships:
- type: followed-by
  target: urn:mif:009b93de-bcad-59b1-a771-a5d9b6f83c78
- type: activity-performed-by
  target: urn:mif:9f373705-43af-5982-9d0a-0dfbb902451c
- type: evidenced-by
  target: urn:mif:61b58a72-811b-5c48-b8f3-9d3ab698e49b
temporal:
  validFrom: '2026-12-30T09:00:00Z'
  recordedAt: '2026-12-30T09:00:00Z'
provenance:
  sourceType: agent_inferred
  sourceRef: invented-example
  agent: claude-opus-5-6
---

# Check the bank details

The clerk calls the supplier.

This record is invented.

## Relationships

- followed-by [Send payment](urn:mif:009b93de-bcad-59b1-a771-a5d9b6f83c78)
- activity-performed-by [Accounts clerk](urn:mif:9f373705-43af-5982-9d0a-0dfbb902451c)
- evidenced-by [Finance manager interview](urn:mif:61b58a72-811b-5c48-b8f3-9d3ab698e49b)
