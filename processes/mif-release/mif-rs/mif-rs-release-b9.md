---
id: "e560cca7-5d81-5d71-a640-46f473eb06a1"
type: "procedural"
created: "2026-12-30T00:00:00Z"
modified: "2026-12-30T00:00:00Z"
title: "Create the GitHub Release with auto-generated notes"
summary: "Create the GitHub Release with auto-generated notes. A draft taken from the sources."
namespace: "_procedural/processes"
ontology:
  '@type': "OntologyReference"
  id: "business-process"
  version: "0.2.0"
entity:
  name: "Create the GitHub Release with auto-generated notes"
  entity_type: "process-activity"
  entity_id: "MIF-RS-RELEASE-B9"
  activity_type: "service"
  display_order: 66
  log_names:
  - "Publish the release"
  status: "draft"
  evidence_level: "quote-verified"
relationships:
- type: "followed-by"
  target: "urn:mif:bd57062f-4b22-5cb3-8b45-472cba460c6f"
- type: "activity-performed-by"
  target: "urn:mif:50e12093-3dbe-5bfb-a885-9d481ad023b9"
- type: "evidenced-by"
  target: "urn:mif:a45bf809-0258-59e7-91f1-b0a6cc0e8845"
temporal:
  validFrom: "2026-12-30T00:00:00Z"
  recordedAt: "2026-12-30T00:00:00Z"
provenance:
  sourceType: "agent_inferred"
  agent: "Claude Code with Claude Opus 5.6: five separate readers, one model; differences settled with the source"
  sourceRef: "modeled-information-format/mif-rs/blob/5fa392c29bdf4dde348ab3aab84fef58629d885c/docs/runbooks/RELEASING.md, modeled-information-format/mif-rs/blob/3c7a94a2394b04f173f407b76fc4161e009f582e/.github/skills/release/SKILL.md"
---

# Create the GitHub Release with auto-generated notes

Create the GitHub Release with auto-generated notes. A draft taken from the sources.

## Relationships

- followed-by [Check whether the Homebrew workflow is enabled](urn:mif:bd57062f-4b22-5cb3-8b45-472cba460c6f)
- activity-performed-by [Release workflow](urn:mif:50e12093-3dbe-5bfb-a885-9d481ad023b9)
- evidenced-by [RELEASING.md, line 202](urn:mif:a45bf809-0258-59e7-91f1-b0a6cc0e8845)
