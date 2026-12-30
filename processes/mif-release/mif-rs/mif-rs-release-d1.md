---
id: "81966bae-19ec-5952-a0ea-c2e91ff55690"
type: "procedural"
created: "2026-12-30T00:00:00Z"
modified: "2026-12-30T00:00:00Z"
title: "Is the skill invoked with no argument or for help?"
summary: "Is the skill invoked with no argument or for help? A draft taken from the sources."
namespace: "_procedural/processes"
ontology:
  '@type': "OntologyReference"
  id: "business-process"
  version: "0.2.0"
entity:
  name: "Is the skill invoked with no argument or for help?"
  entity_type: "decision-point"
  entity_id: "MIF-RS-RELEASE-D1"
  gateway_kind: "exclusive"
  direction: "split"
  question: "Is the skill invoked with no argument or for help?"
  judgment_needed: false
  outcomes:
  - label: "Yes"
    target_id: "MIF-RS-RELEASE-A1"
    condition: "Invoked with no argument, `--help`, or `help`"
  - label: "No"
    target_id: "MIF-RS-RELEASE-A2"
    is_default: true
  status: "draft"
  evidence_level: "quote-verified"
relationships:
- type: "followed-by"
  target: "urn:mif:a5e1025b-6348-54d8-a3ff-abd1e93ddb37"
- type: "followed-by"
  target: "urn:mif:87c19d7b-c45c-5bf1-a8b8-8a87b9df5b42"
- type: "evidenced-by"
  target: "urn:mif:800e1cf2-1e29-59c4-9c46-4db19f1e0376"
temporal:
  validFrom: "2026-12-30T00:00:00Z"
  recordedAt: "2026-12-30T00:00:00Z"
provenance:
  sourceType: "agent_inferred"
  agent: "Claude Code with Claude Opus 5.6: five separate readers, one model; differences settled with the source"
  sourceRef: "modeled-information-format/mif-rs/blob/5fa392c29bdf4dde348ab3aab84fef58629d885c/docs/runbooks/RELEASING.md, modeled-information-format/mif-rs/blob/3c7a94a2394b04f173f407b76fc4161e009f582e/.github/skills/release/SKILL.md"
---

# Is the skill invoked with no argument or for help?

Is the skill invoked with no argument or for help? A draft taken from the sources.

## Relationships

- followed-by [Print the help text](urn:mif:a5e1025b-6348-54d8-a3ff-abd1e93ddb37)
- followed-by [Resolve the package list, the binary list and the owner/repo](urn:mif:87c19d7b-c45c-5bf1-a8b8-8a87b9df5b42)
- evidenced-by [SKILL.md, line 62](urn:mif:800e1cf2-1e29-59c4-9c46-4db19f1e0376)
