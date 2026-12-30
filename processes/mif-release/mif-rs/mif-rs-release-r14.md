---
id: "580bb2f3-e6ba-5fdb-88ad-97da0b5970f4"
type: "semantic"
created: "2026-12-30T00:00:00Z"
modified: "2026-12-30T00:00:00Z"
title: "Content of the PR body"
summary: "The PR body shall list what the release contains and note anything operator-relevant."
namespace: "_semantic/process-rules"
ontology:
  '@type': "OntologyReference"
  id: "business-process"
  version: "0.3.0"
entity:
  name: "Content of the PR body"
  entity_type: "process-rule"
  entity_id: "MIF-RS-RELEASE-R14"
  statements:
  - "The PR body shall list what the release contains and note anything operator-relevant."
  constraint_type: "organizational"
  hardness: "soft"
  check_method: "not-checked"
  status: "proposed"
  evidence_level: "quote-verified"
relationships:
- type: "governs-work"
  target: "urn:mif:59db5ebb-d56d-5cba-b530-cd02840383da"
- type: "evidenced-by"
  target: "urn:mif:9bb478e3-5ef4-5a22-ab44-507ef59db2f9"
temporal:
  validFrom: "2026-12-30T00:00:00Z"
  recordedAt: "2026-12-30T00:00:00Z"
provenance:
  sourceType: "agent_inferred"
  agent: "Claude Code with Claude Opus 5.6: five separate readers, one model; differences settled with the source"
  sourceRef: "modeled-information-format/mif-rs/blob/5fa392c29bdf4dde348ab3aab84fef58629d885c/docs/runbooks/RELEASING.md, modeled-information-format/mif-rs/blob/3c7a94a2394b04f173f407b76fc4161e009f582e/.github/skills/release/SKILL.md"
---

# Content of the PR body

The PR body shall list what the release contains and note anything operator-relevant.

## Relationships

- governs-work [Open the PR](urn:mif:59db5ebb-d56d-5cba-b530-cd02840383da)
- evidenced-by [SKILL.md, lines 154-155](urn:mif:9bb478e3-5ef4-5a22-ab44-507ef59db2f9)
