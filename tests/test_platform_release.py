"""Complete native inventory and compiler-free consumer admission boundaries."""

import json
import os
import shutil
import subprocess
import sys
import zipfile
from pathlib import Path

import pytest

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "src/tooling/release"))
import platform_release as release  # noqa: E402


@pytest.mark.parametrize(
    "system,machine,target",
    [
        ("Windows", "ARM64", "aarch64-pc-windows-msvc"),
        ("Windows", "AMD64", "x86_64-pc-windows-msvc"),
        ("Darwin", "arm64", "aarch64-apple-darwin"),
        ("Darwin", "x86_64", "x86_64-apple-darwin"),
        ("Linux", "aarch64", "aarch64-unknown-linux-gnu"),
        ("Linux", "x86_64", "x86_64-unknown-linux-gnu"),
    ],
)
def test_host_selects_its_native_release_target(monkeypatch, system, machine, target):
    monkeypatch.setattr(release.platform, "system", lambda: system)
    monkeypatch.setattr(release.platform, "machine", lambda: machine)
    assert release.current_platform()["target"] == target


@pytest.fixture
def inventory(tmp_path):
    rows = []
    for platform in release.platforms():
        row = dict(platform)
        for key, suffix in (("wheel", ".whl"), ("native_archive", ".zip")):
            path = tmp_path / (platform["target"] + suffix)
            path.write_bytes(path.name.encode())
            row[key] = release.asset(path)
        rows.append(row)
    npm = tmp_path / "universal.tgz"
    npm.write_bytes(b"all platforms")
    data = {
        "kind": "agentic-workspace/platform-release/v1",
        "version": "1.0.0rc3",
        "source_commit": "a" * 40,
        "platforms": rows,
        "npm": release.asset(npm),
    }
    (tmp_path / release.MANIFEST).write_text(json.dumps(data))
    for row in rows:
        (tmp_path / f"platform-consumer-{row['target']}.json").write_text(
            json.dumps(
                {
                    "kind": "agentic-workspace/platform-consumer/v1",
                    "status": "passed",
                    "target": row["target"],
                    "source_commit": data["source_commit"],
                    "inventory_sha256": release.digest(tmp_path / release.MANIFEST),
                    "rust_available": False,
                    "checks": ["uv-sync", "npm-local-install", "installed-first-contact"],
                }
            )
        )
    return tmp_path, data


@pytest.mark.skipif(os.name == "nt", reason="POSIX shared executable directory")
def test_smoke_isolates_consumer_tools_from_colocated_rust(inventory, monkeypatch):
    import first_contact

    root, data = inventory
    prefix_bin = root / "shared-bin"
    prefix_bin.mkdir()
    required_tools = ("git", "node", "npm", "uv")
    for name in (*required_tools, "cargo", "rustc"):
        tool = prefix_bin / name
        tool.touch(mode=0o755)
    monkeypatch.setenv("PATH", str(prefix_bin))

    target = release.current_platform()["target"]
    row = next(item for item in data["platforms"] if item["target"] == target)
    archive_path = root / row["native_archive"]["asset"]
    with zipfile.ZipFile(archive_path, "w") as archive:
        archive.writestr("agentic-workspace", "")
    row["native_archive"] = release.asset(archive_path)
    (root / release.MANIFEST).write_text(json.dumps(data))

    def check_path(env):
        for name in required_tools:
            assert Path(shutil.which(name, path=env["PATH"])).samefile(prefix_bin / name)
        assert not shutil.which("cargo", path=env["PATH"])
        assert not shutil.which("rustc", path=env["PATH"])

    monkeypatch.setattr(release, "run", lambda args, *, cwd, env: check_path(env))
    monkeypatch.setattr(first_contact, "journey", lambda command, repo, env: check_path(env))
    receipt = root / f"platform-consumer-{target}.json"
    expected = json.loads(receipt.read_text())
    expected["inventory_sha256"] = release.digest(root / release.MANIFEST)
    receipt.unlink()
    release.smoke(root, receipt)
    assert json.loads(receipt.read_text()) == expected


@pytest.mark.parametrize(
    "failure",
    [
        None,
        "missing-platform",
        "duplicate-platform",
        "wrong-target",
        "wheel-drift",
        "npm-drift",
        "missing-proof",
        "stale-proof",
        "compiler-present",
        "extra-artifact",
    ],
)
def test_publication_requires_complete_exact_platforms_and_compiler_free_proof(inventory, failure):
    from tests import native_artifact_consumers

    root, data = inventory
    row = data["platforms"][0]
    receipt_path = root / f"platform-consumer-{row['target']}.json"
    if failure in {"missing-platform", "duplicate-platform", "wrong-target"}:
        if failure == "missing-platform":
            data["platforms"].pop()
        elif failure == "duplicate-platform":
            data["platforms"][-1] = row
        else:
            row["node_arch"] = "wrong"
        (root / release.MANIFEST).write_text(json.dumps(data))
    elif failure in {"wheel-drift", "npm-drift"}:
        item = row["wheel"] if failure == "wheel-drift" else data["npm"]
        (root / item["asset"]).write_bytes(b"changed")
    elif failure == "missing-proof":
        receipt_path.unlink()
    elif failure == "extra-artifact":
        (root / "unadmitted.whl").write_bytes(b"unadmitted")
    elif failure in {"stale-proof", "compiler-present"}:
        receipt = json.loads(receipt_path.read_text())
        receipt["inventory_sha256" if failure == "stale-proof" else "rust_available"] = "old" if failure == "stale-proof" else True
        receipt_path.write_text(json.dumps(receipt))
    if failure:
        with pytest.raises((ValueError, OSError)):
            release.verify_consumers(root)
        if failure not in {"missing-proof", "stale-proof", "compiler-present"}:
            with pytest.raises((ValueError, OSError)):
                native_artifact_consumers.artifacts(root)
    else:
        assert len(release.verify_consumers(root)["platforms"]) == 6
        selected = next(row for row in data["platforms"] if row["target"] == release.current_platform()["target"])
        assert native_artifact_consumers.artifacts(root) == tuple(
            (root / item["asset"]).resolve() for item in (selected["wheel"], data["npm"], selected["native_archive"])
        )
        subprocess.run(
            [
                sys.executable,
                "-I",
                "-c",
                "import sys; from pathlib import Path; sys.path.insert(0, sys.argv[1]); "
                "import native_artifact_consumers; native_artifact_consumers.artifacts(Path(sys.argv[2]))",
                str(ROOT / "tests"),
                str(root),
            ],
            check=True,
            capture_output=True,
            text=True,
        )


def test_platform_receipts_do_not_change_when_manifest_is_extended(inventory):
    root, data = inventory
    install = root / "distribution-install-readiness.json"
    redistribution = root / "redistributable-package-readiness.json"
    install.write_text('{"status":"passed"}')
    redistribution.write_text('{"artifacts":[],"artifact_count":0}')
    release.update_receipts(root, "v1.0.0-rc.3")
    before = install.read_bytes(), redistribution.read_bytes()
    release.update_receipts(root, "v1.0.0-rc.3")
    assert before == (install.read_bytes(), redistribution.read_bytes())
    assert len(json.loads(install.read_text())["platforms"]) == 6
    assert json.loads(redistribution.read_text())["artifact_count"] == 12


@pytest.mark.parametrize("target,minimum", [("x86_64-apple-darwin", "15.0"), ("aarch64-apple-darwin", "14.0")])
def test_macos_builds_use_declared_minimum_even_with_ambient_override(monkeypatch, target, minimum):
    import native_toolchain

    row = next(row for row in release.platforms() if row["target"] == target)
    assert row["macos_deployment_target"] == minimum
    monkeypatch.setenv("MACOSX_DEPLOYMENT_TARGET", "99.0")
    env = native_toolchain.build_environment({"macos_deployment_target": row["macos_deployment_target"]})
    assert env["MACOSX_DEPLOYMENT_TARGET"] == minimum


def test_macos_support_policy_is_bound_by_inventory(inventory):
    root, data = inventory
    row = next(row for row in data["platforms"] if row["node_platform"] == "darwin")
    row["macos_deployment_target"] = "11.0"
    (root / release.MANIFEST).write_text(json.dumps(data))
    with pytest.raises(ValueError, match="Platform declaration mismatch"):
        release.load(root)


def test_entry_archive_uses_existing_release_inventory_and_identity(inventory, tmp_path):
    import zipfile

    import stage_skill_entry

    root, data = inventory
    archive = stage_skill_entry.stage(root, "1.0.0-rc.3")
    data["skill_entry"] = release.asset(archive)
    (root / release.MANIFEST).write_text(json.dumps(data))
    assert release.load(root)["skill_entry"] == release.asset(archive)
    assert data["skill_entry"] in release.entries(data)
    with zipfile.ZipFile(archive) as bundle:
        for name in ["plugin.json", ".claude-plugin/plugin.json"]:
            manifest = json.loads(bundle.read(f"plugins/agentic-workspace-entry/{name}"))
            assert manifest["version"] == "1.0.0-rc.3"
        marketplace = json.loads(bundle.read(".claude-plugin/marketplace.json"))
        assert marketplace["plugins"][0]["version"] == "1.0.0-rc.3"
        assert bundle.read("plugins/agentic-workspace-entry/skills/agentic-workspace-entry/SKILL.md") == (
            ROOT / "src/adapters/skill-entry/SKILL.md"
        ).read_bytes().replace(b"\r\n", b"\n")
    archive.write_bytes(b"changed entry")
    with pytest.raises(ValueError, match="Skill entry artifact digest"):
        release.load(root)
