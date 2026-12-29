---
id: bea8d610-db0b-5d18-9804-640c32307709
type: episodic
created: '2026-12-29T09:00:00Z'
modified: '2026-12-29T09:00:00Z'
title: Ten Tidepool releases, March to November 2026
summary: A summary of ten releases, counted from the event log.
namespace: _episodic/runs
ontology:
  '@type': OntologyReference
  id: business-process
  version: 0.1.0
entity:
  name: Ten Tidepool releases, March to November 2026
  entity_type: process-run
  entity_id: RUN-1
  run_scope: summary
  case_count: 10
  started: '2026-03-02T09:30:00Z'
  ended: '2026-11-09T13:00:00Z'
  run_outcome: 8 announced, 1 refused, 1 withdrawn
  log_format: ocel-2.0
  log_ref: sources/release-log.ocel.json
  log_digest: sha256:8242210c4960dab79ed33846ffae783a7dc5eb2fd60e8a43540300818c1e70fe
  discovery_settings: Counted by activity name, with no filter
  outcome_shares:
  - decision_id: REL-D1
    outcome_label: Pass
    share: 0.7143
  - decision_id: REL-D1
    outcome_label: Fail
    share: 0.2857
  - decision_id: REL-D2
    outcome_label: Approved
    share: 0.875
  - decision_id: REL-D2
    outcome_label: Refused
    share: 0.125
  - decision_id: REL-D5
    outcome_label: Verified
    share: 0.875
  - decision_id: REL-D5
    outcome_label: Not verified
    share: 0.125
  unmatched_activities:
  - Restart the publish job
relationships:
- type: run-of
  target: urn:mif:b6e56dea-38ab-5d2d-b7de-dc290c671a53
temporal:
  validFrom: '2026-12-29T09:00:00Z'
  recordedAt: '2026-12-29T09:00:00Z'
provenance:
  sourceType: agent_inferred
  sourceRef: fixtures/tidepool-release/sources
  agent: claude-opus-5-6
---

# Ten Tidepool releases, March to November 2026

A summary of ten releases, counted from the event log.

This record is invented. It belongs to the Tidepool release fixture.

## Relationships

- run-of [Release Tidepool](urn:mif:b6e56dea-38ab-5d2d-b7de-dc290c671a53)
