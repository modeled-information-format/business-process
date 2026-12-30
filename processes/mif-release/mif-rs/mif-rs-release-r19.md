---
id: "eaca898e-66f5-5b5d-8454-8f190bc5636e"
type: "semantic"
created: "2026-12-30T00:00:00Z"
modified: "2026-12-30T00:00:00Z"
title: "Protection before publish channels"
summary: "Real protection rules, at minimum a required reviewer, shall be configured on the `release` environment before external publish channels are armed."
namespace: "_semantic/process-rules"
ontology:
  '@type': "OntologyReference"
  id: "business-process"
  version: "0.3.0"
entity:
  name: "Protection before publish channels"
  entity_type: "process-rule"
  entity_id: "MIF-RS-RELEASE-R19"
  statements:
  - "Real protection rules, at minimum a required reviewer, shall be configured on the `release` environment before external publish channels are armed."
  constraint_type: "security"
  hardness: "hard"
  check_method: "not-checked"
  status: "proposed"
  evidence_level: "quote-verified"
relationships:
- type: "governs-work"
  target: "urn:mif:1e5ba63f-0b1c-55e8-a63c-67d438fafcdd"
- type: "evidenced-by"
  target: "urn:mif:72bc246a-3524-583b-8eec-f6814f1e0bf6"
- type: "evidenced-by"
  target: "urn:mif:6cd934c1-13e9-5ea5-98ce-6c39202555c2"
temporal:
  validFrom: "2026-12-30T00:00:00Z"
  recordedAt: "2026-12-30T00:00:00Z"
provenance:
  sourceType: "agent_inferred"
  agent: "Claude Code with Claude Opus 5.6: five separate readers, one model; differences settled with the source"
  sourceRef: "modeled-information-format/mif-rs/blob/5fa392c29bdf4dde348ab3aab84fef58629d885c/docs/runbooks/RELEASING.md, modeled-information-format/mif-rs/blob/3c7a94a2394b04f173f407b76fc4161e009f582e/.github/skills/release/SKILL.md"
---

# Protection before publish channels

Real protection rules, at minimum a required reviewer, shall be configured on the `release` environment before external publish channels are armed.

## Relationships

- governs-work [Release mif-rs](urn:mif:1e5ba63f-0b1c-55e8-a63c-67d438fafcdd)
- evidenced-by [RELEASING.md, lines 121-122](urn:mif:72bc246a-3524-583b-8eec-f6814f1e0bf6)
- evidenced-by [RELEASING.md, lines 122-123](urn:mif:6cd934c1-13e9-5ea5-98ce-6c39202555c2)
