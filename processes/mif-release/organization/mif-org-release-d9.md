---
id: "9c2f9982-e0c6-5d31-bfce-9044b408e170"
type: "procedural"
created: "2026-12-30T00:00:00Z"
modified: "2026-12-30T00:00:00Z"
title: "Does the repo ship a Claude Code plugin?"
summary: "Does the repo ship a Claude Code plugin? A draft taken from the sources."
namespace: "_procedural/processes"
ontology:
  '@type': "OntologyReference"
  id: "business-process"
  version: "0.3.0"
entity:
  name: "Does the repo ship a Claude Code plugin?"
  entity_type: "decision-point"
  entity_id: "MIF-ORG-RELEASE-D9"
  gateway_kind: "exclusive"
  direction: "split"
  question: "Does the repo ship a Claude Code plugin?"
  judgment_needed: false
  outcomes:
  - label: "Plugin"
    target_id: "MIF-ORG-RELEASE-A38"
    condition: "The repo ships a Claude Code plugin"
  - label: "No plugin"
    target_id: "MIF-ORG-RELEASE-A39"
    is_default: true
  status: "draft"
  evidence_level: "quote-verified"
relationships:
- type: "followed-by"
  target: "urn:mif:58cf4079-4dcd-5c0c-aec0-05e7a4c6f512"
- type: "followed-by"
  target: "urn:mif:3ef4fb6c-b77b-5e7f-a3ec-fe638c60e60a"
- type: "evidenced-by"
  target: "urn:mif:901ee07a-81ec-5889-852b-c0234bc5fb2a"
temporal:
  validFrom: "2026-12-30T00:00:00Z"
  recordedAt: "2026-12-30T00:00:00Z"
provenance:
  sourceType: "agent_inferred"
  agent: "Claude Code with Claude Opus 5.6: five separate readers, one model; differences settled with the source"
  sourceRef: "modeled-information-format/.github/blob/b05e28bc3015b7649f9f3108c6071a26638dc511/docs/runbooks/release-runbook.md"
---

# Does the repo ship a Claude Code plugin?

Does the repo ship a Claude Code plugin? A draft taken from the sources.

## Relationships

- followed-by [Push the plugin's dependency-resolution tag](urn:mif:58cf4079-4dcd-5c0c-aec0-05e7a4c6f512)
- followed-by [Verify independently from a clean checkout](urn:mif:3ef4fb6c-b77b-5e7f-a3ec-fe638c60e60a)
- evidenced-by [release-runbook.md, lines 130-131](urn:mif:901ee07a-81ec-5889-852b-c0234bc5fb2a)
