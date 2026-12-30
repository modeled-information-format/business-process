---
id: "83abb444-045d-52fa-99fe-d835282b466c"
type: "semantic"
created: "2026-12-30T00:00:00Z"
modified: "2026-12-30T00:00:00Z"
title: "Reviews converged"
summary: "The reviews of an epic PR shall have converged; one known false positive from an automated reviewer shall count as converged and shall not be looped."
namespace: "_semantic/process-rules"
ontology:
  '@type': "OntologyReference"
  id: "business-process"
  version: "0.3.0"
entity:
  name: "Reviews converged"
  entity_type: "process-rule"
  entity_id: "MIF-ORG-RELEASE-R21"
  statements:
  - "The reviews of an epic PR shall have converged; one known false positive from an automated reviewer shall count as converged and shall not be looped."
  constraint_type: "organizational"
  hardness: "hard"
  check_method: "not-checked"
  status: "proposed"
  evidence_level: "quote-verified"
relationships:
- type: "governs-work"
  target: "urn:mif:27428232-743c-5418-8c9a-b00baf514f1d"
- type: "governs-work"
  target: "urn:mif:ed0afc2a-4989-5ced-84fa-5177b29ec783"
- type: "evidenced-by"
  target: "urn:mif:e9c89925-d112-52ba-bd6a-519c52d25862"
- type: "evidenced-by"
  target: "urn:mif:6078031d-ee9d-50d0-9310-1b28b14797e8"
temporal:
  validFrom: "2026-12-30T00:00:00Z"
  recordedAt: "2026-12-30T00:00:00Z"
provenance:
  sourceType: "agent_inferred"
  agent: "Claude Code with Claude Opus 5.6: five separate readers, one model; differences settled with the source"
  sourceRef: "modeled-information-format/.github/blob/b05e28bc3015b7649f9f3108c6071a26638dc511/docs/runbooks/release-runbook.md"
---

# Reviews converged

The reviews of an epic PR shall have converged; one known false positive from an automated reviewer shall count as converged and shall not be looped.

## Relationships

- governs-work [Drive the reviews](urn:mif:27428232-743c-5418-8c9a-b00baf514f1d)
- governs-work [Merge the epic's PR](urn:mif:ed0afc2a-4989-5ced-84fa-5177b29ec783)
- evidenced-by [release-runbook.md, line 110](urn:mif:e9c89925-d112-52ba-bd6a-519c52d25862)
- evidenced-by [release-runbook.md, lines 111-112](urn:mif:6078031d-ee9d-50d0-9310-1b28b14797e8)
