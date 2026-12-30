---
id: "0e5017fa-1b90-5271-8e75-4fdf66547996"
type: "procedural"
created: "2026-12-30T00:00:00Z"
modified: "2026-12-30T00:00:00Z"
title: "Does the Unreleased section have content?"
summary: "Does the Unreleased section have content? A draft taken from the sources."
namespace: "_procedural/processes"
ontology:
  '@type': "OntologyReference"
  id: "business-process"
  version: "0.3.0"
entity:
  name: "Does the Unreleased section have content?"
  entity_type: "decision-point"
  entity_id: "MIF-RS-RELEASE-D7"
  gateway_kind: "exclusive"
  direction: "split"
  question: "Does the Unreleased section have content?"
  judgment_needed: false
  outcomes:
  - label: "Yes"
    target_id: "MIF-RS-RELEASE-A13"
    condition: "`CHANGELOG.md` has content under `## [Unreleased]`"
  - label: "No"
    target_id: "MIF-RS-RELEASE-A12"
    is_default: true
  status: "draft"
  evidence_level: "quote-verified"
relationships:
- type: "followed-by"
  target: "urn:mif:dcf8541a-fc64-5171-9786-76ad77ff5c27"
- type: "followed-by"
  target: "urn:mif:df138a82-c6bc-573f-9aee-1895a80517e5"
- type: "evidenced-by"
  target: "urn:mif:bacc7262-f907-5b38-8c25-4c15ab4397a6"
- type: "evidenced-by"
  target: "urn:mif:a0d86dd2-b2a9-5252-8784-e63f0a0aea2b"
temporal:
  validFrom: "2026-12-30T00:00:00Z"
  recordedAt: "2026-12-30T00:00:00Z"
provenance:
  sourceType: "agent_inferred"
  agent: "Claude Code with Claude Opus 5.6: five separate readers, one model; differences settled with the source"
  sourceRef: "modeled-information-format/mif-rs/blob/5fa392c29bdf4dde348ab3aab84fef58629d885c/docs/runbooks/RELEASING.md, modeled-information-format/mif-rs/blob/3c7a94a2394b04f173f407b76fc4161e009f582e/.github/skills/release/SKILL.md"
---

# Does the Unreleased section have content?

Does the Unreleased section have content? A draft taken from the sources.

## Relationships

- followed-by [Check that the latest pipeline run on main is green](urn:mif:dcf8541a-fc64-5171-9786-76ad77ff5c27)
- followed-by [Ask the user what this release contains](urn:mif:df138a82-c6bc-573f-9aee-1895a80517e5)
- evidenced-by [SKILL.md, line 85](urn:mif:bacc7262-f907-5b38-8c25-4c15ab4397a6)
- evidenced-by [RELEASING.md, line 435](urn:mif:a0d86dd2-b2a9-5252-8784-e63f0a0aea2b)
