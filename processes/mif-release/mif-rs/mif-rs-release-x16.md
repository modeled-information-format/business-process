---
id: "617cdb1d-5c6b-5ba9-ae36-78871b28a5fc"
type: "procedural"
created: "2026-12-30T00:00:00Z"
modified: "2026-12-30T00:00:00Z"
title: "Runbook and skill give different commit messages and contents"
summary: "Runbook and skill give different commit messages and contents. A draft taken from the sources."
namespace: "_procedural/processes"
ontology:
  '@type': "OntologyReference"
  id: "business-process"
  version: "0.4.0"
entity:
  name: "Runbook and skill give different commit messages and contents"
  entity_type: "process-exception"
  entity_id: "MIF-RS-RELEASE-X16"
  exception_kind: "exception"
  sanctioned: "unknown"
  handling: "RELEASING.md commits the version bump separately, as `chore: bump version to X.Y.Z`, with `Cargo.toml` and `Cargo.lock` only; the skill makes one commit `chore(release): v<X.Y.Z>` after all version locations are updated"
  status: "draft"
  evidence_level: "quote-verified"
relationships:
- type: "exception-of"
  target: "urn:mif:ea7d5232-f5c3-562f-8bcc-156d01e0064d"
- type: "evidenced-by"
  target: "urn:mif:10bfaa05-471f-5d13-a339-92a249f33602"
- type: "evidenced-by"
  target: "urn:mif:e215d641-26a1-5dae-a96b-dc6c7e28c37c"
- type: "evidenced-by"
  target: "urn:mif:7a04ca4b-e184-544a-bc18-01c8247f61f5"
temporal:
  validFrom: "2026-12-30T00:00:00Z"
  recordedAt: "2026-12-30T00:00:00Z"
provenance:
  sourceType: "agent_inferred"
  agent: "Claude Code with Claude Opus 5.6: five separate readers, one model; differences settled with the source"
  sourceRef: "modeled-information-format/mif-rs/blob/5fa392c29bdf4dde348ab3aab84fef58629d885c/docs/runbooks/RELEASING.md, modeled-information-format/mif-rs/blob/3c7a94a2394b04f173f407b76fc4161e009f582e/.github/skills/release/SKILL.md"
---

# Runbook and skill give different commit messages and contents

Runbook and skill give different commit messages and contents. A draft taken from the sources.

## Relationships

- exception-of [Commit the release prep](urn:mif:ea7d5232-f5c3-562f-8bcc-156d01e0064d)
- evidenced-by [RELEASING.md, line 170](urn:mif:10bfaa05-471f-5d13-a339-92a249f33602)
- evidenced-by [RELEASING.md, lines 173-174](urn:mif:e215d641-26a1-5dae-a96b-dc6c7e28c37c)
- evidenced-by [SKILL.md, line 154](urn:mif:7a04ca4b-e184-544a-bc18-01c8247f61f5)
