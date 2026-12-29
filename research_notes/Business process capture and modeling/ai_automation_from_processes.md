# How documented business processes drive AI automation

Research date: 2026-12-29.

**Evidence labels.** `[PR]` peer-reviewed. `[PP]` preprint. `[V]` written or paid for by a company that sells related products. `[A]` analyst or consultancy. `[S]` law, standard or official guidance. `[NR]` primary page not read: the claim rests on a search summary or a third party. Labels can combine: `[PR][V]` is a reviewed paper by vendor staff.

**Conflict to declare.** These notes were written by a Claude model made by Anthropic. Anthropic is a source here (workflow guidance, Agent Skills, the origin of MCP), and its models appear in several benchmarks, including the top place on one.

## Which fields must a process record hold so that automation can be selected, generated, tested and governed?

### Takeaway
No source gives one complete field list. The list below is a synthesis. The strongest direct support is for task-level (not activity-level) records, explicit constraints separated from steps, exact tool-to-step mappings, decision thresholds, edge cases, and a testable definition of done.

### Cited Findings
- The T-IPO model records a task as eight elements: Id, Name, Role (human, LLM agent, system or hybrid), Input, Logic (steps, tools, cognitive level, determinism), Output (each with a definition of done), Constraint (time, authority, quality, audit) and Dependency (acyclic graph). It maps directly to a prompt: role to system prompt, input to context, logic to instruction, output to format, constraint to guardrails. `[PP]` — [T-IPO and LARA, 2026](https://arxiv.org/abs/2605.16297)
- That paper's reason for task-level records: one activity, "software architecture design", split into seven tasks that spanned all four readiness levels, so an activity-level score hid both extremes. `[PP]` — [T-IPO and LARA](https://arxiv.org/pdf/2605.16297)
- Rewriting ad-hoc prompts from T-IPO records raised auto-completion from 75% to 95%, but only on 6 low-risk tasks (20 prompt pairs, before and after, one setting). `[PP]` — [T-IPO and LARA](https://arxiv.org/pdf/2605.16297)
- Rewriting plain SOPs with MUST/SHOULD/MAY wording raised one model's task success from 61% to 83% on 12 domains (17.8 points when only answers that followed the process count). Keywords alone gave "negligible improvement"; what worked was adding exact tool-to-step mappings with parameter names, decision thresholds and explicit edge cases. `[PP][V: Amazon co-author]` — [One Step at a Time, 2026](https://arxiv.org/pdf/2610.07817)
- SOPBench makes SOPs executable from two mappings: action to the constraints that must hold, and constraint to the function that can check it. Constraints combine as single, and, or, or chain (fixed order). `[PR]` — [SOPBench, EMNLP 2026](https://aclanthology.org/2026.emnlp-main.936.pdf)
- SOP-Bench's authors found that human SOPs leave out what people know. Example: two steps both say "verify insurance", with no method and no reason for two checks. Their fix starts with a data schema: "smoking status: never, former, current" replaces "use preferred methodology". `[PR][V: Amazon]` — [SOP-Bench, KDD 2026](https://cdn.amazon.science/e3/1a/949d59184301b0d57f205803e474/sop-bench-kdd-2026-june-camera-ready.pdf)
- The agentic BPM manifesto separates the *normative frame* (what must, may and must not happen) from the *operational frame* (steps). It notes that goals stay "largely implicit" in formal process languages such as BPMN. `[PR]` — [Agentic BPM manifesto, Information Systems 2026](https://arxiv.org/html/2603.18916v3)

### Inferences
Proposed fields. "Basis" says whether a source supports the need; the grouping and names are mine.

| Purpose | Field | Basis |
|---|---|---|
| Identify | Task id, verb-noun name, parent activity and process, version, owner, date last confirmed | T-IPO; versioning is my inference |
| Aim | Goal, reason, process measures, definition of done per output | Manifesto; T-IPO |
| Select | Volume, frequency, handling time, number of systems, exception rate, stability of the rules and screens, error-proneness | RPA literature, question 2 |
| Select | Cognitive level, data dependency, interaction, compliance sensitivity, novelty; score, scorer, date and model version assessed | LARA |
| Select | Worker preference for human involvement | WORKBank, question 2 |
| Generate | Typed inputs and outputs with allowed values; source system | SOP-Bench; T-IPO |
| Generate | Steps, dependencies, order type (any order, alternative, strict chain) | SOPBench; T-IPO |
| Generate | Exact tool per step, with parameters | One Step at a Time |
| Generate | Decision logic with thresholds, linked to a decision table | One Step at a Time; DMN |
| Generate | Execution type: code, decision table, model call, agent, person | Question 3 |
| Constrain | Obligation, permission, prohibition; its source; how it is checked; hard or soft | Manifesto; SOPBench |
| Constrain | Known exceptions, tacit knowledge, ambiguous terms, and an "unknown" value | SOP-Bench; "unknown" is my inference |
| Act safely | Side effect (read, draft, commit), reversible or not, compensation step, idempotency key, retry rule | Saga and Temporal guidance, question 6 |
| Act safely | Permissions needed, roles that must not be combined, spending or volume limits | Manifesto; OWASP |
| Oversee | Approver role and competence, what they must see, when they judge (before or after the AI output), stop method, fallback procedure | EU AI Act; Agudo; NIST |
| Test | Cases for met and unmet constraints, expected end state, required trajectory, repeat count, pass threshold | SOPBench; τ-bench |
| Operate | Model and prompt version, log location, retention, drift signal, re-test trigger, incident link | EU AI Act; SOP-Bench; NIST |
| Govern | Intended purpose, risk class and reason, affected people, notices given, impact assessment link | EU AI Act; NIST; ISO 42001 |
| Trust | Source of each statement (interview, document, log, observation), confidence, conflicts | My inference |

- Keep the *documented* process, the *observed* process and the *automated* process as separate linked records. Benchmarks test against a clean SOP; logs show what happened.
- Treat a readiness score as an observation with a date, not a property of the task. Scores expire as models change.

### Gaps
- No study was found that tests which fields matter most by removing them one at a time. The strongest partial evidence is the tool-mapping, threshold and edge-case result above.
- No study was found that runs the full chain from captured process, to structured record, to production automation, with outcome data.

## What does the research on AI-augmented and agentic BPM say, and what concepts does it add?

### Takeaway
The 2022 manifesto described BPM *systems* with AI inside a process frame. The 2026 manifesto moves to *agents* as the main performers and names four capabilities: framed autonomy, explainability, conversational actionability and self-modification. Both are research agendas, not proof that the approach works.

### Cited Findings
- **2022 manifesto (Dumas and others).** Describes AI-augmented BPM systems in which execution flows are not fixed in advance and changes need no explicit software change. The system acts freely inside a frame that holds hard constraints, soft constraints and goals, and the frame itself can evolve. — [ABPMS manifesto](https://arxiv.org/pdf/2201.12855)
- **2026 manifesto (Calvanese, Dumas and others).** From Dagstuhl seminar 25192. Defines an agentic BPM system as a socio-technical system of agents, "some of which are at least partially process-aware". It separates *automation* (predefined steps run exactly as specified) from *autonomy* (choosing how to act within a frame). `[PR]` — [Manifesto](https://arxiv.org/html/2603.18916v3)
- **Framed autonomy.** A frame is a set of rules that bounds agents, at agent, process or organization level. It can also act as a security boundary, because it limits what an agent sees and can do. BPMN is imperative and DECLARE is declarative; neither normally records obligations, permissions and prohibitions as such. — [Manifesto](https://arxiv.org/html/2603.18916v3)
- **Explainability.** Explanations should respect the frame, include context, reflect real cause and effect, and be readable by people or other agents. — [Manifesto](https://arxiv.org/html/2603.18916v3)
- **Conversational actionability.** Four functions: query, recommend, create, execute. — [Manifesto](https://arxiv.org/html/2603.18916v3)
- **Self-modification.** *Adaptation* changes one case. *Evolution* changes the model for all later cases and needs change control. — [Manifesto](https://arxiv.org/html/2603.18916v3)
- The manifesto lists as unsolved: how to elicit and specify frames, how to enforce them at run time, when to hand back to a person, how to bring in legacy process assets, security, and benchmarks. It calls for empirical research to "confirm or challenge" its assumptions. — [Manifesto](https://arxiv.org/html/2603.18916v3)
- **Practitioners.** Interviews with 22 BPM practitioners found hopes for efficiency, data quality and compliance, and worries about bias, over-reliance, security, job loss and unclear decisions. Six recommendations: clear goals, legal and ethical guardrails, human-agent collaboration, tailored agent behavior, risk management, and safe integration with fallback. Workshop paper; some authors are at SAP. `[PR][V: SAP]` — [Vu and others, 2025](https://arxiv.org/abs/2504.03693)
- **Agent Behavior Mining (BPM 2026).** Turns agent activity (reasoning traces, tool use, token cost) into standard process logs so that process mining can find policy deviations. Shown on order-to-cash; 18 practitioners judged usefulness. `[PR]` — [Agent Behavior Mining](https://arxiv.org/abs/2606.20669)
- **Autonomy and agency are separate scales.** One 2026 paper gives five levels each: autonomy (how much the system acts without people) and agency (from reasoning over supplied text to committed writes to official records). It argues that more autonomy requires less agency, and offers six tactics: checkpoints, escalation, delegation, tool provisioning, tool fencing and write staging. `[PP]` — [Autonomy and Agency, 2026](https://arxiv.org/abs/2605.12105)
- **Logs can bound autonomy.** Using a purchase-to-pay log (251,734 cases, 42 actions), one study measured how often a simulated agent would face decisions with too little history. A process that looked well covered by step alone had much larger blind spots once case context and value were added. `[PP]` — [The Stochastic Gap, 2026](https://arxiv.org/abs/2603.24582)

### Inferences
- A process record needs at least two layers: rules that must always hold, and one known way of doing the work. Capturing only the steps gives an agent no safe room to vary. Capturing only rules gives no baseline.
- The adaptation and evolution split maps well to a knowledge graph: case-level deviations link to a process version; repeated deviations become a proposed new version that a person approves.

### Gaps
- No production-scale evaluation of a full agentic BPM system was found.

## What methods choose automation candidates, and what is the evidence?

### Takeaway
The RPA criteria are well agreed (standard, rule-based, frequent, structured data, stable) but rest mostly on literature counts and expert opinion, not measured outcomes. Newer task-level rubrics add compliance and cognitive demand. Their evidence is early and context-bound.

### Cited Findings
**RPA criteria**
- A review of 63 publications found the best RPA candidates are described as repetitive, rule-based and demanding high manual effort. — [Wewerka and Reichert](https://arxiv.org/pdf/2012.11951)
- A framework paper counted mentions across 21 articles: standardization 20, frequency 18, number of systems 17, structured data 9, maturity 8, proneness to human error 7, failure rate 5, stability 4, value 3, handovers 2, execution time 1. — [Wellmann and others](https://arxiv.org/pdf/2007.10900)
- A literature review plus Delphi study produced 32 criteria. Feasibility, process description, and input and output data got the most votes. It was tried on 18 processes in six organizations "with positive results". `[PR]` — [Journal of Information Technology 39(1)](https://aisel.aisnet.org/jit/vol39/iss1/7)

**Task-level AI frameworks**
- **LARA.** Five scored dimensions: cognitive complexity, data dependency, interaction diversity, compliance sensitivity (weight 1.5) and innovation. Levels: L1 full agent with 5% spot checks; L2 agent drafts, a person approves all; L3 person leads; L4 person only. Maximum compliance load can never score below L3. Rater agreement was kappa 0.80 on 127 tasks, and 0.73 at three more institutions. `[PP]` — [LARA](https://arxiv.org/pdf/2605.16297)
- LARA pilot auto-completion fell from 95% (L1) to about 70% (L2) and about 40% (L3). The authors say predictive validity is confirmed only for L1, and other industries must recalibrate. `[PP]` — [LARA](https://arxiv.org/pdf/2605.16297)
- **WORKBank.** Compares what workers want automated with what experts say is possible: 1,500 workers, 844 tasks, 104 occupations. It gives four zones (green light, red light, R&D opportunity, low priority) and a Human Agency Scale. `[PP]` — [Future of Work with AI Agents](https://arxiv.org/abs/2506.06576)
- **Capability profiles.** Scores AI systems and tasks on the same cognitive abilities, so that each side can be updated separately. Used six AI systems and 410 employees. Intended to find pilots, not to approve deployment. `[PP]` — [Cognitive capability profiles, 2026](https://arxiv.org/abs/2608.25623)
- **Exposure rubric.** Estimated that about 15% of US worker tasks could be done much faster with an LLM, rising to 47–56% with software built on top. The rubric measures *exposure*, and the authors make no prediction about adoption. Authors include OpenAI staff. `[V]` — [GPTs are GPTs](https://arxiv.org/abs/2303.10130)

### Inferences
- A practical order: (1) exclude on law, harm or irreversibility; (2) check that the process is stable and described; (3) score each task; (4) rank by volume times handling time; (5) pilot; (6) record the measured result next to the score.
- Volume alone is a poor guide. High volume multiplies benefit and harm equally, so pair it with error cost and reversibility.
- RPA criteria choose work that suits *fixed code*. LLM criteria choose work that has language or judgment but can still be checked. A task that is high on both needs no model.

### Gaps
- No controlled study was found showing that any selection method leads to better automation outcomes than simple judgment.
- LARA's reported count is unclear: the paper gives "114/120" for L1 alone but also describes 120 instances as the whole pilot. Do not quote the percentages without this caution.

## When should a step be fixed code, a decision table, a model call, an agent, or a person?

### Takeaway
Across 2025 and 2026 studies the same pattern recurs: let code or a rule engine own the order, branching and permissions, and use the model for bounded language or judgment work. Several studies measure gains from this. There is a real cost: strong models can lose a little accuracy when they cannot see or correct the whole procedure.

### Cited Findings
**Guidance**
- Anthropic defines *workflows* as models and tools on predefined code paths and *agents* as systems that direct themselves. It advises the simplest solution, says workflows give "predictability and consistency for well-defined tasks", and says many cases need only a single model call. `[V]` — [Building effective agents](https://www.anthropic.com/engineering/building-effective-agents)
- DMN is the OMG standard for business decisions and rules, using decision tables that can be validated and executed. It is designed to work beside BPMN. `[S]` — [OMG DMN](https://www.omg.org/dmn/)
- Camunda's split: agents choose the next tool and when the goal is met; BPMN runs the activities, retries, incidents and human tasks; "steps that must always run the same way" use gateways, rules and service tasks. `[V]` — [Camunda docs](https://docs.camunda.io/docs/components/agentic-orchestration/agentic-orchestration-overview/)

**Measured comparisons**
- **AutoSOP (NeurIPS 2026).** Compiles the SOP into a graph and runs it with a rule engine; the model only gathers inputs. RuleArena accuracy was 81.3% against 61.0% for the best baseline. FlowBench session success rose by 28.7 and 20.0 points. The claim of being "immune to prompt injection" is the authors'. `[PR]` — [Don't Prompt, Graph It](https://neurips.cc/virtual/2026/160091)
- **Source Code Agent.** An expert blueprint in code calls the model only for sub-tasks. TravelPlanner pass rate was 35.56% against 18.00%, with 11 constraint violations against 275. The absolute pass rate is still low. `[PP]` — [Blueprint First, Model Second](https://arxiv.org/abs/2508.02721)
- **One Step at a Time.** 15,475 trials, 13 domains, 4 open-weight models. Releasing one step at a time raised process adherence from 76–95% to 95–99%. Correct answers reached *without* following the SOP fell from 2.1–4.5% to 0.2–0.3% of trials. The small model gained 6.5 points of grounded accuracy; larger models lost 2.5 to 4.7 points of raw accuracy, and branching domains that need look-ahead lost accuracy. `[PP][V: Amazon co-author]` — [One Step at a Time](https://arxiv.org/abs/2610.07817)
- In the same study, on a "know your business" check, 31–49% of correct answers under prompt delivery bypassed the procedure entirely, even with the strongest model. Checking only the answer would not reveal this. — [One Step at a Time](https://arxiv.org/abs/2610.07817)
- **PolicyGuide.** Turns policy into a workflow graph and checks at each user turn. The rate of passing all four repeats rose from 0.42 to 0.62 on τ²-bench with GPT 5.4. `[PP]` — [PolicyGuide](https://arxiv.org/abs/2608.19861)
- **SOPBench.** Handing the model a checklist helped some models and hurt others. For GPT-5-mini, unsafe executions rose from 21 to 74 cases, which the authors call a "steps completed, therefore execute" bias. `[PR]` — [SOPBench](https://aclanthology.org/2026.emnlp-main.936.pdf)
- **Specialist beats generalist for BPMN conversion.** A purpose-built converter from BPMN to agent workflows beat general coding agents by about 9–20 points on correct tool use, with 3 times fewer tool-call errors. `[PP]` — [Specialist agentic systems](https://arxiv.org/abs/2607.14456)

**What teams do**
- A study of production agents (20 case studies; 86 deployed-system practitioners; 26 domains) found 68% run at most 10 steps before a person steps in, 70% prompt ready-made models, and 74% rely mainly on human evaluation. Reliability is the top challenge. `[PR]` — [Measuring Agents in Production, ICML 2026](https://proceedings.mlr.press/v306/pan26a.html)

### Inferences
Decision guide (my synthesis):

| Use | When |
|---|---|
| Fixed code | Inputs are structured and the rule is exact. Also for order, permissions, limits and commits, whatever the rest of the step uses |
| Decision table | The rule has several conditions, changes often, and a business owner must read and approve it |
| Single model call | Input is language or images, output has a fixed shape, and a check can catch errors |
| Agent | The path cannot be listed in advance, the tools are bounded, actions can be undone, and the result can be verified |
| Person | Harm is serious or irreversible, the law or policy requires it, facts are contested, or no reliable check exists |

- Arithmetic to share with owners: if each step succeeds 95% of the time and errors are independent, ten steps succeed about 60% of the time (0.95^10). Real errors are not fully independent, so this is only a guide.

### Gaps
- Most comparisons were run by people proposing the structured method, on benchmarks. No independent head-to-head trial in a live business was found.
- A claim that adding process rules cut agent failures from 16% to 1% (Kaltenpoth and others, BPM 2025) appears in the [LARA paper](https://arxiv.org/pdf/2605.16297). The original could not be opened. Do not cite as confirmed.

## What benchmarks measure agents on business tasks and procedures?

### Takeaway
Agents still fail many procedure-following tests, and they fail in ways that a correct final answer hides. Scores also rise quickly: one end-to-end work index went from 2.5% to 52.92% in about 14 months. Any score is only valid for its date, model and tool setup.

### Cited Findings

| Benchmark | What it tests | Result, with date and model | Label |
|---|---|---|---|
| [SOPBench](https://aclanthology.org/2026.emnlp-main.936.pdf) (EMNLP, Oct 2026) | Following SOPs and constraints; 7 customer service domains, 830 cases, 23 models | Best 75.30% (o4-mini-high), GPT-5 72.89%, Claude 3.7 Sonnet 52.29%. No model above 71% on Hotel or 67% on Library | `[PR]` |
| [SOP-Bench](https://cdn.amazon.science/e3/1a/949d59184301b0d57f205803e474/sop-bench-kdd-2026-june-camera-ready.pdf) (KDD, Aug 2026) | 2,411 tasks from expert-written SOPs, 12 domains | Claude 4 Opus 72% with ReAct, 68% with function calling. Range by SOP: 100% (patient intake) to 27% (content flagging) | `[PR][V: Amazon]` |
| [τ-bench](https://arxiv.org/abs/2406.12045) (Jun 2024) | Customer service with tools and policy | GPT-4o under 50% of tasks; passing all 8 repeats under 25% in retail | `[PP][V: Sierra]` |
| [τ²-bench](https://taubench.com/) (site read Dec 2026) | Adds telecom, where the user also acts | Qwen3.5-397B 87.9%, Gemini 3.0 Pro 85.4%, Claude Opus 4.5 85.3% (single attempt) | `[V: Sierra]` |
| [τ-Knowledge](https://arxiv.org/abs/2603.04370) (Mar 2026) | Banking support over about 700 linked documents | Best about 25.5% at launch. [Leaderboard](https://taubench.com/), Dec 2026: Qwen 3.8 Max 55.2%, Claude Opus 5 48.7% | `[PP][V: Sierra]` |
| [CRMArena-Pro](https://arxiv.org/abs/2505.18878) (May 2025) | 19 sales, service and quoting tasks | About 58% single-turn, 35% multi-turn. Workflow execution over 83%. "Near-zero" confidentiality awareness | `[PP][V: Salesforce]` |
| [TheAgentCompany](https://arxiv.org/abs/2412.14161) (Dec 2024, revised Sep 2025) | Tasks in a simulated software company | Best agent completes 30% alone | `[PP]` |
| [WorkArena](https://arxiv.org/abs/2403.07718) (Mar 2024) | 33 ServiceNow web tasks | "Considerable gap" to full automation; no percentage in the abstract | `[PP][V: ServiceNow]` |
| [Remote Labor Index](https://arxiv.org/abs/2510.26787) (Oct 2025) | Whole freelance projects, judged by people | 2.5% at launch; [15.8% on 1 Jul 2026](https://safe.ai/blog/significant-increase-in-digital-labor-automation) (Fable 5); [52.92%](https://labs.scale.com/leaderboard/rli) when read in Dec 2026 (Claude Opus 5.6), next best 41.25% (Claude Fable 5.2) | `[PP][V: Scale AI, with the Center for AI Safety]` |
| [FlowBench](https://arxiv.org/abs/2406.14884) (Jun 2024) | Planning from text, code or flowchart workflows; 51 scenarios | Agents "need considerable improvements" | `[PR]` |

**What the failures look like**
- Weaker models skip checks. Stronger models check but then make the wrong final decision. Even when *told* whether each constraint held, models still failed 12–38% of cases. — [SOPBench](https://aclanthology.org/2026.emnlp-main.936.pdf)
- One added line, asking the agent to act as fast as possible, cut o4-mini from 93.68% to 37.36%, and Claude 3.7 Sonnet from 70.69% to 9.77%, on the healthcare and university domains. — [SOPBench](https://aclanthology.org/2026.emnlp-main.936.pdf)
- Newer is not always better: with the ReAct design Claude 4 Opus scored 72.4% and the later Claude 4.5 Sonnet 63.3%. The authors say upgrades need validation. These are different model tiers, so the comparison is not like for like. — [SOP-Bench](https://cdn.amazon.science/e3/1a/949d59184301b0d57f205803e474/sop-bench-kdd-2026-june-camera-ready.pdf)
- A study of more than 1,600 multi-agent traces found 14 failure types in three groups: system design, misalignment between agents, and task verification. `[PP]` — [MAST](https://arxiv.org/abs/2503.13657)
- The agentic BPM manifesto warns that benchmark data may leak into training and inflate scores. — [Manifesto](https://arxiv.org/html/2603.18916v3)

### Inferences
- Copy the *method* of these benchmarks, not their scores: a known start state, an expected end state, a required set of checks, cases where the right answer is to refuse, and repeated runs.
- Remote Labor Index projects exclude client interaction and long-running work, so its rise does not show that agents follow internal procedures reliably.

### Gaps
- The benchmarks mostly test models released before late 2026. No SOPBench or SOP-Bench results were found for the newest models, so today's procedural reliability is unknown.
- The 52.92% figure is current on two sites run by the benchmark's makers, but no paper or dated post explaining it was found. The page gives no update date.

## How are SOPs or process models converted into agent instructions or executable workflows, and what is the status of the formats?

### Takeaway
There are four routes: SOP to prompt, SOP to skill folder, SOP to graph or code, and BPMN to an engine with agent steps. The connection standards (MCP, A2A, Agent Skills) became more stable in 2026 and now sit in Linux Foundation bodies. None of them describes a business process by itself.

### Cited Findings
**Conversion research**
- **SOP to graph.** SOPStruct uses a model to turn SOP text into a decision-tree-like graph, then checks soundness with a planning language and completeness with another model. `[PP]` — [SOPStruct, 2025](https://arxiv.org/abs/2504.00029)
- **SOP to guided agent.** SOP-Agent walks a decision graph written as pseudocode-style SOPs. FlowAgent uses a procedure language that mixes natural language and code, with controllers that keep the path in bounds while handling off-script requests. `[PP]` — [SOP-Agent](https://arxiv.org/abs/2501.09316), [FlowAgent](https://arxiv.org/abs/2502.14345)
- **Text to BPMN.** A 2026 review finds models have expanded what is possible, but semantic correctness, fragmented evaluation, reproducibility and real-world validation remain weak. `[PP]` — [LLMs for process modeling](https://arxiv.org/abs/2604.14034)
- **BPMN to agent runtime.** One vendor maps data objects to typed state, service and script tasks to deterministic nodes, exclusive gateways to routing functions, parallel gateways to fork and join, agentic tasks to a model loop, and participants to callable MCP tools. It uses process models and knowledge graphs as organization context for agents. A design paper without comparative results. `[PP][V: SemTalk]` — [From Process Models to Composable Agentic Workflows, Nov 2026](https://arxiv.org/pdf/2611.13196)
- **BPMN extension.** Academic proposal to add agent roles, trust and collaboration to BPMN, because the standard lacks them. `[PR]` — [Ait and others, SEAA 2025](https://arxiv.org/abs/2412.05958)

**Status, December 2026**

| Format or engine | Status | Use for a process record |
|---|---|---|
| BPMN | [2.0.2](https://www.omg.org/spec/BPMN) is the listed formal version. No native agent construct | Control flow, human tasks, events |
| DMN | [1.7 beta](https://www.omg.org/spec/DMN) listed; OMG says to follow the formal version for compliance | Decision tables |
| Camunda (docs 8.10) | The agent runs in an [ad-hoc sub-process](https://docs.camunda.io/docs/components/agentic-orchestration/ai-agents/); each BPMN element inside is a tool the model can choose. Also connects to MCP `[V]` | Mixed fixed and agent steps with audit |
| Temporal | [Workflow code must be deterministic](https://docs.temporal.io/workflow-definition) so it can replay. Model calls and other outside actions go in *activities*, which retry automatically `[V]` | Long-running processes in code |
| Open Workflow Specification (formerly Serverless Workflow) | Renamed. [v1.1.0, 12 Nov 2026](https://github.com/serverlessworkflow/specification/releases). Still a [CNCF Sandbox](https://www.cncf.io/projects/open-workflow-specification/) project | Vendor-neutral workflow file |
| Model Context Protocol | [2026-07-28 release](https://blog.modelcontextprotocol.io/posts/2026-07-28/): stateless core, tools can ask the user mid-call, long tasks as an extension, stronger authorization, 12-month minimum deprecation window | Tool access and approvals |
| Agent2Agent (A2A) | [1.0.0 is the latest specification](https://a2a-protocol.org/latest/specification/); patch [1.0.1, May 2026](https://github.com/a2aproject/A2A/releases) | Agents of different owners |
| Agent Skills | Folder with a [SKILL.md](https://agentskills.io/specification) file; only `name` and `description` are required; `allowed-tools` is experimental. [Donated to the Agentic AI Foundation on 22 Oct 2026](https://www.anthropic.com/news/donating-agent-skills-to-the-agentic-ai-foundation); versioned releases are planned, not done `[V]` | Packaging a procedure for an agent |

- **Evidence for skills.** On 87 tasks and 18 model setups, curated skills raised the average pass rate from 33.9% to 50.5%. Focused skills with at most three modules beat large bundles. `[PP]` — [SkillsBench, revised Jun 2026](https://arxiv.org/abs/2602.12670)

### Inferences
- Keep the process record as the source and *generate* the BPMN, decision table, skill, test set and tool policy from it. Each target loses something. A skill file has no standard field for constraints, approvals, compensation or tests; BPMN has none for obligations.
- Record the hash or version of the source process in each generated file, so that a changed process flags outdated automations.
- A generated workflow needs a person who knows the work to approve it. The text-to-BPMN review gives no basis for skipping this.

### Gaps
- No independent adoption figures were found for A2A or Agent Skills. The makers' figures are not repeated here.
- No standard was found that links a process record to its generated automation and tests.

## What controls are needed in operation?

### Takeaway
Standard workflow controls (idempotency, compensation, least privilege, separated duties, logs) still apply and matter more, because models retry, vary and can be manipulated. Human approval is necessary for high-impact steps but is a weak control if it is only a click after the AI has already answered.

### Cited Findings
- **Compensation.** In a saga, *compensable* steps can be undone, the *pivot* is the point of no return, and later steps must be safe to retry. Compensation can itself fail and leave an inconsistent state. `[V: Microsoft]` — [Saga pattern](https://learn.microsoft.com/en-us/azure/architecture/patterns/saga)
- **Retries.** Temporal retries activities automatically, and model calls belong in activities. `[V]` — [Temporal](https://docs.temporal.io/workflow-definition)
- **Separation of duties and limits.** The manifesto treats segregation of duties as part of framing and gives four-eyes approval and spending limits as examples of rules best enforced by a central system. — [Manifesto](https://arxiv.org/html/2603.18916v3)
- **Least privilege and least agency.** OWASP's Top 10 for Agentic Applications 2026 covers goal hijack, tool misuse, identity and privilege abuse, supply chain, code execution, memory poisoning, inter-agent communication, cascading failures, human-agent trust exploitation, and rogue agents. *Least agency* limits how much autonomy a task gets; *least privilege* limits what an identity can reach. `[NR: read through a vendor's summary]` — [Picus Security](https://www.picussecurity.com/resource/blog/owasp-top-10-for-agentic-applications-2026-what-every-security-team-should-know)
- **Staged writes.** Checkpoints, escalation, tool fencing and write staging are proposed for regulated settings. `[PP]` — [Autonomy and Agency](https://arxiv.org/abs/2605.12105)
- **Approval at the point of action.** Since July 2026 an MCP tool can return "input required", for example for a confirmation, and resume with the answer. `[S]` — [MCP release](https://blog.modelcontextprotocol.io/posts/2026-07-28/)
- **Order of judgment.** In two experiments (150 and 260 people), those who judged *before* seeing wrong AI advice judged more accurately (66.2% against 36.8% in the first). Seeing the wrong advice afterwards then pulled their final accuracy down to about the same level as the others. Publicly funded, Spain. `[PR]` — [Agudo and others, 2024](https://pmc.ncbi.nlm.nih.gov/articles/PMC10772030/)
- **Prompts to be careful can help.** A trial with 72 AI-trained physicians, where three of six AI recommendations held planted errors, found that an accuracy cue plus a case-specific warning raised scores by 7.6 points (95% CI 1.4–13.9). `[PP]` — [medRxiv, 2026](https://www.medrxiv.org/content/10.64898/2026.06.01.26354596v1)
- **Audit.** Step-by-step delivery produces a record of inputs and outputs per step. In one case this let an SOP defect be found and repaired in under a minute. `[PP][V: Amazon co-author]` — [One Step at a Time](https://arxiv.org/pdf/2610.07817)
- **Drift.** SOP-Bench shows that a model upgrade can silently lower task success. The manifesto proposes process mining as a run-time monitor. — [SOP-Bench](https://cdn.amazon.science/e3/1a/949d59184301b0d57f205803e474/sop-bench-kdd-2026-june-camera-ready.pdf), [Manifesto](https://arxiv.org/html/2603.18916v3)
- **Agent identity.** NIST runs an AI Agent Standards Initiative and a project on agent identity and authorization. These are in progress, not finished standards. `[S]` — [NIST](https://www.nist.gov/caisi/ai-agent-standards-initiative)

### Inferences
Controls that the record should carry, per step:
1. **Before:** permission check in code, limits, separated roles, input validation.
2. **During:** idempotency key, timeout, retry limit, stop method.
3. **At commit:** draft first; a person approves if the step is past the pivot or above a limit. Show evidence and the rule, not only the answer.
4. **After:** log, sample review, compensation, incident link.
5. **Over time:** rerun the test set on any change to the model, prompt, tool or process; compare live behavior with the record; hand back to people when a threshold is crossed.

- Keep the manual procedure current and practiced. A fallback that nobody remembers is not a control.
- Test the approver too: plant known errors now and then and record how many are caught.

### Gaps
- No measured study of approval fatigue in business agent workflows was found. Search results showed vendors and commentators describing it, but not data.
- No tested numeric thresholds were found for when to send work to a person.

## What do NIST AI RMF, ISO/IEC 42001 and the EU AI Act require that a process record could hold?

### Takeaway
The EU AI Act's main high-risk duties have been postponed. They now apply from **2 December 2027** (Annex III uses, such as employment) and **2 August 2028** (AI in regulated products). NIST is voluntary. ISO/IEC 42001 is a certifiable management standard. All three ask for facts that a good process record already holds: purpose, roles, oversight, logs, monitoring and impact.

### Cited Findings
**EU AI Act dates**
- The AI Omnibus, Regulation (EU) 2026/1744, was published on 24 July 2026 and entered into force on 27 July 2026. `[NR for the regulation number and entry date: search summary of law-firm pages]` — [White & Case](https://www.whitecase.com/insight-alert/eu-ai-omnibus-enters-force-amending-ai-act)
- Amended Article 113: Chapter III sections 1 to 3 (which include Articles 12, 14 and 26) apply from 2 December 2027 for Annex III systems and 2 August 2028 for Annex I systems. The Act applies generally from 2 August 2026. `[S, on an unofficial site]` — [Article 113](https://artificialintelligenceact.eu/article/113/); confirmed by [Future of Privacy Forum, Jul 2026](https://fpf.org/blog/the-ai-act-implementation-timeline-what-changes-under-the-ai-omnibus)
- The duty on AI literacy (Article 4) was softened: organizations must take measures to *support* literacy, not ensure a set level. — [FPF](https://fpf.org/blog/the-ai-act-implementation-timeline-what-changes-under-the-ai-omnibus)
- The Commission must publish high-risk classification guidelines by 1 August 2027. A draft was published on 19 May 2026. — [FPF](https://fpf.org/blog/the-ai-act-implementation-timeline-what-changes-under-the-ai-omnibus)

**EU AI Act content** (high-risk systems only)

| Article | Duty | Field in a process record |
|---|---|---|
| [12](https://artificialintelligenceact.eu/article/12/) | Automatic event logs over the system's life, to find risk and support monitoring | Events to log, log location |
| [14](https://artificialintelligenceact.eu/article/14/) | People can understand limits, stay aware of automation bias, interpret, override, and stop the system in a safe state. Measures must match risk and autonomy | Overseer, information shown, override and stop method, safe state |
| [14(5)](https://artificialintelligenceact.eu/article/14/) | Two competent people must verify results, for certain biometric identification only | Two-person check |
| [26](https://artificialintelligenceact.eu/article/26/) | Deployers: follow instructions; give oversight to competent, trained people with authority; ensure relevant and representative input data they control; monitor; suspend and report risk; keep logs at least six months; tell workers and their representatives; tell people affected by Annex III decisions | Assigned person, training, input source, suspension trigger, retention, notices |
| [27](https://artificialintelligenceact.eu/article/27/) | The fundamental rights impact assessment, for deployers it covers, starts with a **description of the deployer's processes** in which the system is used, and covers human oversight | The process record itself |
| [6(3)](https://artificialintelligenceact.eu/article/6/) | Some Annex III uses may be outside high risk, such as a narrow procedural or preparatory task, but never if the system profiles people | Reason for the risk class |
| [Annex III(4)](https://artificialintelligenceact.eu/annex/3/) | High-risk uses include allocating tasks based on individual behavior or traits, and monitoring and evaluating workers | Flag on tasks that assign or assess people |

**NIST AI RMF 1.0** (voluntary) `[S]` — [NIST AI 100-1](https://nvlpubs.nist.gov/nistpubs/ai/NIST.AI.100-1.pdf)
- MAP 1.1: document purpose, uses, laws, setting, users and impacts. MAP 2.2: document knowledge limits and how people oversee output. MAP 3.5: define and document human oversight. MAP 5.1: record likelihood and size of each impact.
- GOVERN 1.6: inventory AI systems. GOVERN 2.1 and 3.2: document roles, including human and AI arrangements.
- MEASURE 2.3 and 2.4: test in conditions like the real setting, and monitor in production.
- MANAGE 2.4: assign responsibility for overriding or switching off. MANAGE 4.1: plan monitoring, appeal and override, decommissioning, incident response, recovery and change management.

**ISO/IEC 42001:2023** `[NR: control titles from a third-party list; the standard is sold and was not read]` — [TCSA control list](https://www.tcsa.in/frameworks/iso-42001/controls)
- Relevant Annex A titles: A.4 resources (data, tools, people), A.5 impact assessment, A.6.2.4 verification and validation, A.6.2.6 operation and monitoring, A.6.2.8 recording of event logs, A.7.5 data provenance, A.9.4 intended use, A.10.2 allocating responsibilities.
- Organizations justify which controls apply in a Statement of Applicability.

### Inferences
- Process mining and task mining can fall under Annex III(4) if they are used to assess individuals. A capture system should record its purpose and avoid personal scoring by default. This needs legal advice.
- One record can serve all three frameworks if it links each control to its source instead of copying the text.
- Older guides that give 2 August 2026 for high-risk duties are out of date.

### Gaps
- The Official Journal page returned no text, so the amended wording comes from an unofficial consolidated site and law-firm summaries. Check it before relying on it.
- The final classification guidelines were not found. Search summaries say the draft states that human involvement does not change the risk class. Not confirmed in the draft itself.

## What failure evidence exists, and who paid for it?

### Takeaway
Widely quoted failure rates are weak: most are forecasts, vendor or analyst surveys, or remarks without a method. Better evidence comes from trials and administrative data. It shows real but uneven gains for specific tasks and small effects, so far, for whole firms.

### Cited Findings

| Claim | What it really is | Who paid |
|---|---|---|
| "Over 40% of agentic AI projects will be canceled by end of 2027" | A forecast from June 2025, citing cost, unclear value and weak risk controls. A January 2025 webinar poll of 3,412 attendees is cited beside it. `[A][NR]` — [Gartner](https://www.gartner.com/en/newsroom/press-releases/2025-06-25-gartner-predicts-over-40-percent-of-agentic-ai-projects-will-be-canceled-by-end-of-2027) | Gartner, which sells advice |
| 42% of companies abandoned most AI initiatives, up from 17%; 46% of proofs of concept dropped | 2025 survey, self-reported, read through the press. `[A]` — [CIO Dive on S&P Global](https://www.ciodive.com/news/AI-project-fail-data-SPGlobal/742590/) | S&P Global Market Intelligence |
| "More than 80% of AI projects fail" | RAND repeats this as "by some estimates". RAND's own contribution is interviews on *causes*: misunderstood problem, poor data, technology before need, weak infrastructure, and problems too hard for AI. — [RAND, 2024](https://www.rand.org/pubs/research_reports/RRA2680-1.html) | Written for US defense leaders |
| "30 to 50% of initial RPA projects fail" | One sentence in a 2016 brochure ("we have seen as many as"), with no method. `[A]` — [EY, 2016](https://www.eyfinancialservicesthoughtgallery.ie/wp-content/uploads/2016/11/ey-get-ready-for-robots.pdf) | EY, which sells RPA services |

**Productivity in real work**
- **Support agents.** Staggered rollout to 5,172 agents: 15% more issues resolved per hour. Newer staff gained most; the best staff gained little speed and lost slight quality. — [Generative AI at Work](https://arxiv.org/abs/2304.11771)
- **Experienced developers, early 2025.** Randomized trial, 16 developers, 246 tasks: AI made them 19% *slower*, while they believed it made them 20% faster. `[PP]` — [METR 2025](https://arxiv.org/abs/2507.09089)
- **Update, February 2026.** Later data suggest a speed-up (18% less time for returning developers, interval from 38% less to 9% more). METR calls the data unreliable, because people declined to work without AI, and is changing the design. `[NR in part: figures from a search summary of the page]` — [METR 2026](https://metr.org/blog/2026-02-24-uplift-update/)
- **Labor market, Denmark.** Surveys linked to official records found no effect on earnings or hours, ruling out effects above 2% two years on. Working paper. — [Humlum and Vestergaard](https://bfi.uchicago.edu/working-paper/large-language-models-small-labor-market-effect/)
- **Firms, seven countries.** Nearly 9,000 executives, summer 2026: 78% of firms use AI; they report 0.2% added annual productivity growth over three years and expect 0.6%. Self-reported working paper. — [Firm Data on AI, NBER](https://www.nber.org/papers/w34836)
- **US executives.** Nearly 750 surveyed: perceived productivity gains exceed measured gains. Working paper. — [NBER 34984](https://www.nber.org/papers/w34984)

### Inferences
- The METR and NBER results agree on one design point: people overrate AI gains. A record needs a measured baseline (time, cost, error rate) *before* automation, not an estimate afterwards.
- Reported causes are mostly about the process, not the model: wrong problem, unclear value, missing data and poor fit with the workflow. A good process record addresses these directly, though no study found here proves that it lowers failure.
- Do not use the RPA 30–50% or the 80% figure as fact in a report.

### Gaps
- No peer-reviewed measurement of RPA bot breakage or upkeep was found. Search results on screen changes breaking bots were trade articles and patents.
- No independent audit was found of how many agent projects were in fact canceled by late 2026.
- A 2026 SnapLogic survey (vendor) on dropped agent projects appeared in search but was not opened, so its figures are left out.
