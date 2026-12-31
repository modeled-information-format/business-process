---
id: d9b48254-5b92-504e-907d-0d811720ea63
type: procedural
created: '2026-12-29T09:00:00Z'
modified: '2026-12-29T09:00:00Z'
title: Run the release check in the build system
summary: The build system runs the check and records the result.
namespace: _procedural/automations
ontology:
  '@type': OntologyReference
  id: business-process
  version: 0.4.0
entity:
  name: Run the release check in the build system
  entity_type: automation-specification
  entity_id: AUTO-1
  execution_type: code
  status: approved
  source_definition_id: REL
  source_definition_version: '1'
  permitted_actions:
  - Read the commit
  - Write the check result
  forbidden_actions:
  - Push a tag
  - Publish a package
  approval:
    needed: none
  tool_rules:
  - action: Read the commit
    tool: Repository
    operation: Read commit
    rule: permit
    effect: read
  - action: Write the check result
    tool: Build system
    operation: Write check result
    rule: permit
    effect: commit
  - action: Push a tag
    tool: Repository
    operation: Push tag
    rule: forbid
  - action: Publish a package
    tool: Package index
    operation: Publish package
    rule: forbid
  workflow_steps:
  - tool: Repository
    operation: Read commit
    inputs:
    - Commit
    gives:
    - Files
  - tool: Build system
    operation: Write check result
    inputs:
    - Commit
    - Check result
  stop_method: The release manager turns off the check job
  fallback: A maintainer runs the check by hand
  test_cases:
  - case: The check passes
    expected_result: pass
    expected_path:
    - REL-A2
    - REL-D1
    - REL-A4
  - case: The check fails
    expected_result: fail
    expected_path:
    - REL-A2
    - REL-D1
    - REL-A3
    - REL-A2
relationships:
- type: automates
  target: urn:mif:cea95bd2-63e7-5aec-abb5-77bb1479d0dc
- type: based-on-assessment
  target: urn:mif:8119214a-5df1-538e-847e-2f0edaeb2f70
- type: process-owned-by
  target: urn:mif:41d7467a-91a1-58fe-a812-7081f37648ce
temporal:
  validFrom: '2026-12-29T09:00:00Z'
  recordedAt: '2026-12-29T09:00:00Z'
provenance:
  sourceType: agent_inferred
  sourceRef: fixtures/tidepool-release/sources
  agent: claude-opus-5-6
---

# Run the release check in the build system

The build system runs the check and records the result.

This record is invented. It belongs to the Tidepool release fixture.

## Relationships

- automates [Run the release check](urn:mif:cea95bd2-63e7-5aec-abb5-77bb1479d0dc)
- based-on-assessment [Should code run the release check?](urn:mif:8119214a-5df1-538e-847e-2f0edaeb2f70)
- process-owned-by [Release manager](urn:mif:41d7467a-91a1-58fe-a812-7081f37648ce)
