---
id: abb9d1b0-7e81-5d75-be09-b1b3831d336e
type: semantic
created: '2026-12-29T12:00:00Z'
modified: '2026-12-29T12:00:00Z'
title: Use a small core and map it to outside vocabularies
summary: Of 65 process meta-models, only 11 elements appear in at least a quarter. The closest outside
  model is the Procedural Knowledge Ontology 2.0.0, which lacks organization structure, named gateway
  types, goals, and log import.
namespace: _semantic/research
tags:
- business-process
- research-finding
ontology:
  '@type': OntologyReference
  id: research
  version: 0.1.2
entity:
  name: Use a small core and map it to outside vocabularies
  entity_type: research-finding
  entity_id: F-09
  statement: Of 65 process meta-models, only 11 elements appear in at least a quarter. The closest outside
    model is the Procedural Knowledge Ontology 2.0.0, which lacks organization structure, named gateway
    types, goals, and log import.
  evidence: A peer-reviewed review, and a reading of the ontology file. Its licence is stated in two different
    ways, so confirm it before copying text.
relationships:
- type: relates-to
  target: urn:mif:76f5a0b5-11f7-5a0b-8ce9-2c0a89276ded
- type: relates-to
  target: urn:mif:2cbc3add-e9ae-52b4-832e-9c7a6a7b40e3
citations:
- '@type': Citation
  citationType: paper
  citationRole: supports
  title: Adamo and others, 2025, review of 65 process meta-models
  url: https://www.cambridge.org/core/product/CEF1E656083E50D7FC36C68DFB60D44B/core-reader
  accessed: '2026-12-29'
- '@type': Citation
  citationType: specification
  citationRole: supports
  title: Procedural Knowledge Ontology 2.0.0
  url: https://w3id.org/pko
  accessed: '2026-12-29'
temporal:
  validFrom: '2026-12-29T12:00:00Z'
  recordedAt: '2026-12-29T12:00:00Z'
provenance:
  sourceType: agent_inferred
  sourceRef: reports/Business process capture and modeling.md
  agent: claude-opus-5-6
---

# Use a small core and map it to outside vocabularies

Of 65 process meta-models, only 11 elements appear in at least a quarter. The closest outside model is the Procedural Knowledge Ontology 2.0.0, which lacks organization structure, named gateway types, goals, and log import.

## Strength of the evidence

A peer-reviewed review, and a reading of the ontology file. Its licence is stated in two different ways, so confirm it before copying text.

## What to do

Keep about a dozen types, map them with SKOS, and import no large ontology.

## Relationships

- relates-to [A definition, planned work, and an observed run are three different things](urn:mif:76f5a0b5-11f7-5a0b-8ce9-2c0a89276ded)
- relates-to [Conditions on a path belong in a record, not only on a link](urn:mif:2cbc3add-e9ae-52b4-832e-9c7a6a7b40e3)

## Citations

- [Adamo and others, 2025, review of 65 process meta-models](https://www.cambridge.org/core/product/CEF1E656083E50D7FC36C68DFB60D44B/core-reader)
  - **Type**: paper
  - **Role**: supports
  - **Accessed**: 2026-12-29
- [Procedural Knowledge Ontology 2.0.0](https://w3id.org/pko)
  - **Type**: specification
  - **Role**: supports
  - **Accessed**: 2026-12-29
