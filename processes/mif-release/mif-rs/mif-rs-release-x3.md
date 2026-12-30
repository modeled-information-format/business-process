---
id: "f3b200b4-3018-5764-a214-865d325a376b"
type: "procedural"
created: "2026-12-30T00:00:00Z"
modified: "2026-12-30T00:00:00Z"
title: "Runbook runs the full local suite, the skill a minimum"
summary: "Runbook runs the full local suite, the skill a minimum. A draft taken from the sources."
namespace: "_procedural/processes"
ontology:
  '@type': "OntologyReference"
  id: "business-process"
  version: "0.2.0"
entity:
  name: "Runbook runs the full local suite, the skill a minimum"
  entity_type: "process-exception"
  entity_id: "MIF-RS-RELEASE-X3"
  exception_kind: "exception"
  sanctioned: "unknown"
  handling: "RELEASING.md runs `just check` and `just msrv` before every release; the skill runs the format check and `cargo check` and leaves the full suite to the CI and the release workflow"
  status: "draft"
  evidence_level: "quote-verified"
relationships:
- type: "exception-of"
  target: "urn:mif:5120f727-f347-591d-bb50-3e1e43a15c17"
- type: "evidenced-by"
  target: "urn:mif:023e49d6-f032-5aa4-8bdd-add2654ef649"
- type: "evidenced-by"
  target: "urn:mif:bd70dcee-9b55-5c1e-8a6d-ade6757abafd"
- type: "evidenced-by"
  target: "urn:mif:bac7fce7-da95-5da5-9b1a-6578065658ec"
temporal:
  validFrom: "2026-12-30T00:00:00Z"
  recordedAt: "2026-12-30T00:00:00Z"
provenance:
  sourceType: "agent_inferred"
  agent: "Claude Code with Claude Opus 5.6: five separate readers, one model; differences settled with the source"
  sourceRef: "modeled-information-format/mif-rs/blob/5fa392c29bdf4dde348ab3aab84fef58629d885c/docs/runbooks/RELEASING.md, modeled-information-format/mif-rs/blob/3c7a94a2394b04f173f407b76fc4161e009f582e/.github/skills/release/SKILL.md"
---

# Runbook runs the full local suite, the skill a minimum

Runbook runs the full local suite, the skill a minimum. A draft taken from the sources.

## Relationships

- exception-of [Validate locally](urn:mif:5120f727-f347-591d-bb50-3e1e43a15c17)
- evidenced-by [RELEASING.md, line 153](urn:mif:023e49d6-f032-5aa4-8bdd-add2654ef649)
- evidenced-by [RELEASING.md, lines 155-156](urn:mif:bd70dcee-9b55-5c1e-8a6d-ade6757abafd)
- evidenced-by [SKILL.md, lines 150-151](urn:mif:bac7fce7-da95-5da5-9b1a-6578065658ec)
