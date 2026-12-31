---
id: "9bf5bfe6-9947-52fe-b9b0-532404e7df49"
type: "procedural"
created: "2026-12-30T00:00:00Z"
modified: "2026-12-30T00:00:00Z"
title: "Rollback re-pushes an existing tag, which starts the release automation again"
summary: "Rollback re-pushes an existing tag, which starts the release automation again. A draft taken from the sources."
namespace: "_procedural/processes"
ontology:
  '@type': "OntologyReference"
  id: "business-process"
  version: "0.4.0"
entity:
  name: "Rollback re-pushes an existing tag, which starts the release automation again"
  entity_type: "process-exception"
  entity_id: "MIF-RS-RELEASE-X19"
  exception_kind: "exception"
  sanctioned: "unknown"
  handling: "`latest` is restored by re-pushing a known-good tag, but a tag push triggers all release automation, and `release.yml` may never run again against an existing tag"
  status: "draft"
  evidence_level: "quote-verified"
relationships:
- type: "exception-of"
  target: "urn:mif:0c6be3ff-eead-57e7-9afc-56bc1e3a10c1"
- type: "evidenced-by"
  target: "urn:mif:c90974d9-e176-5d8c-8946-505a93886a68"
- type: "evidenced-by"
  target: "urn:mif:25e87623-aecb-5a0a-8927-10d50ffba768"
- type: "evidenced-by"
  target: "urn:mif:7b2b74fe-dfc7-5fe4-aedc-5890daca5990"
temporal:
  validFrom: "2026-12-30T00:00:00Z"
  recordedAt: "2026-12-30T00:00:00Z"
provenance:
  sourceType: "agent_inferred"
  agent: "Claude Code with Claude Opus 5.6: five separate readers, one model; differences settled with the source"
  sourceRef: "modeled-information-format/mif-rs/blob/5fa392c29bdf4dde348ab3aab84fef58629d885c/docs/runbooks/RELEASING.md, modeled-information-format/mif-rs/blob/3c7a94a2394b04f173f407b76fc4161e009f582e/.github/skills/release/SKILL.md"
---

# Rollback re-pushes an existing tag, which starts the release automation again

Rollback re-pushes an existing tag, which starts the release automation again. A draft taken from the sources.

## Relationships

- exception-of [Re-tag `latest` to the previous good version](urn:mif:0c6be3ff-eead-57e7-9afc-56bc1e3a10c1)
- evidenced-by [RELEASING.md, lines 353-354](urn:mif:c90974d9-e176-5d8c-8946-505a93886a68)
- evidenced-by [RELEASING.md, line 194](urn:mif:25e87623-aecb-5a0a-8927-10d50ffba768)
- evidenced-by [RELEASING.md, line 212](urn:mif:7b2b74fe-dfc7-5fe4-aedc-5890daca5990)
