---
id: "84114d1c-f1e4-5a16-8182-7594ca234637"
type: "procedural"
created: "2026-12-30T00:00:00Z"
modified: "2026-12-30T00:00:00Z"
title: "The tag push triggers the workflows"
summary: "The tag push triggers the workflows. A draft taken from the sources."
namespace: "_procedural/processes"
ontology:
  '@type': "OntologyReference"
  id: "business-process"
  version: "0.4.0"
entity:
  name: "The tag push triggers the workflows"
  entity_type: "decision-point"
  entity_id: "MIF-RS-RELEASE-P1"
  gateway_kind: "parallel"
  direction: "split"
  outcomes:
  - label: "Release"
    target_id: "MIF-RS-RELEASE-B1"
  - label: "Publish"
    target_id: "MIF-RS-RELEASE-C1"
  - label: "Container pipeline"
    target_id: "MIF-RS-RELEASE-G0"
  - label: "Monitoring"
    target_id: "MIF-RS-RELEASE-M1"
  status: "draft"
  evidence_level: "quote-verified"
relationships:
- type: "followed-by"
  target: "urn:mif:3a406a93-59a2-5d71-afb5-28c394154741"
- type: "followed-by"
  target: "urn:mif:b3e6c827-f93d-5d62-be38-4fe9997f046d"
- type: "followed-by"
  target: "urn:mif:20f42be4-1672-570c-a243-ddfed1784c86"
- type: "followed-by"
  target: "urn:mif:ebd12d05-8860-5c8d-a989-4593d332328c"
- type: "evidenced-by"
  target: "urn:mif:68651240-db5c-5ac2-81d6-cdd5480f4c4d"
- type: "evidenced-by"
  target: "urn:mif:326d1f10-e9c0-519c-b989-b862b54e9154"
temporal:
  validFrom: "2026-12-30T00:00:00Z"
  recordedAt: "2026-12-30T00:00:00Z"
provenance:
  sourceType: "agent_inferred"
  agent: "Claude Code with Claude Opus 5.6: five separate readers, one model; differences settled with the source"
  sourceRef: "modeled-information-format/mif-rs/blob/5fa392c29bdf4dde348ab3aab84fef58629d885c/docs/runbooks/RELEASING.md, modeled-information-format/mif-rs/blob/3c7a94a2394b04f173f407b76fc4161e009f582e/.github/skills/release/SKILL.md"
---

# The tag push triggers the workflows

The tag push triggers the workflows. A draft taken from the sources.

## Relationships

- followed-by [Resolve the project metadata](urn:mif:3a406a93-59a2-5d71-afb5-28c394154741)
- followed-by [Run the pre-publish checks](urn:mif:b3e6c827-f93d-5d62-be38-4fe9997f046d)
- followed-by [Does any member have a `\[\[bin\]\]` target?](urn:mif:20f42be4-1672-570c-a243-ddfed1784c86)
- followed-by [Watch the runs](urn:mif:ebd12d05-8860-5c8d-a989-4593d332328c)
- evidenced-by [RELEASING.md, line 198](urn:mif:68651240-db5c-5ac2-81d6-cdd5480f4c4d)
- evidenced-by [SKILL.md, line 196](urn:mif:326d1f10-e9c0-519c-b989-b862b54e9154)
