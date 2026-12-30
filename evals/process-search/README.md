# How well search finds what stands in process records

300 questions about 4,112 invented process records, asked with `mif-retrieval eval`. `just search` makes the records, checks that the questions are those that these records give, and holds the answers to the full gates of `mif-retrieval`.

## The result

On 2026-12-30, with `mif-retrieval` 0.22.0 and its default models, **search did not pass**. Three of its gates failed. One of them has two limits:

| Gate | Needed | Found |
|---|---|---|
| Two-step questions whose path is among the results of the `graph` arm | 0.8 or more | 0.703 of 37 questions |
| Questions without an answer that are said to have none | 0.8 or more | 0.750 of 60 questions |
| Questions with an answer that are said to have none | 0.02 or less | 0.075 of 240 questions |
| The time of the slowest twentieth, compared with that of plain search | 1.5 times or less | 1.91 times |

The second and third row belong to one gate. This was the only run, and no question was changed after it.

What the default search (`auto`) finds:

| Kind of question | Measure | Result |
|---|---|---|
| One link, such as "Which role does Assay the upland basket?" | Share of the evidence in the first 10 results | 0.967 |
| Two or more links, or two records compared | Share of questions with all evidence in the first 10 | 0.575 |
| Lists, such as "List every document that uses System 7" | Share of the list in the first 50 | 0.816 |

So use `business-process ask` for what has to be exact: it follows the links and gives all of them. Search finds the record to ask about.

## What it does not show

- The records are invented and much alike. The figures say how search does with many records that look the same, not how it does with yours.
- There is no baseline yet. `mif-retrieval` records one only for a decision of the owner, so a later run cannot be compared by the program.

## The files

| File | What it holds |
|---|---|
| `allow-list.toml` | Which links the questions are about, and their wording |
| `gold.lock` | The day on which the questions are asked |
| `gold/process-scale.jsonl` | The questions with their answers, made by `mif-retrieval eval generate` |

After a change to `scripts/scale_records.py` or the wording, make the questions again with `mif-retrieval eval generate`, as the recipe `search` does, and copy them here.
