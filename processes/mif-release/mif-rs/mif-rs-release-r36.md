---
id: "acc9a59f-dcb8-5d92-8b2f-a70ee2647a8a"
type: "semantic"
created: "2026-12-30T00:00:00Z"
modified: "2026-12-30T00:00:00Z"
title: "No unpublishing from crates.io"
summary: "A version published to crates.io shall not be unpublished or changed."
namespace: "_semantic/process-rules"
ontology:
  '@type': "OntologyReference"
  id: "business-process"
  version: "0.4.0"
entity:
  name: "No unpublishing from crates.io"
  entity_type: "process-rule"
  entity_id: "MIF-RS-RELEASE-R36"
  statements:
  - "A version published to crates.io shall not be unpublished or changed."
  constraint_type: "technical-platform"
  hardness: "hard"
  check_method: "not-checked"
  status: "proposed"
  evidence_level: "quote-verified"
relationships:
- type: "governs-work"
  target: "urn:mif:ac29adf5-03ac-5c8e-9609-43da31c5feee"
- type: "governs-work"
  target: "urn:mif:8ebbf889-d9b4-53fd-a968-d1ab0b987e3f"
- type: "evidenced-by"
  target: "urn:mif:debffce8-315b-5fd6-9c8f-96cb6d3839f6"
- type: "evidenced-by"
  target: "urn:mif:a5427002-b8d5-55a9-bbd8-441a8c03ebc2"
temporal:
  validFrom: "2026-12-30T00:00:00Z"
  recordedAt: "2026-12-30T00:00:00Z"
provenance:
  sourceType: "agent_inferred"
  agent: "Claude Code with Claude Opus 5.6: five separate readers, one model; differences settled with the source"
  sourceRef: "modeled-information-format/mif-rs/blob/5fa392c29bdf4dde348ab3aab84fef58629d885c/docs/runbooks/RELEASING.md, modeled-information-format/mif-rs/blob/3c7a94a2394b04f173f407b76fc4161e009f582e/.github/skills/release/SKILL.md"
---

# No unpublishing from crates.io

A version published to crates.io shall not be unpublished or changed.

## Relationships

- governs-work [Publish the crates to crates.io](urn:mif:ac29adf5-03ac-5c8e-9609-43da31c5feee)
- governs-work [Which option is taken for the affected crate?](urn:mif:8ebbf889-d9b4-53fd-a968-d1ab0b987e3f)
- evidenced-by [RELEASING.md, line 330](urn:mif:debffce8-315b-5fd6-9c8f-96cb6d3839f6)
- evidenced-by [SKILL.md, line 84](urn:mif:a5427002-b8d5-55a9-bbd8-441a8c03ebc2)
