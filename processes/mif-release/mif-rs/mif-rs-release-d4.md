---
id: "2398d54a-170c-5d65-b4a5-a96f311803de"
type: "procedural"
created: "2026-12-30T00:00:00Z"
modified: "2026-12-30T00:00:00Z"
title: "What is the argument?"
summary: "What is the argument? A draft taken from the sources."
namespace: "_procedural/processes"
ontology:
  '@type': "OntologyReference"
  id: "business-process"
  version: "0.2.0"
entity:
  name: "What is the argument?"
  entity_type: "decision-point"
  entity_id: "MIF-RS-RELEASE-D4"
  gateway_kind: "exclusive"
  direction: "split"
  question: "What is the argument?"
  judgment_needed: false
  outcomes:
  - label: "Explicit version"
    target_id: "MIF-RS-RELEASE-A8"
    condition: "`v<major>.<minor>.<patch>`"
  - label: "Bump type"
    target_id: "MIF-RS-RELEASE-A6"
    condition: "`patch` | `minor` | `major`"
  - label: "Anything else"
    target_id: "MIF-RS-RELEASE-A7"
    is_default: true
  status: "draft"
  evidence_level: "quote-verified"
relationships:
- type: "followed-by"
  target: "urn:mif:5ee0749d-560a-52f1-bb3b-1321b8ab4137"
- type: "followed-by"
  target: "urn:mif:96e59603-5b4f-5d5c-9cf0-44b864942600"
- type: "followed-by"
  target: "urn:mif:3c775b63-cbc7-5bb8-ba9d-5af82272f1fa"
- type: "evidenced-by"
  target: "urn:mif:18d3210f-2c4c-59a1-a15f-e79310252116"
- type: "evidenced-by"
  target: "urn:mif:15e07fae-e9c4-5969-8b98-54798cb16ebe"
- type: "evidenced-by"
  target: "urn:mif:9fceef99-88ff-555f-b281-f100b74ba839"
temporal:
  validFrom: "2026-12-30T00:00:00Z"
  recordedAt: "2026-12-30T00:00:00Z"
provenance:
  sourceType: "agent_inferred"
  agent: "Claude Code with Claude Opus 5.6: five separate readers, one model; differences settled with the source"
  sourceRef: "modeled-information-format/mif-rs/blob/5fa392c29bdf4dde348ab3aab84fef58629d885c/docs/runbooks/RELEASING.md, modeled-information-format/mif-rs/blob/3c7a94a2394b04f173f407b76fc4161e009f582e/.github/skills/release/SKILL.md"
---

# What is the argument?

What is the argument? A draft taken from the sources.

## Relationships

- followed-by [State the resolved version in the first progress message](urn:mif:5ee0749d-560a-52f1-bb3b-1321b8ab4137)
- followed-by [Bump the version component](urn:mif:96e59603-5b4f-5d5c-9cf0-44b864942600)
- followed-by [Ask about the argument](urn:mif:3c775b63-cbc7-5bb8-ba9d-5af82272f1fa)
- evidenced-by [SKILL.md, line 115](urn:mif:18d3210f-2c4c-59a1-a15f-e79310252116)
- evidenced-by [SKILL.md, line 116](urn:mif:15e07fae-e9c4-5969-8b98-54798cb16ebe)
- evidenced-by [SKILL.md, line 121](urn:mif:9fceef99-88ff-555f-b281-f100b74ba839)
