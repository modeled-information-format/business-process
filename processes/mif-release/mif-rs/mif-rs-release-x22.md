---
id: "18879df8-80ba-5215-b219-8bbc276128c8"
type: "procedural"
created: "2026-12-30T00:00:00Z"
modified: "2026-12-30T00:00:00Z"
title: "Runbook and skill give the tag different texts"
summary: "Runbook and skill give the tag different texts. A draft taken from the sources."
namespace: "_procedural/processes"
ontology:
  '@type': "OntologyReference"
  id: "business-process"
  version: "0.2.0"
entity:
  name: "Runbook and skill give the tag different texts"
  entity_type: "process-exception"
  entity_id: "MIF-RS-RELEASE-X22"
  exception_kind: "exception"
  sanctioned: "unknown"
  handling: "The runbook gives the tag one line. The skill adds a paragraph from the changelog, and names the merge commit"
  status: "draft"
  evidence_level: "quote-verified"
relationships:
- type: "exception-of"
  target: "urn:mif:8e6de2e3-e8a7-55dd-8742-51b49ba44fb1"
- type: "evidenced-by"
  target: "urn:mif:d069ae9a-0f45-58d2-ae8c-57590a52197a"
- type: "evidenced-by"
  target: "urn:mif:d762a8e8-d3d7-5666-bda0-6eb86edbf752"
temporal:
  validFrom: "2026-12-30T00:00:00Z"
  recordedAt: "2026-12-30T00:00:00Z"
provenance:
  sourceType: "agent_inferred"
  agent: "Claude Code with Claude Opus 5.6: five separate readers, one model; differences settled with the source"
  sourceRef: "modeled-information-format/mif-rs/blob/5fa392c29bdf4dde348ab3aab84fef58629d885c/docs/runbooks/RELEASING.md, modeled-information-format/mif-rs/blob/3c7a94a2394b04f173f407b76fc4161e009f582e/.github/skills/release/SKILL.md"
---

# Runbook and skill give the tag different texts

Runbook and skill give the tag different texts. A draft taken from the sources.

## Relationships

- exception-of [Create the annotated tag on the merge commit](urn:mif:8e6de2e3-e8a7-55dd-8742-51b49ba44fb1)
- evidenced-by [RELEASING.md, line 185](urn:mif:d069ae9a-0f45-58d2-ae8c-57590a52197a)
- evidenced-by [SKILL.md, line 181](urn:mif:d762a8e8-d3d7-5666-bda0-6eb86edbf752)
