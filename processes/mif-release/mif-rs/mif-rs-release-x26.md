---
id: "ef5bfb7d-396c-5db0-bad5-0f3fbc15e1c5"
type: "procedural"
created: "2026-12-30T00:00:00Z"
modified: "2026-12-30T00:00:00Z"
title: "Hotfix commits the version bump together with the fix"
summary: "Hotfix commits the version bump together with the fix. A draft taken from the sources."
namespace: "_procedural/processes"
ontology:
  '@type': "OntologyReference"
  id: "business-process"
  version: "0.2.0"
entity:
  name: "Hotfix commits the version bump together with the fix"
  entity_type: "process-exception"
  entity_id: "MIF-RS-RELEASE-X26"
  exception_kind: "exception"
  sanctioned: "unknown"
  handling: "The checklist wants a commit of its own for the version bump. The hotfix commits everything at once"
  status: "draft"
  evidence_level: "quote-verified"
relationships:
- type: "exception-of"
  target: "urn:mif:794ac8e9-482d-5982-a885-e46569144c9d"
- type: "evidenced-by"
  target: "urn:mif:10bfaa05-471f-5d13-a339-92a249f33602"
- type: "evidenced-by"
  target: "urn:mif:251dfd62-22e2-57e3-80a3-84a05d537632"
temporal:
  validFrom: "2026-12-30T00:00:00Z"
  recordedAt: "2026-12-30T00:00:00Z"
provenance:
  sourceType: "agent_inferred"
  agent: "Claude Code with Claude Opus 5.6: five separate readers, one model; differences settled with the source"
  sourceRef: "modeled-information-format/mif-rs/blob/5fa392c29bdf4dde348ab3aab84fef58629d885c/docs/runbooks/RELEASING.md, modeled-information-format/mif-rs/blob/3c7a94a2394b04f173f407b76fc4161e009f582e/.github/skills/release/SKILL.md"
---

# Hotfix commits the version bump together with the fix

Hotfix commits the version bump together with the fix. A draft taken from the sources.

## Relationships

- exception-of [Commit the hotfix](urn:mif:794ac8e9-482d-5982-a885-e46569144c9d)
- evidenced-by [RELEASING.md, line 170](urn:mif:10bfaa05-471f-5d13-a339-92a249f33602)
- evidenced-by [RELEASING.md, lines 385-386](urn:mif:251dfd62-22e2-57e3-80a3-84a05d537632)
