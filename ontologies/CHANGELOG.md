# Changes to the draft business process ontology

The ontology is a draft and is not published. The skill in `skills/extract-process` writes its version into each record, so both change together.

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
