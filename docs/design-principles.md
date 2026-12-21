# Agentic Workspace design principles

Agent-driven software development needs an engineering discipline that survives
changes of contributor, model and session. Agentic Workspace (AW) helps a project
improve not only its software, but also the process that produces and evaluates it.

These principles explain the reasoning behind AW's design. [System Intent](../SYSTEM_INTENT.md)
defines the product's commitments; [Architecture](architecture.md) explains how
the responsibilities are divided. This page is not another operating procedure.

## Engineer the process

Agents can produce different solutions to the same task under the same stated
requirements. Think of development as a stochastic search under incomplete
knowledge. Human intent defines the desired outcomes, binding constraints exclude
unacceptable solutions, and evaluation estimates how far a candidate falls short.
Neither this loss function nor the distribution of future situations is fully known.
The model guides engineering judgement; AW does not need a numerical optimiser.

The human or domain expert owns the purpose, consequential priorities and reserved
decisions. Agents help shape what serves that purpose and implement it within the
delegated freedom. Requirements and invariants are enduring product commitments;
code is a realisation of them, not a substitute for their authority. Existing
data and compatibility obligations survive changes of implementation.

Improve the development process by observing its results, identifying deficiencies
and changing their causes. New evidence can change our understanding of a solution;
only the responsible authority can change what counts as an acceptable one.

## Invest in evaluation

When evaluating a solution, start with what the project needs rather than the
implementation an agent happens to have chosen. A sound criterion can reject an
unacceptable solution without prescribing the only acceptable design. This makes
investment in evaluation valuable across different implementations and agents.

Proof should beat preference when choosing between means, not override the values
those means serve. A check must have a justified expectation independent of the
candidate. Challenge important evaluators against bad solutions they might accept,
valid alternatives they might reject and conclusions their evidence cannot support.
A stricter evaluator is not necessarily a better one.

Distinguish whether evidence is current, whether it applies to the actual question
and whether it is sufficient for the decision. Passing a check establishes only
what its observation and assumptions support. Choose the smallest adequate evidence
and broaden it for a named material risk or an applicable requirement. See the
[testing strategy](maintainer/testing-strategy.md).

## Make assurance a property of the system

A project's reliability should not depend on every contributor remembering every
rule or a reviewer recognising every mistake. Even a solo agent-driven project can
produce consequential decisions faster than one person can examine them.

Prefer prevention by construction or enforcement at the responsible boundary when
a settled invariant justifies it. For example, an immutable audit record can prevent
alteration of existing entries; it does not establish that every relevant event
was recorded or correctly attributed.

Structural guarantees, runtime enforcement, automated checks, semantic verification,
independent review and domain validation establish different properties. Use them
where they contribute to the necessary assurance, without confusing a narrow
guarantee with broader correctness. Scale the effort to the consequences of failure
and uncertainty, not the size of the patch. Preserve binding proof and protection
requirements.

## Generalise with grounds and limits

Good software handles relevant unfamiliar states. Good development guidance helps
agents make sound decisions on new tasks. Good evaluation recognises new forms of
failure while permitting unfamiliar valid solutions.

Choose evidence for meaningful distinctions in contracts, states and mechanisms,
rather than accumulating examples. Preserve the reason a conclusion should transfer,
its conditions of use and what would invalidate it. An irrelevant variation should
not reverse the judgement; a changed governing assumption may.

When experience exposes a gap, repair the responsible mechanism, criterion, evidence
or guidance. An escaped defect does not automatically warrant another permanent test
or instruction. If the repair can eliminate a recurring risky decision, prefer that
over teaching every future agent a workaround. When claiming transfer, observe use
in materially different work and distinguish that evidence from a repeated example
already used to shape the solution.

## Keep necessary and sufficient material

Authoritative requirements, decisions and guidance are part of the product. They
deserve the same care as code: unnecessary commitments restrict valid solutions;
ambiguous or obsolete ones create avoidable work.

Retain meaning when its removal would lose a consequential decision, protection
or useful future knowledge. Supply enough scope, rationale and accessible sources
for a capable fresh reader to use it without the originating conversation.
Distinguish obligations from advice, examples and historical rationale. Revise,
merge or withdraw superseded guidance at its authoritative source; keep required
history and evidence without making it govern current work.

Deliver relevant information before the decision that needs it. Make the ordinary
route understandable and keep detailed references available on demand. Removing
words that force the reader to reconstruct necessary meaning is not an improvement.
Follow the [documentation style guide](documentation-style-guide.md) and
[agent-facing writing guide](../src/tooling/contracts/agent_facing_writing.md).

## Optimise the lifetime cost of finishing correctly

Account for defects, repair, human steering, context recovery, checking, handoff,
maintenance and the cost of the process itself. Token counts and test counts are
not objectives. Prefer a trustworthy observation that can change the next decision;
stop optional investigation when further evidence is unlikely to justify its cost.
Required protections and proof remain constraints.

AW has one ordinary working loop: check what applies, do the work, update what
matters. Small tasks should stay small. A restriction should identify the action
or claim it affects and a usable recovery route. Ask humans about genuinely reserved
decisions, not information already available or routine choices they have delegated.
Do not retry an uncertain effect before establishing what happened.

## Keep AW quiet, portable and removable

Keep the project's rules and knowledge in their existing authoritative sources.
Skills teach methods, components such as Planning, Memory and Verification maintain
their own records, the shared Rust core composes current information and performs
supported operations, and adapters connect it to hosts. Leave semantic judgement
with agents and authorised humans. Prefer precise deterministic operations for
settled mechanics, not scripts for ordinary implementation.

Support different repositories and agents, including partial compliance and
unavailable runtime access. AW is not a sandbox: its own refusal does not prohibit
independently authorised work, nor does working outside AW establish its evidence
or waive existing protections. Keep irrelevant capabilities quiet. Modules should
be independent extensions, not new mandatory stages or a reason to expand the core
into a workflow engine or general knowledge store.

Keep package-owned files inside `.agentic-workspace/` wherever practical. Preserve
host-owned rules and records during refresh and removal. Prefer files that cooperate
with ordinary Git work; generate derived files from one source. Retain compatibility
bridges only for real consumers and transitions. Remove or merge older mechanisms
when replacements preserve their necessary meaning and effects.

## Questions for a proposed change

Does the change improve the project's ability to preserve intent, prevent failure,
judge results or learn for later work? Would a fresh contributor benefit from it?
Does it preserve required protections and legitimate alternatives? Does it reduce
the total burden, or merely move it to another person, component or session?

Judge AW itself by these principles. Prefer evidence at the point of use over
publication, successful command execution or a promise of future savings.

## Related maintainer guidance

Use the [contributor playbook](maintainer/contributor-playbook.md) for making and
validating changes, and [operational affordance design](maintainer/operational-affordance-design.md)
for designing usable decisions and actions.
