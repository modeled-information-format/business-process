---
id: 942878a3-f351-5090-8e6a-0fb8bbbcd7a1
type: semantic
created: '2026-12-29T12:00:00Z'
modified: '2026-12-29T12:00:00Z'
title: Most MIF tools accept records that break their ontology
summary: The format validators and the search index accepted wrong values, unknown types, and links that
  the ontology does not allow. The release check caught wrong values but skipped a record of an unknown
  type.
namespace: _semantic/research
tags:
- business-process
- research-finding
ontology:
  '@type': OntologyReference
  id: research
  version: 0.1.2
entity:
  name: Most MIF tools accept records that break their ontology
  entity_type: research-finding
  entity_id: F-14
  statement: The format validators and the search index accepted wrong values, unknown types, and links
    that the ontology does not allow. The release check caught wrong values but skipped a record of an
    unknown type.
  evidence: Tested on 29 December 2026 with mif-cli, mif-mcp, and mif-retrieval 0.21.0 and mif-release
    0.4.0.
relationships:
- type: relates-to
  target: urn:mif:2cbc3add-e9ae-52b4-832e-9c7a6a7b40e3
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

# Most MIF tools accept records that break their ontology

The format validators and the search index accepted wrong values, unknown types, and links that the ontology does not allow. The release check caught wrong values but skipped a record of an unknown type.

## Strength of the evidence

Tested on 29 December 2026 with mif-cli, mif-mcp, and mif-retrieval 0.21.0 and mif-release 0.4.0.

## What to do

Run scripts/check_process_records.py as well as the MIF tools.

## Relationships

- relates-to [Conditions on a path belong in a record, not only on a link](urn:mif:2cbc3add-e9ae-52b4-832e-9c7a6a7b40e3)

## Citations

- [MIF fit and tools notes, 2026-12-29](urn:example:business-process:notes:mif-fit-and-tools)
  - **Type**: documentation
  - **Role**: source
  - **Accessed**: 2026-12-29
  - **Note**: research_notes/Business process capture and modeling/mif_fit_and_tools.md
