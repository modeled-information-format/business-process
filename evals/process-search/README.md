# How well search finds what stands in process records

300 questions about 4,112 invented process records, asked with `mif-retrieval eval`. `just search` makes the records, checks that the questions are those that these records give, and holds the answers to the full gates of `mif-retrieval`.

**A search never says that the records hold no answer.** It shows the nearest records. The tool `mif_retrieval_search`, which agents use, also lists in `untrusted.question` which relationships the records named in the question have, so that a reader can judge. The command `mif-retrieval search` does not. Use `business-process ask` for exact answers.

"Said to have none", in the tables below, is about something else: whether `mif-retrieval` recognizes for itself that a question has no answer. It writes that only to its log, as `abstained`, and counts it in its evaluation. It misses most such questions in free wording. The owner accepted this limit on 2026-12-30.

## The result

On 2026-12-31, with `mif-retrieval` built from `mif-rs` at commit `2366a2c` (version 0.22.0, not yet released), its default models and the ordinary words of the ontology, **search passed every gate for what it finds**:

| Gate | Needed | Found |
|---|---|---|
| Documents that the asker may not see, among the results | none | 0 in 2,591 checks |
| Two-step questions whose path is among the results of the `graph` arm | 0.8 or more | 0.919 of 37 questions |
| Share of the evidence that is found | 0.8 or more | 0.932 of 240 questions |
| Questions without an answer that are said to have none | 0.8 or more | 0.933 of 60 questions |
| Questions with an answer that are said to have none | 0.02 or less | 0.000 of 240 questions |

The baseline is this run, in `baselines/process-scale.json`. It was recorded on the records as `scripts/scale_records.py` writes them since ontology 0.5.0: a namespace without the underscore, and the new version number. A baseline holds for exactly the documents it was recorded on, so it has to be recorded again whenever that script changes what it writes.

Three runs earlier that day, on the records as they were written before, gave 0.933 for the evidence, and 1.000, 0.592 and 0.816 in the table below. The questions were the same.

**The gates for time are not part of this result.** Of five runs that day, four passed them, with 394 ms to 570 ms for the slowest twentieth. One failed them, with 1,033 ms and 5.14 times that of plain search, while other work loaded the same machine. The baseline holds the answers to the questions and no times.

What the default search (`auto`) finds:

| Kind of question | Measure | Result |
|---|---|---|
| One link, such as "Which role does Assay the upland basket?" | Share of the evidence in the first 10 results | 1.000 |
| Two or more links, or two records compared | Share of questions with all evidence in the first 10 | 0.575 |
| Lists, such as "List every document that uses System 7" | Share of the list in the first 50 | 0.812 |

So use `business-process ask` for what has to be exact: it follows the links and gives all of them. Search finds the record to ask about.

### Before the repairs

On 2026-12-30, before three faults of the search were repaired in `mif-rs` (pull requests 352, 354 and 355) and without the ordinary words, three gates failed:

| Gate | Needed | Found then |
|---|---|---|
| Two-step questions whose path is among the results of the `graph` arm | 0.8 or more | 0.703 of 37 questions |
| Questions without an answer that are said to have none | 0.8 or more | 0.750 of 60 questions |
| Questions with an answer that are said to have none | 0.02 or less | 0.075 of 240 questions |
| The time of the slowest twentieth, compared with that of plain search | 1.5 times or less | 1.91 times |

The default search found 0.967, 0.575 and 0.816 then, in the order of the table above.

## With the ordinary words for links

Since version 0.4.0, the ontology holds ordinary words for its links, such as "is performed by". `mif-retrieval` reads them from version 0.22.0, which contains [mif-rs 361](https://github.com/modeled-information-format/mif-rs/pull/361), when `--ontologies` names their folder. `just search` does so.

**The `mif-rs` crates that this repository builds with (commit `52202eb0`) are older.** That does not matter here: the search is a program of its own, and `just search` uses the one that is installed.

Without the words, on 2026-12-31 with the same program and records, the gate for questions without an answer failed with 0.717 of 60. With them it is 0.933, as above.

Before the merge of that pull request, at commit `652a01e`, the words were measured on the same records, with and without them, and also with 200 new questions in free wording:

| Questions | Needed | Without the words | With the words |
|---|---|---|---|
| The 300 above, in fixed wording: no answer, and said to have none | 80% or more | 43 of 60 (72%) | 56 of 60 (93%) |
| The same: an answer, but said to have none | 2% or less | 0 of 240 | 0 of 240 |
| 200 new ones, in free wording: no answer, and said to have none | 80% or more | 1 of 100 | **15 of 100** |
| The same: an answer, but said to have none | 2% or less | 0 of 100 | 0 of 100 |

So the target is reached for the fixed wording, and missed by far for the free wording. The words help mostly where a question uses one of them before the name of the record: there, 12 of 15 questions without an answer were recognized, and 3 of the 85 others.

A model wrote the 200 questions, and no person did. They are not in this repository, and `just search` does not ask them.

## What it does not show

- The records are invented and much alike. The figures say how search does with many records that look the same, not how it does with yours.
- Times. They depend on the machine and on what else it does, so the baseline holds none.

## The files

| File | What it holds |
|---|---|
| `allow-list.toml` | Which links the questions are about, and their wording |
| `gold.lock` | The day on which the questions are asked |
| `gold/process-scale.jsonl` | The questions with their answers, made by `mif-retrieval eval generate` |
| `baselines/process-scale.json` | The result of 2026-12-31 for each question. `just search` holds a later run to it, and fails if the records are no longer those it was recorded on |

After a change to `scripts/scale_records.py` or the wording, make the questions again with `mif-retrieval eval generate`, as the recipe `search` does, and copy them here. Then record the baseline again with `mif-retrieval eval run --record-baseline`, which asks for the owner's decision, and copy it here too.
