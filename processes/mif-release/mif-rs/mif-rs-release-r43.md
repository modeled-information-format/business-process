---
id: "04143712-4acc-5eef-88b3-05f05cbcc543"
type: "semantic"
created: "2026-12-30T00:00:00Z"
modified: "2026-12-30T00:00:00Z"
title: "Checklist before every release"
summary: "The pre-release checklist shall be run through before every release."
namespace: "_semantic/process-rules"
ontology:
  '@type': "OntologyReference"
  id: "business-process"
  version: "0.2.0"
entity:
  name: "Checklist before every release"
  entity_type: "process-rule"
  entity_id: "MIF-RS-RELEASE-R43"
  statements:
  - "The pre-release checklist shall be run through before every release."
  constraint_type: "organizational"
  hardness: "hard"
  check_method: "not-checked"
  status: "proposed"
  evidence_level: "quote-verified"
relationships:
- type: "governs-work"
  target: "urn:mif:dcf8541a-fc64-5171-9786-76ad77ff5c27"
- type: "governs-work"
  target: "urn:mif:84472e40-d878-5d01-98fa-5367fb9cb497"
- type: "governs-work"
  target: "urn:mif:6d660727-6020-529b-9c8e-8b202d225673"
- type: "governs-work"
  target: "urn:mif:1af59538-c634-507d-a5b9-d6908d9aae08"
- type: "governs-work"
  target: "urn:mif:ef40e799-6b24-5aa4-8083-c9cba4c29c64"
- type: "governs-work"
  target: "urn:mif:64ff2456-1cd6-527f-ae9c-c1d1e9be84b1"
- type: "governs-work"
  target: "urn:mif:8d9b451b-2320-5b38-932e-0a10961d51b7"
- type: "governs-work"
  target: "urn:mif:ea7d5232-f5c3-562f-8bcc-156d01e0064d"
- type: "evidenced-by"
  target: "urn:mif:96390027-adea-5a46-8cf4-435a735a27a9"
temporal:
  validFrom: "2026-12-30T00:00:00Z"
  recordedAt: "2026-12-30T00:00:00Z"
provenance:
  sourceType: "agent_inferred"
  agent: "Claude Code with Claude Opus 5.6: five separate readers, one model; differences settled with the source"
  sourceRef: "modeled-information-format/mif-rs/blob/5fa392c29bdf4dde348ab3aab84fef58629d885c/docs/runbooks/RELEASING.md, modeled-information-format/mif-rs/blob/3c7a94a2394b04f173f407b76fc4161e009f582e/.github/skills/release/SKILL.md"
---

# Checklist before every release

The pre-release checklist shall be run through before every release.

## Relationships

- governs-work [Check that the latest pipeline run on main is green](urn:mif:dcf8541a-fc64-5171-9786-76ad77ff5c27)
- governs-work [Update the workspace version in `Cargo.toml`](urn:mif:84472e40-d878-5d01-98fa-5367fb9cb497)
- governs-work [Bump the version in the 8 workspace dependency entries](urn:mif:6d660727-6020-529b-9c8e-8b202d225673)
- governs-work [Build all four release binaries locally](urn:mif:1af59538-c634-507d-a5b9-d6908d9aae08)
- governs-work [Review `CHANGELOG.md` and recent commits](urn:mif:ef40e799-6b24-5aa4-8083-c9cba4c29c64)
- governs-work [Verify the conventional commit messages](urn:mif:64ff2456-1cd6-527f-ae9c-c1d1e9be84b1)
- governs-work [Confirm a MAJOR version bump and `BREAKING CHANGE:` in commit bodies](urn:mif:8d9b451b-2320-5b38-932e-0a10961d51b7)
- governs-work [Commit the release prep](urn:mif:ea7d5232-f5c3-562f-8bcc-156d01e0064d)
- evidenced-by [RELEASING.md, line 134](urn:mif:96390027-adea-5a46-8cf4-435a735a27a9)
