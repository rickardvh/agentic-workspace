# Configure your project

Configure AW when you have a project rule, local preference or repeatable procedure worth preserving. You do not need to configure every capability before starting work. Repository setup installs AW's integration files; it does not choose project policy or create optional task records.

## Start with the first useful task

> Set this repository up for agent-driven development using what is already
> here. Help me settle only the missing project decisions for our first API change.

Your agent can use existing policies and check commands, ask about a decision
such as which API clients you need to support, and connect an authorised answer
to the work that needs it. The agent checks what the first task can use and
reports any remaining decision. A project with enough guidance and working
checks can keep those sources as they are.

## Choose the scope first

| What you want to preserve | Where it belongs |
| --- | --- |
| A rule for everyone working in the repository | Shared instructions under `.agentic-workspace/instructions/`, or an existing shared setting in `config.toml` |
| A rule specific to this checkout or machine | `.agentic-workspace/local/instructions/`, or `config.local.toml` for a supported setting |
| A reusable method | A repository-owned skill, separate from AW's package-managed skills |
| Progress on an unfinished task | Planning, not configuration |
| A lesson with assumptions that may change | Memory, not permanent policy |

Local preferences cannot relax shared requirements. Keep credentials in your normal credential facilities, not in these files. See [Your repository and data](package/installed-surfaces.md) before committing local settings.

## Save a project rule

Ask the agent for the behaviour you want:

> For this repository, read `docs/api-contract.md` before changing files under `src/api/`. Preserve existing response fields unless the API owner approves a change. Save this as shared guidance and show me where it applies.

A corresponding instruction can be small:

```markdown
---
paths:
  - src/api/**
read:
  - docs/api-contract.md
---
Preserve existing response fields unless the API owner approves a change.
```

The path identifies when the instruction applies; `read` identifies a prerequisite source. The paragraph states the rule. Use paths and a document that actually exist in your project. The agent should publish the instruction through the supported instruction operation and verify the result.

Then inspect both a matching and an unrelated task. The matching task should receive the rule; the unrelated task should not acquire an API requirement.

The [scoped-instruction guide](package/scoped-instructions.md) introduces the
installed [instruction-authoring method](../.agentic-workspace/skills/workspace-instruction-authoring/SKILL.md)
and its exact Markdown reference. Add fields only when their behaviour is needed.

Use `read` when the agent needs the contract as context. Use `governed_by` when
the API files must also be reviewed for consistency with that contract.

In this example, files under `src/api/` are the contract's consumers. When the
contract changes, AW can present groups of those files for a current Verification
judgement. Ask the agent:

> Review the API files affected by this contract change. Identify which remain
> consistent, which need changes and what evidence supports that judgement.

The agent should record only the consumers actually reviewed and report any
remaining groups. A still-correct file needs no artificial edit.
The [scoped-instruction example](package/scoped-instructions.md#source-reconciliation)
explains this review obligation. Save the declaration through the supported
instruction operation; ordinary background reading does not create a write.

## Change an existing setting

Ask for the desired outcome instead of guessing a field name:

> Use this AW executable on this machine, without changing the shared repository invocation.

The agent can inspect the current configuration, propose the supported local setting and report the saved value. For lookup, use the [shared configuration reference](reference/workspace-config.md) or [local override reference](reference/workspace-local-override.md). Do not copy the source repository's full configuration into your project.

A saved setting is only part of the check. For an executable location, also verify that the agent can launch it; for a capability, verify that it becomes available for the intended task.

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
