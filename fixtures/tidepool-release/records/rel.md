---
id: b6e56dea-38ab-5d2d-b7de-dc290c671a53
type: procedural
created: '2026-12-29T09:00:00Z'
modified: '2026-12-29T09:00:00Z'
title: Release Tidepool
summary: How a version of Tidepool goes from merged changes to an announced release.
namespace: _procedural/processes
ontology:
  '@type': OntologyReference
  id: business-process
  version: 0.3.0
entity:
  name: Release Tidepool
  entity_type: process-definition
  entity_id: REL
  process_key: release-tidepool
  model_state: as-documented
  definition_version: '1'
  status: disputed
  evidence_level: quote-verified
  purpose: Publish a version that users can install and trust
  trigger: The changes for a version are merged
  result: The version is announced, refused or withdrawn
  end_states:
  - label: Released
    success: true
  - label: Refused
    success: false
  - label: Withdrawn
    success: false
  flow_style: ordered
relationships:
- type: has-element
  target: urn:mif:956a43c9-ab47-5611-a8da-ea0160454d78
- type: has-element
  target: urn:mif:d9638823-1b24-5b70-bb74-46035b79d3a9
- type: has-element
  target: urn:mif:cea95bd2-63e7-5aec-abb5-77bb1479d0dc
- type: has-element
  target: urn:mif:405761cd-6020-5df9-ad29-06961203085f
- type: has-element
  target: urn:mif:72a4ccab-2e49-5f3a-8b79-0c3ae1bafef2
- type: has-element
  target: urn:mif:579d27bd-cb0d-5a21-b770-dc427a0e4d01
- type: has-element
  target: urn:mif:c19dc40f-15a3-5e83-b76b-cff3e7f5825a
- type: has-element
  target: urn:mif:b78a96d0-2eed-5f08-bff7-ff02a89fd9a5
- type: has-element
  target: urn:mif:edaca0cc-3ed3-5480-b3e6-3635c33c5d57
- type: has-element
  target: urn:mif:7427de38-ea5f-5cd9-ad7b-1cc41ffb4c8f
- type: has-element
  target: urn:mif:3d5a6041-bc05-5061-8751-fa2354145e11
- type: has-element
  target: urn:mif:b3e1d9dd-bdfc-55ad-8a4f-1262f616e730
- type: has-element
  target: urn:mif:43f5d02b-1654-5a21-8f9c-e98fbb32a206
- type: has-element
  target: urn:mif:ba640757-facd-53e2-891d-313c1e5da68f
- type: has-element
  target: urn:mif:e19ceacd-8a3a-5bd8-8b06-21a132535db8
- type: has-element
  target: urn:mif:60decc32-816e-59c4-a655-07c217993c9a
- type: has-element
  target: urn:mif:a546041c-617e-5d01-9297-55a145044d19
- type: has-element
  target: urn:mif:bfdc253a-be1a-5d64-94c5-947b419f39e2
- type: has-element
  target: urn:mif:a89527d6-7a89-53e8-88cd-78e1b89907af
- type: has-element
  target: urn:mif:fd601db6-eb3b-52b4-9db5-31186fb8df93
- type: process-owned-by
  target: urn:mif:41d7467a-91a1-58fe-a812-7081f37648ce
- type: evidenced-by
  target: urn:mif:db18f783-790d-5196-b169-1a47f31c5de7
temporal:
  validFrom: '2026-12-29T09:00:00Z'
  recordedAt: '2026-12-29T09:00:00Z'
provenance:
  sourceType: agent_inferred
  sourceRef: fixtures/tidepool-release/sources
  agent: claude-opus-5-6
---

# Release Tidepool

How a version of Tidepool goes from merged changes to an announced release.

This record is invented. It belongs to the Tidepool release fixture.

## Relationships

- has-element [Changes are merged](urn:mif:956a43c9-ab47-5611-a8da-ea0160454d78)
- has-element [Choose the version](urn:mif:d9638823-1b24-5b70-bb74-46035b79d3a9)
- has-element [Run the release check](urn:mif:cea95bd2-63e7-5aec-abb5-77bb1479d0dc)
- has-element [Did the check pass?](urn:mif:405761cd-6020-5df9-ad29-06961203085f)
- has-element [Correct the fault](urn:mif:72a4ccab-2e49-5f3a-8b79-0c3ae1bafef2)
- has-element [Approve or refuse the release](urn:mif:579d27bd-cb0d-5a21-b770-dc427a0e4d01)
- has-element [Is the release approved?](urn:mif:c19dc40f-15a3-5e83-b76b-cff3e7f5825a)
- has-element [Push the tag](urn:mif:b78a96d0-2eed-5f08-bff7-ff02a89fd9a5)
- has-element [Start both publishing jobs](urn:mif:edaca0cc-3ed3-5480-b3e6-3635c33c5d57)
- has-element [Publish the package](urn:mif:7427de38-ea5f-5cd9-ad7b-1cc41ffb4c8f)
- has-element [Build and sign the downloads](urn:mif:3d5a6041-bc05-5061-8751-fa2354145e11)
- has-element [Both jobs are done](urn:mif:b3e1d9dd-bdfc-55ad-8a4f-1262f616e730)
- has-element [Verify the signatures](urn:mif:43f5d02b-1654-5a21-8f9c-e98fbb32a206)
- has-element [Do the signatures verify?](urn:mif:ba640757-facd-53e2-891d-313c1e5da68f)
- has-element [Announce the version](urn:mif:e19ceacd-8a3a-5bd8-8b06-21a132535db8)
- has-element [Withdraw the release](urn:mif:60decc32-816e-59c4-a655-07c217993c9a)
- has-element [Released](urn:mif:a546041c-617e-5d01-9297-55a145044d19)
- has-element [Refused](urn:mif:bfdc253a-be1a-5d64-94c5-947b419f39e2)
- has-element [Withdrawn](urn:mif:a89527d6-7a89-53e8-88cd-78e1b89907af)
- has-element [The package index is slow](urn:mif:fd601db6-eb3b-52b4-9db5-31186fb8df93)
- process-owned-by [Release manager](urn:mif:41d7467a-91a1-58fe-a812-7081f37648ce)
- evidenced-by [Procedure: when to start](urn:mif:db18f783-790d-5196-b169-1a47f31c5de7)
