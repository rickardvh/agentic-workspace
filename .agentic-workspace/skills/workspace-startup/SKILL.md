---
name: workspace-startup
description: Start or resume repository work; decide whether current AW facts or a specialised procedure are needed.
---

# Start ordinary work

Read the task and applicable repository instructions. If supplied text and current
sources suffice, work directly. A new session or context loss alone requires no
AW call, specialist read or duplicate plan. Reuse observations while their relevant
sources and scope remain current and their content is still available.

When asked what governs a kind of work or what changing a practice would affect,
use [the read-only explanation](../workspace-instruction-correction/references/review.md#explain-the-current-process-or-a-proposed-change).
Use current sources and read-only owner queries. Skip assessment, repair and
publication for that request.

When asked whether a check can miss a defect or reject a valid change, use
[the selected evaluator challenge](../workspace-proof-selection/references/design.md#challenge-a-selected-evaluator).

When deciding what earlier checks support or what needs another observation,
use [the claim method](../workspace-proof-selection/references/claim.md).

When asked to establish or revise a lasting goal, requirement, evaluation criterion
or working method, use [the decision change path](../workspace-instruction-correction/references/destination.md#establish-or-change-a-development-decision).
Carry the authorised change through its source and relevant consumers. A
temporary direction applies to the current work at its stated scope.

When asked to establish how agents should work in this repository, start with
[the first useful task](../workspace-setup-jumpstart/references/consumers.md#establish-the-process-needed-for-the-first-task).
Use the project's existing sources and ask only about consequential decisions
that still need an answer.

When asked why a practice is causing failures or avoidable work, or how it
could improve, use [selected review](../workspace-instruction-correction/references/review.md).
Inspect a real case and carry any authorised repair through the decision change path.

**Re-enter `start` when this task changes applicable guidance or introduces a
reusable contributor check.** Do this after writing or discovering the relevant
change and before the next dependent edit or check, including changes you wrote
yourself. Use the same task and pass its affected paths with `--changed`. Follow
the due setup choice when its affected action or claim is needed for this work,
or an applicable source requires it. If the task needs a documented check whose
scoped Verification route is missing or stale, follow
[consumer setup](../workspace-setup-jumpstart/references/consumers.md) before
running the check. The same procedure covers a concrete Planning or Memory gap.
On first use of a documented check, observe its scoped route if it is still
unknown. An already observed working connection needs no new setup pass.

**Before implementation, establish the target checkout's executor policy.** Read
its `.agentic-workspace/config.local.toml` and any selected
`workspace.shared_config_path`; local values take precedence. No declaration
means `local-preferred`. An earlier report, parent checkout or available editor
cannot establish this checkout's policy. For an invalid or unavailable configured
source, use native `start` to obtain the restriction and recovery; do not assume
the default. Under `required-best-fit`, obtain or reuse current executor admission
before affected implementation, including host edits. Follow
`assignment_context.next_step` and [Assignment](../../planning/skills/planning-assignment/SKILL.md).
`local-preferred` needs no routine comparison; `best-fit-advisory` advice does not
prohibit local work. Independent executor requirements still bind.

**Obtain current AW facts when the next action depends on them.** Missing or changed
permission, setup, state, evidence or recovery needed for an edit, test or claim
requires native `start`. Use [ordinary use](references/ordinary.md) for the
configured invocation: local `workspace.cli_invoke`, then repository config,
otherwise `agentic-workspace`. A missing PATH command does not make that invocation
unavailable. When AW cannot run, preserve managed state and use
[the unavailable-runtime procedure](references/unavailable.md); do not infer
missing permission or custody from readable sources.

Load another procedure only for a concern this task needs:

- Before committing to a choice that materially changes code responsibility or
  coupling, dependency commitments, or behaviour that callers or stored data rely
  on, use [change design](../workspace-change-design/SKILL.md). Apply it when the
  choice arises, including during clear tasks and design-only work. Reuse relevant
  guidance already read. Settled mechanical work can proceed directly.
- At entry, judge whether decomposition or durable continuity would materially
  improve execution. Reuse an adequate issue, repository record or explicitly
  related owner. Otherwise use [Planning work](../../planning/skills/planning-work/SKILL.md)
  before important meaning is lost; do not postpone the first judgment to handoff.
  Unrelated remembered plans remain inert.
- Before choosing validation or designing, adding, changing, retaining or removing
  tests, use [proof selection](../workspace-proof-selection/references/select.md).
  Reuse guidance already read; this needs no Verification module or runtime call.
- For setup/refresh or a useful missing setup connection exposed by task sources,
  use [consumer setup](../workspace-setup-jumpstart/references/consumers.md) before
  the dependent action, even after `already-current` or `owner-managed`. Missing
  files alone imply no setup work; reuse settled choices.
- For a finding, correction, unmet prerequisite or useful improvement that could
  change what happens next, supply `material` through
  [ordinary ingress](references/ordinary.md#current-material-and-needs) before
  losing it or taking the dependent action. Applicable repository observation
  rules also cover friction despite eventual success. Nomination needs no proven
  defect or predicted recurrence; no signal needs no scan or call.
- When already-selected retained facts could change an imminent decision, or their
  controlling source changed, use [related findings](../workspace-instruction-correction/references/related.md).
  A requested review of retained repository knowledge uses
  [the selected improvement review](../workspace-instruction-correction/references/review.md).
- Before handoff, pause or context loss, use
  [Planning continuity](../../planning/skills/planning-work/references/continuity.md)
  if existing records omit meaning a later actor needs. Verify the saved result;
  unchanged progress and simple completed work need no new artifact.

Read a returned restriction's `basis`, exact `affects` and recovery before the
dependent action or claim. Use [restriction handling](references/constraints.md)
for an unresolved requirement, owner route, unavailable recovery or human decision.
A restriction alone is no request for human approval. For managed changes, follow
the responsible component's exact request/action through
[owner interaction](references/owners.md); a route or skill grants no authority.
If `start` returns `inactive` with `configuration.enabled: false`, end ordinary AW
startup without retrying or asking to enable it; independent repository rules remain.

Finish when the requested outcome and applicable evidence, protection, producer,
reviewer and custody requirements are satisfied. A completed slice with a pending
prerequisite leaves that objective unfinished. AW bookkeeping or missing optional
attestation adds no acceptance criterion or final-call requirement. Preserve a
material evidence limit once in existing task/PR evidence. Keep lessons only when
they have [future value](references/reconcile.md).
