---
id: "bbe2c193-1664-549b-be32-1b2ddac9a100"
type: "semantic"
created: "2026-12-30T00:00:00Z"
modified: "2026-12-30T00:00:00Z"
title: "Attestation verify is fail-closed"
summary: "The attestation verify shall be fail-closed."
namespace: "_semantic/process-rules"
ontology:
  '@type': "OntologyReference"
  id: "business-process"
  version: "0.4.0"
entity:
  name: "Attestation verify is fail-closed"
  entity_type: "process-rule"
  entity_id: "MIF-ORG-RELEASE-R7"
  statements:
  - "The attestation verify shall be fail-closed."
  constraint_type: "security"
  hardness: "hard"
  check_method: "not-checked"
  status: "proposed"
  evidence_level: "quote-verified"
relationships:
- type: "governs-work"
  target: "urn:mif:2d63dac8-aeb8-5f95-82d6-bc45938c61b6"
- type: "governs-work"
  target: "urn:mif:3ef4fb6c-b77b-5e7f-a3ec-fe638c60e60a"
- type: "evidenced-by"
  target: "urn:mif:d69cc04c-e782-5e91-8d3e-b8ecfc1acd40"
temporal:
  validFrom: "2026-12-30T00:00:00Z"
  recordedAt: "2026-12-30T00:00:00Z"
provenance:
  sourceType: "agent_inferred"
  agent: "Claude Code with Claude Opus 5.6: five separate readers, one model; differences settled with the source"
  sourceRef: "modeled-information-format/.github/blob/b05e28bc3015b7649f9f3108c6071a26638dc511/docs/runbooks/release-runbook.md"
---

# Attestation verify is fail-closed

The attestation verify shall be fail-closed.

## Relationships

- governs-work [Run the attested pipeline](urn:mif:2d63dac8-aeb8-5f95-82d6-bc45938c61b6)
- governs-work [Verify independently from a clean checkout](urn:mif:3ef4fb6c-b77b-5e7f-a3ec-fe638c60e60a)
- evidenced-by [release-runbook.md, line 38](urn:mif:d69cc04c-e782-5e91-8d3e-b8ecfc1acd40)
