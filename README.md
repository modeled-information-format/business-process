# Business process capture

Draft work on recording business processes as documents in
[MIF](https://mif-spec.dev), the Modeled Information Format, so that the records
can feed a knowledge graph and AI automation. Nothing here is published.

Start with the [report](<reports/Business process capture and modeling.md>).

| Folder | What it holds |
|---|---|
| `reports/` | The research report and its recommended design |
| `docs/plans/close-mif-gaps/` | The main [plan](docs/plans/close-mif-gaps/plan.md): capture processes in MIF, and close the tool gaps in the way. Phase 1 has started |
| `docs/plans/execution.md` | [How the plans are carried out](docs/plans/execution.md): forks, reports and reviews |
| `docs/plans/gap-tracing.md` | [Where each researched gap is closed](docs/plans/gap-tracing.md): every gap and its epic. A draft |
| `docs/plans/other-mif-gaps/` | The [plan](docs/plans/other-mif-gaps/plan.md) for the other MIF gaps the research found. A draft |
| `findings/` | The 15 main findings, one MIF document each |
| `ontologies/` | The draft `business-process` ontology and its mappings to outside vocabularies |
| `examples/supplier-invoice/` | An invented process that uses every new record type |
| `fixtures/tidepool-release/` | An invented release process to build against: its [sources, records and expected answers](fixtures/tidepool-release/README.md) |
| `scripts/`, `tests/` | A checker for what the MIF validators leave out, and its tests |
| `research_notes/` | The notes behind the report, with sources and gaps |
| `.mif/ontologies/` | Copies of the parent ontologies, and a link to the draft |

## Check everything

You need [just](https://just.systems), [uv](https://docs.astral.sh/uv/), `mif-cli`, `actionlint` and ShellCheck.

```bash
just check
```

It runs the Python lint, every test, the checker on all three sets of records, `mif-cli` on each record, and the checks of the workflows. CI runs the same command.

To check one folder of records against the ontology and as a process, from the root of the repository:

```bash
uv run python scripts/check_process_records.py examples/supplier-invoice
```

It takes the ontologies from `.mif/ontologies`. Name another folder with `--ontologies`. A Markdown file without front matter or without an `id` is not a record and is not counted, so compare the count in the last line with the number of records you expect.
