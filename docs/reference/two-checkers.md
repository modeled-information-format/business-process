---
id: ef3f0e2f-f786-464f-bb04-5f8405938fc3
type: semantic
created: '2026-12-30T10:58:44Z'
title: "Where the two checkers differ"
---

# Where the two checkers differ

Two programs check the records of a process: the Rust command `business-process check` and the Python checker `scripts/check_process_records.py`. The [README](../../README.md#check-everything) shows how to run them. This page lists each case in which their answers differ, with the reason. [A test](../../tests/test_two_checkers.py) runs an example of each row through both, and fails if a row is no longer true. Use it if you get two different answers.

Both give the same result on the [shared cases of MIF](../../tests/shared_cases.yaml) and on the faults that the tests plant, apart from the cases below. The Rust command uses the check of [`mif-rs`](https://github.com/modeled-information-format/mif-rs), as other MIF tools do. The Python checker has rules of its own. **If in doubt, run both:** a set of records is right when neither reports a problem.

## Splits

| Case | The Rust command | The Python checker | Reason |
|---|---|---|---|
| Branches that run at the same time do not meet again at a join, or a join waits for a branch that may never come | Reports it | Says nothing | This rule needs a search through all ways of the process. It is kept in one place, in Rust |

## The ontology

| Case | The Rust command | The Python checker | Reason |
|---|---|---|---|
| A parent type or the end of a link that nothing defines, or a subtype that does not require all that its parent requires | Says nothing | Reports it | `mif-rs` checks records. The Python checker checks the ontology too |
| An ontology that the schema of MIF refuses, or one that extends itself | Stops with status 4 | Reports it, and goes on where it can | `mif-rs` loads only ontologies that are valid |
| A rule for a whole entity type, such as `minProperties` | Says that the check is not complete, which counts as a problem | Applies the rule | `mif-rs` checks each attribute by itself |
| No ontology in the folder | Stops with status 4 | Stops with status 2 | Each program has its own status for a check that could not run |

## Values

| Case | The Rust command | The Python checker | Reason |
|---|---|---|---|
| Several wrong values in one attribute | Names the attribute and the first of them | Names each one and its place | `mif-rs` stops at the first |
| A date in the year 0 | Accepts it | Calls it wrong | The Python library for dates starts at the year 1 |
| A `pattern` with `$` or `\d`, and a value with a line end or with digits of another script | Calls the value wrong | Accepts it | In Python, `$` also matches before a last line end, and `\d` also matches digits of other scripts |
| A decimal number with `multipleOf`, such as 0.3 with 0.1 | Accepts it | Calls it wrong | The Python library divides inexact numbers |
| A trait that requires `content` | Asks for text below the front matter | Asks for a field of that name | The Python checker sees only the front matter |

## Links

| Case | The Rust command | The Python checker | Reason |
|---|---|---|---|
| The target is a record whose `id` is no UUID, or whose file is `index.md` or `log.md` | Calls the target missing | Follows the link | MIF tools do not find such a record |
| The `entity_id` of the target has blanks around it, or a path holds `%20` or reads as a web address, such as `step:b.md` | Calls the target missing | Follows the link | `mif-rs` reads these names in another way |
| The target is in a subfolder that is a bundle of its own, and the link names its `id` | Calls the target missing | Follows the link | For MIF, that is another bundle |
| The target has a type such as `Role` in place of `role` | Reports the type | Reports the type, and the link as forbidden | `mif-rs` reads both as one name when it looks at the ends of a link |
| Two records have the `id` of the target | Reports the `id`, and judges the link by the first record | Reports the `id`, and judges the link by the last record | The `id` has to be put right in any case |

## The bundle

A bundle is the nearest folder above the records with a `.mif/config.yaml`.

| Case | The Rust command | The Python checker | Reason |
|---|---|---|---|
| A file outside the folder that you check claims an entity that a record claims or links to, or has the `id` of a record | Reports it | Says nothing | The Python checker reads only the folder that you check, and `.mif/entities/` |
| A file elsewhere in the bundle, or a linked bundle, that cannot be read | Says that the check is not complete, which counts as a problem | Says nothing | The same |
| A `.mif/config.yaml` with a mistake in `linked_bundles` | Stops with status 4 | Says nothing | The Python checker reads only the `relationship_types` of that file |
| A `.mif` folder without a `config.yaml` | Calls the target of a link to an entity in `.mif/entities/` missing. Inside a bundle, it also says that the check is not complete | Follows the link | `mif-rs` knows a bundle by its `config.yaml` |
| A file in `.mif/entities/` that is a symbolic link, or starts with a byte order mark | Calls the target of a link to that entity missing | Follows the link | `mif-rs` does not use such a file |
