# Tidepool release

An invented release process to build and test against. Tidepool does not exist. The process is shaped like a real software release: a loop, two jobs at once, a refusal, a withdrawal, and sources that disagree.

| Folder | What it holds |
|---|---|
| `sources/` | What a capture starts from: the procedure (SOP), two interviews, and an OCEL 2.0 event log of ten releases |
| `records/` | The 49 MIF records those sources should give, under the draft `business-process` ontology |
| `expected/` | Answers worked out by hand: counts from the log, the strength of the evidence, ten questions, 42 planted faults, and the disagreements that `compare` has to find, and the text of `read-back` |

## Where the sources disagree

- **Approval:** the procedure and the maintainer say every release is approved. The release manager says not always, and the log shows 2 of 9 tagged releases without approval.
- **Verification:** the procedure says signatures are verified before the announcement. The log shows 1 of 8 announced releases without it.

## Run the tests

From the root of the repository, with uv, Rust and `mif-cli`:

```bash
uv run python -m unittest tests.test_tidepool_release
```

One planted fault is marked `pending` in `expected/faults.yaml`, because no tool reports it yet. When one does, the test fails until its mark is removed.

A quote's record holds the digest of its source. If you change a source, update the digests in the records that name it.
