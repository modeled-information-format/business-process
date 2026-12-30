---
id: "0ee6e75b-7dd9-57f7-aefd-8f710b196291"
type: "procedural"
created: "2026-12-30T00:00:00Z"
modified: "2026-12-30T00:00:00Z"
title: "Runbook bumps the version in two places, the skill in one line"
summary: "Runbook bumps the version in two places, the skill in one line. A draft taken from the sources."
namespace: "_procedural/processes"
ontology:
  '@type': "OntologyReference"
  id: "business-process"
  version: "0.2.0"
entity:
  name: "Runbook bumps the version in two places, the skill in one line"
  entity_type: "process-exception"
  entity_id: "MIF-RS-RELEASE-X2"
  exception_kind: "exception"
  sanctioned: "unknown"
  handling: "RELEASING.md bumps the workspace version and 8 dependency versions; the skill changes one line in `Cargo.toml` and does not mention the 8 entries"
  status: "draft"
  evidence_level: "quote-verified"
relationships:
- type: "exception-of"
  target: "urn:mif:6d660727-6020-529b-9c8e-8b202d225673"
- type: "evidenced-by"
  target: "urn:mif:39de5ed9-feed-5d0e-ac46-a6e04580d59b"
- type: "evidenced-by"
  target: "urn:mif:a6ceac1b-62f4-5ffc-ba50-319b0d78c9c4"
temporal:
  validFrom: "2026-12-30T00:00:00Z"
  recordedAt: "2026-12-30T00:00:00Z"
provenance:
  sourceType: "agent_inferred"
  agent: "Claude Code with Claude Opus 5.6: five separate readers, one model; differences settled with the source"
  sourceRef: "modeled-information-format/mif-rs/blob/5fa392c29bdf4dde348ab3aab84fef58629d885c/docs/runbooks/RELEASING.md, modeled-information-format/mif-rs/blob/3c7a94a2394b04f173f407b76fc4161e009f582e/.github/skills/release/SKILL.md"
---

# Runbook bumps the version in two places, the skill in one line

Runbook bumps the version in two places, the skill in one line. A draft taken from the sources.

## Relationships

- exception-of [Bump the version in the 8 workspace dependency entries](urn:mif:6d660727-6020-529b-9c8e-8b202d225673)
- evidenced-by [RELEASING.md, line 86](urn:mif:39de5ed9-feed-5d0e-ac46-a6e04580d59b)
- evidenced-by [SKILL.md, line 142](urn:mif:a6ceac1b-62f4-5ffc-ba50-319b0d78c9c4)
