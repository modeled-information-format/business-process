---
id: "e286b84a-58c6-5e8f-94b2-d10d302da158"
type: "semantic"
created: "2026-12-30T00:00:00Z"
modified: "2026-12-30T00:00:00Z"
title: "Maintainer sign-off on outward-facing steps"
summary: "Outward-facing steps (deploy, tag, publish) shall have the sign-off of the maintainer."
namespace: "_semantic/process-rules"
ontology:
  '@type': "OntologyReference"
  id: "business-process"
  version: "0.4.0"
entity:
  name: "Maintainer sign-off on outward-facing steps"
  entity_type: "process-rule"
  entity_id: "MIF-ORG-RELEASE-R2"
  statements:
  - "Outward-facing steps (deploy, tag, publish) shall have the sign-off of the maintainer."
  constraint_type: "organizational"
  hardness: "hard"
  check_method: "not-checked"
  status: "proposed"
  evidence_level: "quote-verified"
relationships:
- type: "governs-work"
  target: "urn:mif:58a63e98-d270-5bb7-b3e6-1c216a771c19"
- type: "governs-work"
  target: "urn:mif:2fcce89f-cc71-5d6c-9bd4-0a2a9365b41d"
- type: "governs-work"
  target: "urn:mif:c30856ca-7d79-5f1c-86c1-411abae7e577"
- type: "evidenced-by"
  target: "urn:mif:1abaa21a-1027-5d3f-aeae-64b8efcc8a82"
- type: "evidenced-by"
  target: "urn:mif:f3a30ca2-45e3-5763-8ce1-10d031d6f6ad"
temporal:
  validFrom: "2026-12-30T00:00:00Z"
  recordedAt: "2026-12-30T00:00:00Z"
provenance:
  sourceType: "agent_inferred"
  agent: "Claude Code with Claude Opus 5.6: five separate readers, one model; differences settled with the source"
  sourceRef: "modeled-information-format/.github/blob/b05e28bc3015b7649f9f3108c6071a26638dc511/docs/runbooks/release-runbook.md"
---

# Maintainer sign-off on outward-facing steps

Outward-facing steps (deploy, tag, publish) shall have the sign-off of the maintainer.

## Relationships

- governs-work [Deploy the site](urn:mif:58a63e98-d270-5bb7-b3e6-1c216a771c19)
- governs-work [Tag the version](urn:mif:2fcce89f-cc71-5d6c-9bd4-0a2a9365b41d)
- governs-work [Create the GitHub Release](urn:mif:c30856ca-7d79-5f1c-86c1-411abae7e577)
- evidenced-by [release-runbook.md, line 30](urn:mif:1abaa21a-1027-5d3f-aeae-64b8efcc8a82)
- evidenced-by [release-runbook.md, line 28](urn:mif:f3a30ca2-45e3-5763-8ce1-10d031d6f6ad)
