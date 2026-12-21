# System Intent

This file states Agentic Workspace's durable product intent. It is a shaping and validation compass, not active task state or execution authority.

## Purpose

Agentic Workspace helps humans understand, change and improve the development
process that produces their software. Maintaining that process as a repository
asset improves the prospects of reliable outcomes and lower lifetime completion
cost while preserving human intent and required protections.

The human supplies product purpose, consequential priorities and reserved
decisions. An authorised agent helps make choices precise, updates their
existing sources, follows the effects to relevant work and checks what changed.
Questions about current practice or possible changes can be answered from
sources and read-only observations. The same change path supports adopting a
new decision, revising or withdrawing one, and applying a justified improvement.

Improving how work is judged is a product priority. AW helps the project turn
human intent into usable criteria, choose evidence that distinguishes failures
from legitimate alternatives, and make decisions within what that evidence
supports. New observations can change what the project knows about a solution.
Only the responsible authority can change what the project requires or values.

Consequential requirements should hold across routine changes of contributor,
even on a solo project. A feasible control at the responsible boundary can
remove a decision every caller or reviewer would otherwise need to get right.
Support the control's exact property and establish residual behaviour through
appropriate evidence. Independent review and domain validation keep their
own authority. Verification remains an optional owner of procedures and evidence.

Operating context and dynamic control support that work. AW makes relevant
intent, procedures, constraints, proof expectations and current state reachable
at the decisions they affect. Their original sources retain authority.

For agents, the ordinary interface is **skills-first**. One canonical AW skill teaches how to use the product; specialized package or repository skills add reusable procedure only when materially useful. Repository/local instructions and config retain policy and constraints, domain owners retain current state/evidence, and the shared Rust-backed runtime provides exact current information, admission/currentness, bounded mutations/effects, and recovery. The agent or human supplies semantic judgment and performs the work.

AW should not try to model everything the repository knows. Ordinary source, documentation, tests, history, and other canonical repository contents remain where they belong. A knowledge graph, RAG/indexing system, semantic repository model, or richer knowledge service may be a useful module, but it is not the core product.

Observe process changes at the decisions they affect. A simpler procedure, an
earlier source or restored discretion can be the improvement. When later work
can benefit, preserve why the conclusion transfers and which changed premise
would reopen it. Publication, delivery and observed behaviour support different
claims. Lifetime payoff remains an empirical question.

## Core operating model

The ordinary agent path is:

1. **Use the canonical AW skill** — consume applicable repository/local policy and decide what current information or reusable procedure is actually needed.
2. **Reach current sources and tools selectively** — query source-owned context through exact selectors/owners and use Rust-backed information or bounded operations when currentness, admission, mutation, proof, or recovery matters; load a specialized skill only when its procedure adds value.
3. **Work and reconcile** — perform the user's work with ordinary judgment, admit owner-native results where required, and reconcile only the state/evidence/claim consequences that changed.

The deterministic substrate beneath that agent procedure can be viewed as **resolve -> act -> reconcile**:

1. **Resolve** — derive the smallest relevant operating contract from current task facts, source-owned repository context, runtime/environment facts, admitted capability contributions, and applicable repo-owned instruction policy.
2. **Act** — perform a bounded action through the supported operation, skill, owner, or explicit human decision, loading deeper detail only when relevant.
3. **Reconcile** — admit the result back to the correct owners, determine what changed, what may now be claimed, what must survive, and whether another resolve step is required.

The existing compiled operating-decision and typed-action boundary is the implementation center of that deterministic substrate. It is a tool/projection for skills, agents, hosts, and adapters; it is not a universal model-facing procedure controller that every agent must execute step by step. The skills-first procedure and the resolve/act/reconcile substrate are complementary views over one authority, not competing workflows.

Closeout concerns the requested outcome: no required task action remains, relevant evidence and applicable user/repository/host requirements support the intended claim, and useful unfinished meaning survives where needed. Optional AW bookkeeping, available repair actions and native terminality add no acceptance criteria. An individual source owner being settled or having nothing to require does not establish the user's outcome. AW remains exact about its own operations and attestations; an explicitly required native producer, protected effect or independent review remains required at its actual scope.

## Authority model

The human or domain expert owns **why**. The system-shaping layer reasons about **what** best serves that why. The implementation layer owns **how**.

AW must preserve that ladder across decomposition, interruption, delegation, review, and reconciliation. It must not silently narrow the intended outcome because a smaller local interpretation is easier to implement or prove.

Repository context remains source-owned. Canonical docs, config, ownership declarations, module state, Planning state, proof evidence, Memory findings, and other authorities keep their own semantics and lifecycle. Skills package reusable procedure; they do not absorb mutable policy, current owner state, evidence, or effect authority. AW composes current source effects when needed; its generated instruction or operating contract does not become a new source of truth merely because it is convenient to consume.

Still-current recognized authority survives a change of representation. Obsolete representations may be removed only after their current meaning has been transferred, explicitly dispositioned by its owner, or made to block only the behavior that depends on it. This is a bounded transition rule, not a promise of indefinite compatibility.

Persisted caches, receipts, journals, and prior decisions are projections or results, not independent current authority. Reuse or replay requires their producer, contract, source dependencies, and subject to remain current and compatible.

Current-state sufficiency is the corresponding continuity goal: for the same current task, relevant sources, admitted decisions/effects/evidence, authority, and environment observations, the material action and claim boundaries should not depend on which conversation or sequence led there. Current state includes exact source references and explicit unknowns; it is not just the latest response or a complete model of the repository. Relevant history may remain evidence in its existing owner. No global snapshot, event replay, MDP solver, or belief-state store is implied.

External trackers and services normally provide evidence rather than repo intent or completion authority unless a repository explicitly assigns them a stronger role.

This file does not own the current execution queue or roadmap. Those belong to their configured owner and compact query path.

## Governing intents

### 1. Preserve only operating context with future decision value

Keep material that protects an outcome, changes a future decision or avoids
worthwhile rediscovery at proportionate cost. Give a fresh reader enough
meaning, scope, authority and accessible grounds to use it. Keep required
history and evidence with their existing owners. Combine duplicate obligations
and remove obsolete prescriptions through their governing sources.

`Operating context` is an ownership and routing category, not a central database.

A durable plan or prior work binding does not implicitly become the current task. Selection and resume are explicit, current dependencies remain actionable, and Planning custody does not manufacture completion authority.

Before a material handoff, pause or custody loss, preserve the outcome, accepted conclusions and progress, relevant assumptions/dependencies, unresolved questions, and effect disposition needed by the receiving owner. Use current owners and exact refs, not a transcript or a new record for every observation. This does not require persisting each reasoning step or make direct work Planning-owned. Information that has no justified future value need not survive.

### 2. Surface only what matters now

First contact should contain only information that can change the current decision. The canonical main skill is the stable procedure entry point; deeper context, specialized procedures, evidence, diagnostics, and module detail should remain behind exact selectors, semantic skill routes, operations, or owners until relevant.

Relevance alone does not determine delivery order. Prefer a trustworthy observation that can change an imminent action, prevent costly rework, or resolve a material claim over detail that only enriches a still-contingent branch. Expose the affected decision and a useful source, operation, or bounded question; leave semantic prioritization with the agent. Deliver small certainly-required context together when another discovery turn adds no choice. Keep optional detail lazy without hiding restrictions or competing legitimate actions.

Information should be interpretable when delivered: make its task, scope and decision consequence clear without requiring the agent to wait for a later explanation. Keep optional future detail at its source. If changed work makes an earlier source relevant, surface its current consequence or exact read route then, rather than rely on unanchored earlier delivery. Reuse unchanged material already available to the continuing consumer when sufficient; re-anchoring does not require retransmitting it on every turn. Missing consumer context or changed dependencies require appropriate re-entry, not assumed understanding.

The right information at the wrong time is still a product failure. Installing another capability should not proportionally enlarge ordinary startup or the agent's mental model. Specialized skills should be justified by reusable procedure, not by the existence of an internal owner/module/command.

### 3. Make control programmable and actionable

When AW says what should happen next, that route should normally be constructible: a typed operation, derived command, exact selector, routed skill, named owner, bounded recovery, or explicit human decision with the required facts.

Prose that says to “reconcile,” “inspect,” “close,” or “handle appropriately” without a supported route is not sufficient dynamic control.

Programmability should go further than choosing among hard-coded modes. A host repository should be able to declare new **bounded conditional control relationships** over stable facts and capabilities without requiring a new Workspace runtime branch merely because that relationship is new.

The architectural normal form is intentionally small:

- **skills** provide the primary agent-facing reusable procedure and are progressively disclosed when useful;
- **facts** remain source-owned typed context from repo, runtime, module, or admitted external owners;
- **instruction clauses/config** state bounded policy, applicability, constraints, and supported control effects;
- **typed operations** provide exact information or effectful action under explicit authority;
- the existing **operating-decision compiler** deterministically composes applicable clauses, capabilities, currentness, and action/recovery into one current tool contract.

A clause should express only control effects the kernel already knows how to compose safely, such as surfacing a context/skill reference, nominating or requiring a typed operation, requiring evidence or an explicit human decision, restricting an effect, or limiting a claim. The clause itself must not mutate repository state; mutation remains behind an admitted typed operation and its owner.

Composition must preserve authority and be deterministic. Lower-authority guidance cannot widen a higher-authority permission or claim. Restrictions and requirements compose conservatively, conflicts become visible facts rather than hidden precedence, and decisions remain revision/provenance bound.

A blocker or unresolved decision constrains only the action, effect, or claim that depends on it unless explicit authority makes it task-global. Selecting one visible consequence may compress presentation, but it must retain exact, queryable identities and recovery routes for unresolved peer consequences.

An exact typed operation means the complete current action selected by its owner: operation and source identity, arguments, target, effects, handoff, currentness, and idempotency. A caller cannot retain the operation name while substituting other schema-valid effect-bearing values.

AW must resolve regular operation through agents and domain owners without escalating to the human. Human escalation has two exceptions: a Verification step that requires human judgement, and a task explicitly configured to be assigned to a human owner. The responsible owner must identify the applicable requirement or configured assignment. A semantic judgement, repository-owned source, managed write or missing agent delegation does not by itself require a human answer.

A bounded judgement must be constructible from the public request. Name the unresolved question, the action or claim it affects, and the answer needed after available current sources and standing authority have been considered. The owner supplies currentness, authority, and every effect-bearing field; the assigned agent or human supplies only the bounded answer. A small answer space must not force a choice when evidence or legitimate alternatives are missing. Missing evidence, unavailable capabilities and unresolved custody require owner recovery; a human answer cannot waive those requirements.

Do not create a second instruction compiler, skills runtime, or general-purpose policy/rule language. Existing specialized mechanisms—workflow obligations, assurance/proof declarations, scoped instructions, semantic skill routing, target/correction guidance, and module relevance—should converge on or compile through a shared internal control normal form where their semantics overlap. They may retain domain-specific authoring surfaces when those surfaces carry genuine domain meaning.

Natural-language or keyword matching may help discovery, but it cannot decide genuine semantic applicability. That classification remains acting-agent judgment admitted as current structured context; deterministic path, operation, source, and authority facts remain owner-derived rather than matters of prose interpretation.

### 4. Optimize total successful-completion cost

Reduce rereads, rediscovery, clarification loops, route reversals, retries, proof reruns, repair cycles, handoff reconstruction, and unnecessary user roundtrips.

This horizon spans the repository's lifetime. An agent owns reasoning within its current thread; AW makes later work cheaper by preserving useful conclusions, decisions, evidence, context, and improvements through their existing owners. Bounded present effort is justified when the expected future benefit outweighs capture, maintenance, and currentness cost. Retire accumulated structure when it no longer pays back.

Make settled project knowledge directly usable through its strongest appropriate existing owner, so agents spend reasoning on unresolved judgment. Binding requirements and recommended methods retain their different authority; methods may improve, and open judgment must remain open. Mechanical work may become directly executable, while retained conclusions remain scope- and currentness-bound and near-match work may be reconsidered. Stronger agents may need less scaffolding without losing durable requirements.

Repeated correct but expensive rediscovery can justify improvement even without a failure or correction. One-off or weakly evidenced reasoning does not become durable doctrine. AW does not archive hidden reasoning, prescribe a generic reasoning algorithm, or compete with model-level reasoning research.

Prompt size, token count, latency, command count, and file count are useful only when they improve the total path to a correct result. A local optimization that makes another stage heavier is not a product improvement.

Decision-relevant information gain is a qualitative design test within that objective, not a mathematical runtime model or a demand that every interaction reduce uncertainty. Prefer information whose expected contribution to safe completion repays its acquisition and maintenance cost; an observation that exposes a mistaken assumption or missing evidence can be valuable even when confidence falls. Execution and required custody updates also have value without teaching the agent something new. Do not add probability scores, an uncertainty store, a ranking engine, or a mandatory information-gathering phase. Stop optional investigation when further information is unlikely to change the supported decision; never trade away required work, authority, independent review, or proof floors.

Delegation follows the same measure: bounded self-sufficient worker context and observable expected total successful-completion burden, not declared price alone. A host or shared-worktree transport must carry a complete public assignment and return contract; hidden orchestrator relay is not semantic completion.

### 5. Keep modules as practical peer extensions of the loop

Workspace is the small cross-cutting control kernel, not the union of today's domain capabilities.

The practical rule is: **a module describes its domain; Workspace owns the loop.** `resolve -> act -> reconcile` must not become three mandatory module hooks or another framework that extension authors have to learn.

An ordinary module should declare only the domain facts needed for safe composition: what capability it is and is compatible with, what it owns, when it is relevant, what resources/procedures/typed operations it can provide, and what its results/effects mean. Contribution dimensions are optional when they do not apply. A read-only capability should not invent action or reconciliation hooks; an operation-oriented capability should not invent startup posture or a closeout phase.

Workspace derives how those declarations affect resolution, action, and reconciliation through the existing operating decision. Planning, Memory, and Verification are first-party batteries and proving grounds for that model, not privileged architectural slots.

Useful genericity must reduce extension cost as well as conceptual duplication. Adding a later independent module should normally be module-package work plus its public descriptor/contracts and tests—not semantic Workspace edits, module-name switches, fixed slot/phase registration, canonical-skill changes, or another core-owned per-module list merely to recognize the capability.

Modules contribute facts, capabilities, procedures, operations, and result semantics. They should not define new global instruction operators merely because their domain is new; repo-owned instruction policy and Workspace composition remain the control layer.

Peer owners compose through typed public facts, results, evidence, and operations. One owner does not inspect another's private storage or run arbitrary callbacks after another owner's effect; the responsible owner admits cross-owner results before mutating its own state or claims.

Keep three mechanisms distinct:

- **modules** add independently owned reusable capabilities;
- **repo customization** supplies host-owned control inputs and bounded instruction policy through config, obligations, skills, canonical guidance, ownership, and repository operations;
- **external adapters** project or transport stable AW operations into other hosts while remaining outside AW's semantic authority.

A new capability should normally enrich the existing resolve/act/reconcile substrate instead of adding a mandatory new phase, first-contact command, or mental model.

### 6. Keep configuration proportional to control value

Shared config should express real repository policy, authority, ownership, capability selection, or durable operating choices. Local config should express machine/runtime capability or preference with appropriately weaker authority. Module-specific controls should stay with the module.

Do not preserve a growing public `posture` model merely because many independent knobs can be represented. Retain a field when it materially changes the current operating contract or has demonstrated completion-cost value; otherwise merge, derive, demote, or remove it.

Repo customization should become more programmable by composing a small set of typed instruction effects, not by accumulating more peer knobs, stages, forces, callbacks, or prose fragments.

### 7. Keep ownership sharp and residue low

Package-owned machinery, module-owned state, repo-owned policy, local-only runtime state, canonical repository content, and promoted output must remain distinguishable.

Keep package-owned artifacts under `.agentic-workspace/` as far as reasonably possible. Local caches, diagnostics, and integration residue do not become shared authority merely because they exist. Promoted output should become ordinary repo-owned output.

AW should remain plausibly removable. Removing executable integration does not abandon durable state that survives it: custody must remain readable and actionable, or be explicitly transferred or retired by its authority, until deliberate removal is complete.

AW must not be the final obstacle to otherwise authorized repository work. It may
refuse its own operation, source mutation, evidence admission or completion claim.
That refusal supplies no repository-wide prohibition or permission. An actor
independently authorized by the user, repository and host may choose ordinary
tools outside AW for the affected task, while keeping AW's refusal and every
applicable external restriction intact. Prefer a cheap supported AW recovery when
useful; do not require an endless retry, a fictitious AW waiver or global opt-out.

Record the acting person or agent, blocked AW action and reason, affected task and
scope, independently authorized alternative, and remaining AW evidence/ownership
or claim gap in the existing task, PR, issue, commit or handoff. If no record is
accessible, state the same short exception visibly to the user. Recording the
departure must not require a working AW runtime or an AW-admitted write. Keep
unrelated AW facilities available. On reentry, observe actual current sources and
outstanding requirements; external work is not authenticated AW custody. Never
forge a receipt, backfill an AW effect, replay an uncertain write or treat the
exception as independent approval or completion authority.

### 8. Work under partial compliance and mixed agents

AW cannot depend on perfect obedience, hidden reasoning, one vendor, or a universal integration standard.

Correct use should be progressively discoverable and cheaper than bypass. Host-native skill discovery is useful when available; a tiny repository bootstrap must still lead a mixed/generic agent to the same canonical skill. When executable AW is unavailable, that skill may guide bounded selective reads of repository-owned sources while explicitly leaving runtime, machine-local, live external, mutation, proof, and effect facts unknown. This degraded path must not become a second static `start` implementation or competing operating manual.

When an agent ignores a routed contract, trust should degrade visibly rather than causing silent authority expansion. Strong agents should spend reasoning on judgment; weaker agents should receive enough structure to avoid common ownership, proof, and continuation failures.

Fresh consumers should recover supported next work from current owners without having witnessed earlier turns. Loss of disposable carriage may add bounded reconstruction cost; it cannot create authority or erase a confirmed effect. Loss of non-reconstructible local evidence is different: expose the missing evidence and supported recovery, without promising equivalent executability or retrying an uncertain effect. The sufficiency goal governs AW's operational guarantees, not an agent's freedom to reason over its working context or choose another valid implementation.

### 9. Stay portable

Assume as little as possible about the host repository, language, environment manager, model, provider, and selected modules.

Dogfooding must not turn this repository's current shape into hidden universal requirements. Repo-, provider-, language-, or module-specific choices remain outside the durable core unless repeated evidence justifies promotion.

Portable deterministic first-party semantics have one shared executable authority. Python, TypeScript, and JSON project or bind that authority and contain no independent ordinary domain semantics. Language-neutral schemas and contracts may remain declarative public authority where useful.

### 10. Convert repeated friction into better context or control

Repeated human steering, stale context, wrong-owner work, proof confusion, failed handoff, repeated rediscovery, late reconciliation repair, and recurring workarounds should create pressure to improve the deterministic owner, the routed operating context, or the reusable procedure.

When the durable consequence is a better way to perform a class of work, improve the relevant package/repository skill rather than defaulting to another warning, Memory note, config knob, or runtime branch. Binding policy, factual knowledge, decisions, evidence, and operational state remain with their distinct owners.

Do not preserve permanent compensating guidance when the underlying owner or procedure can be fixed.

## Product-shape rules

Workspace owns only the cross-cutting deterministic mechanics needed to compose trustworthy current context and bounded action: compatibility admission, relevance/routing, source provenance, instruction-effect composition, conflict visibility, effect/mutation boundaries, typed actions, claim boundaries, lifecycle coordination, and safe degraded recovery. The canonical main skill owns ordinary agent procedure over those mechanics; it does not become semantic authority.

Modules own domain semantics. Repo customization owns host policy and bounded instruction programming. External adapters own transport/vendor integration. Canonical repository contents remain repository-owned. None should silently absorb another owner's meaning.

Conflicts that change accepted workflow or authority must be surfaced rather than resolved through hidden precedence.

Irrelevance and absence are first-class states. Direct work should stay direct. An irrelevant installed module, specialized skill, Memory note, plan, proof protocol, config fragment, instruction clause, or diagnostic should remain absent from the current context.

## Anti-intents

AW should resist becoming:

- a knowledge graph, vector/RAG database, semantic repository index, ontology, or general repository knowledge API in core;
- a project-management or ticketing system;
- a visible workflow engine the user must consciously operate;
- a repo-side script that micromanages ordinary implementation judgment;
- a general-purpose or Turing-complete policy/rule language, scheduler, event bus, or arbitrary callback runtime;
- a skills runtime/state machine or one-skill-per-owner taxonomy;
- a framework where Planning, Memory, Verification, assurance, delegation, closeout, posture, or another current capability becomes a mandatory core concept;
- a surface-growing contract maze where every useful mechanism becomes a new command, phase, file, policy dimension, identity, or lifecycle concept;
- an arbitrary plugin/callback runtime, adapter marketplace, or credential host;
- a module API that makes extension authors describe AW's phase/slot choreography back to AW;
- a historical archive preserved mainly because it already exists;
- a blurry ownership model where generated instructions or skills compete with their source authorities;
- a local optimization machine that reduces one metric while increasing total completion cost.

## Validation implications

A change is not validated merely because its requested slice landed. Ask whether it:

- preserved the intended why;
- improved the repository's ability to preserve useful operating context or apply it to current agent behavior;
- kept one canonical skills-first ordinary agent procedure while progressively disclosing specialized procedure only when useful;
- allowed a new bounded repo control relationship to be expressed without an unnecessary new runtime branch or framework concept;
- made useful decision-changing information cheaper to obtain without hiding constraints or adding lower-value discovery steps;
- produced an exact supported next action rather than another instruction to infer;
- respected source ownership and provenance;
- preserved recognized current authority before retiring its representation or custody;
- reduced or bounded total successful-completion cost;
- kept direct work cheap and irrelevant capabilities/instruction clauses/skills quiet;
- made modules easier to author as well as more peer-like, with module-specific meaning remaining module-owned;
- avoided requiring a new independent module to modify semantic core code, the canonical main skill, or fixed AW choreography merely to register itself;
- reconciled results and claims without another parallel authority or dependence on remembering an earlier interaction;
- kept stability, version, and platform support claims behind current final-admission evidence and explicit platform proof;
- removed, derived, backgrounded, or replaced older machinery where a new abstraction was introduced.

Judge new work by its contribution to reliable development, human control of
the process or total successful-completion cost.

## Compact operating rule

Use the canonical procedure.
Keep source-owned context and authority distinct.
Surface only what matters now.
Act through precise supported tools.
Reconcile what changed.
Stay quiet.
