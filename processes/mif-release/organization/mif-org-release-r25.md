---
id: "502d0d33-c71c-5f7a-8f49-5beadb2c8c3e"
type: "semantic"
created: "2026-12-30T00:00:00Z"
modified: "2026-12-30T00:00:00Z"
title: "Audit trail left behind"
summary: "The process shall leave behind the audit report, one issue per epic with real sub-issues, a decision log on the decision sub-issues and the workplan issue, the release workplan issue, one PR per epic, the cutover PR, the tag, the Release, and the verified attestation."
namespace: "_semantic/process-rules"
ontology:
  '@type': "OntologyReference"
  id: "business-process"
  version: "0.3.0"
entity:
  name: "Audit trail left behind"
  entity_type: "process-rule"
  entity_id: "MIF-ORG-RELEASE-R25"
  statements:
  - "The process shall leave behind the audit report, one issue per epic with real sub-issues, a decision log on the decision sub-issues and the workplan issue, the release workplan issue, one PR per epic, the cutover PR, the tag, the Release, and the verified attestation."
  constraint_type: "data"
  hardness: "hard"
  check_method: "not-checked"
  status: "proposed"
  evidence_level: "quote-verified"
relationships:
- type: "governs-work"
  target: "urn:mif:9cc3a5e8-cad6-5728-9d20-6493ec895ea6"
- type: "evidenced-by"
  target: "urn:mif:1c2da32a-285b-549f-81e6-3038aac053d6"
- type: "evidenced-by"
  target: "urn:mif:fc62142a-2224-5ab5-b7d2-d27afcc4140d"
temporal:
  validFrom: "2026-12-30T00:00:00Z"
  recordedAt: "2026-12-30T00:00:00Z"
provenance:
  sourceType: "agent_inferred"
  agent: "Claude Code with Claude Opus 5.6: five separate readers, one model; differences settled with the source"
  sourceRef: "modeled-information-format/.github/blob/b05e28bc3015b7649f9f3108c6071a26638dc511/docs/runbooks/release-runbook.md"
---

# Audit trail left behind

The process shall leave behind the audit report, one issue per epic with real sub-issues, a decision log on the decision sub-issues and the workplan issue, the release workplan issue, one PR per epic, the cutover PR, the tag, the Release, and the verified attestation.

## Relationships

- governs-work [Audit-gated attested release](urn:mif:9cc3a5e8-cad6-5728-9d20-6493ec895ea6)
- evidenced-by [release-runbook.md, line 149](urn:mif:1c2da32a-285b-549f-81e6-3038aac053d6)
- evidenced-by [release-runbook.md, lines 151-153](urn:mif:fc62142a-2224-5ab5-b7d2-d27afcc4140d)
