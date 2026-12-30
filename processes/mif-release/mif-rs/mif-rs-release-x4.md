---
id: "059f9b86-4157-5065-b1d3-e7ace8f9c227"
type: "procedural"
created: "2026-12-30T00:00:00Z"
modified: "2026-12-30T00:00:00Z"
title: "Runbook pushes the version bump without a PR, the skill opens one"
summary: "Runbook pushes the version bump without a PR, the skill opens one. A draft taken from the sources."
namespace: "_procedural/processes"
ontology:
  '@type': "OntologyReference"
  id: "business-process"
  version: "0.3.0"
entity:
  name: "Runbook pushes the version bump without a PR, the skill opens one"
  entity_type: "process-exception"
  entity_id: "MIF-RS-RELEASE-X4"
  exception_kind: "exception"
  sanctioned: "unknown"
  handling: "RELEASING.md commits the version bump and pushes, and names no branch and no PR; the skill branches off main and opens a PR"
  status: "draft"
  evidence_level: "quote-verified"
relationships:
- type: "exception-of"
  target: "urn:mif:59db5ebb-d56d-5cba-b530-cd02840383da"
- type: "evidenced-by"
  target: "urn:mif:c25bc620-fea1-5d3f-bbcb-cd5fddfa60c8"
- type: "evidenced-by"
  target: "urn:mif:f227f53b-79fd-5d35-b3c8-d9ba58238944"
temporal:
  validFrom: "2026-12-30T00:00:00Z"
  recordedAt: "2026-12-30T00:00:00Z"
provenance:
  sourceType: "agent_inferred"
  agent: "Claude Code with Claude Opus 5.6: five separate readers, one model; differences settled with the source"
  sourceRef: "modeled-information-format/mif-rs/blob/5fa392c29bdf4dde348ab3aab84fef58629d885c/docs/runbooks/RELEASING.md, modeled-information-format/mif-rs/blob/3c7a94a2394b04f173f407b76fc4161e009f582e/.github/skills/release/SKILL.md"
---

# Runbook pushes the version bump without a PR, the skill opens one

Runbook pushes the version bump without a PR, the skill opens one. A draft taken from the sources.

## Relationships

- exception-of [Open the PR](urn:mif:59db5ebb-d56d-5cba-b530-cd02840383da)
- evidenced-by [RELEASING.md, lines 174-175](urn:mif:c25bc620-fea1-5d3f-bbcb-cd5fddfa60c8)
- evidenced-by [SKILL.md, line 154](urn:mif:f227f53b-79fd-5d35-b3c8-d9ba58238944)
