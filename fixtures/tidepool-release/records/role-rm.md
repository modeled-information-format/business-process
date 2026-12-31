---
id: 41d7467a-91a1-58fe-a812-7081f37648ce
type: semantic
created: '2026-12-29T09:00:00Z'
modified: '2026-12-29T09:00:00Z'
title: Release manager
summary: Owns the release process and carries it out.
namespace: semantic/business-architecture/organization
ontology:
  '@type': OntologyReference
  id: business-process
  version: 0.4.0
entity:
  name: Release manager
  entity_type: role
  entity_id: ROLE-RM
  responsibilities:
  - Choose the version
  - Push the tag
  - Verify and announce the release
temporal:
  validFrom: '2026-12-29T09:00:00Z'
  recordedAt: '2026-12-29T09:00:00Z'
provenance:
  sourceType: agent_inferred
  sourceRef: fixtures/tidepool-release/sources
  agent: claude-opus-5-6
---

# Release manager

Owns the release process and carries it out.

This record is invented. It belongs to the Tidepool release fixture.
