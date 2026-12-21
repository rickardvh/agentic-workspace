# Everyday use

Once AW is [installed and added to your repository](agentic-workspace-install.md), give your agent ordinary tasks. The repository's `AGENTS.md` entry points to the AW skill, which explains when to read saved context or use a tool. You do not need to run a command sequence around every edit.

## Make a normal change

State the result you need and any constraints the agent cannot infer from the repository.

> Add pagination to the users API. Preserve existing response fields and show which compatibility checks passed.

In a repository with API guidance configured, the agent can find that guidance and the relevant checks. It still chooses the implementation and uses its normal development tools. AW does not discover an unwritten requirement by itself; establish missing project rules through [configuration](customization.md).

For a typo, a direct edit and proportionate checking may be enough. Plans, retained lessons and delegation are optional aids, not evidence that the agent used AW properly.

## Understand a project practice

> What governs testing for API changes here, and which choices are still mine?

You can also ask what replacing a coverage target with contract-based testing
would affect. Ask for the applicable requirements, choices and sources. The
agent should keep a possible change hypothetical and explain any limits on
what it could verify from the available sources.

<a id="continue-work-or-receive-a-worker-result"></a>

## Stop and continue later

Before ending a session with unfinished work, ask:

> Preserve the intended outcome, accepted progress, important decisions, unresolved questions and next step so another session can continue this task.

Planning can keep the remaining work with the repository. Check that the saved task explains what is left to do, not just what already happened. Commit shared records together with the work they describe; machine-local test or execution details do not automatically transfer to another checkout.

In the next session:

> Find the saved pagination task, check whether its assumptions still hold, and continue from the next unfinished step.

A fresh agent should identify the relevant task rather than assume the last saved plan is today's assignment. If it cannot establish whether an interrupted action took effect, it should investigate or recover that action before repeating it.

For an interrupted policy change, give the next agent the existing work item
or issue. It can check which updates took effect, continue the pending reviews
and preserve independent requirements without reconstructing the conversation.

<a id="a-scoped-repository-rule"></a>
<a id="configuration-without-protocol-copying"></a>

## Change how future work is done

Make the lifetime of your correction explicit:

> For this change, keep the existing error wording.

> For future work anywhere in this repository, read the API contract before changing a public response.

> Only on this machine, use this executable location.

The first request applies to the task. For a lasting decision, the agent should
update the source that governs it, check where future work will encounter the
change and explain the result. A machine-only choice stays local. [Configure
your project](customization.md) covers the available sources.

## Delegate a clearly limited task

Describe a result that can be checked independently:

> Ask another agent to inspect the pagination patch for compatibility problems. Give it the API contract and patch, request findings with evidence, and do not let it modify the repository.

Delegation depends on the agent host and configured way of sending work. A manual handoff is a valid alternative when automatic execution is unavailable. The receiving agent needs the task limits, relevant sources and expected result, not necessarily the entire parent conversation.

When it returns, the responsible agent still checks the result and integrates any changes. Receiving a patch or review-like report does not by itself establish independent approval.

## Check the result

> These checks passed earlier. What do they establish for this change, and
> what still needs its own evidence?

Ask what was checked, against which revision, and what remains unverified.
Verification can save procedures and evidence when enabled. The project's
requirements also apply when you use ordinary development tools or read the
repository without executable AW.

A previous result can support the same bounded claim when its relevant inputs
still apply. You can reuse the method on changed work and obtain a fresh result
for what changed. Ask which conclusion still holds, which observation is needed
next and which independent checks or reviews remain due.

<a id="preserve-a-useful-lesson-or-decision"></a>
<a id="improve-a-method-within-current-authority"></a>

## Improve a development practice

> Could this check accept a broken result or reject a valid refactor? Use our
> contract to find out and fix the check if the evidence supports an update.

The agent should examine a real case, identify why the check judged it that
way and verify an authorised repair at the source responsible for it. Ask
which future decisions can use the result and which changed conditions would
require a fresh judgment.

## Keep something useful from the work

Retain information when it is likely to change a future decision:

> Save the cause of this non-obvious failure and the conditions under which the workaround applies.

Memory can preserve that as advice. A binding project decision belongs in the project's decision records or policy; a repeatable method belongs in a skill. Correct the source of a deterministic defect rather than leaving a permanent warning about it elsewhere.

It is also reasonable to retain nothing: code, tests and the PR may already explain the result adequately.

<a id="read-with-repository-access-only"></a>

## Work with a repository-only reviewer

A reviewer without executable AW can read the same main skill and follow the relevant references in `.agentic-workspace/READING.json`. It can inspect recorded goals, progress and lessons. Those files cannot establish live machine state, available credentials or newly passing tests.

For saved files, see [Your repository and data](package/installed-surfaces.md).
For failures, see [Troubleshooting](troubleshooting.md). Direct CLI operation is
an [integration and debugging reference](reference/native-cli.md).
