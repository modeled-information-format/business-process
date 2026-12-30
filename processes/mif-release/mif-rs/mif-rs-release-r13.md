---
id: "94483fe0-662d-5fbf-9c10-fc3246e584f0"
type: "semantic"
created: "2026-12-30T00:00:00Z"
modified: "2026-12-30T00:00:00Z"
title: "No broken lock file or format in the PR"
summary: "A broken lockfile or fmt failure shall not reach the PR."
namespace: "_semantic/process-rules"
ontology:
  '@type': "OntologyReference"
  id: "business-process"
  version: "0.3.0"
entity:
  name: "No broken lock file or format in the PR"
  entity_type: "process-rule"
  entity_id: "MIF-RS-RELEASE-R13"
  statements:
  - "A broken lockfile or fmt failure shall not reach the PR."
  constraint_type: "organizational"
  hardness: "soft"
  check_method: "not-checked"
  status: "proposed"
  evidence_level: "quote-verified"
relationships:
- type: "governs-work"
  target: "urn:mif:5120f727-f347-591d-bb50-3e1e43a15c17"
- type: "evidenced-by"
  target: "urn:mif:811c5e41-4983-5c69-a861-df1419eae5df"
temporal:
  validFrom: "2026-12-30T00:00:00Z"
  recordedAt: "2026-12-30T00:00:00Z"
provenance:
  sourceType: "agent_inferred"
  agent: "Claude Code with Claude Opus 5.6: five separate readers, one model; differences settled with the source"
  sourceRef: "modeled-information-format/mif-rs/blob/5fa392c29bdf4dde348ab3aab84fef58629d885c/docs/runbooks/RELEASING.md, modeled-information-format/mif-rs/blob/3c7a94a2394b04f173f407b76fc4161e009f582e/.github/skills/release/SKILL.md"
---

# No broken lock file or format in the PR

A broken lockfile or fmt failure shall not reach the PR.

## Relationships

- governs-work [Validate locally](urn:mif:5120f727-f347-591d-bb50-3e1e43a15c17)
- evidenced-by [SKILL.md, lines 151-152](urn:mif:811c5e41-4983-5c69-a861-df1419eae5df)
