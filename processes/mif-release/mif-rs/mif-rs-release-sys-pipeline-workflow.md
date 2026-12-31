---
id: "d039775f-c9c6-576a-97d7-06473e49c823"
type: "semantic"
created: "2026-12-30T00:00:00Z"
modified: "2026-12-30T00:00:00Z"
title: "Pipeline workflow"
summary: "Pipeline workflow. A draft taken from the sources."
namespace: "_semantic/entities"
ontology:
  '@type': "OntologyReference"
  id: "business-process"
  version: "0.4.0"
entity:
  name: "Pipeline workflow"
  entity_type: "component"
  entity_id: "MIF-RS-RELEASE-SYS-pipeline-workflow"
  responsibility: "Build and push one container image per binary crate; Verify the image attestations; Scan the image of the first resolved bin"
temporal:
  validFrom: "2026-12-30T00:00:00Z"
  recordedAt: "2026-12-30T00:00:00Z"
provenance:
  sourceType: "agent_inferred"
  agent: "Claude Code with Claude Opus 5.6: five separate readers, one model; differences settled with the source"
  sourceRef: "modeled-information-format/mif-rs/blob/5fa392c29bdf4dde348ab3aab84fef58629d885c/docs/runbooks/RELEASING.md, modeled-information-format/mif-rs/blob/3c7a94a2394b04f173f407b76fc4161e009f582e/.github/skills/release/SKILL.md"
---

# Pipeline workflow

Pipeline workflow. A draft taken from the sources.
