# How AW fits into a project

AW helps you maintain the process your coding agent uses to work on the project.
You can ask what makes a change acceptable, how to check it, and whether a
passing result supports the decision you need to make. AW helps the agent use
your project's criteria, check a consequential guarantee at the boundary that
enforces it and carry a useful conclusion into later work. Your sources and
review process supply the authority.
Start with [Getting started](../agentic-workspace-install.md) to try it.

## Keep project context where it belongs

Project documentation, code, tests and decisions remain in their existing files.
Save extra context when later work needs it, such as where a task stopped,
what made an earlier approach fail and when a different situation would call
for a different choice.

## Apply only what matters to this task

A repository can define rules for particular paths or kinds of work. Skills
explain reusable procedures. The agent chooses a useful procedure from the task;
AW checks the relevant current sources before presenting their requirements.

The result can include a document to read, a checking procedure, an unresolved
question or an available action. Unrelated capabilities stay out of the way. The
agent still decides how to implement the requested change.

## Save useful results in the right place

[Planning](modules.md#planning) can save an unfinished task's outcome and next
step. [Memory](modules.md#memory) can save advice together with its assumptions.
[Verification](modules.md#verification) can save checking procedures and evidence.
These serve different purposes: a lesson does not become policy, and a previous
successful check does not automatically prove changed code.

The CLI and Rust, Python and TypeScript APIs all use the same Rust implementation
for current queries and controlled updates. The repository's AW skill teaches the
agent when to use those tools without imposing a command sequence on every task.

For Rust applications, the stable calls are `operating::start` and
`operating::invoke`. The [API guide](../architecture/shared-rust-core.md) and
[compatibility policy](../release-and-versioning.md#package-compatibility-boundary)
define the supported calls and current capability discovery contract.

[Configure your project](../customization.md) for rules and procedures;
[Your repository and data](installed-surfaces.md) for saved files and removal;
[Architecture](../architecture.md) for implementation details.
