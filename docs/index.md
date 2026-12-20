# Agentic Workspace documentation

Use AW with a coding agent in your repository. Start with [Getting started](agentic-workspace-install.md); for the product introduction, read the [README](../README.md).

## User guide

| I want to… | Read |
| --- | --- |
| Install AW and try it on a task | [Getting started](agentic-workspace-install.md) |
| Understand, change or improve a practice, or check an agent's work | [Everyday use](everyday-use.md) |
| Set up the first task, preserve a project decision or adjust a local setting | [Configure your project](customization.md) |
| Understand saved data, update AW or remove it | [Your repository and data](package/installed-surfaces.md) |
| Find out why something did not work | [Troubleshooting](troubleshooting.md) |

You do not need to read the reference or understand the implementation before using AW.

## Reference

[CLI guide](package/commands.md) · [Configuration](reference/workspace-config.md) · [Rust, Python and TypeScript APIs](architecture/shared-rust-core.md)

The [package compatibility policy](release-and-versioning.md#package-compatibility-boundary)
names the supported calls, including Rust `operating::{start, invoke}`.

Use the [reference index](reference/index.md) to look up a particular interface. [Compatibility and support](evidence-and-support.md) explains release and environment limits; the [security guide](security/threat-model.md) covers execution and credentials.

## Build on AW

[Integrate an agent or tool](extension-boundary.md) · [Add a capability](module-capability-contract.md)

For a project-specific rule or skill, start with [configuration](customization.md). Extending AW is a separate task, not a prerequisite for customising a repository.

## Contribute to AW

[Development and contribution guide](maintainer/contributor-playbook.md) · [Architecture](architecture.md) · [Maintainer documentation](maintainer/index.md)
