---
id: "58a63e98-d270-5bb7-b3e6-1c216a771c19"
type: "procedural"
created: "2026-12-30T00:00:00Z"
modified: "2026-12-30T00:00:00Z"
title: "Deploy the site"
summary: "Deploy the site. A draft taken from the sources."
namespace: "_procedural/processes"
ontology:
  '@type': "OntologyReference"
  id: "business-process"
  version: "0.4.0"
entity:
  name: "Deploy the site"
  entity_type: "process-activity"
  entity_id: "MIF-ORG-RELEASE-A32"
  activity_type: "service"
  display_order: 40
  log_names:
  - "Run the workflow Deploy to GitHub Pages"
  status: "draft"
  evidence_level: "quote-verified"
relationships:
- type: "followed-by"
  target: "urn:mif:50bc4ff1-6d17-59c0-a77d-dfe368db04f8"
- type: "activity-performed-by"
  target: "urn:mif:f89a739f-6ca4-5605-b495-b569ac8b245c"
- type: "evidenced-by"
  target: "urn:mif:d7a5adc2-fad7-5696-b501-5c42a954836d"
temporal:
  validFrom: "2026-12-30T00:00:00Z"
  recordedAt: "2026-12-30T00:00:00Z"
provenance:
  sourceType: "agent_inferred"
  agent: "Claude Code with Claude Opus 5.6: five separate readers, one model; differences settled with the source"
  sourceRef: "modeled-information-format/.github/blob/b05e28bc3015b7649f9f3108c6071a26638dc511/docs/runbooks/release-runbook.md"
---

# Deploy the site

Deploy the site. A draft taken from the sources.

## Relationships

- followed-by [Verify the live site, the served schema mirror, and a clean llms.txt](urn:mif:50bc4ff1-6d17-59c0-a77d-dfe368db04f8)
- activity-performed-by [Deploy.yml](urn:mif:f89a739f-6ca4-5605-b495-b569ac8b245c)
- evidenced-by [release-runbook.md, line 126](urn:mif:d7a5adc2-fad7-5696-b501-5c42a954836d)
