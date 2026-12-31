---
id: "7b40d815-324d-5944-8dc5-f9a8e8939090"
type: "procedural"
created: "2026-12-30T00:00:00Z"
modified: "2026-12-30T00:00:00Z"
title: "Changelog called generated from commits and maintained by hand"
summary: "Changelog called generated from commits and maintained by hand. A draft taken from the sources."
namespace: "_procedural/processes"
ontology:
  '@type': "OntologyReference"
  id: "business-process"
  version: "0.4.0"
entity:
  name: "Changelog called generated from commits and maintained by hand"
  entity_type: "process-exception"
  entity_id: "MIF-RS-RELEASE-X18"
  exception_kind: "exception"
  sanctioned: "unknown"
  handling: "The checklist says that commit messages drive changelog generation; the section on the changelog says that it is maintained by hand"
  status: "draft"
  evidence_level: "quote-verified"
relationships:
- type: "exception-of"
  target: "urn:mif:64ff2456-1cd6-527f-ae9c-c1d1e9be84b1"
- type: "evidenced-by"
  target: "urn:mif:f17eb3f1-80fe-5218-a010-91b7ea130bc9"
- type: "evidenced-by"
  target: "urn:mif:b6a7b413-3230-597d-9204-0eee8c0030e9"
temporal:
  validFrom: "2026-12-30T00:00:00Z"
  recordedAt: "2026-12-30T00:00:00Z"
provenance:
  sourceType: "agent_inferred"
  agent: "Claude Code with Claude Opus 5.6: five separate readers, one model; differences settled with the source"
  sourceRef: "modeled-information-format/mif-rs/blob/5fa392c29bdf4dde348ab3aab84fef58629d885c/docs/runbooks/RELEASING.md, modeled-information-format/mif-rs/blob/3c7a94a2394b04f173f407b76fc4161e009f582e/.github/skills/release/SKILL.md"
---

# Changelog called generated from commits and maintained by hand

Changelog called generated from commits and maintained by hand. A draft taken from the sources.

## Relationships

- exception-of [Verify the conventional commit messages](urn:mif:64ff2456-1cd6-527f-ae9c-c1d1e9be84b1)
- evidenced-by [RELEASING.md, lines 166-167](urn:mif:f17eb3f1-80fe-5218-a010-91b7ea130bc9)
- evidenced-by [RELEASING.md, line 414](urn:mif:b6a7b413-3230-597d-9204-0eee8c0030e9)
