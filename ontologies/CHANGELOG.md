# Changes to the draft business process ontology

The ontology is a draft and is not published. It keeps the version 0.2.0 until its next release, because the skill in `skills/extract-process` writes that version into its records.

## Unreleased, still 0.2.0

### Changes that break

- `confirmed_by_role` and `last_confirmed` of a process definition are removed. `confirmations` takes their place. A record that has one of the old fields no longer passes the check. No record in this repository had one.

### Added

- `confirmations`, on all six types that have an `evidence_level`: the role in which someone confirmed the record, and the day.
- `activity_type` can be `not-stated`, for an activity whose sources do not say how it is done.
- `skipped_counts` of a run: in how many cases an activity was left out, or came too late, although the process requires it.
