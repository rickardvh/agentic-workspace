"""Current source judgments use Verification, without a documentation workflow."""

from __future__ import annotations

import copy
import hashlib
import json
import os
import shutil
import subprocess
from pathlib import Path

import pytest
from tests.native_planning_fixtures import fixture_source
from tests.test_native_public_cli import consume
from tests.test_native_public_cli import native_cli as native_cli


def repository(root: Path) -> dict:
    instruction = root / ".agentic-workspace/instructions/feature.md"
    instruction.parent.mkdir(parents=True)
    instruction.write_text("---\npaths: [src/**]\nread: [docs/context.md]\nreconcile: [docs/guide.md]\n---\nKeep the guide consistent.\n")
    (root / "docs").mkdir()
    (root / "docs/guide.md").write_text("The existing feature behavior.\n")
    (root / "docs/context.md").write_text("Context is not a reconciliation obligation.\n")
    (root / "src").mkdir()
    (root / "src/feature.txt").write_text("feature behavior\n")
    for args in (
        ["init", "-q"],
        ["add", "."],
        ["-c", "user.name=Fixture", "-c", "user.email=fixture@example.invalid", "commit", "-qm", "source authority"],
    ):
        subprocess.run(["git", "-C", str(root), *args], check=True, capture_output=True)
    pin = subprocess.check_output(["git", "-C", str(root), "rev-parse", "HEAD"], text=True).strip()
    (root / ".agentic-workspace/config.toml").write_text(f'[assurance]\ninstruction_revision="{pin}"\n')
    return {"target": str(root), "task": "Complete the feature change", "changed": ["src/feature.txt"]}


@pytest.mark.parametrize("route", ["full", "reference", "delegated"])
def test_two_source_confirmation_exposes_exact_request_and_publishes(tmp_path, shared_core_binary, native_cli, route):
    from tests.test_native_public_cli import pin_instructions

    context = repository(tmp_path)
    instruction = tmp_path / ".agentic-workspace/instructions/feature.md"
    instruction.write_text(instruction.read_text().replace("reconcile: [docs/guide.md]", "reconcile: [docs/guide.md, docs/second.md]"))
    (tmp_path / "docs/second.md").write_text("A second canonical source.\n")
    subprocess.run(["git", "-C", str(tmp_path), "add", "docs/second.md"], check=True, capture_output=True)
    pin_instructions(tmp_path)
    if route == "delegated":
        config = tmp_path / ".agentic-workspace/config.toml"
        config.write_text(
            config.read_text()
            + '\ndecision_delegations=[{owner="verification",scope=["path:docs/guide.md","path:docs/second.md","path:src/feature.txt"]}]\n'
        )

    def call(extra=None):
        return consume("native", shared_core_binary, native_cli, {**context, **(extra or {})}, host_path=os.environ["PATH"])

    material = call()["verification"]["source_reconciliation"]["requests"][0]
    material["arguments"]["judgments"] = {
        path: {"disposition": "reviewed-current", "reason": "Compared this canonical source with the current feature behavior."}
        for path in ("docs/guide.md", "docs/second.md")
    }
    proposed = call({"request": material})
    if route == "delegated":
        ready = proposed
    else:
        owner = proposed["verification"]["source_reconciliation"]
        assert owner["status"] == "bounded-domain-judgment-required"
        question = next(q for q in proposed["decision_packet"]["pending_consequences"]["decisions"] if q["id"] == "source-reconciliation")
        exact = owner["confirmation_request"]
        assert exact == question["response_request"]
        assert exact["id"].startswith("answer:decision:")
        incomplete = copy.deepcopy(material)
        incomplete["arguments"] = {**exact["arguments"], "answer": "confirm"}
        with pytest.raises(AssertionError, match="source-reconciliation-request-shape"):
            call({"request": incomplete})
        stale = copy.deepcopy(exact)
        stale["arguments"].update(answer="confirm", proposal_revision="changed-proposal")
        with pytest.raises(AssertionError, match="source-reconciliation-stale"):
            call({"request": stale})
        deferred = copy.deepcopy(exact)
        deferred["arguments"]["answer"] = "defer"
        assert call({"request": deferred})["verification"]["source_reconciliation"]["status"] == "deferred"
        source = tmp_path / "docs/second.md"
        original = source.read_bytes()
        source.write_bytes(original + b"changed source")
        confirmed = copy.deepcopy(exact)
        confirmed["arguments"]["answer"] = "confirm"
        with pytest.raises(AssertionError, match="source-reconciliation-stale"):
            call({"request": confirmed})
        assert not (tmp_path / ".agentic-workspace/proof/receipts").exists()
        source.write_bytes(original)
        if route == "full":
            ready = call({"request": confirmed})
        else:
            carried = call({"request": material, "projection": "carried"})
            packet = carried["view"]["decision_packet"]
            question = next(
                q
                for q in [packet["decision_request"], *packet["pending_consequences"]["decisions"]]
                if q and q["id"] == "source-reconciliation"
            )
            ready = consume(
                "native",
                shared_core_binary,
                native_cli,
                {"request": carried["carriage"], "reference": question["reference"], "answer": "confirm"},
                host_path=os.environ["PATH"],
            )
    action = ready["decision_packet"]["primary_action"]
    assert action["operation_id"] == "verification.record-source-reconciliation"
    first = call({"invocation": action})
    assert first["status"] == "applied"
    assert call({"invocation": action})["value"] == first["value"]
    owner = call()["verification"]["source_reconciliation"]
    assert owner["status"] == "current"
    assert set(owner["evidence"]["judgments"]) == {"docs/guide.md", "docs/second.md"}
    assert owner["evidence"]["completion_authority"] is False
    (tmp_path / "unrelated.txt").write_text("unrelated task material")
    assert call()["verification"]["source_reconciliation"]["status"] == "current"


@pytest.mark.parametrize("surface", ["native", "json", "python", "typescript"])
@pytest.mark.parametrize("disposition", ["updated", "reviewed-current"])
def test_exact_source_judgment_is_retained_and_selectively_stales(tmp_path, shared_core_binary, native_cli, surface, disposition):
    context = repository(tmp_path)

    def call(extra=None):
        return consume(surface, shared_core_binary, native_cli, {**context, **(extra or {})}, host_path=os.environ["PATH"])

    initial = call()
    reconciliation = initial["verification"]["source_reconciliation"]
    assert reconciliation["status"] == "judgment-material-required"
    assert reconciliation["obligations"] == ["docs/guide.md"]
    assert initial["instructions"]["sources"][0]["read"] == ["docs/context.md"]
    request = reconciliation["requests"][0]
    request["arguments"]["judgments"] = {
        "docs/guide.md": {"disposition": disposition, "reason": "Checked the guide against the exact feature behavior."}
    }
    proposed = call({"request": request})
    decision = proposed["decision_packet"]["pending_consequences"]["decisions"][0]
    assert decision["resolution"] == "bounded-domain-answer"
    assert decision.get("human_context") is None
    request = decision["response_request"]
    request["arguments"]["answer"] = "confirm"
    ready = call({"request": request})
    action = ready["decision_packet"]["primary_action"]
    assert action["operation_id"] == "verification.record-source-reconciliation"
    before = (tmp_path / "docs/guide.md").read_bytes()
    result = call({"invocation": action})
    assert result["status"] == "applied", result
    current = call()["verification"]["source_reconciliation"]
    assert current["status"] == "current", current
    assert current["evidence"]["authority_basis"]["kind"] == "exact-bounded-domain-judgment"
    assert current["evidence"]["authority_basis"]["human_authorization"] is False
    assert current["evidence"]["authority_basis"]["identity_authentication"] == "not-claimed"
    assert (tmp_path / "docs/guide.md").read_bytes() == before
    assert not (tmp_path / ".agentic-workspace/planning").exists()
    (tmp_path / "docs/unrelated.md").write_text("unrelated")
    assert call()["verification"]["source_reconciliation"]["status"] == "current"
    # New relevant work during an opaque interval is absent from `changed`.
    (tmp_path / "src/new.txt").write_text("new behavior")
    assert call()["verification"]["source_reconciliation"]["status"] == "judgment-material-required"
    with pytest.raises(AssertionError, match="stale or differs"):
        call({"request": request})


def test_source_judgment_rejects_forged_labels_and_missing_sources(tmp_path, shared_core_binary, native_cli):
    context = repository(tmp_path)

    def call(extra=None):
        return consume("json", shared_core_binary, native_cli, {**context, **(extra or {})}, host_path=os.environ["PATH"])

    issued = call()["verification"]["source_reconciliation"]["requests"][0]
    answered = copy.deepcopy(issued)
    answered["arguments"]["judgments"] = {"docs/guide.md": {"disposition": "reviewed-current", "reason": "Checked."}}
    for field in ("actor", "authority", "provenance"):
        forged = copy.deepcopy(answered)
        forged["arguments"][field] = "trusted-human"
        with pytest.raises(AssertionError):
            call({"request": forged})
    (tmp_path / "docs/guide.md").unlink()
    assert call()["verification"]["source_reconciliation"]["status"] == "source-admission-required"


@pytest.mark.parametrize("reference", ["docs/guide.md", "src/feature.txt"])
@pytest.mark.parametrize("size", [1_048_575, 1_048_577])
def test_large_regular_sources_reconcile_by_reference_and_stale_on_byte_change(tmp_path, shared_core_binary, native_cli, reference, size):
    context = repository(tmp_path)
    source = tmp_path / reference
    content = b"x" * size
    source.write_bytes(content)

    def call(extra=None):
        return consume("json", shared_core_binary, native_cli, {**context, **(extra or {})})

    initial = call()
    relation = initial["verification"]["source_reconciliation"]
    assert relation["status"] == "judgment-material-required"
    revision = "sha256:" + hashlib.sha256(content).hexdigest()
    observations = {**relation["proposal"]["sources"], **relation["proposal"]["work_postimages"]}
    assert observations[reference] == {"status": "present", "revision": revision, "bytes": size}
    assert content.decode() not in json.dumps(initial)
    material = call({"request": relation["material_request"]})["verification"]["source_reconciliation"]["material"]
    delivered = next(row for row in material if row["reference"] == reference)
    assert delivered["delivery"] == "inspect-by-reference"
    assert delivered["revision"] == revision and "text" not in delivered
    # Ordinary file inspection supplies semantic material; hashes never do.
    assert source.read_bytes() == content
    ready = call({"request": answer_for(call)})
    action = ready["decision_packet"]["primary_action"]
    assert call({"invocation": action})["status"] == "applied"
    assert call()["verification"]["source_reconciliation"]["status"] == "current"
    source.write_bytes(content[:-1] + b"y")
    assert call()["verification"]["source_reconciliation"]["status"] == "judgment-material-required"
    with pytest.raises(AssertionError, match="stale|changed|current"):
        call({"invocation": action})


def test_unavailable_source_is_scoped_and_preserves_unrelated_entry(tmp_path, shared_core_binary, native_cli):
    context = repository(tmp_path)
    source = tmp_path / "docs/guide.md"
    source.unlink()
    source.mkdir()
    current = consume("json", shared_core_binary, native_cli, context)
    relation = current["verification"]["source_reconciliation"]
    assert relation["status"] == "source-observation-required"
    assert relation["unavailable_sources"]["docs/guide.md"]["reason"] == "source-observation-not-regular"
    assert relation["requests"] == [] and relation["action"] is None
    assert current["planning"]["status"] == "direct"
    assert any(row["code"] == "source-relation-observation-unavailable" for row in current["decision_packet"]["blockers"])
    quiet = consume("json", shared_core_binary, native_cli, {**context, "changed": ["other/file.txt"]})
    assert quiet["verification"]["source_reconciliation"]["status"] == "not-required"
    assert not any(row["code"] == "source-relation-observation-unavailable" for row in quiet["decision_packet"]["blockers"])
    # A missing canonical source also blocks dependent proof with exact recovery.
    source.rmdir()
    missing = consume("json", shared_core_binary, native_cli, context)
    relation = missing["verification"]["source_reconciliation"]
    assert relation["status"] == "source-admission-required"
    assert relation["unavailable_sources"]["docs/guide.md"]["reason"] == "source-observation-missing"
    assert any(row["code"] == "source-relation-observation-unavailable" for row in missing["decision_packet"]["blockers"])
    # Independent empty-index custody transfer remains executable while source
    # proof is unavailable; a broad proof-effect blocker would prevent recovery.
    proof = tmp_path / ".agentic-workspace/proof/receipts"
    proof.mkdir(parents=True)
    (proof / "index.json").write_text(json.dumps({"kind": "agentic-workspace/trusted-producer-receipt-index/v1", "receipts": {}}))
    maintenance = consume("json", shared_core_binary, native_cli, context)["verification"]["retention"]["requests"][0]
    maintenance["arguments"]["reason"] = "Transfer the empty fixture proof index into current publication custody; no receipt is retired."
    ready = consume("json", shared_core_binary, native_cli, {**context, "request": maintenance})
    action = ready["decision_packet"]["primary_action"]
    assert action["operation_id"] == "verification.retire-receipts"
    assert consume("json", shared_core_binary, native_cli, {**context, "invocation": action})["status"] == "applied"
    # An available selected relation must not hide an unavailable peer relation.
    source.write_text("Current guide.\n")
    (tmp_path / "docs/unavailable.md").mkdir()
    second = tmp_path / ".agentic-workspace/instructions/second.md"
    second.write_text("---\npaths: [src/**]\ngoverned_by: [docs/unavailable.md]\n---\nA separate governed source.\n")
    subprocess.run(["git", "-C", str(tmp_path), "add", str(second)], check=True, capture_output=True)
    subprocess.run(
        [
            "git",
            "-C",
            str(tmp_path),
            "-c",
            "user.name=Fixture",
            "-c",
            "user.email=fixture@example.invalid",
            "commit",
            "-qm",
            "second source relation",
        ],
        check=True,
        capture_output=True,
    )
    pin = subprocess.check_output(["git", "-C", str(tmp_path), "rev-parse", "HEAD"], text=True).strip()
    (tmp_path / ".agentic-workspace/config.toml").write_text(f'[assurance]\ninstruction_revision="{pin}"\n')
    peers = consume("json", shared_core_binary, native_cli, context)
    relation = peers["verification"]["source_reconciliation"]
    assert relation["status"] == "judgment-material-required"
    assert any(row["status"] == "source-observation-required" for row in relation["relations"])
    assert any(row["code"] == "source-relation-observation-unavailable" for row in peers["decision_packet"]["blockers"])
    verification = tmp_path / ".agentic-workspace/verification/manifest.toml"
    verification.parent.mkdir()
    verification.write_text(
        'schema_version="agentic-workspace/verification-manifest/v1"\n[protocols.check]\napplies_to_paths=["src/**"]\n'
        '[proof_routes.check]\nprotocol_refs=["check"]\ncommands=["echo checked"]\n'
    )
    entry = consume("json", shared_core_binary, native_cli, context)
    request = entry["verification"]["execution_requests"][0]
    selected = consume("json", shared_core_binary, native_cli, {**context, "request": request})
    assert selected["decision_packet"]["primary_action"] is None
    blocker = next(row for row in selected["decision_packet"]["blockers"] if row["code"] == "source-relation-observation-unavailable")
    assert "effect:proof-execution" in blocker["affects"]


def test_new_instruction_source_invalidates_absent_obligation(tmp_path, shared_core_binary, native_cli):
    context = repository(tmp_path)
    context["changed"] = ["other/file.txt"]
    quiet = consume("json", shared_core_binary, native_cli, context)
    assert quiet["verification"]["source_reconciliation"]["status"] == "not-required"
    new = tmp_path / ".agentic-workspace/instructions/new.md"
    new.write_text("---\npaths: [other/**]\nreconcile: [docs/guide.md]\n---\nNew source requirement.\n")
    fresh = consume("json", shared_core_binary, native_cli, context)
    assert fresh["verification"]["source_reconciliation"]["status"] == "source-admission-required"
    assert fresh["verification"]["source_reconciliation"]["obligations"] == ["docs/guide.md"]


def answer_for(call):
    request = call()["verification"]["source_reconciliation"]["requests"][0]
    request["arguments"]["judgments"] = {
        source: {"disposition": "reviewed-current", "reason": "Checked exact resulting work and canonical source."}
        for source in call()["verification"]["source_reconciliation"]["obligations"]
    }
    proposed = call({"request": request})
    assert proposed["decision_packet"]["primary_action"] is None
    question = next(q for q in proposed["decision_packet"]["pending_consequences"]["decisions"] if q["id"] == "source-reconciliation")
    request = question["response_request"]
    request["arguments"]["answer"] = "confirm"
    return request


@pytest.mark.parametrize("drift", ["source", "dependency", "policy", "work", "instruction"])
def test_exact_answer_stales_before_publication(tmp_path, shared_core_binary, native_cli, drift):
    context = repository(tmp_path)

    def call(extra=None):
        return consume("json", shared_core_binary, native_cli, {**context, **(extra or {})})

    answer = answer_for(call)
    paths = {
        "source": "docs/guide.md",
        "dependency": "docs/context.md",
        "policy": ".agentic-workspace/config.toml",
        "work": "src/feature.txt",
        "instruction": ".agentic-workspace/instructions/feature.md",
    }
    path = tmp_path / paths[drift]
    path.write_text(path.read_text() + "\n# changed\n")
    if drift == "policy":
        # Comments preserve the answer; a matching delegation changes the
        # semantic authority and requires a fresh request.
        assert call({"request": answer})["decision_packet"]["primary_action"] is not None
        path.write_text(
            path.read_text() + '\ndecision_delegations=[{owner="verification",scope=["path:docs/guide.md","path:src/feature.txt"]}]\n'
        )
    if drift == "instruction":
        assert call()["verification"]["source_reconciliation"]["status"] == "source-admission-required"
    else:
        with pytest.raises(AssertionError):
            call({"request": answer})
    assert not (tmp_path / ".agentic-workspace/proof/receipts").exists()


@pytest.mark.parametrize("delegated", [False, True])
def test_retained_semantics_ignore_unrelated_policy_and_admission_transport(tmp_path, shared_core_binary, native_cli, delegated):
    context = repository(tmp_path)
    config = tmp_path / ".agentic-workspace/config.toml"
    grant = 'decision_delegations=[{owner="verification",scope=["path:docs/guide.md","path:src/feature.txt"]}]\n'
    if delegated:
        config.write_text(config.read_text() + grant)

    def call(extra=None):
        return consume("json", shared_core_binary, native_cli, {**context, **(extra or {})})

    if delegated:
        answer = call()["verification"]["source_reconciliation"]["requests"][0]
        answer["arguments"]["judgments"] = {"docs/guide.md": {"disposition": "reviewed-current", "reason": "Checked exact behavior."}}
    else:
        answer = answer_for(call)
    ready = call({"request": answer})
    semantics = ready["verification"]["source_reconciliation"]["proposal"]["assessment_semantics"]
    assert semantics["assessment_role"] == "untrusted-caller-proposal"
    assert semantics["decision_role"] == "confirm-exact-domain-assessment"
    assert semantics["scope"]["sources"] == ["docs/guide.md"]
    assert semantics["scope"]["work_references"] == ["src/feature.txt"]
    assert semantics["scope"]["publication_scope"] == "this-group-only"
    assert semantics["limits"] == {
        "identity_authentication": "not-claimed",
        "assessment_authorship": "not-authenticated",
        "personal_source_review": "not-attested",
        "semantic_truth": "judgment-not-mechanically-proven",
        "independent_review": "not-granted",
        "completion_authority": False,
    }
    if not delegated:
        nomination = call()["verification"]["source_reconciliation"]["requests"][0]
        nomination["arguments"]["judgments"] = answer["arguments"]["judgments"]
        pending = call({"request": nomination})["decision_packet"]["pending_consequences"]["decisions"][0]
        assert pending["material"]["assessment_semantics"] == semantics
        assert pending["material"]["judgments"] == answer["arguments"]["judgments"]
    action = ready["decision_packet"]["primary_action"]
    assert call({"invocation": action})["status"] == "applied"
    before = call()
    evidence = before["verification"]["source_reconciliation"]["evidence"]
    assert evidence["assessment_semantics"] == semantics
    assert evidence["judgments"] == answer["arguments"]["judgments"]
    assert evidence["completion_authority"] is False
    receipts = sorted((tmp_path / ".agentic-workspace/proof/receipts").glob("source-reconciliation-*.json"))

    # Checked-in evidence binds this checkout without retaining its machine path.
    for receipt in receipts:
        original = receipt.read_bytes()
        record = json.loads(original)
        assert record["invocation"]["arguments"]["target"] == "."
        assert record["custody"]["attempt"]["target"] == "."
        assert str(tmp_path).replace("\\", "\\\\") not in original.decode()
        record["target_revisions"]["/custody/attempt/target"] = "sha256:" + "0" * 64
        receipt.write_text(json.dumps(record), encoding="utf-8")
        with pytest.raises(AssertionError, match="different target"):
            call()
        receipt.write_bytes(original)
    assert call()["verification"]["source_reconciliation"]["status"] == "current"

    # An unrelated interpreted policy value must not stale accepted semantics.
    config.write_text(config.read_text() + '\n[workspace]\ncli_invoke="aw-current"\n')
    assert call()["verification"]["source_reconciliation"]["evidence"] == evidence

    # A different owner's restriction changes the aggregate action contract.
    unrelated = tmp_path / ".agentic-workspace/instructions/unrelated.md"
    unrelated.write_text("---\npaths: [other/**]\nprotect: [other/**]\n---\nUnrelated restriction.\n")
    subprocess.run(["git", "-C", str(tmp_path), "add", str(unrelated)], check=True, capture_output=True)
    subprocess.run(
        [
            "git",
            "-C",
            str(tmp_path),
            "-c",
            "user.name=Fixture",
            "-c",
            "user.email=fixture@example.invalid",
            "commit",
            "-qm",
            "unrelated owner",
        ],
        check=True,
        capture_output=True,
    )
    pin = subprocess.check_output(["git", "-C", str(tmp_path), "rev-parse", "HEAD"], text=True).strip()
    old_pin = config.read_text().split('instruction_revision="')[1].split('"')[0]
    config.write_text(config.read_text().replace(old_pin, pin))
    current = call()["verification"]["source_reconciliation"]
    assert current["status"] == "current"
    assert current["evidence"] == evidence
    assert sorted((tmp_path / ".agentic-workspace/proof/receipts").glob("source-reconciliation-*.json")) == receipts
    # Coverage is reusable, but an old publication envelope is not new authority.
    with pytest.raises(AssertionError):
        call({"request": answer})

    # New membership needs its own assessment, preserving the old exact grant.
    (tmp_path / "src/added.txt").write_text("new consumer")
    membership = call()["verification"]["source_reconciliation"]
    assert membership["coverage"]["accepted"] == 1
    assert membership["coverage"]["pending"] == 1
    nomination = membership["requests"][0]
    nomination["arguments"]["judgments"] = {"docs/guide.md": {"disposition": "reviewed-current", "reason": "Checked the new consumer."}}
    proposed = call({"request": nomination})
    assert proposed["verification"]["source_reconciliation"]["status"] == "bounded-domain-judgment-required"
    next_action = call({"request": answer_for(call)})["decision_packet"]["primary_action"]
    assert call({"invocation": next_action})["status"] == "applied"
    assert call()["verification"]["source_reconciliation"]["coverage"]["accepted_groups"] == 2

    # Adding/removing the applicable grant changes semantic authority.
    text = config.read_text()
    config.write_text(text.replace(grant, "") if delegated else text.replace("[assurance]\n", "[assurance]\n" + grant))
    assert call()["verification"]["source_reconciliation"]["status"] == "judgment-material-required"
    assert call()["verification"]["source_reconciliation"]["coverage"]["accepted"] == 1

    # A receiving checkout needs its own judgment without erasing imported
    # immutable history or transferring the former checkout's publication grant.
    relocated = tmp_path.with_name(tmp_path.name + "-relocated")
    shutil.copytree(tmp_path, relocated)
    history = {path.relative_to(tmp_path): path.read_bytes() for path in receipts if path.exists()}

    def receiving_call(extra=None):
        return consume("json", shared_core_binary, native_cli, {**context, "target": str(relocated), **(extra or {})})

    pending = receiving_call()["verification"]["source_reconciliation"]
    assert pending["status"] == "judgment-material-required"
    assert pending["coverage"]["accepted"] == 0
    with pytest.raises(AssertionError):
        receiving_call({"invocation": action})
    fresh = receiving_call({"request": answer_for(receiving_call)})["decision_packet"]["primary_action"]
    assert receiving_call({"invocation": fresh})["status"] == "applied"
    assert receiving_call()["verification"]["source_reconciliation"]["status"] == "current"
    for path, original in history.items():
        assert (relocated / path).read_bytes() == original

    # A fresh checkout may reuse exactly the same canonical pathname. Git keeps
    # the published source/projection/receipts, but not ignored local custody.
    receiving_receipts = sorted((relocated / ".agentic-workspace/proof/receipts").glob("source-reconciliation-*.json"))
    imported = {path: path.read_bytes() for path in receiving_receipts}
    projection = next((relocated / ".agentic-workspace/proof/current").glob("source-reconciliation-*.json"))
    projection_before = projection.read_bytes()
    current_receipt = json.loads((relocated / fresh["arguments"]["receipt_ref"]).read_bytes())
    attempt_path = relocated / current_receipt["custody"]["attempt"]["path"]
    attempt_bytes = attempt_path.read_bytes()
    attempt_path.unlink()
    with pytest.raises(AssertionError):  # A remaining local result is uncertain custody, not an import.
        receiving_call()
    attempt_path.write_bytes(attempt_bytes)
    subprocess.run(
        ["git", "-C", str(relocated), "add", "src", ".agentic-workspace/config.toml", ".agentic-workspace/proof"],
        check=True,
        capture_output=True,
    )
    subprocess.run(
        [
            "git",
            "-C",
            str(relocated),
            "-c",
            "user.name=Fixture",
            "-c",
            "user.email=fixture@example.invalid",
            "commit",
            "-qm",
            "shared assessment",
        ],
        check=True,
        capture_output=True,
    )
    prior_checkout = relocated.with_name(relocated.name + "-prior")
    relocated.rename(prior_checkout)
    subprocess.run(["git", "clone", "-q", "--no-hardlinks", str(prior_checkout), str(relocated)], check=True, capture_output=True)
    assert not (relocated / ".agentic-workspace/local").exists()
    # Git checkout may apply this host's line-ending policy. Publication must
    # preserve the actual receiving bytes, independently of that transformation.
    source_before = (relocated / "src/feature.txt").read_bytes()
    same_path = receiving_call()["verification"]["source_reconciliation"]
    assert same_path["status"] == "judgment-material-required"
    assert same_path["coverage"]["accepted"] == 0
    assert projection.read_bytes() == projection_before
    with pytest.raises(AssertionError):
        receiving_call({"invocation": fresh})
    replacement = receiving_call({"request": answer_for(receiving_call)})["decision_packet"]["primary_action"]
    assert replacement["arguments"]["receipt_ref"] != fresh["arguments"]["receipt_ref"]
    assert receiving_call({"invocation": replacement})["status"] == "applied"
    assert receiving_call()["verification"]["source_reconciliation"]["status"] == "current"
    assert (relocated / "src/feature.txt").read_bytes() == source_before
    for path, original in imported.items():
        assert path.read_bytes() == original


@pytest.mark.parametrize("stage", ["receipt", "temporary", "superseded"])
def test_interrupted_publication_recovers_exact_owner_answer(tmp_path, shared_core_binary, native_cli, stage):
    import json

    context = repository(tmp_path)

    def call(extra=None):
        return consume("json", shared_core_binary, native_cli, {**context, **(extra or {})})

    old_receipt = None
    old_bytes = None
    if stage == "superseded":
        first = call({"request": answer_for(call)})["decision_packet"]["primary_action"]
        call({"invocation": first})
        old_receipt = tmp_path / first["arguments"]["receipt_ref"]
        old_bytes = old_receipt.read_bytes()
        (tmp_path / "src/feature.txt").write_text("new behavior", encoding="utf-8")
    answer = answer_for(call)
    action = call({"request": answer})["decision_packet"]["primary_action"]
    done = call({"invocation": action})
    receipt = tmp_path / action["arguments"]["receipt_ref"]
    before = receipt.read_bytes()
    (tmp_path / done["custody"]["committed"]["path"]).unlink()
    if old_receipt is not None:
        assert not old_receipt.exists()
        old_receipt.write_bytes(old_bytes)  # Exact preimage before superseded deletion.
    if stage == "temporary":
        receipt.rename(str(receipt) + ".tmp")
    recovered = call()
    assert recovered["verification"]["source_reconciliation"]["status"] == "publication-required"
    retry = recovered["decision_packet"]["primary_action"]
    assert retry == action
    call({"invocation": retry})
    assert receipt.read_bytes() == before
    if old_receipt is not None:
        assert not old_receipt.exists()
    assert call()["verification"]["source_reconciliation"]["status"] == "current"
    assert json.loads(before)["value"]["authority_basis"]["kind"] == "exact-bounded-domain-judgment"


def test_defer_and_changed_proposal_do_not_publish(tmp_path, shared_core_binary, native_cli):
    context = repository(tmp_path)

    def call(extra=None):
        return consume("json", shared_core_binary, native_cli, {**context, **(extra or {})})

    answer = answer_for(call)
    forged = copy.deepcopy(answer)
    forged["arguments"]["judgments"]["docs/guide.md"]["reason"] = "Different decision"
    with pytest.raises(AssertionError):
        call({"request": forged})
    answer["arguments"]["answer"] = "defer"
    result = call({"request": answer})
    assert result["verification"]["source_reconciliation"]["status"] == "deferred"
    assert result["decision_packet"]["primary_action"] is None
    assert not (tmp_path / ".agentic-workspace/proof/receipts").exists()


def test_non_document_source_and_duplicate_instruction(tmp_path, shared_core_binary, native_cli):
    context = repository(tmp_path)
    instruction = tmp_path / ".agentic-workspace/instructions/feature.md"
    instruction.write_text(instruction.read_text().replace("docs/guide.md", "contracts/format.json"))
    (instruction.parent / "duplicate.md").write_bytes(instruction.read_bytes())
    (tmp_path / "contracts").mkdir()
    (tmp_path / "contracts/format.json").write_text('{"format":1}')
    subprocess.run(["git", "-C", str(tmp_path), "add", "."], check=True)
    subprocess.run(
        ["git", "-C", str(tmp_path), "-c", "user.name=Fixture", "-c", "user.email=fixture@example.invalid", "commit", "-qm", "contract"],
        check=True,
    )
    pin = subprocess.check_output(["git", "-C", str(tmp_path), "rev-parse", "HEAD"], text=True).strip()
    (tmp_path / ".agentic-workspace/config.toml").write_text(f'[assurance]\ninstruction_revision="{pin}"\n')

    def call(extra=None):
        return consume("json", shared_core_binary, native_cli, {**context, **(extra or {})})

    assert call()["verification"]["source_reconciliation"]["obligations"] == ["contracts/format.json"]
    answer = answer_for(call)
    call({"invocation": call({"request": answer})["decision_packet"]["primary_action"]})
    assert call()["verification"]["source_reconciliation"]["status"] == "current"
    assert (tmp_path / "contracts/format.json").read_text() == '{"format":1}'


def test_planning_reentry_preserves_pending_obligation(tmp_path, shared_core_binary, native_cli):
    import json

    context = repository(tmp_path)
    ref = Path(".agentic-workspace/planning/execplans/v1-contraction-2983-2990.plan.json")
    plan = tmp_path / ref
    plan.parent.mkdir(parents=True)
    plan.write_bytes(fixture_source(ref).read_bytes())
    original = json.loads(plan.read_bytes())
    (plan.parent.parent / "state.toml").write_text(
        f'[[active.execplans]]\nid="{original["id"]}"\npath="{ref.as_posix()}"\nstatus="active"\n'
    )

    def call(extra=None):
        return consume("json", shared_core_binary, native_cli, {**context, **(extra or {})})

    first = call()
    continuation = first["planning"]["selection_requests"][0]
    selected = call({"request": continuation})
    assert selected["planning"]["source_reconciliation"]["obligations"] == ["docs/guide.md"]
    action = selected["decision_packet"]["primary_action"]
    call({"invocation": action})
    fresh = call()
    assert fresh["planning"]["source_reconciliation"]["obligations"] == ["docs/guide.md"]
    assert fresh["planning"]["source_reconciliation"]["status"] == "judgment-material-required"
    assert plan.read_bytes() == fixture_source(ref).read_bytes()


def test_protected_receipt_destination_never_publishes(tmp_path, shared_core_binary, native_cli):
    context = repository(tmp_path)
    instruction = tmp_path / ".agentic-workspace/instructions/feature.md"
    instruction.write_text(instruction.read_text().replace("read:", "protect: [.agentic-workspace/proof/**]\nread:"))
    subprocess.run(["git", "-C", str(tmp_path), "add", "."], check=True)
    subprocess.run(
        ["git", "-C", str(tmp_path), "-c", "user.name=Fixture", "-c", "user.email=fixture@example.invalid", "commit", "-qm", "protection"],
        check=True,
    )
    pin = subprocess.check_output(["git", "-C", str(tmp_path), "rev-parse", "HEAD"], text=True).strip()
    (tmp_path / ".agentic-workspace/config.toml").write_text(f'[assurance]\ninstruction_revision="{pin}"\n')

    def call(extra=None):
        return consume("json", shared_core_binary, native_cli, {**context, **(extra or {})})

    answer = answer_for(call)
    ready = call({"request": answer})
    assert ready["decision_packet"]["primary_action"] is None
    assert any("protected-proof-write" in b["code"] for b in ready["decision_packet"]["blockers"])
    assert not (tmp_path / ".agentic-workspace/proof/receipts").exists()


def test_global_reconciliation_observes_opaque_new_work(tmp_path, shared_core_binary, native_cli):
    context = repository(tmp_path)
    instruction = tmp_path / ".agentic-workspace/instructions/feature.md"
    instruction.write_text(instruction.read_text().replace("paths: [src/**]\n", ""))
    subprocess.run(["git", "-C", str(tmp_path), "add", "."], check=True)
    subprocess.run(
        ["git", "-C", str(tmp_path), "-c", "user.name=Fixture", "-c", "user.email=fixture@example.invalid", "commit", "-qm", "global"],
        check=True,
    )
    pin = subprocess.check_output(["git", "-C", str(tmp_path), "rev-parse", "HEAD"], text=True).strip()
    (tmp_path / ".agentic-workspace/config.toml").write_text(f'[assurance]\ninstruction_revision="{pin}"\n')

    def call(extra=None):
        return consume("json", shared_core_binary, native_cli, {**context, **(extra or {})})

    answer = answer_for(call)
    call({"invocation": call({"request": answer})["decision_packet"]["primary_action"]})
    assert call()["verification"]["source_reconciliation"]["status"] == "current"
    (tmp_path / "new-behavior.txt").write_text("Not listed by the caller")
    assert call()["verification"]["source_reconciliation"]["status"] == "judgment-material-required"


def test_linked_scope_cannot_supply_currentness(tmp_path, shared_core_binary, native_cli):
    context = repository(tmp_path)
    source = tmp_path / "src"
    moved = tmp_path / "real-src"
    source.rename(moved)
    if os.name == "nt":
        subprocess.run(["cmd", "/c", "mklink", "/J", str(source), str(moved)], check=True, capture_output=True)
    else:
        source.symlink_to(moved, target_is_directory=True)
    fresh = consume("json", shared_core_binary, native_cli, context)
    assert fresh["verification"]["source_reconciliation"]["status"] == "scope-observation-required"
    assert fresh["decision_packet"]["primary_action"] is None


def test_unknown_receipt_is_preserved_without_claim_authority(tmp_path, shared_core_binary, native_cli):
    context = repository(tmp_path)

    def call(extra=None):
        return consume("json", shared_core_binary, native_cli, {**context, **(extra or {})})

    answer = answer_for(call)
    action = call({"request": answer})["decision_packet"]["primary_action"]
    receipt = tmp_path / action["arguments"]["receipt_ref"]
    receipt.parent.mkdir(parents=True)
    receipt.write_text('{"value":{"authority_basis":"trusted-human"}}')
    before = receipt.read_bytes()
    fresh = call()
    assert fresh["verification"]["source_reconciliation"]["status"] == "publication-review-required"
    assert fresh["decision_packet"]["primary_action"] is None
    with pytest.raises(AssertionError):
        call({"invocation": action})
    assert receipt.read_bytes() == before


def test_escaped_receipt_budget_rejects_before_admission(tmp_path, shared_core_binary, native_cli):
    context = repository(tmp_path)
    instruction = tmp_path / ".agentic-workspace/instructions/feature.md"
    refs = [f"docs/guide-{i}.md" for i in range(16)]
    for ref in refs:
        (tmp_path / ref).write_text("Canonical source")
    instruction.write_text(instruction.read_text().replace("docs/guide.md", ", ".join(refs)))
    subprocess.run(["git", "-C", str(tmp_path), "add", "."], check=True)
    subprocess.run(
        [
            "git",
            "-C",
            str(tmp_path),
            "-c",
            "user.name=Fixture",
            "-c",
            "user.email=fixture@example.invalid",
            "commit",
            "-qm",
            "bounded sources",
        ],
        check=True,
    )
    pin = subprocess.check_output(["git", "-C", str(tmp_path), "rev-parse", "HEAD"], text=True).strip()
    (tmp_path / ".agentic-workspace/config.toml").write_text(f'[assurance]\ninstruction_revision="{pin}"\n')

    def call(extra=None):
        return consume("json", shared_core_binary, native_cli, {**context, **(extra or {})})

    request = call()["verification"]["source_reconciliation"]["requests"][0]
    request["arguments"]["judgments"] = {ref: {"disposition": "reviewed-current", "reason": "\u0001" * 4096} for ref in refs}
    proposed = call({"request": request})
    answer = proposed["decision_packet"]["pending_consequences"]["decisions"][0]["response_request"]
    answer["arguments"]["answer"] = "confirm"
    action = call({"request": answer})["decision_packet"]["primary_action"]
    with pytest.raises(AssertionError, match="bounded recovery size"):
        call({"invocation": action})
    assert not (tmp_path / ".agentic-workspace/local/effects").exists()
    assert not (tmp_path / ".agentic-workspace/proof/receipts").exists()


def test_grouped_coverage_resumes_with_exact_membership_and_selective_drift(tmp_path, shared_core_binary, native_cli):
    context = repository(tmp_path)
    for index in range(270):
        (tmp_path / f"src/item-{index:03}.txt").write_text("unchanged consumer")

    def call(extra=None):
        return consume("json", shared_core_binary, native_cli, {**context, **(extra or {})})

    material_request = call()["verification"]["source_reconciliation"]["material_request"]
    material = call({"request": material_request})["verification"]["source_reconciliation"]["material"]
    assert 1 <= len(material) <= 16
    assert all(row["text"] and row["revision"] for row in material)
    for group in range(5):
        owner = call()["verification"]["source_reconciliation"]
        assert owner["coverage"]["total"] == 271
        assert owner["coverage"]["accepted"] == group * 64
        assert len(owner["proposal"]["work_postimages"]) <= 64
        answer = answer_for(call)
        action = call({"request": answer})["decision_packet"]["primary_action"]
        assert call({"invocation": action})["status"] == "applied"
        repeated = call({"request": answer})["verification"]["source_reconciliation"]
        assert repeated["status"] == ("partial" if group < 4 else "current")
        # Fresh process and different task cannot erase repository-level coverage.
        context["task"] = f"Continue exact source consistency group {group}"
    owner = call()["verification"]["source_reconciliation"]
    assert owner["status"] == "current"
    assert owner["coverage"]["accepted"] == 271
    assert owner["coverage"]["accepted_groups"] == 5
    # Selecting a Planning subject must not republish repository assessments.
    proof = tmp_path / ".agentic-workspace/proof"
    before = {p.relative_to(proof): p.read_bytes() for p in proof.rglob("*") if p.is_file()}
    ref = Path(".agentic-workspace/planning/execplans/v1-contraction-2983-2990.plan.json")
    plan = tmp_path / ref
    plan.parent.mkdir(parents=True)
    plan.write_bytes(fixture_source(ref).read_bytes())
    original = json.loads(plan.read_bytes())
    (plan.parent.parent / "state.toml").write_text(
        f'[[active.execplans]]\nid="{original["id"]}"\npath="{ref.as_posix()}"\nstatus="active"\n'
    )
    continuation = call()["planning"]["selection_requests"][0]
    selected = call({"request": continuation})
    selection_action = selected["decision_packet"]["primary_action"]
    assert selection_action["operation_id"] == "planning.reconcile"
    assert call({"invocation": selection_action})["status"] == "applied"
    observed = call()
    owner = observed["verification"]["source_reconciliation"]
    assert owner["status"] == "current"
    assert owner["coverage"]["accepted_groups"] == 5
    assert owner["requests"] == [] and owner["decisions"] == [] and owner["action"] is None
    assert {p.relative_to(proof): p.read_bytes() for p in proof.rglob("*") if p.is_file()} == before
    assert owner["evidence"]["completion_authority"] is False
    assert owner["assessment_basis"]["kind"] == "repository-source-assessment"
    (tmp_path / "src/item-269.txt").write_text("changed consumer")
    owner = call()["verification"]["source_reconciliation"]
    assert owner["coverage"]["accepted"] == 256
    assert owner["coverage"]["pending"] == 15
    answer = answer_for(call)
    (tmp_path / "src/added.txt").write_text("new membership")
    with pytest.raises(AssertionError, match="stale or differs"):
        call({"request": answer})
    owner = call()["verification"]["source_reconciliation"]
    assert owner["coverage"]["total"] == 272
    assert owner["coverage"]["accepted"] == 256
    # Publishing just this changed/new group preserves all four unrelated groups.
    action = call({"request": answer_for(call)})["decision_packet"]["primary_action"]
    assert call({"invocation": action})["status"] == "applied"
    owner = call()["verification"]["source_reconciliation"]
    assert owner["coverage"]["accepted"] == 272
    assert owner["coverage"]["accepted_groups"] == 5
    (tmp_path / "docs/guide.md").write_text("changed governing source")
    assert call()["verification"]["source_reconciliation"]["coverage"]["accepted"] == 0


def test_governed_subset_publication_crosses_default_group_boundary(tmp_path, shared_core_binary, native_cli):
    from tests.test_native_public_cli import pin_instructions

    context = repository(tmp_path)
    instruction = tmp_path / ".agentic-workspace/instructions/feature.md"
    instruction.write_text(instruction.read_text().replace("reconcile:", "governed_by:"))
    pin_instructions(tmp_path)
    for index in range(69):
        (tmp_path / f"src/item-{index:03}.txt").write_text("current consumer")
    context["changed"] = ["docs/guide.md"]
    selected = ["src/item-000.txt", "src/item-068.txt"]
    guide = "docs/guide.md"

    def call(extra=None):
        return consume("native", shared_core_binary, native_cli, {**context, **(extra or {})}, host_path=os.environ["PATH"])

    def owner(extra=None):
        return call(extra)["verification"]["source_reconciliation"]

    initial = owner()
    assert initial["coverage"]["total"] == 70
    assert selected[0] in initial["proposal"]["work_postimages"]
    assert selected[1] not in initial["proposal"]["work_postimages"]
    material = initial["material_request"]
    outside = copy.deepcopy(material)
    outside["arguments"]["consumer_references"] = [selected[0], "docs/context.md"]
    with pytest.raises(AssertionError, match="current consumers"):
        owner({"request": outside})
    material["arguments"].update(consumer_references=selected, read_references=[guide, *selected])
    read = owner({"request": material})
    assert {row["reference"] for row in read["material"]} == {guide, *selected}
    assert set(read["proposal"]["work_postimages"]) == set(selected)
    assert not (tmp_path / ".agentic-workspace/proof/receipts").exists()

    judgment = read["requests"][0]
    judgment["arguments"]["judgments"] = {guide: {"disposition": "reviewed-current", "reason": "Reviewed both named consumers."}}
    proposal = owner({"request": judgment})
    assert proposal["proposal"]["assessment_semantics"]["scope"]["work_references"] == selected
    answer = proposal["confirmation_request"]
    answer["arguments"]["answer"] = "confirm"
    action = call({"request": answer})["decision_packet"]["primary_action"]
    for changed in (selected[1], guide):
        path = tmp_path / changed
        original = path.read_bytes()
        path.write_bytes(original + b"\nchanged source")
        with pytest.raises(AssertionError, match="stale"):
            call({"invocation": action})
        assert not (tmp_path / action["arguments"]["receipt_ref"]).exists()
        path.write_bytes(original)

    published = call({"invocation": action})
    assert published["status"] == "applied"
    assert published["value"]["assessment_semantics"]["scope"]["work_references"] == selected
    receipt = tmp_path / action["arguments"]["receipt_ref"]
    receipt_bytes = receipt.read_bytes()
    assert set(json.loads(receipt_bytes)["invocation"]["arguments"]["binding"]["work_postimages"]) == set(selected)
    # Simulate interruption after projection publication and before effect commit.
    (tmp_path / published["custody"]["committed"]["path"]).unlink()
    assert owner()["coverage"]["accepted"] == 0
    recovered = call({"request": answer})["decision_packet"]["primary_action"]
    assert recovered == action
    assert call({"invocation": recovered})["status"] == "applied"
    assert receipt.read_bytes() == receipt_bytes
    assert call({"invocation": action})["value"] == published["value"]
    context["task"] = "Resume review of the remaining consumers"
    fresh = owner()
    assert fresh["coverage"]["status"] == "partial"
    assert fresh["coverage"]["accepted"] == 2
    assert fresh["coverage"]["pending"] == 68
    assert set(selected).isdisjoint(fresh["proposal"]["work_postimages"])

    overlap = fresh["material_request"]
    overlap["arguments"].update(consumer_references=[selected[0], "src/item-001.txt"], read_references=[guide])
    with pytest.raises(AssertionError, match="already has current coverage"):
        owner({"request": overlap})
    next_action = call({"request": answer_for(call)})["decision_packet"]["primary_action"]
    assert call({"invocation": next_action})["status"] == "applied"
    remaining = owner()["coverage"]
    assert remaining["accepted"] == 66
    assert remaining["pending"] == 4


def test_inferred_reconciliation_excludes_only_declared_disposable_output(tmp_path, shared_core_binary, native_cli):
    from tests.test_native_public_cli import pin_instructions

    context = repository(tmp_path)
    rules = tmp_path / ".agentic-workspace/instructions"
    (rules / "feature.md").write_text(
        "---\npaths: [src/**, src/.tool-cache/explicit[.bin]\n"
        "governed_by: [docs/guide.md]\n"
        "reconcile_exclude: [src/__pycache__, src/.tool-cache]\n"
        "---\nReview the feature sources.\n"
    )
    (rules / "other.md").write_text(
        "---\npaths: [other/**]\ngoverned_by: [docs/context.md]\n---\nReview separate work.\n"
    )
    (tmp_path / ".gitignore").write_text("__pycache__/\n.tool-cache/\ngenerated.txt\n")
    for directory in ["src/__pycache__", "src/.tool-cache", "other"]:
        (tmp_path / directory).mkdir()
    retained = {
        "src/feature.txt",
        "src/__pycache__/tracked.txt",
        "src/.tool-cache/explicit[.bin",
        "src/generated.txt",
    }
    output_path = "src/.tool-cache/part[.json"
    for path in retained | {"other/main.txt", output_path}:
        (tmp_path / path).write_text("fixture source or output")
    git = ["git", "-C", str(tmp_path)]
    subprocess.run([*git, "add", "-f", "src/__pycache__/tracked.txt"], check=True, capture_output=True)
    pin_instructions(tmp_path)
    context["changed"] = ["src/feature.txt", "other/main.txt"]

    def call(extra=None):
        return consume("json", shared_core_binary, native_cli, {**context, **(extra or {})})

    def owner():
        return call()["verification"]["source_reconciliation"]

    first = owner()
    assert set(first["proposal"]["work_postimages"]) == retained
    assert set(first["discovery_exclusions"]) == {"src/__pycache__", "src/.tool-cache"}
    for _ in range(2):
        action = call({"request": answer_for(call)})["decision_packet"]["primary_action"]
        assert call({"invocation": action})["status"] == "applied"
    assert owner()["status"] == "current"

    for index in range(4097):
        (tmp_path / f"src/__pycache__/generated-{index:04}.pyc").write_bytes(b"cache")
    (tmp_path / "src/__pycache__/generated-0000.pyc").write_bytes(b"changed cache")
    output = tmp_path / output_path
    output.write_bytes(b"changed tool output")
    assert all(relation["status"] == "current" for relation in owner()["relations"])

    context["changed"].append(output_path)
    explicit = owner()
    assert explicit["coverage"]["total"] == len(retained) + 1
    assert set(explicit["proposal"]["work_postimages"]) == {output_path}
    output.unlink()
    assert owner()["proposal"]["work_postimages"][output_path]["status"] == "absent"
    context["changed"].pop()
    assert owner()["status"] == "current"

    (tmp_path / "src/generated.txt").write_text("changed intentional generated source")
    changed = owner()
    assert changed["status"] != "current"
    assert changed["coverage"]["total"] == len(retained)
    assert "src/generated.txt" in changed["proposal"]["work_postimages"]

    for index in range(4097):
        (tmp_path / f"src/in-scope-{index:04}.txt").write_text("governed source")
    relations = {relation["relation_id"]: relation for relation in owner()["relations"]}
    crowded = relations[".agentic-workspace/instructions/feature.md"]
    assert crowded["status"] == "scope-observation-required"
    assert "4096" in crowded["reason"] and "narrow" in crowded["reason"]
    assert relations[".agentic-workspace/instructions/other.md"]["status"] == "current"


def test_excluded_index_entries_only_charge_governed_discovery(tmp_path, shared_core_binary, native_cli):
    from tests.test_native_public_cli import pin_instructions

    context = repository(tmp_path)
    (tmp_path / ".agentic-workspace/instructions/feature.md").write_text(
        "---\npaths: [src/**/*.rs]\ngoverned_by: [docs/guide.md]\n"
        "reconcile_exclude: [src/cache]\n---\nReview the Rust sources.\n"
    )
    pin_instructions(tmp_path)
    ordinary = "src/lib/current.rs"
    cached = "src/cache/retained.rs"
    context["changed"] = [ordinary]
    for source in (ordinary, cached):
        path = tmp_path / source
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text("governed source")
    cache = tmp_path / "src/cache"
    for index in range(4097):
        (cache / f"output-{index:04}.json").write_text("{}")
    git = ["git", "-C", str(tmp_path)]
    subprocess.run([*git, "add", "src/cache"], check=True, capture_output=True)

    def owner():
        return consume("json", shared_core_binary, native_cli, context)["verification"]["source_reconciliation"]

    observed = owner()
    assert "proposal" in observed, observed.get("reason")
    assert set(observed["proposal"]["work_postimages"]) == {ordinary, cached}

    replaced = cache / "output-0000.json"
    replaced.unlink()
    replaced.mkdir()
    (replaced / "nested.rs").write_text("governed source under a replaced index entry")
    conflicting = owner()
    assert conflicting["status"] == "scope-observation-required"
    assert "tracked directory src/cache/output-0000.json" in conflicting["reason"]


@pytest.mark.parametrize(
    "case",
    ["excluded-root", "submodule", "submodule-root", "disjoint-submodule", "unmatched-file", "nested-exclusion"],
)
def test_inferred_reconciliation_preserves_scoped_git_authority(tmp_path, shared_core_binary, native_cli, case):
    from tests.test_native_public_cli import pin_instructions

    context = repository(tmp_path)
    patterns, exclusions, changed = {
        "excluded-root": ("src/service-a/cache/*.pyc", "src/service-a/cache", "src/service-a/cache/user-selected.pyc"),
        "submodule": ("src/*.rs", "src/cache", "src/current.rs"),
        "submodule-root": ("src/cache/vendor/api/**", "src/cache", "src/cache/vendor/api/current.rs"),
        "disjoint-submodule": (
            "src/cache/vendor/api/**, src/service/**",
            "src/cache/vendor/scratch, src/service/cache",
            "src/service/current.rs",
        ),
        "nested-exclusion": (
            "src/cache/vendor/**",
            "src/cache/vendor/__pycache__",
            "src/cache/vendor/api/current.rs",
        ),
        "unmatched-file": (
            "src/cache/vendor/*.rs",
            "src/cache/vendor/build.json",
            "src/cache/vendor/api/current.rs",
        ),
    }[case]
    rule = tmp_path / ".agentic-workspace/instructions/feature.md"
    rule.write_text(
        f"---\npaths: [{patterns}]\ngoverned_by: [docs/guide.md]\n"
        f"reconcile_exclude: [{exclusions}]\n---\nReview the inferred scope.\n"
    )
    changed_path = tmp_path / changed
    changed_path.parent.mkdir(parents=True, exist_ok=True)
    changed_path.write_text("explicit source")
    context["changed"] = [changed]
    pin = pin_instructions(tmp_path)
    git = ["git", "-C", str(tmp_path)]
    expected = {changed}
    if case != "excluded-root":
        library = "src/cache/vendor/api/lib.rs"
        (tmp_path / library).parent.mkdir(parents=True, exist_ok=True)
        (tmp_path / library).write_text("governed submodule source")
        expected.add(library)
        subprocess.run(
            [*git, "update-index", "--add", "--cacheinfo", f"160000,{pin},src/cache/vendor"],
            check=True,
            capture_output=True,
        )
        if case == "nested-exclusion":
            output = tmp_path / "src/cache/vendor/__pycache__/output.pyc"
            output.parent.mkdir()
            output.write_bytes(b"cache")
        if case == "unmatched-file":
            (tmp_path / "src/cache/vendor/build.json").write_text("outside the governed source selector")
    else:
        for number in range(4097):
            (changed_path.parent / f"output-{number:04}.pyc").write_bytes(b"cache")
        # An unrelated part of the index exceeds the observer's byte limit.
        # The rule queries only service-a's cache subtree and its exact ancestors.
        blob = subprocess.check_output([*git, "rev-parse", "HEAD:src/feature.txt"], text=True).strip()
        prefix = "src/service-b/" + ("x" * 200 + "/") * 16
        entries = "".join(f"100644 {blob}\t{prefix}{index:04}\n" for index in range(2700))
        subprocess.run([*git, "update-index", "--index-info"], input=entries.encode(), check=True, capture_output=True)
        assert len(subprocess.check_output([*git, "ls-files", "--stage", "-z"])) > 8 * 1024 * 1024

    result = consume("json", shared_core_binary, native_cli, context)["verification"]["source_reconciliation"]
    if case == "nested-exclusion":
        assert result["status"] == "scope-observation-required"
        assert not result["requests"]
        assert "src/cache/vendor/__pycache__" in result["reason"]
        assert "reconcile the submodule as its own workspace" in result["reason"]
    else:
        assert set(result["proposal"]["work_postimages"]) == expected


def test_current_group_projection_ignores_history_and_preserves_missing_evidence(tmp_path, shared_core_binary, native_cli):
    import json

    context = repository(tmp_path)

    def call(extra=None):
        return consume("json", shared_core_binary, native_cli, {**context, **(extra or {})})

    action = call({"request": answer_for(call)})["decision_packet"]["primary_action"]
    call({"invocation": action})
    receipt = tmp_path / action["arguments"]["receipt_ref"]
    for index in range(300):
        (receipt.parent / f"source-reconciliation-historical-{index}.json").write_text("historical, not operational")
    assert call()["verification"]["source_reconciliation"]["status"] == "current"
    (tmp_path / "docs/guide.md").write_text("Changed source basis")
    assert call()["verification"]["source_reconciliation"]["coverage"]["accepted"] == 0
    action = call({"request": answer_for(call)})["decision_packet"]["primary_action"]
    call({"invocation": action})
    projection = next((tmp_path / ".agentic-workspace/proof/current").glob("source-reconciliation-*.json"))
    assert json.loads(projection.read_text()) == [action["arguments"]["receipt_ref"]]
    assert not receipt.exists()  # authenticated superseded evidence has no live consumer
    current_projection = projection.read_bytes()
    projection.unlink()
    missing_projection = call()["verification"]["source_reconciliation"]
    assert missing_projection["status"] == "publication-review-required"
    assert missing_projection["coverage"]["accepted"] == 0
    assert missing_projection["action"] is None
    assert not projection.exists()
    projection.write_bytes(current_projection)
    current_receipt = tmp_path / action["arguments"]["receipt_ref"]
    current_receipt.unlink()
    with pytest.raises(AssertionError, match="current reconciliation receipt unavailable"):
        call()
    projection.write_text("corrupt current projection")
    with pytest.raises(AssertionError):
        call()


def test_governing_source_reverse_scope_is_admitted_resumable_and_quiet(tmp_path, shared_core_binary, native_cli):
    from tests.test_native_instruction_write import instruction

    context = repository(tmp_path)
    source = ".agentic-workspace/instructions/feature.md"
    for index in range(65):
        (tmp_path / f"src/adapter-{index:03}.txt").write_text("wire format adapter")

    def call(extra=None, **kwargs):
        return consume("json", shared_core_binary, native_cli, {**context, **(extra or {}), **kwargs})

    content = "---\npaths: [src/**]\nread: [docs/context.md]\ngoverned_by: [docs/guide.md]\n---\nFollow the declared wire format.\n"
    _, _, action = instruction(call, source, content)
    assert call(invocation=action)["status"] == "applied"
    row = call()["instructions"]["sources"][0]
    assert row["binding_admission"]["status"] == "current"
    assert row["read"] == ["docs/context.md", "docs/guide.md"]
    context["changed"] = ["docs/guide.md"]  # Outside the declared consumer paths.
    owner = call()["verification"]["source_reconciliation"]
    assert owner["coverage"]["total"] == 66
    assert owner["relations"][0]["relation_id"] == source
    original = (tmp_path / "src/feature.txt").read_bytes()
    for _ in range(2):
        action = call({"request": answer_for(call)})["decision_packet"]["primary_action"]
        assert call({"invocation": action})["status"] == "applied"
        context["task"] = "Continue wire-format consistency in a fresh task"
    assert call()["verification"]["source_reconciliation"]["status"] == "current"
    assert (tmp_path / "src/feature.txt").read_bytes() == original
    context["changed"] = ["docs/context.md"]
    (tmp_path / "docs/context.md").write_text("Changed ordinary background")
    assert call()["verification"]["source_reconciliation"]["status"] == "not-required"
    context["changed"] = ["unrelated.rs"]
    assert call()["verification"]["source_reconciliation"]["status"] == "not-required"
    context["changed"] = ["docs/guide.md"]
    (tmp_path / "docs/guide.md").write_text("Substantive wire-format change")
    assert call()["verification"]["source_reconciliation"]["coverage"]["accepted"] == 0
    # Historical preparations cannot exhaust operational source discovery.
    effects = tmp_path / ".agentic-workspace/local/effects"
    for index in range(300):
        (effects / f"instruction-historical-{index}.prepared.json").write_text("old preparation")
    _, _, replacement = instruction(call, source, content + "Keep this explicit scope.\n")
    assert call(invocation=replacement)["status"] == "applied"
    # An unadmitted withdrawal cannot erase the existing owner-published relation.
    (tmp_path / source).write_text("---\npaths: [elsewhere/**]\nread: [docs/guide.md]\n---\nContext only\n")
    assert call()["verification"]["source_reconciliation"]["status"] == "source-admission-required"
    (tmp_path / source).unlink()
    assert call()["verification"]["source_reconciliation"]["status"] == "source-admission-required"
    # Corrupt real admitted custody after withdrawal must not erase governance.
    import json

    index = effects / "instruction-current/index.json"
    posts = json.loads(index.read_text())[source]
    assert isinstance(posts, str)
    assert posts == replacement["arguments"]["post_revision"]
    current = next(
        p
        for p in effects.glob("instruction-*.prepared.json")
        if "historical" not in p.name and json.loads(p.read_text())["invocation"]["arguments"]["post_revision"] == posts
    )
    record = json.loads(current.read_text())
    record["outcome"] = {"status": "forged"}
    current.write_text(json.dumps(record))
    view = call()
    assert view["instructions"]["governance_discovery"]["status"] == "unavailable"
    assert any(row["code"].endswith("admitted-source-discovery-unavailable") for row in view["decision_packet"]["blockers"])
    index.unlink()
    assert call()["instructions"]["governance_discovery"]["status"] == "unavailable"


def test_governing_overlap_and_self_membership_keep_separate_authority(tmp_path, shared_core_binary, native_cli):
    context = repository(tmp_path)
    first = tmp_path / ".agentic-workspace/instructions/feature.md"
    first.write_text("---\npaths: [docs/**]\ngoverned_by: [docs/guide.md]\n---\nGovern the declared scope.\n")
    second = first.with_name("overlap.md")
    second.write_text(first.read_text())
    subprocess.run(["git", "-C", str(tmp_path), "add", "."], check=True)
    subprocess.run(
        [
            "git",
            "-C",
            str(tmp_path),
            "-c",
            "user.name=Fixture",
            "-c",
            "user.email=fixture@example.invalid",
            "commit",
            "-qm",
            "admitted governance",
        ],
        check=True,
    )
    pin = subprocess.check_output(["git", "-C", str(tmp_path), "rev-parse", "HEAD"], text=True).strip()
    (tmp_path / ".agentic-workspace/config.toml").write_text(f'[assurance]\ninstruction_revision="{pin}"\n')
    context["changed"] = ["docs/guide.md"]

    def call(extra=None):
        return consume("json", shared_core_binary, native_cli, {**context, **(extra or {})})

    for index in range(2):
        owner = call()["verification"]["source_reconciliation"]
        assert owner["status"] != "current"
        assert len(owner["relations"]) == 2
        assert owner["coverage"]["total"] == 2
        assert sum(row["status"] == "current" for row in owner["relations"]) == index
        action = call({"request": answer_for(call)})["decision_packet"]["primary_action"]
        assert call({"invocation": action})["status"] == "applied"
    assert call()["verification"]["source_reconciliation"]["status"] == "current"
    first.write_text("Ordinary background only")
    assert call()["verification"]["source_reconciliation"]["status"] == "source-admission-required"
