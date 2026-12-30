---
id: "2d63dac8-aeb8-5f95-82d6-bc45938c61b6"
type: "procedural"
created: "2026-12-30T00:00:00Z"
modified: "2026-12-30T00:00:00Z"
title: "Run the attested pipeline"
summary: "Run the attested pipeline. A draft taken from the sources."
namespace: "_procedural/processes"
ontology:
  '@type': "OntologyReference"
  id: "business-process"
  version: "0.2.0"
entity:
  name: "Run the attested pipeline"
  entity_type: "process-activity"
  entity_id: "MIF-ORG-RELEASE-A37"
  activity_type: "service"
  display_order: 45
  log_names:
  - "Run the workflow Release"
  status: "draft"
  evidence_level: "quote-verified"
relationships:
- type: "followed-by"
  target: "urn:mif:9c2f9982-e0c6-5d31-bfce-9044b408e170"
- type: "activity-performed-by"
  target: "urn:mif:d3a20e7c-0bd1-515d-8637-2cabcebacbde"
- type: "evidenced-by"
  target: "urn:mif:ef6ebe04-e7c5-569a-ab6a-6086e6e00971"
temporal:
  validFrom: "2026-12-30T00:00:00Z"
  recordedAt: "2026-12-30T00:00:00Z"
provenance:
  sourceType: "agent_inferred"
  agent: "Claude Code with Claude Opus 5.6: five separate readers, one model; differences settled with the source"
  sourceRef: "modeled-information-format/.github/blob/b05e28bc3015b7649f9f3108c6071a26638dc511/docs/runbooks/release-runbook.md"
---

# Run the attested pipeline

Run the attested pipeline. A draft taken from the sources.

## Relationships

- followed-by [Does the repo ship a Claude Code plugin?](urn:mif:9c2f9982-e0c6-5d31-bfce-9044b408e170)
- activity-performed-by [Release.yml](urn:mif:d3a20e7c-0bd1-515d-8637-2cabcebacbde)
- evidenced-by [release-runbook.md, lines 129-130](urn:mif:ef6ebe04-e7c5-569a-ab6a-6086e6e00971)
