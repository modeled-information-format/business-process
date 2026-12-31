---
id: "c44cfb4e-c5f2-5be1-82bb-7cd2606972ac"
type: "semantic"
created: "2026-12-30T00:00:00Z"
modified: "2026-12-30T00:00:00Z"
title: "Commit prefixes and changelog sections"
summary: "Each conventional commit prefix shall map onto its changelog section: `feat:` Added, `fix:` Fixed, `docs:` Documentation, `perf:` Performance, `refactor:` Refactored, `test:` Testing, `chore:` Miscellaneous."
namespace: "_semantic/process-rules"
ontology:
  '@type': "OntologyReference"
  id: "business-process"
  version: "0.4.0"
entity:
  name: "Commit prefixes and changelog sections"
  entity_type: "process-rule"
  entity_id: "MIF-RS-RELEASE-R40"
  statements:
  - "Each conventional commit prefix shall map onto its changelog section: `feat:` Added, `fix:` Fixed, `docs:` Documentation, `perf:` Performance, `refactor:` Refactored, `test:` Testing, `chore:` Miscellaneous."
  constraint_type: "data"
  hardness: "hard"
  check_method: "not-checked"
  status: "proposed"
  evidence_level: "quote-verified"
relationships:
- type: "governs-work"
  target: "urn:mif:bc82b28d-4275-5a0d-b557-e3dfd2fe0a8e"
- type: "governs-work"
  target: "urn:mif:64ff2456-1cd6-527f-ae9c-c1d1e9be84b1"
- type: "evidenced-by"
  target: "urn:mif:615c9696-927a-5828-8d81-a31b7b77d8d3"
- type: "evidenced-by"
  target: "urn:mif:f82d4b45-2e80-508f-8310-dac18d636d70"
temporal:
  validFrom: "2026-12-30T00:00:00Z"
  recordedAt: "2026-12-30T00:00:00Z"
provenance:
  sourceType: "agent_inferred"
  agent: "Claude Code with Claude Opus 5.6: five separate readers, one model; differences settled with the source"
  sourceRef: "modeled-information-format/mif-rs/blob/5fa392c29bdf4dde348ab3aab84fef58629d885c/docs/runbooks/RELEASING.md, modeled-information-format/mif-rs/blob/3c7a94a2394b04f173f407b76fc4161e009f582e/.github/skills/release/SKILL.md"
---

# Commit prefixes and changelog sections

Each conventional commit prefix shall map onto its changelog section: `feat:` Added, `fix:` Fixed, `docs:` Documentation, `perf:` Performance, `refactor:` Refactored, `test:` Testing, `chore:` Miscellaneous.

## Relationships

- governs-work [Insert the new version heading in `CHANGELOG.md`](urn:mif:bc82b28d-4275-5a0d-b557-e3dfd2fe0a8e)
- governs-work [Verify the conventional commit messages](urn:mif:64ff2456-1cd6-527f-ae9c-c1d1e9be84b1)
- evidenced-by [RELEASING.md, line 420](urn:mif:615c9696-927a-5828-8d81-a31b7b77d8d3)
- evidenced-by [RELEASING.md, lines 424-425](urn:mif:f82d4b45-2e80-508f-8310-dac18d636d70)
