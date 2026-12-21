# Configure your project

Give the agent the behaviour you want for future work. Start with the project's
existing decisions, procedures and checks. Repository setup supplies the
integration. You provide choices that matter to the project.

## Start with the first useful task

> Set this repository up for agent-driven development using what is already
> here. Help me settle only the missing project decisions for our first API change.

Your agent can use existing policies and check commands, ask about a decision
such as which API clients you need to support, and connect an authorised answer
to the work that needs it. The agent checks what the first task can use and
reports any remaining decision. A project with enough guidance and working
checks can keep those sources as they are.

## Save a project rule

> For future API changes, judge the result by whether existing supported clients
> can still use it. Keep internal design choices open. Put the criteria we agree
> on in the existing API contract.

The agent should use the existing governing source or the smallest suitable
project rule, then check how relevant work applies it before test or design
decisions. If supported clients or exceptions are unclear, settle only the
choices that would affect a real decision. A question about possible criteria
can end with a proposal. Use the [scoped-instruction guide](package/scoped-instructions.md)
when you need the exact Markdown or want to inspect how reviews of affected
files are recorded. The agent records only the consumers actually reviewed.

## Change an existing setting

> Use this AW executable on this machine, without changing the shared repository invocation.

The agent should preserve the machine scope and verify that it can use the
executable. Local choices cannot relax shared requirements. For exact fields,
see the [shared configuration reference](reference/workspace-config.md)
and [local override reference](reference/workspace-local-override.md).
Keep credentials in your normal credential facilities.

## Add a reusable procedure

A rule says what must hold. A skill explains how to perform a recurring kind of work.

For example, a change-note skill can tell an agent to compare the patch with accepted behaviour and draft a user-facing note only when behaviour changed. Keep that method in repository-owned files, such as `tools/skills/change-note/SKILL.md`, rather than editing an installed AW skill.

Start with ordinary Markdown the agent can read directly. The [skill-authoring guide](package/skill-authoring.md) shows that complete example, then adds optional questions, selectively loaded branches and a deterministic helper. Those additions are useful only when they reduce repeated work; an ordinary skill does not need them.

For a procedure that prepares dependencies before tests, connect it to the test
action, including a run with no file changes. The agent should reuse the project's
commands and check that required outputs or services are actually available.
Unchanged inputs do not establish that generated files still exist or a service
is running. See the installed
[working-rule procedure](../.agentic-workspace/skills/workspace-setup-jumpstart/references/working-rules.md)
for that use case.

## Specialise the default change-design method

AW offers a [change-design method](../.agentic-workspace/skills/workspace-change-design/SKILL.md)
when a task can change which component owns a behaviour, what the project
depends on or what callers and stored data can rely on. The agent can consult
it from startup or when the choice comes up later in the task.

Use your existing scoped instructions or contracts for project-specific
decisions, such as which component owns a public interface. A requirement in
scope can strengthen the default or specify a different method, subject to
applicable user, shared and host restrictions. Keep those rules in your own
sources so package updates and removal can manage the installed guidance
separately.

## Use the default testing judgment

AW supplies [testing judgment](../.agentic-workspace/skills/workspace-proof-selection/references/select.md)
before the agent chooses validation or designs, changes or removes tests, including in a fresh project
without a custom strategy or enabled Verification. It separates evidence for the
change, permanent test coverage and recurring execution cost. Coverage starts
from intended contracts, justified expected results and realistic boundaries.
An escaped bug prompts diagnosis and repair of the evidence gap; distinct cases
remain useful when they improve protection or diagnosis. No new permanent test
is also a normal outcome. Detailed design examples and research are available
on demand from the method, without a new setup step.

Add a host-specific proof strategy for actual project requirements, commands,
environments or test methods. Explicit applicable repository, user and host
requirements take precedence; the strategy need not restate the portable
baseline. AW does not install guessed test commands or weaken required checks.

## Configure a capability when it becomes useful

Planning helps with interrupted or delegated work. Memory helps retain expensive-to-rediscover lessons. Verification helps reuse checking procedures and evidence.

All three are available by default. Ask the agent to use the relevant capability
and identify any project configuration it still needs. Enable it first only if
your repository explicitly disabled it. Verification, for example, still needs
the project's checking procedures; availability does not invent test commands or
prove the code correct. [Modules](package/modules.md) explains these choices.

A new project rule or method usually needs no module. A separately reusable capability with its own data or operations may justify one; that is the [module-authoring](module-capability-contract.md) path.

## Change or undo a customisation

> Withdraw the general endpoint coverage rule, keeping the streaming replay
> and the release checks. Update the guidance that depended on it and show
> where the change takes effect.

The agent should revise the controlling source, find affected work and checks
and verify that later work uses the new policy. If the change is interrupted,
it should retain what took effect, what remains and which outcome it needs to
check before continuing. For a blocked update, see [Troubleshooting](troubleshooting.md).
