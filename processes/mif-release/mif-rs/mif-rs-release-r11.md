---
id: "2b1aae94-ace5-58ba-80cf-59e9c25f1f39"
type: "semantic"
created: "2026-12-30T00:00:00Z"
modified: "2026-12-30T00:00:00Z"
title: "Changelog before the tag"
summary: "`CHANGELOG.md` shall be maintained by hand and updated before tagging."
namespace: "_semantic/process-rules"
ontology:
  '@type': "OntologyReference"
  id: "business-process"
  version: "0.2.0"
entity:
  name: "Changelog before the tag"
  entity_type: "process-rule"
  entity_id: "MIF-RS-RELEASE-R11"
  statements:
  - "`CHANGELOG.md` shall be maintained by hand and updated before tagging."
  constraint_type: "organizational"
  hardness: "hard"
  check_method: "not-checked"
  status: "proposed"
  evidence_level: "quote-verified"
relationships:
- type: "governs-work"
  target: "urn:mif:bc82b28d-4275-5a0d-b557-e3dfd2fe0a8e"
- type: "governs-work"
  target: "urn:mif:d016dea8-0b87-5391-907d-0b9e419f4331"
- type: "evidenced-by"
  target: "urn:mif:17b18d8f-42bd-50b4-8917-aca701603a39"
temporal:
  validFrom: "2026-12-30T00:00:00Z"
  recordedAt: "2026-12-30T00:00:00Z"
provenance:
  sourceType: "agent_inferred"
  agent: "Claude Code with Claude Opus 5.6: five separate readers, one model; differences settled with the source"
  sourceRef: "modeled-information-format/mif-rs/blob/5fa392c29bdf4dde348ab3aab84fef58629d885c/docs/runbooks/RELEASING.md, modeled-information-format/mif-rs/blob/3c7a94a2394b04f173f407b76fc4161e009f582e/.github/skills/release/SKILL.md"
---

# Changelog before the tag

`CHANGELOG.md` shall be maintained by hand and updated before tagging.

## Relationships

- governs-work [Insert the new version heading in `CHANGELOG.md`](urn:mif:bc82b28d-4275-5a0d-b557-e3dfd2fe0a8e)
- governs-work [Update the compare links in `CHANGELOG.md`](urn:mif:d016dea8-0b87-5391-907d-0b9e419f4331)
- evidenced-by [RELEASING.md, lines 414-415](urn:mif:17b18d8f-42bd-50b4-8917-aca701603a39)
