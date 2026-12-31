# Changes to the draft business process ontology

The ontology is a draft and is not published. The skill in `skills/extract-process` writes its version into each record, so both change together.

## 0.5.0

### Changed

- The three namespace roots are declared without the underscore: `procedural`, `semantic` and `episodic`. MIF decided this form on 2026-12-30 ([MIF 444](https://github.com/modeled-information-format/MIF/issues/444)). The form with the underscore is still read and means the same, so `_procedural/processes` and `procedural/processes` are one namespace.
- The parent ontologies in `.mif/ontologies/` are those of commit `6ebbe4a` of `ontologies`, which declare and suggest the same form: `mif-base` 2.2.0, `enterprise-architecture` 0.5.0, `engineering-base` 0.5.0, `regulatory-legal` 0.5.0 and `research` 0.2.0. In `regulatory-legal`, three links also have a hyphen in place of an underscore: `applies-in`, `governed-by` and `has-jurisdiction-in`. No record in this repository uses them. `business-process.context.jsonld` has their new names.

No type, attribute or link of this ontology changed. A record that was valid with 0.4.0 only needs the new version number.

## 0.4.0

### Added

- `phrases` on each of the 25 links: 273 ordinary words for them, such as "is performed by" for `activity-performed-by`, and "performs" for the way back. This is a field of MIF 1.8.0. Search uses the words to see which link a question means. The `mif-rs` that this repository uses does not read them yet. [What they change, and what they do not](../evals/process-search/README.md#with-the-ordinary-words-for-links).

Nothing else changed. A record that was valid with 0.3.0 only needs the new version number.

## 0.3.0

### Changes that break

- `confirmed_by_role` and `last_confirmed` of a process definition are removed. `confirmations` takes their place. The Python checker reports a record that still has one of the old fields. No record in this repository had one.
- The levels `confirmed-by-one-person` and `confirmed-by-two-roles` need entries in `confirmations`: one for the first, and two with different roles for the second. A record with such a level and without them no longer passes either checker. No record in this repository had such a level.
- Both checkers now refuse an approved automation specification whose assessments are not of the work that it automates. No record in this repository was like that.

### Added

- `confirmations`, on all six types that have an `evidence_level`: the role in which someone confirmed the record, and the day.
- `activity_type` can be `not-stated`, for an activity whose sources do not say how it is done.
- `skipped_counts` of a run: in how many cases an activity was left out, or came too late, although the process requires it.
- `assessor_kind` of an assessment can be `code`: the rules of `business-process assess` weighed the records.
- `tool_rules`, `workflow_steps`, `stop_rules` and `duplicate_key` of an automation specification, and `threshold_test` of its approval: what it may do, in which order, when it stops and who approves, in a form that a program checks before each action. An approved specification needs `tool_rules` and `workflow_steps`.
- `automation_id`, `departures`, `open_case_count` and `other_records_count` of a run: what an automation did that its approved specification does not allow. `business-process replay` writes them.
