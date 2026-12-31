---
id: "ebe35f7f-a1b6-5738-9ee3-022dbc4cc72b"
type: "procedural"
created: "2026-12-30T00:00:00Z"
modified: "2026-12-30T00:00:00Z"
title: "Runbook verifies one platform, the skill all five"
summary: "Runbook verifies one platform, the skill all five. A draft taken from the sources."
namespace: "_procedural/processes"
ontology:
  '@type': "OntologyReference"
  id: "business-process"
  version: "0.4.0"
entity:
  name: "Runbook verifies one platform, the skill all five"
  entity_type: "process-exception"
  entity_id: "MIF-RS-RELEASE-X15"
  exception_kind: "exception"
  sanctioned: "unknown"
  handling: "RELEASING.md verifies the provenance and the SBOM of the linux-amd64 binaries only; the skill verifies them for 5 platforms"
  status: "draft"
  evidence_level: "quote-verified"
relationships:
- type: "exception-of"
  target: "urn:mif:22efea0e-61fd-5207-9ca1-ac4f2e7d3bb9"
- type: "evidenced-by"
  target: "urn:mif:b211b4e4-a51d-54a4-88e5-da8a1c0d6dbd"
- type: "evidenced-by"
  target: "urn:mif:dc0fc8f3-c5e2-5d57-80bf-8adf560483da"
temporal:
  validFrom: "2026-12-30T00:00:00Z"
  recordedAt: "2026-12-30T00:00:00Z"
provenance:
  sourceType: "agent_inferred"
  agent: "Claude Code with Claude Opus 5.6: five separate readers, one model; differences settled with the source"
  sourceRef: "modeled-information-format/mif-rs/blob/5fa392c29bdf4dde348ab3aab84fef58629d885c/docs/runbooks/RELEASING.md, modeled-information-format/mif-rs/blob/3c7a94a2394b04f173f407b76fc4161e009f582e/.github/skills/release/SKILL.md"
---

# Runbook verifies one platform, the skill all five

Runbook verifies one platform, the skill all five. A draft taken from the sources.

## Relationships

- exception-of [Verify the provenance of each binary](urn:mif:22efea0e-61fd-5207-9ca1-ac4f2e7d3bb9)
- evidenced-by [RELEASING.md, lines 269-271](urn:mif:b211b4e4-a51d-54a4-88e5-da8a1c0d6dbd)
- evidenced-by [SKILL.md, line 278](urn:mif:dc0fc8f3-c5e2-5d57-80bf-8adf560483da)
