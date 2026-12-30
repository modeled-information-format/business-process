---
id: f177bf7c-71a4-4cc3-b0d7-0712c257aa19
type: semantic
created: '2026-12-29T13:04:55-05:00'
title: "Where each researched gap is closed"
---

# Where each researched gap is closed

**Status:** draft. Last changed 2026-12-30. Each gap closes when all of its epics do. `ontologies` 155 and `MIF` 424 are closed, so the gaps that name only these are closed in the source. No release holds the fixes yet. Three rows name only these two, and are marked as closed. The last part of `business-process` 7, the record check in Rust, is built. Of `business-process` 8, only the next version of the extraction skill is left.

The gaps come from the [report](<../../reports/Business process capture and modeling.md>) and the [notes on the MIF tools](<../../research_notes/Business process capture and modeling/mif_fit_and_tools.md>). The epics follow the [main plan](close-mif-gaps/plan.md) and the [plan for the other gaps](other-mif-gaps/plan.md).

## Checking records

| Gap | Epic |
|---|---|
| General validators accept wrong values, unknown types, undeclared links and forbidden ends | [mif-rs 325](https://github.com/modeled-information-format/mif-rs/issues/325) |
| `okf_validate.py` accepts the same faulty records (closed) | [MIF 424](https://github.com/modeled-information-format/MIF/issues/424) |
| Trait fields are not checked by any tool that was tested | [mif-rs 325](https://github.com/modeled-information-format/mif-rs/issues/325), [MIF 424](https://github.com/modeled-information-format/MIF/issues/424) |
| The specification leaves inheritance cases open | [MIF 424](https://github.com/modeled-information-format/MIF/issues/424), [MIF 426](https://github.com/modeled-information-format/MIF/issues/426) |
| Misspelled attributes pass | [mif-rs 325](https://github.com/modeled-information-format/mif-rs/issues/325), [MIF 424](https://github.com/modeled-information-format/MIF/issues/424) |
| Links to a missing target, or a wrong ontology version, pass in some tools | [mif-rs 325](https://github.com/modeled-information-format/mif-rs/issues/325), [MIF 424](https://github.com/modeled-information-format/MIF/issues/424) |
| Nothing checks the process as a whole: reachable steps, owners, closed splits | [business-process 7](https://github.com/modeled-information-format/business-process/issues/7) |
| A record does not say how strong its evidence is | [business-process 7](https://github.com/modeled-information-format/business-process/issues/7) |
| The Obsidian plugin does not check values | [obsidian-plugin 40](https://github.com/modeled-information-format/obsidian-plugin/issues/40) |
| Obsidian warnings never stop a faulty record | [obsidian-plugin 40](https://github.com/modeled-information-format/obsidian-plugin/issues/40) |

## Ontologies

| Gap | Epic |
|---|---|
| `technology` and two traits are used but not defined (closed) | [ontologies 155](https://github.com/modeled-information-format/ontologies/issues/155) |
| The corpus check does not report undefined traits and link ends (closed) | [ontologies 155](https://github.com/modeled-information-format/ontologies/issues/155) |
| The corpus check does not report trait conflicts or unknown keys | [ontologies 156](https://github.com/modeled-information-format/ontologies/issues/156) |
| Link names with underscores cannot be used in documents | [ontologies 156](https://github.com/modeled-information-format/ontologies/issues/156) |
| Purchased applications have no fitting type | [ontologies 155](https://github.com/modeled-information-format/ontologies/issues/155), [business-process 7](https://github.com/modeled-information-format/business-process/issues/7) |
| No field for matches to outside vocabularies | [MIF 425](https://github.com/modeled-information-format/MIF/issues/425) |
| No inverse names or weights (ADR-023) | [MIF 426](https://github.com/modeled-information-format/MIF/issues/426) |
| Search routes (ADR-024) and link validity (ADR-027) are only proposed | [MIF 426](https://github.com/modeled-information-format/MIF/issues/426) |
| The converter drops unknown keys in silence | [MIF 425](https://github.com/modeled-information-format/MIF/issues/425) |

## Knowledge graph and search

| Gap | Epic |
|---|---|
| Attributes outside the MIF context are left out of RDF | [MIF 425](https://github.com/modeled-information-format/MIF/issues/425) |
| Links with the same name in two ontologies share an address | [MIF 425](https://github.com/modeled-information-format/MIF/issues/425) |
| Link metadata cannot be declared or checked | [MIF 425](https://github.com/modeled-information-format/MIF/issues/425), [mif-rs 326](https://github.com/modeled-information-format/mif-rs/issues/326) |
| Answers leave out link metadata, such as conditions | [mif-rs 326](https://github.com/modeled-information-format/mif-rs/issues/326) |
| Confidence covers a whole record, not one statement | [MIF 425](https://github.com/modeled-information-format/MIF/issues/425) |
| Unknown types are indexed in silence | [mif-rs 326](https://github.com/modeled-information-format/mif-rs/issues/326) |
| `impact` misses links between records | [mif-rs 326](https://github.com/modeled-information-format/mif-rs/issues/326) |
| Answers do not show the index's age ([mif-rs 329](https://github.com/modeled-information-format/mif-rs/issues/329)) | [mif-rs 326](https://github.com/modeled-information-format/mif-rs/issues/326) |
| Claim checks, short names and index updates ([mif-rs 328](https://github.com/modeled-information-format/mif-rs/issues/328), [mif-rs 330](https://github.com/modeled-information-format/mif-rs/issues/330), [mif-rs 331](https://github.com/modeled-information-format/mif-rs/issues/331)) | [mif-rs 327](https://github.com/modeled-information-format/mif-rs/issues/327) |
| Search with thousands of records was never measured | [business-process 9](https://github.com/modeled-information-format/business-process/issues/9) |

## Capture, exchange and automation

| Gap | Epic |
|---|---|
| No capture from interviews, documents, logs or desktops | [business-process 8](https://github.com/modeled-information-format/business-process/issues/8) |
| No skill for a business process document | [mif-docs-plugin 321](https://github.com/modeled-information-format/mif-docs-plugin/issues/321) |
| The front matter skill gives wrong levels | [mif-docs-plugin 322](https://github.com/modeled-information-format/mif-docs-plugin/issues/322) |
| No process diagram in Obsidian | [obsidian-plugin 41](https://github.com/modeled-information-format/obsidian-plugin/issues/41) |
| No BPMN or DMN import or export | [business-process 10](https://github.com/modeled-information-format/business-process/issues/10) |
| No OCEL or XES import | [business-process 8](https://github.com/modeled-information-format/business-process/issues/8) |
| Nothing turns an approved record into controlled automation | [business-process 11](https://github.com/modeled-information-format/business-process/issues/11) |
| The whole chain was never tried on a real process, except automation: see below | [business-process 2](https://github.com/modeled-information-format/business-process/issues/2), [business-process 8](https://github.com/modeled-information-format/business-process/issues/8) |

## Only partly covered

| Gap | What is covered | What is not |
|---|---|---|
| Automation was never tried on a real process | It runs on invented examples ([business-process 11](https://github.com/modeled-information-format/business-process/issues/11)) | An activity of the real process. You decided on 2026-12-30 that the invented examples are enough |
| No tool runs or monitors a process | A workflow is generated, and runs are compared with the record ([business-process 11](https://github.com/modeled-information-format/business-process/issues/11)) | The runner that carries out the workflow. You chose one of our own (2026-12-30). It works with simulated tools. A real tool, and a proof of who approves, are missing |

## Noted in the research, with no work planned

The notes on the MIF tools say that nothing in MIF stops a record from holding a person's name. You did not ask for a check, so none is planned.

They also leave open whether the process ontology goes into the shared corpus. No plan does that: it stays a draft in this repository.

## Handled by the process ontology, with no change to MIF

| Limit of MIF | How it is handled |
|---|---|
| Links have no order | `followed-by` links between steps |
| Links have no branch or join | `decision-point` records |
| A link joins only two records | A record of its own for the assignment, rule or decision |
| Each record is a file, which does not suit large event logs | The log stays outside, and a `process-run` record sums it up |
| No way to mark a record as today's process, the intended one or a variant | The `model_state` attribute and the `variant-of` link |
| No fields for durations, costs and frequencies | Counts in `process-run` records, and `process-measure` records for the rest |
| A citation needs a web address, which an interview does not have | `evidence-item` records |

## Out of scope by your decision (2026-12-29)

`mif-release` is experimental, so the plans do not depend on it. This leaves these findings open: unknown types skipped in silence, links checked against its own profile, one type at each end of a link rule, link data missing from its tables, its untested policy loader, and ArchiMate 4 output.
