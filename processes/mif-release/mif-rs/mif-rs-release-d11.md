---
id: "25ff3943-36e0-5a88-889b-05c708e480fc"
type: "procedural"
created: "2026-12-30T00:00:00Z"
modified: "2026-12-30T00:00:00Z"
title: "Do breaking changes exist?"
summary: "Do breaking changes exist? A draft taken from the sources."
namespace: "_procedural/processes"
ontology:
  '@type': "OntologyReference"
  id: "business-process"
  version: "0.3.0"
entity:
  name: "Do breaking changes exist?"
  entity_type: "decision-point"
  entity_id: "MIF-RS-RELEASE-D11"
  gateway_kind: "exclusive"
  direction: "split"
  question: "Do breaking changes exist?"
  judgment_needed: false
  outcomes:
  - label: "Yes"
    target_id: "MIF-RS-RELEASE-A27"
    condition: "Breaking changes exist"
  - label: "No"
    target_id: "MIF-RS-RELEASE-A28"
    is_default: true
  status: "draft"
  evidence_level: "quote-verified"
relationships:
- type: "followed-by"
  target: "urn:mif:8d9b451b-2320-5b38-932e-0a10961d51b7"
- type: "followed-by"
  target: "urn:mif:ea7d5232-f5c3-562f-8bcc-156d01e0064d"
- type: "evidenced-by"
  target: "urn:mif:ada3e52d-5dd5-5c43-960f-2e5b1b49eeb2"
temporal:
  validFrom: "2026-12-30T00:00:00Z"
  recordedAt: "2026-12-30T00:00:00Z"
provenance:
  sourceType: "agent_inferred"
  agent: "Claude Code with Claude Opus 5.6: five separate readers, one model; differences settled with the source"
  sourceRef: "modeled-information-format/mif-rs/blob/5fa392c29bdf4dde348ab3aab84fef58629d885c/docs/runbooks/RELEASING.md, modeled-information-format/mif-rs/blob/3c7a94a2394b04f173f407b76fc4161e009f582e/.github/skills/release/SKILL.md"
---

# Do breaking changes exist?

Do breaking changes exist? A draft taken from the sources.

## Relationships

- followed-by [Confirm a MAJOR version bump and `BREAKING CHANGE:` in commit bodies](urn:mif:8d9b451b-2320-5b38-932e-0a10961d51b7)
- followed-by [Commit the release prep](urn:mif:ea7d5232-f5c3-562f-8bcc-156d01e0064d)
- evidenced-by [RELEASING.md, line 168](urn:mif:ada3e52d-5dd5-5c43-960f-2e5b1b49eeb2)
