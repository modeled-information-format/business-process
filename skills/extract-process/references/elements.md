# What counts as an element

| Type | What it is | Typical words |
|---|---|---|
| `start` | What sets the process off | "starts when", "on receipt of" |
| `activity` | Work that somebody or something does, with a result of its own | a verb with an object |
| `choice` | The process goes on in one of several ways | "if", "otherwise", "unless" |
| `split` | Several branches go on at the same time | "at the same time", "meanwhile" |
| `join` | The branches of a split have all ended | "when both are done" |
| `merge` | The ways of a choice come together again before a join | none: it only makes the order exact |
| `wait` | The process stands still for a time or until something happens | "wait an hour", "after two days" |
| `end` | One way in which the process is over | "is complete", "goes no further" |
| `rule` | A limit on the work that is not a step itself | "must", "never", "only", "no one may" |
| `exception` | A departure from the usual way: a failure, a workaround, a habit | "sometimes", "now and then", "in practice" |

## The process itself

- **Its quotes** show which process the text describes. From each source, quote the title or the sentence that names the process. Quote the sentence that gives its purpose, and the one that names its owner, as well.
- **Its purpose** is why the process exists: what it is good for, or what goes wrong without it. Take it from the source, also if it stands at the end or in passing. The reason for a single step is not the purpose of the process, and neither is a title that only names it.
- **If no source gives the purpose, write `null`.** Do not make one up from the name or the steps. `gaps` then lists it, and a person can say it later.

## Activities

- **Go by results.** "The baker weighs the flour and lights the oven" is two activities. Verbs that make one result together are one activity: "picks up the phone and calls the supplier". Take the verb that names the result.
- **A person's decision is an activity and a choice.** "The editor accepts or refuses the article" gives the activity `Accept or refuse the article`, by the editor, and the choice that follows it. In the same way, "the editor compares the article with its sources" is an activity of its own when the decision comes after it.
- **A check is an activity,** and what follows from its result is a choice.
- **Work done again is not a second activity.** "If the dough is too dry, the baker kneads it again" is a choice with a way back to `Knead the dough`. Work that is only done in the case of a fault, such as "the baker adds water", is an activity.
- **The same work at two places** is one activity if the process goes on in the same way after it. Give it both quotes.
- **The name** has the verb and the object of the source, in the base form: `Weigh the flour`. Do not replace the source's word with a more usual one.
- **The performer** is the role or the system that the source names. A pronoun stands for the role it refers to. In an interview, "I" is the role of the person who speaks. If a table has a column for it, take it from there. If nobody is named, the performer is `null`, and so is `done_by`. "We" or a passive sentence names nobody.
- **Different performers are different performers.** Keep "second baker" apart from "baker".

These are no activities: background, purpose, reasons, examples, history, what happens in another process, and what must not be done.

## Choices, splits and joins

- Each question that the process asks is one `choice`, with an outcome for every way. "If" with nothing said for the other case still has two outcomes: the other one goes on with the next step.
- Three cases of one question, such as three ranges of an amount, are one choice with three outcomes.
- Copy each condition with its numbers. If one outcome stands for "in every other case", leave its condition `null`. If the source does not say what decides, leave every condition `null`: the record then says that it takes judgment. Do not make one up.
- Work is a `split` only if the source says that it happens at the same time. A list of steps is a sequence.
- Every split has to close: its branches meet at a `join`, or end. A join waits until every step that leads to it has happened. If the source has no words for the join, quote the first step after it.
- The ways of a choice simply lead to the same next step. Only where that next step is a `join`, put a `merge` in between, with the quote of the join: `Copy the letter` and "no copy wanted" both lead to the merge, and the merge leads to the join.
- If something found in one branch can stop the whole process, put the choice about it after the join. Otherwise the join would wait for ever.

## Start, ends and waits

- One `start` in most cases. If the source does not say what sets the process off, name it `Start not stated`, quote the first step, and add an open question.
- An `end` for each way in which the source says that the process is over, also when it fails or is refused. If a way simply stops after its last activity, add an `end` that quotes that activity.
- A stated waiting time before the next step is a `wait`. A duration that belongs to an activity, such as "bakes it for forty minutes", is not.

## Rules and exceptions

- A `rule` holds whatever step is under way, forbids something, or sets a limit that has to be met.
- **A limit can be a rule and a choice.** "Every loaf has to weigh a pound. The baker puts a lighter one aside" gives the rule `Every loaf shall weigh at least a pound.` and the choice `Does the loaf weigh a pound?`. Write both. A bare condition, such as "if the customer wants a copy", states no limit and is only a choice.
- Write each rule as one sentence with "shall": `Nobody shall leave a lit oven alone.`
- An instruction in the order of the steps is an activity, even with "must" in it.
- An `exception` is work that fails or has to be done again, what the source calls unusual, or what people do although the procedure does not say it. What a check is there to find, such as a missing paper, a damaged box or a wrong signature, is no failed work. It is only a choice, unless work is done again because of it.
- **An exception can be a choice as well.** If work fails or is done again, and an "if" or "when" says how the process goes on, as in "If the dough is too dry, the baker adds water and the machine kneads it again", write the `choice` with its ways, its activities, and the `exception` too. An ordinary answer is no exception, only a choice: a request that is refused, a large order that goes to the manager, a customer who wants no copy.
- If the source only says that something happens now and then, as in "On market days the baker sometimes buys in rolls", the `exception` is enough. Add no choice for it.
- Say in `handling` what people do. If the case changes nothing in the order of the steps, do not add activities for it. If a choice sends the work to what is done about the case, `at` is that choice, not a step before it. Set `handled_by` only if an activity that is in the draft anyway handles it. Otherwise write `null`.
- If a source shows that a rule is not kept, record both: the rule and the exception.

## Several sources

Take the process as one draft. Make separate accounts only if you are asked to compare, for example, what is documented with what people say. Give an element a quote from each source that states it. If sources contradict each other, do not choose in silence: keep what the procedure says as the flow, record the other as an exception, and add an open question.

## The last look

1. Is there an activity for every verb that has a result, and none for the others?
2. Is the order that of the source, also where it surprises you?
3. Does every element rest on what its quote says, not on what you know?
4. Is every performer named in the source?
5. Does every "if" have its choice, and every "must" or "never" its rule?
6. Look at each choice again. Does the source also state a limit there? Then the rule belongs in the draft too. Does work fail there, or is it done again? Then the exception does. What a check is there to find is neither.
7. Is the purpose in a source, and quoted, or is it `null`?
