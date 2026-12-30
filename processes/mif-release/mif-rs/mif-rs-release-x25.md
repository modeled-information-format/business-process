---
id: "6165f629-51f4-5c12-9b28-4327445dfb44"
type: "procedural"
created: "2026-12-30T00:00:00Z"
modified: "2026-12-30T00:00:00Z"
title: "Images cannot change under a tag, yet `latest` is set again"
summary: "Images cannot change under a tag, yet `latest` is set again. A draft taken from the sources."
namespace: "_procedural/processes"
ontology:
  '@type': "OntologyReference"
  id: "business-process"
  version: "0.2.0"
entity:
  name: "Images cannot change under a tag, yet `latest` is set again"
  entity_type: "process-exception"
  entity_id: "MIF-RS-RELEASE-X25"
  exception_kind: "exception"
  sanctioned: "unknown"
  handling: "The runbook calls the images immutable by tag, and sets the tag `latest` to another version as a rollback"
  status: "draft"
  evidence_level: "quote-verified"
relationships:
- type: "exception-of"
  target: "urn:mif:0c6be3ff-eead-57e7-9afc-56bc1e3a10c1"
- type: "evidenced-by"
  target: "urn:mif:14c2aa2d-66b7-5e41-ac5a-ae5ce3ee6138"
- type: "evidenced-by"
  target: "urn:mif:298dd61e-a66d-5cbb-a562-5a506687d7f7"
temporal:
  validFrom: "2026-12-30T00:00:00Z"
  recordedAt: "2026-12-30T00:00:00Z"
provenance:
  sourceType: "agent_inferred"
  agent: "Claude Code with Claude Opus 5.6: five separate readers, one model; differences settled with the source"
  sourceRef: "modeled-information-format/mif-rs/blob/5fa392c29bdf4dde348ab3aab84fef58629d885c/docs/runbooks/RELEASING.md, modeled-information-format/mif-rs/blob/3c7a94a2394b04f173f407b76fc4161e009f582e/.github/skills/release/SKILL.md"
---

# Images cannot change under a tag, yet `latest` is set again

Images cannot change under a tag, yet `latest` is set again. A draft taken from the sources.

## Relationships

- exception-of [Re-tag `latest` to the previous good version](urn:mif:0c6be3ff-eead-57e7-9afc-56bc1e3a10c1)
- evidenced-by [RELEASING.md, line 342](urn:mif:14c2aa2d-66b7-5e41-ac5a-ae5ce3ee6138)
- evidenced-by [RELEASING.md, line 353](urn:mif:298dd61e-a66d-5cbb-a562-5a506687d7f7)
