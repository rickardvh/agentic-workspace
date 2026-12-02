"""Configuration's public foothold lifecycle preserves repository ownership."""

import copy
import hashlib
import json
import os
import shutil
import subprocess
import tomllib

import pytest
import yaml
from tests.test_native_public_cli import ROOT, consume
from tests.test_native_public_cli import native_cli as native_cli


@pytest.fixture(scope="module")
def former_adoption_cli(tmp_path_factory):
    """A frozen synthetic former payload, authenticated by its own compiled pair.

    No former receipt is forged, no binary is downloaded, and the new artifact
    never treats this fixture's portable inventory as replacement authority.
    """
    fixture = tmp_path_factory.mktemp("former-adoption-artifact")
    source = fixture / "source"
    tracked = subprocess.check_output(["git", "ls-files", "-z"], cwd=ROOT).decode().split("\0")
    for name in filter(None, tracked):
        destination = source / name
        destination.parent.mkdir(parents=True, exist_ok=True)
        shutil.copyfile(ROOT / name, destination)
    seed = source / "src/core/payload/.agentic-workspace/skills/workspace-startup/SKILL.md"
    seed.write_bytes(seed.read_bytes() + b"\n<!-- Frozen former distribution payload. -->\n")
    (source / ".agentic-workspace/skills/workspace-startup/SKILL.md").write_bytes(seed.read_bytes())
    target = ROOT / "target/former-adoption-fixture"
    subprocess.run(["cargo", "build", "--locked", "--workspace", "--bins", "--target-dir", str(target)], cwd=source, check=True)
    installed = fixture / "installed"
    installed.mkdir()
    suffix = ".exe" if os.name == "nt" else ""
    for name in ("agentic-workspace", "agentic-workspace-core"):
        shutil.copy2(target / "debug" / (name + suffix), installed / (name + suffix))
    return installed / ("agentic-workspace" + suffix)


@pytest.mark.parametrize("change", ["unchanged", "edited", "unknown-identity", "unknown-artifact", "fence"])
def test_fresh_clone_reacquires_only_through_authentic_former_setup(tmp_path, former_adoption_cli, native_cli, change):
    origin = tmp_path / "origin"
    origin.mkdir()
    subprocess.run(["git", "init", "-q", str(origin)], check=True)
    config = origin / ".agentic-workspace/config.toml"
    config.parent.mkdir()
    config.write_text("[workspace]\nenabled=false\n", encoding="utf-8")
    (origin / "AGENTS.md").write_text("Keep the host instructions.\n", encoding="utf-8")
    note = origin / ".agentic-workspace/memory/repo/domains/host.md"
    note.parent.mkdir(parents=True)
    note.write_text("Host-owned knowledge.\n", encoding="utf-8")

    def setup(cli, target, *args, success=True):
        result = subprocess.run([str(cli), "setup", "--target", str(target), "--format", "json", *args], capture_output=True, text=True)
        assert (result.returncode == 0) is success, result.stderr
        return json.loads(result.stdout)

    assert setup(former_adoption_cli, origin, "--yes")["effect_outcome"]["status"] == "committed"
    subprocess.run(["git", "-C", str(origin), "add", "."], check=True, capture_output=True)
    subprocess.run(
        [
            "git",
            "-C",
            str(origin),
            "-c",
            "user.name=Fixture",
            "-c",
            "user.email=fixture@example.invalid",
            "commit",
            "-qm",
            "Former adoption",
        ],
        check=True,
        capture_output=True,
    )
    clone = tmp_path / "clone"
    subprocess.run(["git", "-c", "core.autocrlf=false", "clone", "-q", str(origin), str(clone)], check=True)
    assert not (clone / ".agentic-workspace/local/effects").exists()
    startup = clone / ".agentic-workspace/skills/workspace-startup/SKILL.md"
    if change == "edited":
        startup.write_bytes(startup.read_bytes() + b"Host edit.\n")
    elif change == "unknown-identity":
        (clone / ".agentic-workspace/adoption.json").write_text("{}\n")
    elif change == "unknown-artifact":
        (clone / ".agentic-workspace/payload-provenance.json").write_text("{}\n")
    elif change == "fence":
        agents = clone / "AGENTS.md"
        agents.write_text(agents.read_text().replace("Before repository work", "Changed host fence"))
    preserved = {
        p: (clone / p).read_bytes()
        for p in (".agentic-workspace/config.toml", "AGENTS.md", ".agentic-workspace/memory/repo/domains/host.md")
    }
    before = {p: p.read_bytes() for p in clone.rglob("*") if p.is_file() and ".git" not in p.parts}
    blocked = setup(native_cli, clone, "--dry-run", success=False)
    recovery = blocked["custody_recovery"]
    if change == "unknown-artifact":
        assert recovery is None and blocked["setup_gap"]
        assert before == {p: p.read_bytes() for p in before}
        assert not (clone / ".agentic-workspace/local/effects").exists()
        return
    assert recovery["condition"] == "local-adoption-custody-absent"
    assert recovery["status"] == ("prior-artifact-required" if change == "unchanged" else "unavailable")
    assert before == {p: p.read_bytes() for p in before}
    assert not (clone / ".agentic-workspace/local/effects").exists()
    if change != "unchanged":
        assert recovery["gaps"]
        return
    arguments = recovery["prior_setup"]["arguments"]
    assert arguments[:2] == ["setup", "--target"] and arguments[3:] == ["--dry-run", "--format", "json"]
    assert os.path.samefile(arguments[2], clone)
    prior = setup(former_adoption_cli, clone, "--dry-run")
    assert set(prior["created"]) <= {".agentic-workspace/local/.gitignore"}
    assert not prior["updated"] and not prior["removed"]
    assert setup(former_adoption_cli, clone, "--yes")["effect_outcome"]["status"] == "committed"
    assert not subprocess.check_output(["git", "-C", str(clone), "diff", "--name-only"])
    assert setup(native_cli, clone, "--yes")["effect_outcome"]["status"] == "committed"
    assert setup(native_cli, clone, "--dry-run")["status"] == "already-current"
    assert all((clone / path).read_bytes() == content for path, content in preserved.items())
    ordinary = subprocess.run(
        [str(native_cli), "start", "--target", str(clone), "--task", "Edit the host document"], capture_output=True, text=True, check=True
    )
    assert json.loads(ordinary.stdout)["status"] == "inactive"


def test_configuration_maintenance_is_bound_and_restricts_effects(tmp_path, shared_core_binary, native_cli):
    context = {"target": str(tmp_path), "task": "Repair package payload", "maintenance": "configuration"}

    def call(**extra):
        return consume("native", shared_core_binary, native_cli, {**context, **extra}, allow_failure=True)

    initial = call()
    assert initial["activation"]["status"] == "not-evaluated"
    compact = call(projection="compact")
    assert compact["reentry"]["maintenance"] == "configuration"
    request = initial["configuration_write"]["payload_discovery_request"]
    with pytest.raises(AssertionError, match="work|identity"):
        call(maintenance=None, request=request)
    unrelated = {**request, "owner": "activation", "request_kind": "activation/judge/v1"}
    with pytest.raises(AssertionError, match="only Configuration"):
        call(request=unrelated)
    rejected = call(invocation={"operation_id": "proof.report"})
    assert rejected["effect_outcome"]["status"] == "rejected-before-effect"
    assert "only Configuration" in rejected["error"]["message"]
    assert not list(tmp_path.iterdir())


@pytest.mark.parametrize("interrupted", [False, True])
def test_registry_first_upgrade_reenters_configuration_maintenance(tmp_path, shared_core_binary, native_cli, interrupted):
    """A fresh process can repair coupled package sources without weakening activation."""
    from aw_maintainer.native_conformance import admit_stored_attempt, commit_stored_attempt

    subprocess.run(["git", "init", "-q", str(tmp_path)], check=True)
    context = {
        "target": str(tmp_path),
        "task": "Upgrade adopted package payload",
        "material": [
            {
                "id": "upgrade-proof",
                "kind": "need",
                "summary": "Verify the current upgrade before continuing.",
                "source": {"producer": "acting-agent", "reference": "upgrade requirement", "coverage": "bounded"},
            }
        ],
    }

    def call(maintenance=False, allow_failure=False, **extra):
        repair = {"maintenance": "configuration"} if maintenance else {}
        return consume(
            "native",
            shared_core_binary,
            native_cli,
            {**context, **repair, **extra},
            host_path=os.environ["PATH"],
            allow_failure=allow_failure,
        )

    def authorize(request, maintenance=False):
        proposed = call(maintenance, request=request)
        answer = next(d for d in proposed["decision_packet"]["pending_consequences"]["decisions"] if d["owner"] == "configuration")[
            "response_request"
        ]
        answer["arguments"]["answer"] = "authorize-write"
        return call(maintenance, request=answer)["decision_packet"]["primary_action"]

    # Model a previous artifact through real attempt-store custody, as in the
    # legacy ownership case below. Never rewrite an authenticated record.
    owner = call(request=call()["configuration_write"]["repository_adoption_request"])["configuration_write"]
    legacy = authorize(next(r for r in owner["adoption_requests"] if r["arguments"]["mode"] == "adopt"))
    state = legacy["arguments"]["binding"]["state"]
    registry = ".agentic-workspace/skills/REGISTRY.json"
    procedure = ".agentic-workspace/skills/workspace-proof-selection/procedure.md"
    indexed = json.loads(state["updates"][registry]["after"])
    entry = next(row for row in indexed["activation_index"] if row["id"] == "workspace-proof-selection")
    current_applicability = entry["activation"]["applicability"]
    entry["activation"]["applicability"] = "Previous artifact proof selection."
    state["updates"][registry]["after"] = json.dumps(indexed)
    state["updates"][procedure]["after"] = state["updates"][procedure]["after"].replace(
        current_applicability, entry["activation"]["applicability"]
    )
    for path, update in state["updates"].items():
        if update["after"] is not None:
            destination = tmp_path / path
            destination.parent.mkdir(parents=True, exist_ok=True)
            destination.write_bytes(update["after"].encode())
            if path in state["installed"]:
                state["installed"][path] = "sha256:" + hashlib.sha256(destination.read_bytes()).hexdigest()
    admission = admit_stored_attempt(str(tmp_path), {"ready_actions": [legacy]}, legacy)
    committed = commit_stored_attempt(
        str(tmp_path),
        admission["custody"],
        {
            "status": "applied",
            "effects": ["configuration-source"],
            "value": {"kind": "agentic-workspace/repository-adoption-result/v1", "mode": "adopt", "completion_authority": False},
        },
    )
    (tmp_path / ".agentic-workspace/local/effects/adoption.prepared.json").write_text(
        json.dumps({"invocation": legacy, "custody": committed["custody"]})
    )
    preserved = {
        ".agentic-workspace/config.toml": b'[workspace]\nenabled=true\nagent_instructions_file="POLICY.md"\n',
        "POLICY.md": b"Preserve host policy and independent owner state.\n",
        ".agentic-workspace/local/host-note.txt": b"Independent local state.\n",
        ".agentic-workspace/memory/repo/domains/host-note.md": b"Independent memory state.\n",
        ".agentic-workspace/custom/plugin/config.txt": b"Host customization.\n",
    }
    for path, content in preserved.items():
        destination = tmp_path / path
        destination.parent.mkdir(parents=True, exist_ok=True)
        destination.write_bytes(content)

    def payload(maintenance=False):
        request = call(maintenance)["configuration_write"]["payload_discovery_request"]
        return call(maintenance, request=request)["configuration_write"]["payload_choices"]

    row = next(row for row in payload() if row["source"] == registry)
    action = authorize(row["request"])
    assert any(r["owner"] == "startup-adapter" for r in action["source_requests"])
    result = call(invocation=action)
    assert result["effect_outcome"]["status"] == "committed"
    # Registry publication is real even though ordinary continuation cannot read
    # its now-inconsistent procedure dependency.
    assert result["continuation_status"] == "unavailable"
    with pytest.raises(AssertionError, match="activation index stale"):
        call()
    if interrupted:
        (tmp_path / result["custody"]["committed"]["path"]).unlink()
        recovery = next(row for row in payload(True) if row["source"] == registry)["recovery_request"]
        repair = call(True, request=recovery)["decision_packet"]["primary_action"]
        assert call(True, invocation=repair)["effect_outcome"]["status"] == "committed"
    else:
        # Reproduce the reported manual rollback after a consumed write. The
        # supported escape remains fresh adoption, never replay of that effect.
        (tmp_path / registry).write_bytes(state["updates"][registry]["after"].encode())
        consumed = call(invocation=action, allow_failure=True)
        assert consumed["effect_outcome"]["status"] == "uncertain"
        assert "consumed" in consumed["error"]["message"]
        assert (tmp_path / registry).read_bytes() == state["updates"][registry]["after"].encode()

    def setup(*args):
        result = subprocess.run(
            [str(native_cli), "setup", "--target", str(tmp_path), "--format", "json", *args], capture_output=True, text=True
        )
        assert result.returncode == 0, result.stderr
        return json.loads(result.stdout)

    preview = setup("--dry-run")
    assert procedure in preview["updated"]
    completed = setup("--yes")
    assert completed["effect_outcome"]["status"] == "committed"
    if interrupted:
        # Model a stopped grouped publication with a remaining exact preimage
        # and no committed receipt. Recovery must also ignore stale activation.
        (tmp_path / procedure).write_bytes(state["updates"][procedure]["after"].encode())
        (tmp_path / completed["custody"]["committed"]["path"]).unlink()
        assert setup("--recover", "--yes")["effect_outcome"]["status"] == "committed"
    assert setup("--dry-run")["status"] == "already-current"
    assert all(row["status"] == "current" for row in payload())
    assert call()["activation"].get("status") != "not-evaluated"
    assert call(invocation=action, allow_failure=True)["effect_outcome"]["status"] == "rejected-before-effect"
    assert all((tmp_path / path).read_bytes() == content for path, content in preserved.items())


@pytest.mark.parametrize("object_format", ["sha1", "sha256"])
def test_setup_refreshes_ownership_profile_in_repository_object_format(tmp_path, native_cli, object_format):
    from aw_maintainer.ownership_profile import LEDGER, PROFILE

    target = tmp_path / "target"
    subprocess.run(["git", "init", "-q", f"--object-format={object_format}", str(target)], check=True)
    (target / ".gitattributes").write_bytes(f"{LEDGER} text eol=lf\n".encode())
    ledger, profile = target / LEDGER, target / PROFILE

    def setup(option, *, env=None):
        result = subprocess.run(
            [str(native_cli), "setup", "--target", str(target), option, "--format", "json"], capture_output=True, env=env
        )
        assert result.returncode == 0, result.stderr.decode()
        return json.loads(result.stdout)

    def check_profile():
        expected = subprocess.check_output(
            ["git", "hash-object", "--stdin", f"--path={LEDGER}"], cwd=target, input=ledger.read_bytes()
        ).decode().strip()
        assert json.loads(profile.read_bytes())["source"] == {"path": LEDGER, f"git_blob_{object_format}": expected}
        return expected

    assert PROFILE in setup("--dry-run")["created"]
    assert not ledger.exists() and not profile.exists()
    assert setup("--yes")["effect_outcome"]["status"] == "committed"
    initial_id = check_profile()
    assert setup("--dry-run")["status"] == "already-current"

    # The explicit setup target takes precedence over the caller's repository.
    caller = tmp_path / "caller"
    caller_format = "sha256" if object_format == "sha1" else "sha1"
    subprocess.run(["git", "init", "-q", f"--object-format={caller_format}", str(caller)], check=True)
    caller_env = {**os.environ, "GIT_DIR": str(caller / ".git")}
    assert setup("--dry-run", env=caller_env)["status"] == "already-current"

    # A host edit makes the profile stale, and CRLF exercises path-aware hashing.
    edited = ledger.read_bytes().replace(b"\r\n", b"\n").replace(b"\n", b"\r\n") + b"\r\n# Host note\r\n"
    ledger.write_bytes(edited)
    before_refresh = profile.read_bytes()
    assert PROFILE in setup("--dry-run", env=caller_env)["updated"]
    assert profile.read_bytes() == before_refresh
    assert setup("--yes", env=caller_env)["effect_outcome"]["status"] == "committed"
    assert check_profile() != initial_id
    assert ledger.read_bytes() == edited
    assert setup("--dry-run")["status"] == "already-current"


def test_human_setup_authorisation_preservation_and_recovery(tmp_path, shared_core_binary, native_cli):
    subprocess.run(["git", "init", "-q", str(tmp_path)], check=True)
    agents = tmp_path / "AGENTS.md"
    agents.write_text("Repository-owned instructions.\n", encoding="utf-8")

    def setup(*args, success=True):
        result = subprocess.run(
            [str(native_cli), "setup", "--target", str(tmp_path), *args], capture_output=True, text=True, encoding="utf-8"
        )
        assert (result.returncode == 0) is success, result.stderr
        return result

    proposal = json.loads(setup("--dry-run", "--format", "json").stdout)
    assert yaml.safe_load(setup("--dry-run", "--format", "yaml").stdout) == proposal
    assert proposal["status"] == "authorization-required"
    assert "AGENTS.md" in proposal["updated"]
    assert not (tmp_path / ".agentic-workspace").exists()
    setup("--format", "json", success=False)
    assert not (tmp_path / ".agentic-workspace").exists()
    # Write-footprint protection is applied only once authorization produces the
    # exact action, exercising setup's post-authorization continuation fallback.
    protection = tmp_path / ".agentic-workspace/instructions/protect-setup.md"
    protection.parent.mkdir(parents=True)
    protection.write_text("---\nprotect: [AGENTS.md]\n---\nPreserve the repository instructions.\n")
    assert json.loads(setup("--dry-run", "--format", "json").stdout)["status"] == "authorization-required"
    blocked = json.loads(setup("--yes", "--format", "json", success=False).stdout)
    continuation = blocked["continuation"]
    assert continuation["configuration_write"]["status"] == "write-ready"
    assert not continuation["decision_packet"]["ready_actions"]
    human = setup("--yes", success=False)
    for blocker in blocked["policy_blockers"]:
        assert blocker["message"] in human.stdout
    assert blocked["continuation_message"] in human.stdout
    assert "decision_packet" not in human.stdout + human.stderr
    assert "capability_revision" not in human.stdout + human.stderr
    assert agents.read_text() == "Repository-owned instructions.\n"
    assert not (tmp_path / ".agentic-workspace/local/effects/adoption.prepared.json").exists()
    protection.unlink()
    result = json.loads(setup("--yes", "--format", "json").stdout)
    assert result["effect_outcome"]["status"] == "committed"
    assert agents.read_text().startswith("Repository-owned instructions.\n")
    # A live owner belongs to unrelated work. Setup must derive its independent
    # posture from typed maintenance, preserving native selection and custody.
    from tests.test_native_planning_create import material

    planning_context = {"target": str(tmp_path), "task": "Implement the unrelated feature"}

    def planning_call(**extra):
        return consume("native", shared_core_binary, native_cli, {**planning_context, **extra}, host_path=os.environ["PATH"])

    request = planning_call()["planning"]["creation_requests"][0]
    request["arguments"] = {"material": material()}
    created = planning_call(invocation=planning_call(request=request)["decision_packet"]["primary_action"])
    planning_context = created["continuation"]["context"]
    preserved_planning = {p: p.read_bytes() for p in tmp_path.rglob("*") if p.is_file() and "planning" in p.parts}
    ordinary = planning_call(task="Set up Agentic Workspace in this repository")
    # A remembered owner is advisory until this different task selects it.
    assert ordinary["planning"]["task_relation"] == "no-incumbent"
    assert ordinary["planning"]["selected_owner"] is None
    maintenance = planning_call(task="Any wording", maintenance="configuration")
    assert maintenance["planning"]["task_relation"] == "no-incumbent"
    assert maintenance["planning"]["status"] == "direct"
    assert maintenance["planning"]["selected_owner"] is None
    policy = tmp_path / ".agentic-workspace/config.toml"
    disabled = b"[workspace]\nenabled = false\n"
    policy.write_bytes(disabled)
    custom = tmp_path / ".agentic-workspace/local/host-note.txt"
    custom.write_text("Preserve independently owned state.\n")
    # A bounded missing package integration surface needs refresh while ordinary
    # operation is deliberately disabled. Preview and authorization must agree.
    (tmp_path / ".agentic-workspace/local/.gitignore").unlink()
    context = {"target": str(tmp_path), "task": "Inspect disabled maintenance", "maintenance": "configuration"}

    def call(**extra):
        return consume("native", shared_core_binary, native_cli, {**context, **extra}, host_path=os.environ["PATH"])

    def assert_disabled():
        assert policy.read_bytes() == disabled
        assert not any(b["code"] == "workspace-disabled" for b in call()["decision_packet"]["blockers"])
        assert call(maintenance=None)["status"] == "inactive"
        assert custom.read_text() == "Preserve independently owned state.\n"
        assert all(p.read_bytes() == data for p, data in preserved_planning.items())

    assert_disabled()
    policy.write_bytes(disabled + b'agent_instructions_file = "MISSING.md"\n')
    for args in (("--dry-run",), ("--yes",)):
        rejected = setup(*args, "--format", "json", success=False)
        blocked = json.loads(rejected.stdout)
        assert blocked["status"] == "policy-blocked"
        assert any(b["code"] == "configured-startup-source-unavailable" for b in blocked["policy_blockers"])
        assert "no longer actionable" not in rejected.stderr
    policy.write_bytes(disabled)
    assert json.loads(setup("--dry-run", "--format", "json").stdout)["status"] == "authorization-required"
    read = call(request=call()["configuration_write"]["repository_adoption_request"])["configuration_write"]
    removal = next(r for r in read["adoption_requests"] if r["arguments"]["mode"] == "remove")
    removal_proposal = call(request=removal)
    removal_answer = next(
        d
        for d in removal_proposal["decision_packet"]["pending_consequences"]["decisions"]
        if d["id"] == "repository-adoption-authorization"
    )["response_request"]
    removal_answer["arguments"]["answer"] = "authorize-write"
    denied = call(request=removal_answer)
    assert not denied["decision_packet"]["ready_actions"]
    assert not any(b["code"] == "workspace-disabled" for b in denied["decision_packet"]["blockers"])
    request = next(r for r in read["adoption_requests"] if r["arguments"]["mode"] == "adopt")
    proposal = call(request=request)
    answer = next(
        d for d in proposal["decision_packet"]["pending_consequences"]["decisions"] if d["id"] == "repository-adoption-authorization"
    )["response_request"]
    answer["arguments"]["answer"] = "authorize-write"
    authorised = call(request=answer)
    action = authorised["decision_packet"]["primary_action"]
    assert action["operation_id"] == "configuration.repository-adoption"
    assert not any(b["code"] == "workspace-disabled" for b in authorised["decision_packet"]["blockers"])
    original = agents.read_bytes()
    agents.write_bytes(original + b"Concurrent repository edit.\n")
    with pytest.raises(AssertionError, match="changed|stale"):
        call(invocation=action)
    agents.write_bytes(original)
    result = json.loads(setup("--yes", "--format", "json").stdout)
    assert result["effect_outcome"]["status"] == "committed"
    assert_disabled()
    before = {p: p.read_bytes() for p in tmp_path.rglob("*") if p.is_file() and ".git" not in p.parts}
    assert "already-current" in setup().stdout
    assert before == {p: p.read_bytes() for p in before}
    # Withhold the real committed receipt: the same owner must recover its exact
    # interrupted publication, and ordinary setup must never silently replay it.
    (tmp_path / result["custody"]["committed"]["path"]).unlink()
    assert "recovery-required" in setup("--yes", success=False).stdout
    recovered = json.loads(setup("--recover", "--yes", "--format", "json").stdout)
    assert recovered["effect_outcome"]["status"] == "committed"
    assert_disabled()
    skill = tmp_path / ".agentic-workspace/skills/workspace-startup/SKILL.md"
    skill.write_text("Custom body must survive.\n", encoding="utf-8")
    blocked = json.loads(setup("--dry-run", "--format", "json", success=False).stdout)
    assert blocked["status"] == "preserved-blocked"
    assert blocked["conflicts"]
    assert "preserved-blocked" in setup("--yes", success=False).stdout
    assert skill.read_text() == "Custom body must survive.\n"


def test_current_source_maintenance_has_enclave_owners_without_host_leakage(tmp_path, shared_core_binary, native_cli):
    manual = ".agentic-workspace/local/delegation-manual/"
    for ledger in (
        ROOT / ".agentic-workspace/OWNERSHIP.toml",
        ROOT / "src/core/contracts/portable_ownership.toml",
        ROOT / "src/core/payload/.agentic-workspace/OWNERSHIP.toml",
    ):
        row = next(row for row in tomllib.loads(ledger.read_text())["managed_surfaces"] if row["path"] == manual)
        assert row["module"] == "workspace" and row["ownership"] == "module_managed"
        assert row["kind"] == "structured-local-owner"
        assert row["uninstall_policy"] == "preserve-current-owner-state"
        assert row["lifetime"].startswith("pending-or-needed-evidence;")
    source = json.loads((ROOT / "src/tooling/contracts/source_maintenance_surfaces.json").read_text())
    host = json.loads((ROOT / "src/core/contracts/workspace_surfaces.json").read_text())
    required = set(source["payload_files"] + source["necessary_surface_files"])
    required.update(path for paths in source["module_surface_files"].values() for path in paths)

    def inventory(target):
        context = {"target": str(target), "task": "Check current source-maintenance classification"}
        current = consume("native", shared_core_binary, native_cli, context, host_path=os.environ["PATH"])
        request = current["configuration_write"]["repository_adoption_request"]
        return consume("native", shared_core_binary, native_cli, {**context, "request": request}, host_path=os.environ["PATH"])[
            "configuration_write"
        ]["repository_adoption"]["enclave"]

    # Read the actual source checkout through the same public owner used by updates.
    current = inventory(ROOT)
    assert not required.intersection(current["removals"])
    assert all(path in current["entries"] for path in source["payload_files"])

    # The same source-only support on an ordinary host is still cleanup residue.
    subprocess.run(["git", "init", "-q", str(tmp_path)], check=True)
    source_only = {
        row["path"]
        for row in tomllib.loads((ROOT / ".agentic-workspace/OWNERSHIP.toml").read_text())["enclave"]
        if row["owner"] == "source-maintenance"
    }
    assert source_only.isdisjoint(host["payload_files"])
    assert source_only
    for path in source_only:
        destination = tmp_path / path
        destination.parent.mkdir(parents=True, exist_ok=True)
        destination.write_bytes((ROOT / path).read_bytes())
    ledger = tmp_path / ".agentic-workspace/OWNERSHIP.toml"
    ledger.write_bytes((ROOT / "src/core/payload/.agentic-workspace/OWNERSHIP.toml").read_bytes())
    ordinary = inventory(tmp_path)
    assert source_only <= ordinary["removals"].keys()


def test_payload_inventory_reconciliation_preserves_content_and_custody(tmp_path, shared_core_binary, native_cli):
    subprocess.run(["git", "init", "-q", str(tmp_path)], check=True)
    context = {"target": str(tmp_path), "task": "Reconcile package inventory"}

    def call(**extra):
        return consume("native", shared_core_binary, native_cli, {**context, **extra}, host_path=os.environ["PATH"])

    def propose(mode):
        read = call(request=call()["configuration_write"]["repository_adoption_request"])["configuration_write"]
        request = next(r for r in read["adoption_requests"] if r["arguments"]["mode"] == mode)
        return call(request=request)

    def action(proposal):
        answer = next(
            d for d in proposal["decision_packet"]["pending_consequences"]["decisions"] if d["id"] == "repository-adoption-authorization"
        )["response_request"]
        answer["arguments"]["answer"] = "authorize-write"
        return call(request=answer)["decision_packet"]["primary_action"]

    assert call(invocation=action(propose("adopt")))["effect_outcome"]["status"] == "committed"
    record = tmp_path / ".agentic-workspace/local/effects/adoption.prepared.json"
    previous = json.loads(record.read_text(encoding="utf-8"))["invocation"]["arguments"]["binding"]["state"]
    provenance = tmp_path / ".agentic-workspace/payload-provenance.json"
    expected = provenance.read_bytes()
    old = json.loads(expected)
    old["payload_files"] = []
    provenance.write_text(json.dumps(old))
    (tmp_path / ".agentic-workspace/config.toml").write_text('[payload]\ntarget_release="source-current"\npolicy="required-before-work"\n')
    skill = tmp_path / ".agentic-workspace/skills/workspace-startup/SKILL.md"
    source = skill.read_bytes()
    skill.write_bytes(source + b"\nHost customization\n")
    assert propose("reconcile-payload")["configuration_write"]["status"] == "preserved-blocked"
    skill.write_bytes(source)
    planning_skill = tmp_path / ".agentic-workspace/planning/skills/planning-assignment/SKILL.md"
    planning_source = planning_skill.read_bytes()
    planning_skill.write_bytes(planning_source + b"\nHost Planning customization\n")
    assert propose("reconcile-payload")["configuration_write"]["status"] == "preserved-blocked"
    assert planning_skill.read_bytes() == planning_source + b"\nHost Planning customization\n"
    planning_skill.write_bytes(planning_source)
    old["host_notes"] = "Preserve me"
    provenance.write_text(json.dumps(old))
    assert propose("reconcile-payload")["configuration_write"]["status"] == "preserved-blocked"
    del old["host_notes"]
    provenance.write_text(json.dumps(old))
    exact = action(propose("reconcile-payload"))
    state = exact["arguments"]["binding"]["state"]
    assert set(state["updates"]) == {".agentic-workspace/payload-provenance.json"}
    assert state["installed"] == previous["installed"]
    assert state["ownership_baseline"] == previous["ownership_baseline"]
    result = call(invocation=exact)
    assert result["effect_outcome"]["status"] == "committed"
    assert provenance.read_bytes() == expected
    assert skill.read_bytes() == source
    assert propose("reconcile-payload")["configuration_write"]["status"] == "already-current"
    assert propose("adopt")["configuration_write"]["status"] == "already-current"
    (tmp_path / result["custody"]["committed"]["path"]).unlink()
    read = call(request=call()["configuration_write"]["repository_adoption_request"])["configuration_write"]
    recovered = call(invocation=action(call(request=read["recovery_requests"][0])))
    assert recovered["effect_outcome"]["status"] == "committed"
    assert provenance.read_bytes() == expected
    assert skill.read_bytes() == source


def test_fresh_source_current_checkout_without_adoption_custody(tmp_path, shared_core_binary, native_cli):
    """Committed source projections work on a new machine, without writer custody."""

    from aw_maintainer.ownership_profile import LEDGER, PROFILE, render

    subprocess.run(["git", "init", "-q", str(tmp_path)], check=True)
    host = json.loads((ROOT / "src/core/contracts/workspace_surfaces.json").read_text())
    for ref in [*host["payload_files"], ".agentic-workspace/payload-provenance.json"]:
        destination = tmp_path / ref
        destination.parent.mkdir(parents=True, exist_ok=True)
        destination.write_text((ROOT / ref).read_text(encoding="utf-8"), encoding="utf-8", newline="\n")
    (tmp_path / ".agentic-workspace/config.toml").write_text('[payload]\ntarget_release="source-current"\npolicy="required-before-work"\n')
    context = {"target": str(tmp_path), "task": "Work in the fresh source checkout"}

    def call(**extra):
        return consume("native", shared_core_binary, native_cli, {**context, **extra}, host_path=os.environ["PATH"])

    ledger = tmp_path / LEDGER
    before = ledger.read_bytes()
    reading = json.loads((tmp_path / PROFILE).read_text())
    assert (tmp_path / PROFILE).read_text() == render(ledger.read_bytes().decode(), target=tmp_path)
    assert "tools/skills/REGISTRY.json" in [ref for row in reading["entries"] for ref in row["refs"]]
    portable = json.loads((ROOT / "src/core/payload" / PROFILE).read_text())
    assert "tools/skills/REGISTRY.json" not in [ref for row in portable["entries"] for ref in row["refs"]]
    provenance = json.loads((tmp_path / ".agentic-workspace/payload-provenance.json").read_text())
    assert provenance["payload_files"] == host["payload_files"]
    for _ in range(2):
        current = call()
        assert current["configuration"]["payload"]["status"] == "satisfied"
        assert current["configuration"]["payload"]["gaps"] == []
        assert ledger.read_bytes() == before
        assert not (tmp_path / ".agentic-workspace/adoption.json").exists()
        assert not (tmp_path / ".agentic-workspace/local/effects").exists()
    # A real package-fact change still fails closed, and discovery identifies
    # its exact source rather than manufacturing a migration baseline.
    ledger.write_text(ledger.read_text().replace('path = ".agentic-workspace/memory/"', 'path = "unexpected/"'))
    invalid = call()
    assert invalid["configuration"]["payload"]["status"] == "unresolved"
    discovery = call(request=invalid["configuration_write"]["payload_discovery_request"])
    choice = next(row for row in discovery["configuration_write"]["payload_choices"] if row["source"] == LEDGER)
    assert choice["status"] == "preserved-blocked"
    assert "conflicting package ownership fact" in choice["reason"]


@pytest.mark.parametrize("change", ["unchanged", "customized", "conflict", "unknown-history"])
def test_legacy_adoption_reconciles_authenticated_history(tmp_path, shared_core_binary, native_cli, change):
    """A legacy producer held installed hashes, not a structured baseline."""
    from aw_maintainer.native_conformance import admit_stored_attempt, commit_stored_attempt
    from aw_maintainer.ownership_profile import LEDGER, PROFILE, render

    subprocess.run(["git", "init", "-q", str(tmp_path)], check=True)
    context = {"target": str(tmp_path), "task": "Refresh legacy repository ownership"}

    def call(**extra):
        return consume("native", shared_core_binary, native_cli, {**context, **extra}, host_path=os.environ["PATH"])

    def propose():
        discovery = call(request=call()["configuration_write"]["repository_adoption_request"])["configuration_write"]
        request = next(r for r in discovery["adoption_requests"] if r["arguments"]["mode"] == "adopt")
        return call(request=request)

    def authorize(proposed):
        answer = next(
            d for d in proposed["decision_packet"]["pending_consequences"]["decisions"] if d["id"] == "repository-adoption-authorization"
        )["response_request"]
        answer["arguments"]["answer"] = "authorize-write"
        return call(request=answer)["decision_packet"]["primary_action"]

    # Model the old producer through the real immutable attempt store. This is
    # fixture construction, not an edit of already-authenticated custody files.
    legacy = authorize(propose())
    state = legacy["arguments"]["binding"]["state"]
    del state["ownership_baseline"]
    old_ledger = (ROOT / LEDGER).read_text(encoding="utf-8")
    # Retain the legacy package-owned collision explicitly: the current source
    # ledger is now intentionally composition-compatible without prior custody.
    old_ledger = old_ledger.replace(
        'refs = [".agentic-workspace/skills/REGISTRY.json"]',
        'refs = [".agentic-workspace/skills/REGISTRY.json", "tools/skills/REGISTRY.json"]',
    )
    state["updates"][LEDGER]["after"] = old_ledger
    state["updates"][PROFILE]["after"] = render(old_ledger, target=tmp_path)
    for path, update in state["updates"].items():
        if update["after"] is not None:
            output = tmp_path / path
            output.parent.mkdir(parents=True, exist_ok=True)
            output.write_bytes(update["after"].encode())
            if path in state["installed"]:
                state["installed"][path] = "sha256:" + hashlib.sha256(output.read_bytes()).hexdigest()
    if change == "unknown-history":
        # No trusted postimage matching the installed identity is available.
        state["updates"][LEDGER]["after"] = "schema_version=1\n"
    admission = admit_stored_attempt(str(tmp_path), {"ready_actions": [legacy]}, legacy)
    committed = commit_stored_attempt(
        str(tmp_path),
        admission["custody"],
        {
            "status": "applied",
            "effects": ["configuration-source"],
            "value": {"kind": "agentic-workspace/repository-adoption-result/v1", "mode": "adopt", "completion_authority": False},
        },
    )
    record = tmp_path / ".agentic-workspace/local/effects/adoption.prepared.json"
    record.write_text(json.dumps({"invocation": legacy, "custody": committed["custody"]}))
    ledger, profile = tmp_path / LEDGER, tmp_path / PROFILE
    host_subsystems = []
    host_authorities = []
    if change == "customized":
        customized = old_ledger.replace("proof = [", 'proof = ["host-test", ', 1)
        customized += (
            '\n[[subsystems]]\nid="backend"\npaths=["backend/**"]\nowns=["host API"]\n'
            'does_not_own=["frontend"]\nproof=["host-test backend"]\nescalate_when=["API changes"]\n'
            '[[authority_surfaces]]\nconcern="host-api"\nsurface="docs/api.md"\n'
            'owner="repo"\nownership="repo_owned"\nauthority="primary"\n'
            'read={refs=["docs/api.md"],select="Read the host API",unknown=["runtime"]}\n'
        )
        ledger.write_bytes(customized.encode())
        host = tomllib.loads(customized)
        host_subsystems = [host["subsystems"][0], host["subsystems"][-1]]
        host_authorities = [host["authority_surfaces"][-1]]
    elif change == "conflict":
        ledger.write_text(old_ledger.replace('path = ".agentic-workspace/memory/"', 'path = "unexpected/"'))
    elif change == "unknown-history":
        ledger.write_bytes(ledger.read_bytes() + b"\n# Host customization after RC3 adoption\n")
    if change in ("conflict", "unknown-history"):
        before = ledger.read_bytes()
        assert propose()["configuration_write"]["status"] == "preserved-blocked"
        assert ledger.read_bytes() == before
        return
    assert call(invocation=authorize(propose()))["effect_outcome"]["status"] == "committed"
    portable = tomllib.loads((ROOT / "src/core/contracts/portable_ownership.toml").read_text())
    expected = copy.deepcopy(portable)
    if host_subsystems:
        expected["subsystems"] = host_subsystems
        expected["authority_surfaces"] += host_authorities
    assert tomllib.loads(ledger.read_text()) == expected
    reading = json.loads(profile.read_text())
    route = next(row for row in reading["entries"] if row["concern"] == "canonical-agent-procedure")
    assert route["refs"] == [".agentic-workspace/skills/REGISTRY.json"]
    raw = ledger.read_bytes()
    assert (
        reading["source"]["git_blob_sha1"]
        == subprocess.check_output(["git", "hash-object", f"--path={LEDGER}", "--stdin"], cwd=tmp_path, input=raw).decode().strip()
    )
    migrated = json.loads(record.read_text())["invocation"]["arguments"]["binding"]["state"]
    assert migrated["ownership_baseline"] == portable
    before = ledger.read_bytes(), profile.read_bytes()
    assert propose()["configuration_write"]["status"] == "already-current"
    assert (ledger.read_bytes(), profile.read_bytes()) == before


@pytest.mark.parametrize("customized", [False, True])
def test_host_ownership_composition_and_profile_converge(tmp_path, shared_core_binary, native_cli, customized):
    """One native journey also runs unchanged against installed release artifacts."""
    from aw_maintainer.ownership_profile import LEDGER, PROFILE, render

    subprocess.run(["git", "init", "-q", str(tmp_path)], check=True)
    root = tmp_path / ".agentic-workspace"
    root.mkdir()
    ledger, profile = tmp_path / LEDGER, tmp_path / PROFILE
    config = root / "config.toml"
    config.write_text('[payload]\ntarget_release="source-current"\npolicy="advisory"\n')
    context = {"target": str(tmp_path), "task": "Refresh repository ownership", "changed": ["backend/service.py"]}
    (tmp_path / ".gitattributes").write_text(f"{LEDGER} text eol=lf\n", encoding="utf-8", newline="\n")
    preserved = {}
    if customized:
        ledger.write_text(
            'schema_version=1\n[[subsystems]]\nid="backend"\npaths=["backend/**"]\n'
            'owns=["host API"]\ndoes_not_own=["user interface"]\nproof=["host-test backend"]\n'
            'escalate_when=["API changes"]\n[[authority_surfaces]]\nconcern="host-api"\n'
            'surface="docs/api.md"\nowner="repo"\nownership="repo_owned"\nauthority="primary"\n'
            'read={refs=["docs/api.md"],select="Read the host API contract",unknown=["runtime compatibility"]}\n'
        )
        host = tomllib.loads(ledger.read_text())
        ledger.write_bytes(ledger.read_text().replace("\n", "\r\n").encode())
        # Previous distributed projection is valid generated material, but bound
        # to AW's source ledger instead of this host. It must be recomputed.
        profile.write_text(render((ROOT / LEDGER).read_bytes().decode(), target=ROOT))
        verification = root / "verification/manifest.toml"
        verification.parent.mkdir()
        verification.write_text(
            'schema_version="agentic-workspace/verification-manifest/v1"\n'
            '[assurance.proof_profiles.host]\nrequired_commands=["host-test backend"]\n'
            '[assurance.subsystem_profiles.backend]\nassurance_level="high"\n'
            'force="required-before-closeout"\nscope_refs=["ownership.subsystems.backend"]\nproof_profile="host"\n'
        )
        intent = root / "system-intent/subsystems.toml"
        intent.parent.mkdir()
        intent.write_text(
            'schema_version=1\nkind="agentic-workspace/subsystem-intent-set/v1"\n'
            '[[subsystems]]\nid="backend"\nscope="backend/**"\nstatus="active"\nsummary="Preserve the host API"\n'
            'governing_intents=["Preserve API compatibility"]\nneeds_review=false\n'
        )
        preserved = {p: p.read_bytes() for p in [verification, intent]}

    def call(**extra):
        return consume("native", shared_core_binary, native_cli, {**context, **extra}, host_path=os.environ["PATH"])

    def payload():
        return call(request=call()["configuration_write"]["payload_discovery_request"])["configuration_write"]["payload_choices"]

    if customized:
        for path in [LEDGER, PROFILE]:
            choice = next(row for row in payload() if row["source"] == path)
            proposed = call(request=choice["request"])
            post = proposed["configuration_write"]["proposal"]["postimage"]
            if path == LEDGER:
                assert tomllib.loads(post)["subsystems"] == host["subsystems"]
            answer = next(d for d in proposed["decision_packet"]["pending_consequences"]["decisions"] if d["owner"] == "configuration")[
                "response_request"
            ]
            answer["arguments"]["answer"] = "authorize-write"
            result = call(invocation=call(request=answer)["decision_packet"]["primary_action"])
            assert result["effect_outcome"]["status"] == "committed"

    def adopt():
        read = call(request=call()["configuration_write"]["repository_adoption_request"])["configuration_write"]
        request = next(r for r in read["adoption_requests"] if r["arguments"]["mode"] == "adopt")
        return call(request=request)

    proposed = adopt()
    answer = next(
        d for d in proposed["decision_packet"]["pending_consequences"]["decisions"] if d["id"] == "repository-adoption-authorization"
    )["response_request"]
    answer["arguments"]["answer"] = "authorize-write"
    assert call(invocation=call(request=answer)["decision_packet"]["primary_action"])["effect_outcome"]["status"] == "committed"
    actual = tomllib.loads(ledger.read_text())
    reading = json.loads(profile.read_text())
    raw = ledger.read_bytes()
    assert (
        reading["source"]["git_blob_sha1"]
        == subprocess.check_output(["git", "hash-object", f"--path={LEDGER}", "--stdin"], cwd=tmp_path, input=raw).decode().strip()
    )
    if customized:
        assert actual["subsystems"] == host["subsystems"]
        assert next(row for row in actual["authority_surfaces"] if row["concern"] == "host-api") == host["authority_surfaces"][0]
        assert next(row for row in reading["entries"] if row["concern"] == "host-api")["refs"] == ["docs/api.md"]
        assert all(path.read_bytes() == before for path, before in preserved.items())
        assert {row["id"] for row in tomllib.loads(intent.read_text())["subsystems"]} <= {row["id"] for row in actual["subsystems"]}
        assert call()["verification"]["assurance_applicability"]["requirements"][0]["id"] == "subsystem:backend"
    else:
        assert not actual.get("subsystems")
    before = {path: path.read_bytes() for path in [ledger, profile, root / "adoption.json"]}
    assert adopt()["configuration_write"]["status"] == "already-current"
    assert all(row["status"] == "current" for row in payload())
    assert all(path.read_bytes() == raw for path, raw in before.items())
    if customized:
        stale_profile = next(row["request"] for row in payload() if row["source"] == PROFILE)
        ledger.write_bytes(ledger.read_bytes() + "\r\n# Host note: café\r\n".encode())
        with pytest.raises(AssertionError, match="stale|changed"):
            call(request=stale_profile)
        # Customization after adoption remains legitimate; old whole-file custody
        # is not required to update the derived profile and integration identity.
        changed = adopt()
        answer = next(
            d for d in changed["decision_packet"]["pending_consequences"]["decisions"] if d["id"] == "repository-adoption-authorization"
        )["response_request"]
        answer["arguments"]["answer"] = "authorize-write"
        assert call(invocation=call(request=answer)["decision_packet"]["primary_action"])["effect_outcome"]["status"] == "committed"
        assert ledger.read_bytes().endswith("# Host note: café\r\n".encode())
        raw = ledger.read_bytes()
        assert (
            json.loads(profile.read_text())["source"]["git_blob_sha1"]
            == subprocess.check_output(["git", "hash-object", f"--path={LEDGER}", "--stdin"], cwd=tmp_path, input=raw).decode().strip()
        )
        assert adopt()["configuration_write"]["status"] == "already-current"
        current_profile = profile.read_bytes()
        edited = json.loads(current_profile)
        edited["authority"] = "User-owned instructions"
        profile.write_text(json.dumps(edited))
        assert next(row for row in payload() if row["source"] == PROFILE)["status"] == "preserved-blocked"
        assert adopt()["configuration_write"]["status"] == "preserved-blocked"
        profile.write_bytes(current_profile)
    # Even an authenticated adoption never grants blanket replacement authority.
    ledger.write_text(ledger.read_text().replace('path = ".agentic-workspace/memory/"', 'path = "unexpected/"'))
    blocked = next(row for row in payload() if row["source"] == LEDGER)
    assert blocked["status"] == "preserved-blocked" and "request" not in blocked
    assert adopt()["configuration_write"]["status"] == "preserved-blocked"


@pytest.mark.parametrize("host_declarations", [False, True])
def test_repository_foothold_currentness_removal_and_reentry(tmp_path, shared_core_binary, native_cli, host_declarations):
    initial = consume("native", shared_core_binary, native_cli, {"target": str(tmp_path), "task": "Configure repository integration"})
    assert "repository_adoption_request" not in initial["configuration_write"]
    assert not (tmp_path / ".agentic-workspace").exists()
    subprocess.run(["git", "init", "-q", str(tmp_path)], check=True)
    instructions = tmp_path / "AGENTS.md"
    instructions.write_text("# Repository policy\nPreserve this text.\n", encoding="utf-8")
    original_instructions = instructions.read_bytes()
    # Convergence uses current ownership, never a historical package digest.
    retired = ".agentic-workspace/obsolete-support/old.bin"
    old = tmp_path / retired
    old.parent.mkdir(parents=True, exist_ok=True)
    old.write_bytes(b"\xff\x00unknown historic support")
    unknown = tmp_path / ".agentic-workspace/unknown.txt"
    unknown.write_text("Unknown material is residue")
    preserved_state = {
        ".agentic-workspace/config.toml": b"# repository policy\n",
        ".agentic-workspace/planning/execplans/archive/history.json": b"{}",
        ".agentic-workspace/planning/assignments/current.assignment.json": b"{}",
        ".agentic-workspace/proof/receipts/source-reconciliation.json": b"{}",
        ".agentic-workspace/proof/manifests/current.json": b"{}",
        ".agentic-workspace/proof/current/source-reconciliation-current.json": b"[]",
        ".agentic-workspace/proof/current/source-reconciliation-current.json.tmp": b"[]",
        ".agentic-workspace/evaluations.json": b'{"kind":"agentic-workspace/evaluations/v1","evaluations":[]}',
        ".agentic-workspace/evaluations/history.json": b"{}",
        ".agentic-workspace/agent-aids/candidate.md": b"repo-owned candidate",
        ".agentic-workspace/example/state/current.json": b"independent state",
        ".agentic-workspace/example/support.md": b"independent support",
        ".agentic-workspace/memory/repo/domains/lesson.md": b"durable lesson",
        ".agentic-workspace/verification/evidence/proof.json": b"{}",
        ".agentic-workspace/custom/plugin/config.txt": b"custom extension",
        ".agentic-workspace/local/scratch/retained.bin": b"\xfflocal custody",
        ".agentic-workspace/local/delegation-manual/pending.json": b'{"pending":"manual assignment"}',
        ".agentic-workspace/local/delegation-manual/retiring.json": b'{"pending":"exact cleanup recovery"}',
    }
    if not host_declarations:
        for ref in (
            ".agentic-workspace/agent-aids/candidate.md",
            ".agentic-workspace/example/state/current.json",
            ".agentic-workspace/example/support.md",
        ):
            del preserved_state[ref]
    for ref, content in preserved_state.items():
        path = tmp_path / ref
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_bytes(content)
    if host_declarations:
        (tmp_path / ".agentic-workspace/OWNERSHIP.toml").write_text(
            'schema_version=1\n[[authority_surfaces]]\nconcern="agent-aids"\n'
            'surface=".agentic-workspace/agent-aids/"\nowner="repo"\nownership="repo_owned"\nauthority="primary"\n'
            '[[enclave]]\npath=".agentic-workspace/example/state"\nowner="example"\n'
            'scope="subtree"\nclass="mutable-state"\nlifetime="durable"\n'
            '[[enclave]]\npath=".agentic-workspace/example/support.md"\nowner="example"\n'
            'scope="exact"\nclass="managed-support"\nlifetime="current-version"\n'
        )
    module_skill = ".agentic-workspace/memory/skills/memory-hygiene/SKILL.md"
    module_path = tmp_path / module_skill
    module_path.parent.mkdir(parents=True, exist_ok=True)
    module_path.write_bytes(b"Existing module-owned support, customized before Workspace adoption")
    stale = [
        ".agentic-workspace/proof/unowned/current.json",
        ".agentic-workspace/planning/schemas/obsolete.json",
        ".agentic-workspace/memory/skills/obsolete/prepare.py",
        ".agentic-workspace/example/obsolete.md",
        ".agentic-workspace/skills/workspace-intent-discovery/prepare.py",
        ".agentic-workspace/skills/workspace-setup-jumpstart/prepare.py",
        ".agentic-workspace/memory/skills/memory-hygiene/prepare.py",
        ".agentic-workspace/planning/skills/planning-work/references/legacy.md",
        ".agentic-workspace/skills/workspace-proof-selection/references/legacy.md",
    ]
    for ref in stale:
        path = tmp_path / ref
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text("unknown support")
    outside = tmp_path / "outside"
    outside.mkdir()
    sentinel = outside / "sentinel.txt"
    sentinel.write_text("untouched")
    link = tmp_path / ".agentic-workspace/unknown-link"
    if os.name == "nt":
        subprocess.run(["cmd", "/c", "mklink", "/J", str(link), str(outside)], check=True, capture_output=True)
    else:
        link.symlink_to(outside, target_is_directory=True)
    context = {"target": str(tmp_path), "task": "Configure repository integration"}

    def call(**extra):
        return consume("native", shared_core_binary, native_cli, {**context, **extra}, host_path=os.environ["PATH"])

    def read():
        request = call()["configuration_write"]["repository_adoption_request"]
        return call(request=request)["configuration_write"]

    def action(mode):
        discovery = read()
        request = next(r for r in discovery["adoption_requests"] if r["arguments"]["mode"] == mode)
        proposed = call(request=request)
        decisions = proposed["decision_packet"]["pending_consequences"]["decisions"]
        answer = next(d for d in decisions if d["id"] == "repository-adoption-authorization")["response_request"]
        answer["arguments"]["answer"] = "authorize-write"
        return call(request=answer)["decision_packet"]["primary_action"]

    assert read()["status"] == "unadopted"
    prepared = action("adopt")
    enclave = prepared["arguments"]["binding"]["state"]["enclave"]
    removals = enclave["removals"]
    for name in ("pending.json", "retiring.json"):
        ref = f".agentic-workspace/local/delegation-manual/{name}"
        assert ref not in removals
        # Local owner subtrees are classified without enumerating their contents.
        _, row = max(
            ((path, row) for path, row in enclave["entries"].items() if ref.startswith(path + "/")),
            key=lambda item: len(item[0]),
        )
        assert row["owner"] == "workspace" and row["scope"] == "subtree"
        assert row["class"] == "local-only" and row["lifetime"] == "local"
    assert set([retired, ".agentic-workspace/unknown.txt", ".agentic-workspace/unknown-link", *stale]) <= set(removals)
    forged = copy.deepcopy(prepared)
    forged["arguments"]["binding"]["state"]["updates"]["AGENTS.md"]["after"] = "Forged"
    with pytest.raises(AssertionError):
        call(invocation=forged)
    result = call(invocation=prepared)
    assert result["effect_outcome"]["status"] == "committed"
    assert instructions.read_text().startswith("# Repository policy\nPreserve this text.\n")
    assert instructions.read_bytes() == original_instructions + (
        b"<!-- agentic-workspace:workflow:start -->\n"
        b"Before repository work in each new or resumed context, you must follow `.agentic-workspace/skills/workspace-startup/SKILL.md`. "
        b"If native skill discovery is unavailable, read that file directly.\n"
        b"<!-- agentic-workspace:workflow:end -->\n"
    )
    assert instructions.read_text().count("<!-- agentic-workspace:workflow:start -->") == 1
    assert "update-observation" not in instructions.read_text()
    identity = tmp_path / ".agentic-workspace/adoption.json"
    assert identity.is_file()
    ignored = subprocess.run(
        ["git", "-C", str(tmp_path), "check-ignore", ".agentic-workspace/local/effects/adoption.prepared.json"],
        capture_output=True,
        text=True,
    )
    assert ignored.returncode == 0
    assert not old.exists()
    assert not unknown.exists() and not link.exists()
    assert sentinel.read_text() == "untouched"
    assert all((tmp_path / ref).read_bytes() == content for ref, content in preserved_state.items())
    assert all(not (tmp_path / ref).exists() for ref in stale)
    assert read()["repository_adoption"]["enclave"]["status"] == "current"
    assert module_skill not in read()["repository_adoption"]["installed"]
    assert module_path.read_bytes() == b"Existing module-owned support, customized before Workspace adoption"
    request = next(r for r in read()["adoption_requests"] if r["arguments"]["mode"] == "adopt")
    assert call(request=request)["configuration_write"]["status"] == "already-current"
    # Lost outcome evidence recovers without replaying published files.
    (tmp_path / result["custody"]["committed"]["path"]).unlink()
    partial = tmp_path / ".agentic-workspace/skills/workspace-startup/SKILL.md"
    expected = partial.read_bytes()
    partial.unlink()
    recovery = read()["recovery_requests"][0]
    proposed = call(request=recovery)
    answer = next(
        d for d in proposed["decision_packet"]["pending_consequences"]["decisions"] if d["id"] == "repository-adoption-authorization"
    )["response_request"]
    answer["arguments"]["answer"] = "authorize-write"
    recovered = call(invocation=call(request=answer)["decision_packet"]["primary_action"])
    assert recovered["effect_outcome"]["status"] == "committed"
    assert partial.read_bytes() == expected

    def exposure(mode):
        request = call()["configuration_write"]["skill_exposure_request"]
        row = next(
            row for row in call(request=request)["configuration_write"]["skill_exposure"] if row["state"]["name"] == "workspace-startup"
        )
        proposed = call(request=row[mode + "_request"])
        answer = proposed["configuration_write"]["authorization_request"]
        answer["arguments"]["answer"] = "authorize-write"
        return call(invocation=call(request=answer)["decision_packet"]["primary_action"])

    assert exposure("expose")["effect_outcome"]["status"] == "committed"
    request = next(r for r in read()["adoption_requests"] if r["arguments"]["mode"] == "remove")
    assert call(request=request)["configuration_write"]["status"] == "remove-owned-skill-exposures-first"
    assert exposure("remove")["effect_outcome"]["status"] == "committed"
    preserved = tmp_path / ".agentic-workspace/planning/execplans/retained.md"
    preserved.parent.mkdir(parents=True, exist_ok=True)
    preserved.write_text("Independent durable work")
    if host_declarations:
        request = next(r for r in read()["adoption_requests"] if r["arguments"]["mode"] == "remove")
        assert call(request=request)["configuration_write"]["status"] == "preserved-blocked"
        assert all((tmp_path / ref).read_bytes() == content for ref, content in preserved_state.items())
        return
    removed = call(invocation=action("remove"))
    assert removed["effect_outcome"]["status"] == "committed"
    assert not identity.exists()
    assert preserved.read_text() == "Independent durable work"
    assert "Preserve this text." in instructions.read_text()
    assert "agentic-workspace:workflow" not in instructions.read_text()
    # Deliberate re-adoption needs no removal tombstone or registry reset.
    assert call(invocation=action("adopt"))["effect_outcome"]["status"] == "committed"
    skill = tmp_path / ".agentic-workspace/skills/workspace-startup/SKILL.md"
    skill.write_text(skill.read_text() + "\nUser edits\n")
    removal = next(r for r in read()["adoption_requests"] if r["arguments"]["mode"] == "remove")
    blocked = call(request=removal)["configuration_write"]
    assert blocked["status"] == "preserved-blocked"
    assert any("edited or unowned" in b for b in blocked["repository_adoption"]["blockers"])
    assert skill.read_text().endswith("User edits\n")


def test_managed_fence_boundary_refresh_and_removal(tmp_path, shared_core_binary, native_cli):
    subprocess.run(["git", "init", "-q", str(tmp_path)], check=True)
    context = {"target": str(tmp_path), "task": "Refresh the managed skill pointer"}
    instructions = tmp_path / "AGENTS.md"
    start = b"<!-- agentic-workspace:workflow:start -->"
    end = b"<!-- agentic-workspace:workflow:end -->"
    prefix = "# Repository café\r\nKeep whitespace.  \n".encode()
    suffix = b"\r\n\r\nKeep this suffix without a final newline."
    canonical = (
        start
        + b"\nBefore repository work in each new or resumed context, you must follow `.agentic-workspace/skills/workspace-startup/SKILL.md`. "
        b"If native skill discovery is unavailable, read that file directly.\n" + end
    )

    def call(**extra):
        return consume("native", shared_core_binary, native_cli, {**context, **extra}, host_path=os.environ["PATH"])

    def apply(mode):
        discovery = call(request=call()["configuration_write"]["repository_adoption_request"])["configuration_write"]
        request = next(r for r in discovery["adoption_requests"] if r["arguments"]["mode"] == mode)
        proposed = call(request=request)
        answer = next(
            d for d in proposed["decision_packet"]["pending_consequences"]["decisions"] if d["id"] == "repository-adoption-authorization"
        )["response_request"]
        answer["arguments"]["answer"] = "authorize-write"
        assert call(invocation=call(request=answer)["decision_packet"]["primary_action"])["effect_outcome"]["status"] == "committed"

    # Marker custody replaces old entry wording and unknown interior text alike,
    # both before adoption and on later refreshes; surrounding policy is untouched.
    soft_bootstrap = (
        b"\nUse `.agentic-workspace/skills/workspace-startup/SKILL.md` for repository procedure; "
        b"if native skill discovery is unavailable, read it directly.\n"
    )
    prior_mandatory = (
        b"\nFor repository work, you must follow `.agentic-workspace/skills/workspace-startup/SKILL.md`. "
        b"If native skill discovery is unavailable, read that file directly.\n"
    )
    for interior in (soft_bootstrap, prior_mandatory, b"", b"arbitrary package-owned text", "\r\n# Unknown procedure\r\n秘密\n".encode()):
        instructions.write_bytes(prefix + start + interior + end + suffix)
        apply("adopt")
        assert instructions.read_bytes() == prefix + canonical + suffix
    skill_path = ".agentic-workspace/skills/workspace-startup/SKILL.md"
    skill = (tmp_path / skill_path).read_bytes()
    assert skill == (ROOT / skill_path).read_bytes()

    malformed = (start, end, end + start, start + start + end, start + end + end, start + end + start + end)
    for block in malformed:
        before = prefix + block + suffix
        instructions.write_bytes(before)
        with pytest.raises(AssertionError, match="conflicting managed fence"):
            call(request=call()["configuration_write"]["repository_adoption_request"])
        assert instructions.read_bytes() == before

    # Removal uses the same ownership boundary, without an interior preimage.
    instructions.write_bytes(prefix + start + b"\nAnother unknown interior\n" + end + suffix)
    apply("remove")
    assert instructions.read_bytes() == prefix + suffix
