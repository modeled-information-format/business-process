---
id: "1ae6ded3-c1c5-5dd0-9288-9e7b225e6724"
type: "semantic"
created: "2026-12-30T00:00:00Z"
modified: "2026-12-30T00:00:00Z"
title: "Contents of the release tracking epic"
summary: "The release tracking epic shall capture the current state, the fixed decisions, the prerequisite epics, the cutover phases, verification, and rollback."
namespace: "_semantic/process-rules"
ontology:
  '@type': "OntologyReference"
  id: "business-process"
  version: "0.2.0"
entity:
  name: "Contents of the release tracking epic"
  entity_type: "process-rule"
  entity_id: "MIF-ORG-RELEASE-R24"
  statements:
  - "The release tracking epic shall capture the current state, the fixed decisions, the prerequisite epics, the cutover phases, verification, and rollback."
  constraint_type: "data"
  hardness: "hard"
  check_method: "not-checked"
  status: "proposed"
  evidence_level: "quote-verified"
relationships:
- type: "governs-work"
  target: "urn:mif:854e04a7-b13e-56bc-b818-7a060e53fbce"
- type: "evidenced-by"
  target: "urn:mif:bb89bed1-8132-596e-bacd-91d31d28052c"
- type: "evidenced-by"
  target: "urn:mif:fd3c4bd6-e4e1-5498-ad90-72972e0d9574"
temporal:
  validFrom: "2026-12-30T00:00:00Z"
  recordedAt: "2026-12-30T00:00:00Z"
provenance:
  sourceType: "agent_inferred"
  agent: "Claude Code with Claude Opus 5.6: five separate readers, one model; differences settled with the source"
  sourceRef: "modeled-information-format/.github/blob/b05e28bc3015b7649f9f3108c6071a26638dc511/docs/runbooks/release-runbook.md"
---

# Contents of the release tracking epic

The release tracking epic shall capture the current state, the fixed decisions, the prerequisite epics, the cutover phases, verification, and rollback.

## Relationships

- governs-work [Create the release tracking epic](urn:mif:854e04a7-b13e-56bc-b818-7a060e53fbce)
- evidenced-by [release-runbook.md, lines 97-98](urn:mif:bb89bed1-8132-596e-bacd-91d31d28052c)
- evidenced-by [release-runbook.md, lines 98-99](urn:mif:fd3c4bd6-e4e1-5498-ad90-72972e0d9574)
