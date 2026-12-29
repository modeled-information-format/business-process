---
id: fd601db6-eb3b-52b4-9db5-31186fb8df93
type: procedural
created: '2026-12-29T09:00:00Z'
modified: '2026-12-29T09:00:00Z'
title: The package index is slow
summary: The publish job does not finish because the package index is slow.
namespace: _procedural/processes
ontology:
  '@type': OntologyReference
  id: business-process
  version: 0.2.0
entity:
  name: The package index is slow
  entity_type: process-exception
  entity_id: REL-X1
  exception_kind: workaround
  detected_when: The publish job does not finish
  handling: The release manager waits ten minutes and restarts the job
  reason: The package index is slow
  sanctioned: unknown
  status: confirmed
  evidence_level: observed-in-practice
relationships:
- type: exception-of
  target: urn:mif:7427de38-ea5f-5cd9-ad7b-1cc41ffb4c8f
- type: handled-by-activity
  target: urn:mif:7427de38-ea5f-5cd9-ad7b-1cc41ffb4c8f
- type: evidenced-by
  target: urn:mif:382e4fc8-2e35-5b7b-b074-b17a0776051d
- type: evidenced-by
  target: urn:mif:bea8d610-db0b-5d18-9804-640c32307709
temporal:
  validFrom: '2026-12-29T09:00:00Z'
  recordedAt: '2026-12-29T09:00:00Z'
provenance:
  sourceType: agent_inferred
  sourceRef: fixtures/tidepool-release/sources
  agent: claude-opus-5-6
---

# The package index is slow

The publish job does not finish because the package index is slow.

This record is invented. It belongs to the Tidepool release fixture.

## Relationships

- exception-of [Publish the package](urn:mif:7427de38-ea5f-5cd9-ad7b-1cc41ffb4c8f)
- handled-by-activity [Publish the package](urn:mif:7427de38-ea5f-5cd9-ad7b-1cc41ffb4c8f)
- evidenced-by [Release manager: a slow package index](urn:mif:382e4fc8-2e35-5b7b-b074-b17a0776051d)
- evidenced-by [Ten Tidepool releases, March to November 2026](urn:mif:bea8d610-db0b-5d18-9804-640c32307709)
