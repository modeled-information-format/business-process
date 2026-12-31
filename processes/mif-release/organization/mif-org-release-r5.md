---
id: "5763c542-f884-5038-b2ac-e60a81215bf0"
type: "semantic"
created: "2026-12-30T00:00:00Z"
modified: "2026-12-30T00:00:00Z"
title: "No merge on a red required check"
summary: "No merge shall take place before the required status checks are green."
namespace: "_semantic/process-rules"
ontology:
  '@type': "OntologyReference"
  id: "business-process"
  version: "0.4.0"
entity:
  name: "No merge on a red required check"
  entity_type: "process-rule"
  entity_id: "MIF-ORG-RELEASE-R5"
  statements:
  - "No merge shall take place before the required status checks are green."
  constraint_type: "organizational"
  hardness: "hard"
  check_method: "not-checked"
  status: "proposed"
  evidence_level: "quote-verified"
relationships:
- type: "governs-work"
  target: "urn:mif:ed0afc2a-4989-5ced-84fa-5177b29ec783"
- type: "governs-work"
  target: "urn:mif:6010ba2e-e9c5-5ee9-b8a3-d7807acb9036"
- type: "evidenced-by"
  target: "urn:mif:2d70e3d8-e9a1-545b-a821-fc7dfad206d2"
- type: "evidenced-by"
  target: "urn:mif:fd7f9cec-79da-529f-b804-197c35d6fdab"
- type: "evidenced-by"
  target: "urn:mif:ac8965fd-9694-53d9-8fca-1cecfb9a538f"
temporal:
  validFrom: "2026-12-30T00:00:00Z"
  recordedAt: "2026-12-30T00:00:00Z"
provenance:
  sourceType: "agent_inferred"
  agent: "Claude Code with Claude Opus 5.6: five separate readers, one model; differences settled with the source"
  sourceRef: "modeled-information-format/.github/blob/b05e28bc3015b7649f9f3108c6071a26638dc511/docs/runbooks/release-runbook.md"
---

# No merge on a red required check

No merge shall take place before the required status checks are green.

## Relationships

- governs-work [Merge the epic's PR](urn:mif:ed0afc2a-4989-5ced-84fa-5177b29ec783)
- governs-work [Merge the integration branch to main via PR with a merge commit](urn:mif:6010ba2e-e9c5-5ee9-b8a3-d7807acb9036)
- evidenced-by [release-runbook.md, lines 35-36](urn:mif:2d70e3d8-e9a1-545b-a821-fc7dfad206d2)
- evidenced-by [release-runbook.md, line 110](urn:mif:fd7f9cec-79da-529f-b804-197c35d6fdab)
- evidenced-by [release-runbook.md, line 125](urn:mif:ac8965fd-9694-53d9-8fca-1cecfb9a538f)
