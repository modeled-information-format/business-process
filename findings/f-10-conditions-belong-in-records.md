---
id: 2cbc3add-e9ae-52b4-832e-9c7a6a7b40e3
type: semantic
created: '2026-12-29T12:00:00Z'
modified: '2026-12-29T12:00:00Z'
title: Conditions on a path belong in a record, not only on a link
summary: In tests, the MIF retrieval tool returned the strength of a link but not its metadata, and the
  release table has no column for it.
namespace: _semantic/research
tags:
- business-process
- research-finding
ontology:
  '@type': OntologyReference
  id: research
  version: 0.1.2
entity:
  name: Conditions on a path belong in a record, not only on a link
  entity_type: research-finding
  entity_id: F-10
  statement: In tests, the MIF retrieval tool returned the strength of a link but not its metadata, and
    the release table has no column for it.
  evidence: Tested on 29 December 2026 with mif-retrieval 0.21.0. The table layout was read in the source
    code.
relationships:
- type: relates-to
  target: urn:mif:abb9d1b0-7e81-5d75-be09-b1b3831d336e
- type: relates-to
  target: urn:mif:942878a3-f351-5090-8e6a-0fb8bbbcd7a1
citations:
- '@type': Citation
  citationType: documentation
  citationRole: source
  title: MIF fit and tools notes, 2026-12-29
  url: urn:example:business-process:notes:mif-fit-and-tools
  accessed: '2026-12-29'
  note: research_notes/Business process capture and modeling/mif_fit_and_tools.md
temporal:
  validFrom: '2026-12-29T12:00:00Z'
  recordedAt: '2026-12-29T12:00:00Z'
provenance:
  sourceType: agent_inferred
  sourceRef: reports/Business process capture and modeling.md
  agent: claude-opus-5-6
---

# Conditions on a path belong in a record, not only on a link

In tests, the MIF retrieval tool returned the strength of a link but not its metadata, and the release table has no column for it.

## Strength of the evidence

Tested on 29 December 2026 with mif-retrieval 0.21.0. The table layout was read in the source code.

## What to do

Make each decision point a record with an outcomes list, and check that its links agree.

## Relationships

- relates-to [Use a small core and map it to outside vocabularies](urn:mif:abb9d1b0-7e81-5d75-be09-b1b3831d336e)
- relates-to [Most MIF tools accept records that break their ontology](urn:mif:942878a3-f351-5090-8e6a-0fb8bbbcd7a1)

## Citations

- [MIF fit and tools notes, 2026-12-29](urn:example:business-process:notes:mif-fit-and-tools)
  - **Type**: documentation
  - **Role**: source
  - **Accessed**: 2026-12-29
  - **Note**: research_notes/Business process capture and modeling/mif_fit_and_tools.md
