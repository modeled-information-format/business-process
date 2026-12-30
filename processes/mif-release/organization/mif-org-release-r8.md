---
id: "f11e291f-9a9e-5f36-be4c-1de8ab60aaee"
type: "semantic"
created: "2026-12-30T00:00:00Z"
modified: "2026-12-30T00:00:00Z"
title: "Verification not only in the pipeline"
summary: "The attestation shall be verified independently from a clean checkout, not just in the pipeline."
namespace: "_semantic/process-rules"
ontology:
  '@type': "OntologyReference"
  id: "business-process"
  version: "0.2.0"
entity:
  name: "Verification not only in the pipeline"
  entity_type: "process-rule"
  entity_id: "MIF-ORG-RELEASE-R8"
  statements:
  - "The attestation shall be verified independently from a clean checkout, not just in the pipeline."
  constraint_type: "security"
  hardness: "hard"
  check_method: "not-checked"
  status: "proposed"
  evidence_level: "quote-verified"
relationships:
- type: "governs-work"
  target: "urn:mif:3ef4fb6c-b77b-5e7f-a3ec-fe638c60e60a"
- type: "evidenced-by"
  target: "urn:mif:97a37a33-88b3-5768-a972-5c23e2b02990"
temporal:
  validFrom: "2026-12-30T00:00:00Z"
  recordedAt: "2026-12-30T00:00:00Z"
provenance:
  sourceType: "agent_inferred"
  agent: "Claude Code with Claude Opus 5.6: five separate readers, one model; differences settled with the source"
  sourceRef: "modeled-information-format/.github/blob/b05e28bc3015b7649f9f3108c6071a26638dc511/docs/runbooks/release-runbook.md"
---

# Verification not only in the pipeline

The attestation shall be verified independently from a clean checkout, not just in the pipeline.

## Relationships

- governs-work [Verify independently from a clean checkout](urn:mif:3ef4fb6c-b77b-5e7f-a3ec-fe638c60e60a)
- evidenced-by [release-runbook.md, lines 38-39](urn:mif:97a37a33-88b3-5768-a972-5c23e2b02990)
