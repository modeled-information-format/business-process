---
id: 7355d925-1369-4247-9589-603011b6d491
type: procedural
created: '2026-12-29T13:04:55-05:00'
title: "Close the other MIF gaps the research found"
---

# Close the other MIF gaps the research found

**Status:** draft, still being worked on. Two small parts are done, and nothing else has been started. Last changed 2026-12-29.

How the work is coordinated, reported and reviewed is in [How the plans are carried out](../execution.md).

These gaps came out of the business process research, but a process system does not need them. The [main plan](../close-mif-gaps/plan.md) holds those it does need. Each fix is made in the tool's own repository. Each group is one stack, lowest part first. The groups do not depend on each other, except where stated. When they are done, before, between or after the phases of the main plan, is still open.

The rules under "What governs development" in the main plan apply here too: cases first, exact expected results, and code that decides.

## Format (`MIF`)

1. **Inverse names and weights:** complete ADR-023, which is still "proposed", and add both fields to the schema.
2. **Discovery patterns** (merged with `MIF` 432, not released)**:** they are inherited, and of two with the same text, the one in the extending ontology holds. Still open: two unrelated ontologies that have the same pattern with different suggestions. The test below is still to be written.
3. **Search routes:** complete ADR-024, which is still "proposed". `mif-docs` already uses `discovery.strategies`, but no schema defines it and the converter drops it.
4. **When a link is valid:** complete ADR-027, which is still "proposed", so that a link can state from when and until when it holds.

**Tests:** cases for a valid, wrong and conflicting `inverse` and `weight`, and for a child and parent with the same discovery pattern. The JSON-LD is compared with an expected file.

**Validations:** every published ontology still passes the schema.

**Evaluation:** none needed.

## Corpus (`ontologies`)

1. **Link names:** 14 ontologies have names with underscores, which no document can use. Rename them with hyphens, as ADR-023 says. This needs ADR-023 to be accepted.
2. **Example** (done with `ontologies` 155)**:** `resolved_by` in `docs/how-to/add-a-domain-ontology.md` is now `resolved-by`.
3. **Corpus check:** report conflicts between traits, relationships and namespace type hints, unknown keys, and link names that documents cannot use.

**Tests:** one planted fault for each kind of problem, each with a correct twin that passes. These extend `scripts/tests/test_ontology_validation.py`.

**Validations:** the whole corpus passes, no link name has an underscore, and every ontology example in the documentation is checked.

**Evaluation:** none needed.

**Inheritance pages:** your pull request 152 corrected them on 24 December. The research read an older clone and reported them as wrong. Please say if anything about them still is.

## Search (`mif-rs`)

1. **Claim checks** ([mif-rs 328](https://github.com/modeled-information-format/mif-rs/issues/328)): read figures in words, and never report an unchecked sentence as supported.
2. **Short names** ([mif-rs 330](https://github.com/modeled-information-format/mif-rs/issues/330)): name the other candidates.
3. **Index updates** ([mif-rs 331](https://github.com/modeled-information-format/mif-rs/issues/331)): the server watches the files and updates its index.

**Tests:** the steps in these three issues become regression tests that fail on the code of today. File changes are fed in by the test, so that nothing depends on timing.

**Evaluation:** a fixed set of true and false sentences, with figures in digits and words. No false or unchecked sentence may be reported as supported.

**Validations:** after any series of changes, the updated index is the same as one built from new.

## Writing (`mif-docs-plugin`)

1. **Front matter skill:** stop calling citations and relationships Level 3 fields, since the checkers do not require them.

**Tests:** each level the skill describes has an example, and the validator must agree with the skill about it.

**Evaluation:** cases in the skill's `evals.json`, decided only by `deterministic_checks`.

**Validations:** every template in the skill passes at the level it claims.

## Viewing (`obsidian-plugin`)

This builds on the shared cases of [MIF 424](https://github.com/modeled-information-format/MIF/issues/424), which are merged.

1. **Attribute values:** check them, including trait fields. Today the plugin checks only that required ones are present.
2. **Strict mode:** an optional setting that refuses to save a faulty record through the plugin's own commands. Warnings are only advice today.
3. **Inheritance rules:** follow what `MIF` 432 settled for discovery patterns and for the type hints of namespaces, once it is published.

**Tests:** the shared cases for ontology checks give the same result here as in `mif-rs`. Discovery patterns have no shared cases yet, so the plugin needs a test of its own for them.

**Validations:** the plugin's own example files still give the same result, apart from the new problems expected.

**Evaluation:** none needed.

## Settled with you (2026-12-29)

- **Link names:** renamed outright, with no period in which both names exist.
- **Process diagram:** moved to Phase 2 of the main plan.
