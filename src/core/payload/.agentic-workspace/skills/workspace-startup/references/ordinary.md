## Ordinary use

Use this reference when the next action needs current AW facts. If the task can
be completed from sufficient current sources already available, continue directly.
For example, explaining supplied text needs no startup command; resolving whether
a protected write may proceed needs the current result for that write.

Use native resolution when current owner state can affect the work or a dependent
action or claim. If current static sources suffice without a dynamic dependency,
work directly. Context entry requires that judgment, not an unconditional call.
Planning's `direct` status reports absence of a current owner obligation. It does
not judge whether new work benefits from a plan. Make that judgment from the task
and available continuity sources through
[Planning work](../../../planning/skills/planning-work/SKILL.md); no selected
owner is required to discover Planning or use its native creation request.
Reuse a current observation; resolve again when relevant dependencies change or
required current facts are unavailable. Use the configured invocation: local `workspace.cli_invoke`, then shared
`workspace.cli_invoke`, otherwise `agentic-workspace`. Pass the actual task to
`start`; this is the agent's machine interface, not a command the human must run
around each edit. Repository-local npm uses `npm exec --no -- agentic-workspace`.
For a source checkout, follow the existing [source preparation boundary](../../workspace-setup-jumpstart/references/boundaries.md)
before first native use and after changing bundled or Rust sources.
Read the `workspace.cli_invoke` value in `.agentic-workspace/config.local.toml`
or `.agentic-workspace/config.toml` when not already available. The key names a
configuration value, not an executable called `workspace.cli_invoke`. Append
`start --target . --task "<actual task>"` to that invocation; task text is not a
positional argument. A missing PATH command does not make a configured local
executable unavailable.

When building a host tool submission, keep a simple AW call direct. If a later
call needs an earlier result, submit the earlier call on its own and inspect its
result before building the next request. Independent operations may use separate
or parallel submissions when safe. Keep verbose shell preparation and substantial
structured input out of the execution command. Follow [owner carriage](owners.md)
for file input and [recovery after a missing result](owners.md#recover-after-a-missing-result)
if the host refuses or loses a submission.

Plain shell/tool callers use the default compact output. It includes the selected
exact request/action and required material; follow a returned `detail_refs`
reference only for missing useful detail. Do not request full projection merely
to find an owner key. Use [exact owner carriage](owners.md) when a caller can keep
structured transport outside model output; otherwise compact needs no scratch.
Consume a useful current invocation continuation directly. Resolve changed work
or a missing continuation when the next native operation or needed fact depends
on it; adequate completed work needs no final resolution call.

Use a surfaced setup assessment when it can change this work or an applicable
source requires it. Answer the due job and scope in `setup_context.next_step`
using its returned `input` with `answer` added. Send that complete object to
`start --input -` or `start --input <file>` for each setup step. For example,
in PowerShell, with the returned result decoded using `ConvertFrom-Json -AsHashtable`:

```powershell
$step = $result.setup_context.next_step
$step.input.answer = $step.answer_shape
ConvertTo-Json -InputObject $step.input -Compress -Depth 100 | agentic-workspace start --input -
```

Replace placeholders with the actual bounded judgment before submission.
The selected job travels in `input.setup` when needed for a later answer.
After an effect, inspect its
current continuation for any remaining setup job or consumer need. The
assessment supplies current installed guidance when repository copies
are old or missing. Refresh package bytes through Configuration when needed or
explicitly required by payload policy; optional assessment is no extra deliverable.
Unchanged deferred choices need no repeated question. Revisit them only when their
prerequisite changes, dependent work needs them, or the human asks.
Read each consequence's affected action or claim. An unresolved integration
assessment does not by itself block unrelated task work or its completion;
preserve the integration gap separately. A setup dry run checks package bytes,
not semantic assessment, and cannot discharge that assessment.

After setup, do the task directly. Read extra evidence only when it could change
the work or a required claim; see [evidence sufficiency](evidence.md). Use returned
requests and actions for managed changes, following [owner carriage](owners.md).
A successful effect does not prove the whole task complete. Preserve only useful
continuation or knowledge through [reconciliation](reconcile.md).

## Responsibility split

Repository instructions and configuration set policy. Skills supply procedure.
Domain owners hold current state, evidence and effects. Rust is the deterministic
authority; language bindings carry its requests. The agent judges relevance and
does the work. A skill or route never grants mutation, proof or completion rights.

## Current material and needs

Nominate one finding with `--observation`, or an unmet prerequisite with `--need`,
through the same `start` invocation. Keep the original task and supply the actual
source you know. For example, with the configured invocation in place of
`agentic-workspace`:

```sh
agentic-workspace start --target . --task "The unchanged current task" --need "The service must be running before validation" --source "Current service check requirement"
```

Use `--observation` for a fact, correction, tool result or external/module finding.
Optional `--coverage bounded|partial|unknown` and `--source-revision` carry facts
you actually know. Omitted source and coverage remain `unknown`; `cli-caller`
identifies the submitting transport, not an authenticated person or agent.
These flags create ordinary `material`, with no retention, authority or proof.
An asserted revision does not check a file's current bytes.

For a concrete gap in Verification, Planning or Memory, add
`--setup-consumer verification`, `--setup-consumer planning` or
`--setup-consumer memory` to `--need` and `--source`. Keep the actual task and
the changed paths it depends on. `setup_context.consumer_needs` carries the
owner route independently of Configuration assessment and payload status.
Structured inputs can put the same name in the need's `setup_consumer` field.

If current reentry is already held in a file, `start --input <reentry.json>` with
the single-finding flags keeps that task and its earlier answers and material.
Use the returned reentry for subsequent owner questions without repeating the
flags. There is no event store. For multiple findings, explicit producer labels
or checked source dependencies, use [structured material carriage](transport.md#structured-current-material).
No finding needs no call or retrospective.

Read `activation` for procedures that may help handle this finding. Read the
restrictions in the same result before taking an affected action. When a returned
request asks whether a procedure applies, answer only that unresolved question with
`applicable`, `unknown`, `defer`, `no-match` or justified `no-retention` and a reason.
Keep earlier answers when selecting another method. Use the returned entry to
read the selected procedure, or follow the exact component request directly.
Reading a skill does not complete its task. Verify the changed source and its
effect on the affected action, distinguish
stable knowledge from transient availability, and preserve an explicit gap when
the current owner or required host capability is unavailable.

## Specialised skills and semantic routes

Before build/test or other dependent work, apply the repository's relevant
prerequisite instruction or already-used skill even when there are no edits.
Select its existing activity/semantic route when needed; do not invent changed
paths to trigger lockfile guidance. Determine applicability separately from input
freshness, output validity and live readiness. Reuse sufficient observations and
self-preparing commands. If an enduring rule is missing during requested setup
or correction, use [working rules](../../workspace-setup-jumpstart/references/working-rules.md)
to establish that connection once; ordinary entry needs no prerequisite census.

During setup, investigation or test planning with no edited files, select the
relevant existing semantic activity before the dependent action when stored advice
could prevent an expensive search or mistaken assumption. Use the current
semantic-route request; do not invent edited paths. Small selected advice arrives
with its source and validity limits. Reuse sufficient current advice without a
per-turn call, and check live environment facts separately from historical notes.

Select a known useful leaf directly, or inspect one relevant route branch. Follow
its returned procedure reference; do not load every skill or rediscover module
topology. Exact paths and owner facts take precedence over lexical hints. A changed
task or route source can require fresh discovery. Missing carriage grants no
authority, and an optional skill cannot waive current owner restrictions.

Repository and package skills use the same mechanism. Keep current policy and
mutable owner state in their own sources, not copied into procedure.
