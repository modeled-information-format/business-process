---
id: 19cdce39-e878-4b14-a068-36cebf87ad05
type: procedural
created: '2026-12-31T21:00:00Z'
modified: '2026-12-31T23:00:00Z'
namespace: how-to/demonstration
title: "How to give the live demonstration"
tags:
  - how-to
  - demonstration
temporal:
  '@type': TemporalMetadata
  validFrom: '2026-12-31T00:00:00Z'
  recordedAt: '2026-12-31T21:00:00Z'
  ttl: P1Y
relationships:
  - type: relates-to
    target: urn:mif:caddf0ab-2317-40d5-9673-be854a971fd6
---

# How to give the live demonstration

Show people who do not know this project what the `business-process` command does, on a page in the browser that runs the command while they watch.

## Prerequisites

- This repository on your computer, and a terminal in its root folder.
- [just](https://just.systems), [uv](https://docs.astral.sh/uv/), [Node.js](https://nodejs.org) 20.12 or newer, and Rust from [rustup](https://rustup.rs).
- A browser on the same computer. Share its window if the audience is elsewhere.

## Step 1: Start the page

```bash
just demo
```

The first start builds the command, which takes a few minutes. The terminal then prints the address:

```text
The demonstration is at http://127.0.0.1:8765/ . Stop it with Ctrl-C.
```

If another program uses port 8765, name a free one: `just demo 8800`.

## Step 2: Open the page

Open <http://127.0.0.1:8765/> in the browser. Make the window at least 1,200 points wide, so that the list of chapters stands beside the text.

## Step 3: Choose the records

Press one of the four buttons at the top left. Each set was collected in a different way:

- **Pay a supplier invoice:** an invented process of 24 records, with one of each kind of source. Start here, because it is small enough to follow.
- **Release Tidepool:** an invented process of 49 records, from a procedure, two interviews and a log that disagree.
- **Release mif-rs:** a real process of 519 records, from two documents and the records of GitHub.
- **Release in the organization:** a real process of 199 records, from one runbook.

## Step 4: Go through the chapters

Move with the right and left arrow keys, or press a chapter in the list. Each chapter runs the command when it opens. The dark line above a result shows the command that ran, its exit status and its time.

| Chapter | What to press | What the audience sees |
|---|---|---|
| 1. The process, written down | Nothing | The steps in their order |
| 2. How it was collected | Each set in turn, then **Import a desktop recording** | How this set was collected, its sources with their quotes, and another way of collecting at work |
| 3. Can we trust it? | **Break two things, then check** | The check fails, and names both faults with their file |
| 4. How do we know? | Nothing | How strong the evidence of each step is |
| 5. Ask it a question | A record in the list, then one of the questions | The answer, with the words of the source |
| 6. Read it back to the team | Nothing | The records in plain sentences |
| 7. Compare with what happened | Nothing | A log counted against the records |
| 8. Open it in other tools | **Write the decision tables (DMN)** | The process diagram, then the decision table |
| 9. Should a machine do it? | A step in the list | Whether to automate the step, with the reasons |

To show that a result is not prepared, open **Show exactly what the command printed** under it.

## Step 5: Jump to one chapter

Add the set and the number of the chapter to the address. For chapter 5 on the real process:

```text
http://127.0.0.1:8765/#release/5
```

## Step 6: Stop the page

Press Ctrl-C in the terminal.

The demonstration is given. It changed no record: what it wrote went to a temporary folder.
