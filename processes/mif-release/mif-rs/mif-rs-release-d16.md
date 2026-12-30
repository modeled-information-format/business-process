---
id: "b70fc017-feea-5025-a82c-36da5191d956"
type: "procedural"
created: "2026-12-30T00:00:00Z"
modified: "2026-12-30T00:00:00Z"
title: "Is the Homebrew formula to be verified?"
summary: "Is the Homebrew formula to be verified? A draft taken from the sources."
namespace: "_procedural/processes"
ontology:
  '@type': "OntologyReference"
  id: "business-process"
  version: "0.3.0"
entity:
  name: "Is the Homebrew formula to be verified?"
  entity_type: "decision-point"
  entity_id: "MIF-RS-RELEASE-D16"
  gateway_kind: "exclusive"
  direction: "split"
  question: "Is the Homebrew formula to be verified?"
  judgment_needed: false
  outcomes:
  - label: "Yes"
    target_id: "MIF-RS-RELEASE-V14"
    condition: "The `package-homebrew.yml` workflow is enabled and the `{owner}/homebrew-tap` repo exists"
  - label: "No"
    target_id: "MIF-RS-RELEASE-V15"
    condition: "The workflow is disabled or there is no tap repo"
  status: "draft"
  evidence_level: "quote-verified"
relationships:
- type: "followed-by"
  target: "urn:mif:d0d5d4bc-0390-5248-acf3-21f73fe8477f"
- type: "followed-by"
  target: "urn:mif:af0315c9-da35-5dd7-a8f0-3523f5e417ce"
- type: "evidenced-by"
  target: "urn:mif:cf9aea70-205b-5a88-b7f4-9ba0841f7cc6"
- type: "evidenced-by"
  target: "urn:mif:ecfd80ec-3a8a-5852-8391-4c3c73b88010"
temporal:
  validFrom: "2026-12-30T00:00:00Z"
  recordedAt: "2026-12-30T00:00:00Z"
provenance:
  sourceType: "agent_inferred"
  agent: "Claude Code with Claude Opus 5.6: five separate readers, one model; differences settled with the source"
  sourceRef: "modeled-information-format/mif-rs/blob/5fa392c29bdf4dde348ab3aab84fef58629d885c/docs/runbooks/RELEASING.md, modeled-information-format/mif-rs/blob/3c7a94a2394b04f173f407b76fc4161e009f582e/.github/skills/release/SKILL.md"
---

# Is the Homebrew formula to be verified?

Is the Homebrew formula to be verified? A draft taken from the sources.

## Relationships

- followed-by [Check the Homebrew run and the version in the tap formula](urn:mif:d0d5d4bc-0390-5248-acf3-21f73fe8477f)
- followed-by [Mark the Homebrew item skipped](urn:mif:af0315c9-da35-5dd7-a8f0-3523f5e417ce)
- evidenced-by [RELEASING.md, line 295](urn:mif:cf9aea70-205b-5a88-b7f4-9ba0841f7cc6)
- evidenced-by [RELEASING.md, lines 300-301](urn:mif:ecfd80ec-3a8a-5852-8391-4c3c73b88010)
