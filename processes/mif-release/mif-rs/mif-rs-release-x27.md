---
id: "79ad3b81-82a3-5bec-88c4-e2645d241cdd"
type: "procedural"
created: "2026-12-30T00:00:00Z"
modified: "2026-12-30T00:00:00Z"
title: "Organization gives the signer flag for each artifact, the skill forbids it for some"
summary: "Organization gives the signer flag for each artifact, the skill forbids it for some. A draft taken from the sources."
namespace: "_procedural/processes"
ontology:
  '@type': "OntologyReference"
  id: "business-process"
  version: "0.3.0"
entity:
  name: "Organization gives the signer flag for each artifact, the skill forbids it for some"
  entity_type: "process-exception"
  entity_id: "MIF-RS-RELEASE-X27"
  exception_kind: "exception"
  sanctioned: "unknown"
  handling: "The organization's runbook verifies each artifact with `--signer-workflow`. The skill says not to use that flag for binaries and crates"
  status: "draft"
  evidence_level: "quote-verified"
relationships:
- type: "exception-of"
  target: "urn:mif:22efea0e-61fd-5207-9ca1-ac4f2e7d3bb9"
- type: "evidenced-by"
  target: "urn:mif:d004655c-d2a7-501a-bd8f-dffe2cde8db0"
- type: "evidenced-by"
  target: "urn:mif:4f1acf49-ccf6-5a43-8cfe-de144040d9dc"
temporal:
  validFrom: "2026-12-30T00:00:00Z"
  recordedAt: "2026-12-30T00:00:00Z"
provenance:
  sourceType: "agent_inferred"
  agent: "Claude Code with Claude Opus 5.6: five separate readers, one model; differences settled with the source"
  sourceRef: "modeled-information-format/mif-rs/blob/5fa392c29bdf4dde348ab3aab84fef58629d885c/docs/runbooks/RELEASING.md, modeled-information-format/mif-rs/blob/3c7a94a2394b04f173f407b76fc4161e009f582e/.github/skills/release/SKILL.md, modeled-information-format/.github/blob/b05e28bc3015b7649f9f3108c6071a26638dc511/docs/runbooks/release-runbook.md"
---

# Organization gives the signer flag for each artifact, the skill forbids it for some

Organization gives the signer flag for each artifact, the skill forbids it for some. A draft taken from the sources.

## Relationships

- exception-of [Verify the provenance of each binary](urn:mif:22efea0e-61fd-5207-9ca1-ac4f2e7d3bb9)
- evidenced-by [release-runbook.md, line 137](urn:mif:d004655c-d2a7-501a-bd8f-dffe2cde8db0)
- evidenced-by [SKILL.md, line 313](urn:mif:4f1acf49-ccf6-5a43-8cfe-de144040d9dc)
