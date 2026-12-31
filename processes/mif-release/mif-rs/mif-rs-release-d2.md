---
id: "37ef052a-a8cb-585b-92db-7f4c214d8e22"
type: "procedural"
created: "2026-12-30T00:00:00Z"
modified: "2026-12-30T00:00:00Z"
title: "Does a crate you expect to ship show `publishable: false`?"
summary: "Does a crate you expect to ship show `publishable: false`? A draft taken from the sources."
namespace: "_procedural/processes"
ontology:
  '@type': "OntologyReference"
  id: "business-process"
  version: "0.4.0"
entity:
  name: "Does a crate you expect to ship show `publishable: false`?"
  entity_type: "decision-point"
  entity_id: "MIF-RS-RELEASE-D2"
  gateway_kind: "exclusive"
  direction: "split"
  question: "Does a crate you expect to ship show `publishable: false`?"
  judgment_needed: false
  outcomes:
  - label: "Yes"
    target_id: "MIF-RS-RELEASE-A4"
    condition: "A crate you expect to ship shows `publishable: false`"
  - label: "No"
    target_id: "MIF-RS-RELEASE-A5"
    is_default: true
  status: "draft"
  evidence_level: "quote-verified"
relationships:
- type: "followed-by"
  target: "urn:mif:5e549369-8bcd-5ead-aa27-854426a32b49"
- type: "followed-by"
  target: "urn:mif:79824e02-0f17-56fc-9381-4d0556a8a12c"
- type: "evidenced-by"
  target: "urn:mif:78d103ac-e63e-5c24-b5ba-ceb5ffe80793"
temporal:
  validFrom: "2026-12-30T00:00:00Z"
  recordedAt: "2026-12-30T00:00:00Z"
provenance:
  sourceType: "agent_inferred"
  agent: "Claude Code with Claude Opus 5.6: five separate readers, one model; differences settled with the source"
  sourceRef: "modeled-information-format/mif-rs/blob/5fa392c29bdf4dde348ab3aab84fef58629d885c/docs/runbooks/RELEASING.md, modeled-information-format/mif-rs/blob/3c7a94a2394b04f173f407b76fc4161e009f582e/.github/skills/release/SKILL.md"
---

# Does a crate you expect to ship show `publishable: false`?

Does a crate you expect to ship show `publishable: false`? A draft taken from the sources.

## Relationships

- followed-by [Confirm with the user whether that is intentional](urn:mif:5e549369-8bcd-5ead-aa27-854426a32b49)
- followed-by [Check out main and pull it](urn:mif:79824e02-0f17-56fc-9381-4d0556a8a12c)
- evidenced-by [SKILL.md, line 109](urn:mif:78d103ac-e63e-5c24-b5ba-ceb5ffe80793)
