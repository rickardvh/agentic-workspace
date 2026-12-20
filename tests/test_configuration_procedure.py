"""Fresh selected consumers observe actual Configuration consequences."""

from __future__ import annotations

import copy
import json
import os
import subprocess

import pytest
from jsonschema import Draft202012Validator
from tests.test_native_maintainer_logging import events
from tests.test_native_public_cli import consume
from tests.test_native_public_cli import native_cli as native_cli

TASK = "Configure the requested repository behavior"


@pytest.mark.parametrize("projection", ["compact", "carried"])
def test_remove_job_distinguishes_interrupted_adoption_recovery(tmp_path, shared_core_binary, native_cli, projection):
    subprocess.run(["git", "init", "-q", str(tmp_path)], check=True)
    sentinel = tmp_path / "needed.txt"
    sentinel.write_text("Preserve independent repository material")
    context = {"target": str(tmp_path), "task": "Recover adoption then remove its owned footprint"}

    def call(data):
        return consume("native", shared_core_binary, native_cli, data, host_path=os.environ["PATH"])

    def view(result):
        return result["view"] if "view" in result else result

    def authorize(proposed):
        question = view(proposed)["decision_packet"]["decision_request"]
        if question:
            ready = view(call(view(proposed)["reentry"] | {"reference": question["reference"], "answer": "authorize-write"}))
        else:
            authorization = next(
                row["response_request"]
                for row in view(proposed)["decision_packet"]["pending_consequences"]["decisions"]
                if row["id"] == "repository-adoption-authorization"
            )
            authorization["arguments"]["answer"] = "authorize-write"
            ready = call(context | {"request": authorization})
        return call(context | {"invocation": ready["decision_packet"]["primary_action"]})

    initial = call(context)
    owner = call(context | {"request": initial["configuration_write"]["repository_adoption_request"]})["configuration_write"]
    install = next(row for row in owner["adoption_requests"] if row["arguments"]["mode"] == "adopt")
    committed = authorize(call(context | {"request": install, "projection": "compact"}))
    assert committed["effect_outcome"]["status"] == "committed"
    # Lose only publication evidence after a real effect; the owner supplies its
    # authentic interrupted-effect recovery beside normal removal.
    (tmp_path / committed["custody"]["committed"]["path"]).unlink()
    job = call(context)["configuration_write"]["setup_job_request"]
    job["arguments"] = {"job": "remove-adoption"}
    selected = view(call(context | {"request": job, "projection": projection}))
    step = selected["setup_context"]["next_step"]
    assert set(step["choices"]) == {"remove", "recover"}
    assert len(step["choices"]) == 2
    preserved = {path: path.read_bytes() for path in tmp_path.rglob("*") if path.is_file()}
    for choice in ("remove", "recover"):
        narrowed = view(call(step["input"] | {"answer": {"choice": choice}}))
        assert len(narrowed["setup_context"]["choices"]) == 1
        proposed = call(narrowed["setup_context"]["next_step"]["input"] | {"answer": {}, "projection": "compact"})
        assert all(path.read_bytes() == data for path, data in preserved.items())
        if choice == "remove":
            assert not view(proposed)["decision_packet"]["primary_action"]
        else:
            recovered = authorize(proposed)
            assert recovered["effect_outcome"]["status"] == "committed"
    fresh = view(
        call(
            context
            | {
                "request": call(context)["configuration_write"]["setup_job_request"] | {"arguments": {"job": "remove-adoption"}},
                "projection": projection,
            }
        )
    )
    removed = authorize(call(fresh["setup_context"]["next_step"]["input"] | {"answer": {}, "projection": "compact"}))
    assert removed["effect_outcome"]["status"] == "committed"
    assert not (tmp_path / ".agentic-workspace/adoption.json").exists()
    assert sentinel.read_text() == "Preserve independent repository material"


@pytest.mark.parametrize("projection", ["compact", "carried"])
def test_setup_step_carries_selection_and_recovers_missing_context(tmp_path, shared_core_binary, native_cli, projection):
    workspace = tmp_path / ".agentic-workspace"
    workspace.mkdir()
    source = workspace / "config.toml"
    source.write_text("[workspace]\nenabled=true\n")
    context = {"target": str(tmp_path), "task": TASK}

    def call(data):
        return consume("json", shared_core_binary, native_cli, data)

    def view(result):
        return result["view"] if "view" in result else result

    discovery = call(context | {"reference": "owner:request:configuration:configuration/setup-job/v1"})
    selected = call(
        discovery["reentry"]
        | {
            "reference": discovery["next_step"]["reference"],
            "answer": {"job": "configure-behavior", "concern": "instructions"},
            "projection": projection,
        }
    )
    step = view(selected)["setup_context"]["next_step"]
    before = source.read_bytes()
    rejected = consume("json", shared_core_binary, native_cli, step["input"] | {"invocation": {}}, allow_failure=True)
    assert rejected["effect_outcome"]["status"] == "rejected-before-effect"
    # Only an ordinary semantic answer accompanies the product's complete input.
    read = call(step["input"] | {"answer": {}})
    edit = view(read)["setup_context"]["next_step"]
    assert edit["answer_shape"] == {"value": "AGENTS.md"}
    Draft202012Validator(edit["answer_schema"]).validate({"value": "GUIDE.md"})
    proposed = call(edit["input"] | {"answer": {"value": "GUIDE.md"}})
    assert source.read_bytes() == before
    assert view(proposed)["decision_packet"]["decision_request"]["choices"]

    lost = copy.deepcopy(step["input"])
    lost.pop("setup")
    recovery = view(call(lost | {"answer": {}}))
    assert recovery["status"] == "selection-context-required"
    assert recovery["authority_effect"] == "none"
    assert not recovery["decision_packet"]["primary_action"]
    resumed = view(
        call(recovery["setup_context"]["next_step"]["input"] | {"answer": {"job": "configure-behavior", "concern": "instructions"}})
    )
    assert resumed["setup_context"]["job"] == "configure-behavior"
    assert resumed["setup_context"]["next_step"]
    assert source.read_bytes() == before

    foreign = copy.deepcopy(lost)
    foreign["task"] = "Different work"
    with pytest.raises(AssertionError, match="work context changed"):
        call(foreign | {"answer": {}})
    for field, changed in (("task", "Different work"), ("changed", ["source.txt"])):
        foreign = copy.deepcopy(step["input"])
        foreign[field] = changed
        with pytest.raises(AssertionError, match="stale|changed"):
            call(foreign | {"answer": {}})
    forged = copy.deepcopy(step["input"])
    forged["reference"] = forged["reference"][:-1] + ("0" if forged["reference"][-1] != "0" else "1")
    with pytest.raises(AssertionError, match="stale|unknown"):
        call(forged | {"answer": {}})
    source.write_bytes(before + b"\n# Changed source\n")
    with pytest.raises(AssertionError, match="stale|changed"):
        call(step["input"] | {"answer": {}})
    assert source.read_bytes() == before + b"\n# Changed source\n"


@pytest.mark.parametrize("projection", ["compact", "carried"])
def test_refresh_job_selects_semantic_source_before_separate_authorization(tmp_path, shared_core_binary, native_cli, projection):
    from tests.test_native_public_cli import ROOT

    context = {"target": str(tmp_path), "task": "Refresh the requested package file"}
    source = ".agentic-workspace/skills/workspace-startup/SKILL.md"
    sentinel = tmp_path / "needed.txt"
    sentinel.write_text("Preserve unrelated authored material")

    def call(data):
        return consume("native", shared_core_binary, native_cli, data)

    def view(result):
        return result["view"] if "view" in result else result

    discovery = call(context | {"reference": "owner:request:configuration:configuration/setup-job/v1"})
    selected = view(
        call(
            discovery["reentry"]
            | {"reference": discovery["next_step"]["reference"], "answer": {"job": "refresh-payload"}, "projection": projection}
        )
    )
    step = selected["setup_context"]["next_step"]
    assert source in step["choices"]
    with pytest.raises(AssertionError, match="not uniquely available"):
        call(step["input"] | {"answer": {"choice": "foreign/source"}})
    narrowed = view(call(step["input"] | {"answer": {"choice": source}}))
    assert len(narrowed["setup_context"]["choices"]) == 1
    Draft202012Validator(narrowed["setup_context"]["next_step"]["answer_schema"]).validate({})
    proposed = view(call(narrowed["setup_context"]["next_step"]["input"] | {"answer": {}}))
    assert not (tmp_path / source).exists()
    question = proposed["decision_packet"]["decision_request"]
    ready_result = call(proposed["reentry"] | {"reference": question["reference"], "answer": "authorize-write", "projection": projection})
    ready = view(ready_result)
    assert not (tmp_path / source).exists()
    committed = (
        call(ready["reentry"] | {"invocation": ready["decision_packet"]["primary_action"]})
        if projection == "compact"
        else call(
            {
                "invocation": ready_result["carriage"],
                "reference": ready["decision_packet"]["primary_action"]["reference"],
                "projection": "carried",
            }
        )
    )
    assert committed["effect_outcome"]["status"] == "committed"
    assert (tmp_path / source).read_bytes() == (ROOT / "src/core/payload" / source).read_bytes()
    assert sentinel.read_text() == "Preserve unrelated authored material"


def test_setup_job_prepares_bounded_behavior_and_assessment(tmp_path, shared_core_binary, native_cli):
    subprocess.run(["git", "init", "-q", str(tmp_path)], check=True)
    workspace = tmp_path / ".agentic-workspace"
    workspace.mkdir()
    (workspace / "config.toml").write_text("[workspace]\nenabled=true\n")
    (tmp_path / "GUIDE.md").write_text("Use the required review convention.\n")
    context = {"target": str(tmp_path), "task": TASK}

    def call(**extra):
        return consume("native", shared_core_binary, native_cli, {**context, **extra}, host_path=os.environ["PATH"])

    adoption = call(request=call()["configuration_write"]["repository_adoption_request"])["configuration_write"]
    install = next(row for row in adoption["adoption_requests"] if row["arguments"]["mode"] == "adopt")
    proposed = call(request=install)
    authorization = next(
        row["response_request"]
        for row in proposed["decision_packet"]["pending_consequences"]["decisions"]
        if row["owner"] == "configuration"
    )
    authorization["arguments"]["answer"] = "authorize-write"
    installed = call(invocation=call(request=authorization)["decision_packet"]["primary_action"])
    assert installed["effect_outcome"]["status"] == "committed"
    adoption = call(request=call()["configuration_write"]["repository_adoption_request"])["configuration_write"]
    assert adoption["repository_adoption"]["enclave"]["status"] == "current"

    job = call()["configuration_write"]["setup_job_request"]
    job["arguments"] = {"job": "configure-behavior", "concern": "instructions"}
    selected = call(request=job)
    compact = call(request=job, projection="compact")
    choice = compact["setup_context"]["choices"][0]["request"]
    assert "source_revision" not in json.dumps(compact["setup_context"])
    read = call(**{**compact["reentry"], "reference": choice["reference"], "answer": choice["answer_shape"], "projection": "compact"})
    assert read["setup_context"]["job"] == "configure-behavior"
    setting = read["setup_context"]["choices"][0]
    assert setting["setting"] == "workspace.agent_instructions_file"
    assert setting["value_schema"]["type"] == "string"
    edit = setting["request"]
    proposed = call(**{**read["reentry"], "reference": edit["reference"], "answer": {"value": "GUIDE.md"}, "projection": "compact"})
    answer = proposed["decision_packet"]["decision_request"]
    ready = call(**{**proposed["reentry"], "reference": answer["reference"], "answer": "authorize-write", "projection": "compact"})
    before = (workspace / "config.toml").read_bytes()
    conflicting = copy.deepcopy(ready["reentry"])
    conflicting["request"][0]["arguments"]["value"] = "OTHER.md"
    with pytest.raises(AssertionError):
        call(**{**conflicting, "invocation": ready["decision_packet"]["primary_action"]})
    assert (workspace / "config.toml").read_bytes() == before
    result = call(**{**ready["reentry"], "invocation": ready["decision_packet"]["primary_action"]})
    assert result["setup_result"]["effect"] == "committed"
    assert result["setup_result"]["consumer_verification"]["status"] == "verified"
    restrictions = {row["consequence_id"]: row for row in result["continuation"]["result"]["decision_packet"]["blockers"]}
    assert any(row["resolution"] == "current-owner-route" for row in restrictions.values())
    for rows in (
        result["setup_result"]["remaining_gaps"],
        result["configuration_behavior"]["remaining_restrictions"],
    ):
        assert rows
        for row in rows:
            current = restrictions[row["consequence_id"]]
            assert row["resolution"] == current["resolution"]
            assert row["affects"] == current["affects"]
    fresh_job = call()["configuration_write"]["setup_job_request"]
    fresh_job["arguments"] = {"job": "configure-behavior", "concern": "instructions"}
    fresh = call(request=fresh_job, projection="compact")
    detail = call(
        **{
            **fresh["reentry"],
            "reference": fresh["detail_refs"]["/configuration_behavior"],
            "projection": "compact",
        }
    )
    assert detail["authority"] == "detail-only"
    assert detail["value"]["remaining_restrictions"] == fresh["decision_packet"]["blockers"]
    assert selected["configuration_behavior"]["observation"]["selected_source"] != "GUIDE.md"

    need = {
        "id": "guide-check",
        "kind": "need",
        "summary": "The reusable check documented in GUIDE.md needs a scoped route.",
        "source": {"reference": "GUIDE.md", "coverage": "bounded", "producer": "acting-agent"},
        "setup_consumer": "verification",
    }
    initial = call(material=[need], projection="compact")
    setup = initial["setup_context"]
    assert [row["job"] for row in setup["needed"]] == ["assess-setup"]
    step = setup["next_step"]
    assert step["answer_shape"] == {"job": "assess-setup", "concern": "instructions", "scope": "repository"}
    assert setup["consumer_needs"][0]["owner"] == "verification"
    selected_assessment = call(**(step["input"] | {"answer": step["answer_shape"]}))
    assessment_step = selected_assessment["setup_context"]
    assert assessment_step["consumer_verification"]["adapter_status"] == "source-context-delivered"
    assert assessment_step["consumer_verification"]["source"] == "GUIDE.md"
    question = assessment_step["next_step"]
    answer = {"judgment": "working", "reason": "The selected GUIDE.md was delivered."}
    Draft202012Validator(question["answer_schema"]).validate(answer)
    for changed_choice in ({"scope": "machine-local"}, {"concern": "preferences"}):
        with pytest.raises(AssertionError, match="cannot change the selected concern or scope"):
            call(**(question["input"] | {"answer": answer | changed_choice}))
    configured = (workspace / "config.toml").read_bytes()
    (workspace / "config.toml").write_bytes(configured + b"\n# Change the source behind the offered question.\n")
    with pytest.raises(AssertionError, match=r"stale.*fresh setup_context\.next_step"):
        call(**(question["input"] | {"answer": answer}))
    assert not (workspace / "configuration-assessment.json").exists()
    (workspace / "config.toml").write_bytes(configured)
    prepared = call(**(question["input"] | {"answer": answer}))
    action = prepared["decision_packet"]["primary_action"]
    assert action["operation_id"] == "configuration.write"
    result = call(**prepared["setup_context"]["invoke_input"])
    assert result["setup_result"]["effect"] == "committed"
    assert result["setup_result"]["consumer_verification"]["consumers"][0]["status"] == "verified"
    continuation = result["continuation"]["result"]["setup_context"]
    assert continuation["needed"] == []
    handoff = continuation["consumer_needs"][0]
    assert handoff["material_id"] == need["id"]
    assert handoff["owner"] == "verification"
    assert handoff["status"] == "owner-follow-through"
    assert handoff["owner_detail"].startswith("detail:verification:")
    saved = json.loads((workspace / "configuration-assessment.json").read_text())
    assert saved["dispositions"][0]["observation"]["owner"] == "startup-adapter"
    quiet = call(projection="compact")
    assert "setup_context" not in quiet
    current = call()["configuration_write"]
    assert current["setup_assessment"]["record"] == saved
    assert current["setup_assessment"]["assessment_due"] is False
    assert current["managed_refresh"]["required"] is False
    guidance = call(changed=["GUIDE.md"], projection="compact")["setup_context"]
    assert guidance["needed"] == []
    assert "consumer_needs" not in guidance
    assert guidance["changed_guidance_follow_through"]["source"] == "GUIDE.md"
    assert "setup_context" not in call(changed=["README.md"], projection="compact")
    manifest = workspace / "verification" / "manifest.toml"
    manifest.parent.mkdir(exist_ok=True)
    manifest.write_text(
        'schema_version="agentic-workspace/verification-manifest/v1"\n'
        '[protocols.existing]\napplies_to_paths=["GUIDE.md"]\ncommands=["echo previous-check"]\n'
    )
    existing = call(changed=["GUIDE.md"], projection="compact")
    assert existing["setup_context"]["changed_guidance_follow_through"]["source"] == "GUIDE.md"
    request = existing["verification_context"]["scoped_check"]["selection_input"]["request"][-1]
    assert request["arguments"]["command"] == "echo previous-check"
    assert "setup_context" not in call(changed=["README.md"], projection="compact")
    manifest.unlink()
    # An explicit new setup request on current, settled state needs no full read.
    before = {path: path.read_bytes() for path in workspace.rglob("*") if path.is_file()}
    issued = call(**{**quiet["reentry"], "reference": "owner:request:configuration:configuration/setup-job/v1"})
    assert issued["status"] == "current", issued
    selected = call(
        **{
            **quiet["reentry"],
            "reference": issued["reference"],
            "answer": {"job": "configure-behavior", "concern": "preferences"},
        }
    )
    assert selected["setup_context"]["job"] == "configure-behavior"
    assert selected["setup_context"]["concern"] == "preferences"
    assert selected["setup_context"]["choices"]
    assert all(path.read_bytes() == value for path, value in before.items())
    assert "setup_context" not in call(task="Fix the parser's empty-input handling", projection="compact")

    modules_job = current["setup_job_request"]
    modules_job["arguments"] = {"job": "assess-setup", "concern": "modules"}
    selected_modules = call(request=modules_job, projection="compact")["setup_context"]["next_step"]
    prepared_modules = call(**(selected_modules["input"] | {"answer": {
        "judgment": "handled-by-owner", "reason": "Verification owns checking according to current module policy."
    }}))
    assert call(**prepared_modules["setup_context"]["invoke_input"])["effect_outcome"]["status"] == "committed"
    assert call()["configuration_write"]["setup_assessment"]["owner_managed_concerns"] == ["modules"]

    provenance = workspace / "payload-provenance.json"
    original = provenance.read_text()
    provenance.write_text(json.dumps(json.loads(original) | {"managed_revision": "previous-installation"}))
    refresh = call(projection="compact")["setup_context"]
    assert [row["job"] for row in refresh["needed"]] == ["refresh-payload"]
    assert refresh["next_step"]["answer_shape"] == {"job": "refresh-payload"}
    (tmp_path / "GUIDE.md").write_text("Use the required review convention and run the check again after a correction.\n")
    both = call(material=[need], projection="compact")["setup_context"]
    assert [row["job"] for row in both["needed"]] == ["refresh-payload", "assess-setup"]
    assert both["next_step"]["answer_shape"] == {"job": "refresh-payload"}
    provenance.write_text(original)
    stale = call(material=[need], projection="compact")["setup_context"]
    assert stale["needed"][0]["changed_dependencies"] == ["GUIDE.md"]
    assert stale["next_step"]["answer_shape"] == step["answer_shape"]

    config = workspace / "config.toml"
    config.write_text(config.read_text() + "\n[modules]\nenabled = []\n")
    excluded = call(material=[need], projection="compact")["setup_context"]
    assert excluded["consumer_needs"] == [
        {"owner": "verification", "status": "excluded", "reason": "Current module policy excludes this owner.", "material_id": "guide-check"}
    ]
    bounded = excluded["next_step"]
    assert bounded["answer_shape"]["concern"] == "<one returned concern>"
    assert excluded["needed"][0]["reassessment_concerns"] == ["instructions", "modules"]
    answer = bounded["answer_shape"] | {"concern": "instructions"}
    Draft202012Validator(bounded["answer_schema"]).validate(answer)
    instructions = call(**(bounded["input"] | {"answer": answer}))["setup_context"]["next_step"]
    prepared = call(**(instructions["input"] | {"answer": {
        "judgment": "working", "reason": "The revised GUIDE.md was delivered."
    }}))
    result = call(**prepared["setup_context"]["invoke_input"])
    assert result["effect_outcome"]["status"] == "committed"
    outstanding = result["continuation"]["result"]["setup_context"]["next_step"]
    assert outstanding["answer_shape"] == {"job": "assess-setup", "scope": "repository", "concern": "modules"}
    assessment = call()["configuration_write"]["setup_assessment"]
    assert assessment["assessment_due"] is True
    assert assessment["integration_complete"] is False
    assert assessment["owner_managed_concerns"] == []
    pending = next(row for row in assessment["record"]["dispositions"] if row["concern"] == "modules")
    assert pending["status"] == "pending"
    assert pending["reassessment_required"] is True
    modules = call(**(outstanding["input"] | {"answer": outstanding["answer_shape"]}))
    assert modules["setup_context"]["concern"] == "modules"

    config.write_text("[workspace]\nenabled = false\n")
    disabled = call(material=[need], projection="compact")
    assert disabled["status"] == "inactive"
    assert "setup_context" not in disabled


def test_setup_job_preserves_other_owner_gap_and_unfinished_resume(tmp_path, shared_core_binary, native_cli):
    workspace = tmp_path / ".agentic-workspace"
    workspace.mkdir()
    (workspace / "config.toml").write_text("[workspace]\nenabled=true\n")
    context = {"target": str(tmp_path), "task": TASK}

    def call(**extra):
        return consume("native", shared_core_binary, native_cli, {**context, **extra})

    def selected_assessment(concern):
        job = call()["configuration_write"]["setup_job_request"]
        job["arguments"] = {"job": "assess-setup", "concern": concern}
        selected = call(request=job)
        assert selected["setup_context"]["consumer_verification"]["status"] == "owner-check-required"
        return selected

    def question(concern):
        return selected_assessment(concern)["configuration_write"]["concern_assessment_request"]

    instructions = selected_assessment("instructions")["setup_context"]
    assert instructions["consumer_verification"]["adapter_status"] == "absent"
    step = instructions["next_step"]
    validator = Draft202012Validator(step["answer_schema"])
    reason = "The startup adapter does not report delivery."
    for judgment in ("working", "handled-by-owner", "pending"):
        assert not validator.is_valid({"judgment": judgment, "reason": reason})
    unfinished = {"judgment": "pending", "reason": reason, "resume": "Verify delivery through the startup adapter."}
    validator.validate(unfinished)
    with pytest.raises(AssertionError, match="no current consumer observation.*setup_context.next_step"):
        call(**(step["input"] | {"answer": {"judgment": "working", "reason": reason}}))
    with pytest.raises(AssertionError, match="next action in resume"):
        call(**(step["input"] | {"answer": {"judgment": "pending", "reason": reason}}))
    prepared = call(**(step["input"] | {"answer": unfinished}))
    assert prepared["decision_packet"]["primary_action"]["operation_id"] == "configuration.write"
    assert not (workspace / "configuration-assessment.json").exists()

    pending = question("modules")
    pending["arguments"].update(judgment="pending", reason="Memory state is absent.")
    with pytest.raises(AssertionError, match="Unfinished setup needs its exact owner and next action"):
        call(request=pending)
    pending["arguments"].update(
        judgment="pending", reason="Memory state is absent.", resume="Memory owner: establish current state and admission."
    )
    call(invocation=call(request=pending)["decision_packet"]["primary_action"])
    before = {path: path.read_bytes() for path in workspace.rglob("*") if path.is_file()}
    for concern in ("diagnostics", "assignment", "modules", "invocation", "instructions"):
        unproven = question(concern)
        unproven["arguments"] = {
            "concern": concern,
            "judgment": "working",
            "reason": "No consumer evidence was supplied.",
        }
        with pytest.raises(AssertionError, match="no current consumer observation"):
            call(request=unproven)
        assert {path: path.read_bytes() for path in workspace.rglob("*") if path.is_file()} == before
    handled = question("diagnostics")
    handled["arguments"] = {
        "concern": "diagnostics",
        "judgment": "handled-by-owner",
        "reason": "Session logging owns actual capture evidence.",
    }
    call(invocation=call(request=handled)["decision_packet"]["primary_action"])
    saved = json.loads((workspace / "configuration-assessment.json").read_text())
    assert len(saved["dispositions"]) == 2
    assert saved["continuation"] == {"task": TASK, "next_action": "Memory owner: establish current state and admission."}
    assert all("observation" not in row for row in saved["dispositions"])
    assert call()["configuration_write"]["setup_assessment"]["integration_complete"] is False
    assert "setup_context" not in call(projection="compact")


def test_setup_assessment_routes_integrates_and_reuses_current_sources(tmp_path, shared_core_binary, native_cli):
    """Native-entry recovery, consumer and currentness; not proof that old skills invoke AW."""
    workspace = tmp_path / ".agentic-workspace"
    workspace.mkdir()
    source = workspace / "config.toml"
    source.write_text('[workspace]\nenabled=true\ncli_invoke="nonexistent-configured-launch"\n')
    (tmp_path / "README.md").write_text("Repository rules live in GUIDE.md and must reach ordinary agents.\n")
    guide = tmp_path / "GUIDE.md"
    guide.write_text("Use the repository's required review convention.\n")
    # Native entry recovers preceding material without a payload policy.
    # This explicit call does not prove that an old skill invokes the runtime.
    old_skill = workspace / "skills/workspace-startup/SKILL.md"
    old_skill.parent.mkdir(parents=True)
    old_skill.write_text("Keep sufficient direct work direct; use native entry for current facts.\n")
    context = {"target": str(tmp_path), "task": "Fix the parser's empty-input handling"}

    def call(**extra):
        return consume("native", shared_core_binary, native_cli, {**context, **extra})

    def assessment():
        discovery = call()["configuration_write"]["setup_assessment"]["request"]
        return call(request=discovery)["configuration_write"]["setup_assessment"]

    initial = call(projection="compact")
    recovery = next(r for r in initial["consequence_recovery"] if r["owner"] == "configuration")
    assert all(c["affects"] == ["claim:configuration-integration-complete"] for c in recovery["consequences"])
    offered = assessment()
    assert offered["status"] == "assessment-required"
    assert "optional" in json.dumps(offered["material"])
    assert not (workspace / "configuration-assessment.json").exists()
    missing = copy.deepcopy(offered["record_request"])
    missing["arguments"]["value"].update(
        coverage="Instruction delivery has not been established.",
        dispositions=[
            {"subject": "instructions", "concern": "instructions", "status": "effective", "reason": "Unproven", "observation": {}}
        ],
    )
    with pytest.raises(AssertionError, match="consumer effectiveness"):
        call(request=missing)

    request = next(r for r in call()["configuration_write"]["requests"] if r["arguments"]["key"] == "workspace.agent_instructions_file")
    request["arguments"]["value"] = "GUIDE.md"
    answer = call(request=request)["decision_packet"]["decision_request"]["response_request"]
    answer["arguments"]["answer"] = "authorize-write"  # Standing repository intent, not a new human prompt.
    action = call(request=answer)["decision_packet"]["primary_action"]
    result = call(invocation=action)
    assert result["effect_outcome"]["status"] == "committed"
    assert "required review convention" in json.dumps(result["configuration_behavior"]["observation"])
    assert assessment()["integration_complete"] is False

    behavior_request = call()["configuration_write"]["behavior_request"]
    behavior_request["arguments"]["concern"] = "instructions"
    witness = call(request=behavior_request)["configuration_behavior"]["setup_witness"]
    record = assessment()["record_request"]
    record["arguments"]["value"]["coverage"] = (
        "Reviewed current setup material against README intent; instruction delivery improves ordinary work. Other optional integrations have no established repository need."
    )
    record["arguments"]["value"]["dispositions"] = [
        {
            "subject": "Instruction source",
            "status": "effective",
            "reason": "GUIDE.md is now delivered by the actual startup consumer.",
            "concern": "instructions",
            "observation": witness,
        },
        {
            "subject": "Other current optional setup",
            "status": "irrelevant",
            "reason": "This repository has no delegation, retained planning or diagnostic requirement.",
        },
    ]
    # One concern-class matrix covers every advertised path. Owners outside this
    # assessment settle consideration, never readiness or fabricated effectiveness.
    schema = offered["judgment_schema"]
    validator = Draft202012Validator(schema)
    concerns = {row["concern"]: row["settlement"] for row in offered["concerns"]}
    assert set(concerns) == {"instructions", "preferences", "diagnostics", "assignment", "modules", "invocation"}
    for concern, contract in concerns.items():
        behavior_request["arguments"]["concern"] = concern
        behavior = call(request=behavior_request)["configuration_behavior"]
        assert behavior["setup_settlement"] == contract
        if concern == "instructions":
            continue
        row = {"subject": concern, "concern": concern, "reason": contract["boundary"]}
        if contract["effective_supported"]:
            assert behavior["setup_witness"] is not None
            row.update(status="already-effective", observation=behavior["setup_witness"])
        else:
            assert behavior["setup_witness"] is None
            row["status"] = "owner-managed"
            for scope in ("repository", "machine-local"):
                selected = call()["configuration_write"]["setup_assessment"]["request"]
                selected["arguments"]["scope"] = scope
                invalid = call(request=selected)["configuration_write"]["setup_assessment"]["record_request"]
                value = invalid["arguments"]["value"]
                value["coverage"] = "Attempt an unsupported effectiveness claim."
                value["dispositions"] = [{**row, "status": "effective", "observation": {"owner": "fabricated"}}]
                assert list(validator.iter_errors(value))
                with pytest.raises(AssertionError, match="unsupported setup settlement"):
                    call(request=invalid)
            invalid = copy.deepcopy(record)
            invalid["arguments"]["value"]["dispositions"] = [{**row, "observation": {"capture": "success"}}]
            with pytest.raises(AssertionError, match="unsupported setup settlement"):
                call(request=invalid)
        record["arguments"]["value"]["dispositions"].append(row)
    validator.validate(record["arguments"]["value"])
    action = call(request=record)["decision_packet"]["primary_action"]
    assert action["operation_id"] == "configuration.write"
    assert call(invocation=action)["effect_outcome"]["status"] == "committed"
    saved = (workspace / "configuration-assessment.json").read_bytes()
    settled = assessment()
    assert set(settled["owner_managed_concerns"]) == {"diagnostics", "assignment", "modules", "invocation"}
    assert "no readiness" in settled["settlement_boundary"]
    assert settled["machine_readiness"] == "not-certified-by-configuration-assessment"
    # Shared preference evidence must not incorporate machine-local choices.
    # Persist each scope with its own witness, and reject cross-scope substitution.
    local_source = workspace / "config.local.toml"

    def preference_witness(scope):
        request = call()["configuration_write"]["behavior_request"]
        request["arguments"].update(concern="preferences", scope=scope)
        behavior = call(request=request)["configuration_behavior"]
        assert behavior["setup_scope"] == scope
        return behavior["setup_witness"]

    def scoped_assessment(scope, reconsider=False):
        request = call()["configuration_write"]["setup_assessment"]["request"]
        request["arguments"].update(scope=scope, reconsider=reconsider)
        return call(request=request)["configuration_write"]["setup_assessment"]

    shared_witness = preference_witness("repository")
    local_witness = preference_witness("machine-local")
    assert shared_witness["scope"] == "repository"
    assert local_witness["scope"] == "machine-local"
    assert shared_witness != local_witness
    local = scoped_assessment("machine-local")["record_request"]
    local["arguments"]["value"]["coverage"] = "Local preferences observed; no capture or launch readiness is certified."
    local["arguments"]["value"]["dispositions"] = [
        row for row in record["arguments"]["value"]["dispositions"] if row["status"] == "owner-managed"
    ]
    local["arguments"]["value"]["dispositions"].append(
        {
            "subject": "preferences",
            "concern": "preferences",
            "status": "effective",
            "reason": "Local consumer observed",
            "observation": local_witness,
        }
    )
    shared_record = scoped_assessment("repository", reconsider=True)["record_request"]
    for request, wrong_witness in ((shared_record, local_witness), (local, shared_witness)):
        invalid = copy.deepcopy(request)
        preference = next(row for row in invalid["arguments"]["value"]["dispositions"] if row.get("concern") == "preferences")
        preference["observation"] = copy.deepcopy(wrong_witness)
        with pytest.raises(AssertionError, match="consumer effectiveness"):
            call(request=invalid)
        # Altering the visible scope cannot relabel the digest's evidence domain.
        preference["observation"]["scope"] = invalid["arguments"]["value"]["scope"]
        with pytest.raises(AssertionError, match="consumer effectiveness"):
            call(request=invalid)
    assert call(invocation=call(request=local)["decision_packet"]["primary_action"])["effect_outcome"]["status"] == "committed"
    assert call()["configuration_write"]["local_setup_assessment"]["status"] == "settled"
    local_saved = (workspace / "local/configuration-assessment.json").read_bytes()
    for path, original, wrong_witness in (
        (workspace / "configuration-assessment.json", saved, local_witness),
        (workspace / "local/configuration-assessment.json", local_saved, shared_witness),
    ):
        crossed = json.loads(original)
        next(row for row in crossed["dispositions"] if row.get("concern") == "preferences")["observation"] = wrong_witness
        path.write_text(json.dumps(crossed))
        rejected = scoped_assessment(crossed["scope"])
        assert rejected["assessment_due"] is True
        assert rejected["changed_consumers"] == ["preferences"]
        assert rejected["record_request"]
        path.write_bytes(original)
    local_source.write_text('[clarification]\nmode="ask-first"\n')
    assert assessment()["status"] == "settled"
    assert (workspace / "configuration-assessment.json").read_bytes() == saved
    stale = scoped_assessment("machine-local")
    assert stale["integration_complete"] is False
    assert stale["assessment_due"] is True
    assert stale["record_request"]
    assert ".agentic-workspace/config.local.toml" in stale["changed_dependencies"]
    assert ".agentic-workspace/config.local.toml" not in [d["identity"] for d in assessment()["record"]["dependencies"]]
    assert preference_witness("repository") == shared_witness
    assert preference_witness("machine-local") != local_witness
    local_source.unlink()
    assert call()["configuration_write"]["local_setup_assessment"]["status"] == "settled"
    assert (workspace / "local/configuration-assessment.json").read_bytes() == local_saved
    context["task"] = "Document a parser example"
    (tmp_path / "unrelated.txt").write_text("Unrelated repository change")
    assert assessment()["status"] == "settled"
    assert (workspace / "configuration-assessment.json").read_bytes() == saved
    # Common repository filenames alone do not make their edits setup changes.
    for name in ("README.md", "AGENTS.md", "SYSTEM_INTENT.md"):
        (tmp_path / name).write_text("Unrelated documentation edit.\n")
        assert assessment()["status"] == "settled"
        assert (workspace / "configuration-assessment.json").read_bytes() == saved
    # Managed-only identity changes request bounded refresh, not semantic review.
    provenance = workspace / "payload-provenance.json"
    runtime_version = json.loads(saved)["runtime_version"]
    provenance_record = {
        "kind": "agentic-workspace/payload-provenance/v1",
        "payload_schema": "agentic-workspace/payload/v1",
        "release_identity": {"package": "agentic-workspace", "version": runtime_version},
        "managed_revision": "prior-managed-bytes",
    }
    provenance.write_text(json.dumps(provenance_record))
    changed = call()["configuration_write"]
    assert changed["managed_refresh"]["required"] is True
    assert changed["setup_assessment"]["status"] == "settled"
    assert changed["setup_assessment"]["assessment_due"] is False
    provenance.write_text(json.dumps({**provenance_record, "managed_revision": changed["managed_refresh"]["revision"]}))
    assert call()["configuration_write"]["managed_refresh"]["required"] is False
    assert (workspace / "configuration-assessment.json").read_bytes() == saved
    # A skipped compatible version with the same setup basis is quiet. A source
    # material change under the same version is not hidden by a version stamp.
    path = workspace / "configuration-assessment.json"
    baseline = json.loads(saved)
    baseline["runtime_version"] = "0.0.0.dev0" if runtime_version == "0.0.0-dev.0" else runtime_version.split(".")[0] + ".0.0"
    path.write_text(json.dumps(baseline))
    assert assessment()["status"] == "settled"
    assert "record_request" not in assessment()
    baseline["basis"] = "sha256:preceding-setup-material"
    path.write_text(json.dumps(baseline))
    assert assessment()["status"] == "assessment-required"
    path.write_bytes(saved)
    guide.write_text("Changed review convention.\n")
    assert assessment()["status"] == "assessment-required"
    assert "GUIDE.md" in assessment()["changed_dependencies"]


def test_setup_dispositions_preserve_unfinished_and_incompatible_state(tmp_path, shared_core_binary, native_cli):
    workspace = tmp_path / ".agentic-workspace"
    workspace.mkdir()
    (workspace / "config.toml").write_text("[workspace]\nenabled=true\n")
    context = {"target": str(tmp_path), "task": "Implement ordinary repository work"}

    def call(**extra):
        return consume("native", shared_core_binary, native_cli, {**context, **extra})

    def assessment():
        request = call()["configuration_write"]["setup_assessment"]["request"]
        return call(request=request)["configuration_write"]["setup_assessment"]

    record = assessment()["record_request"]
    record["arguments"]["value"]["coverage"] = "Current setup material considered; local diagnostics need a new privacy choice."
    record["arguments"]["value"]["continuation"] = {"task": context["task"]}
    record["arguments"]["value"]["dispositions"] = [
        {
            "subject": "Diagnostics",
            "status": "deferred",
            "reason": "No standing privacy authorisation",
            "resume": "Use Configuration diagnostics with the source owner to resolve local capture policy.",
        }
    ]
    action = call(request=record)["decision_packet"]["primary_action"]
    assert call(invocation=action)["effect_outcome"]["status"] == "committed"
    assert assessment()["status"] == "unfinished"
    context["task"] = "Continue a different ordinary task"
    assert assessment()["record"]["dispositions"][0]["resume"]
    unchanged = call()["configuration_write"]
    assert unchanged["setup_assessment"]["review_complete"] is True
    assert unchanged["setup_assessment"]["integration_complete"] is False
    assert unchanged["setup_assessment"]["assessment_due"] is False
    assert "configuration-assessment-required" not in json.dumps(call()["decision_packet"])
    revisit = unchanged["setup_assessment"]["request"]
    revisit["arguments"]["reconsider"] = True
    assert call(request=revisit)["configuration_write"]["setup_assessment"]["assessment_due"] is True
    local_read = call()["configuration_write"]["setup_assessment"]["request"]
    local_read["arguments"]["scope"] = "machine-local"
    local = call(request=local_read)["configuration_write"]["setup_assessment"]["record_request"]
    for field in ("coverage", "dispositions", "continuation"):
        local["arguments"]["value"][field] = copy.deepcopy(record["arguments"]["value"][field])
    assert call(invocation=call(request=local)["decision_packet"]["primary_action"])["effect_outcome"]["status"] == "committed"
    (workspace / "config.local.toml").write_text("[session_logging]\nenabled=false\n")
    scoped = call()["configuration_write"]
    assert scoped["setup_assessment"]["status"] == "unfinished"
    assert scoped["local_setup_assessment"]["status"] == "assessment-required"

    invalid = assessment()["record_request"]
    invalid["arguments"]["value"]["coverage"] = "reviewed"
    invalid["arguments"]["value"]["dispositions"] = [
        {"subject": "Modules", "status": "effective", "reason": "Enabled flag", "concern": "modules", "observation": {}}
    ]
    with pytest.raises(AssertionError, match="unsupported setup settlement"):
        call(request=invalid)

    # The same filename is relevant when deliberately selected for a judgment.
    selected = call()["configuration_write"]["setup_assessment"]["request"]
    selected["arguments"]["dependencies"] = ["README.md"]
    relevant = call(request=selected)["configuration_write"]["setup_assessment"]["record_request"]
    assert call(invocation=call(request=relevant)["decision_packet"]["primary_action"])["effect_outcome"]["status"] == "committed"
    stale = assessment()["record_request"]
    (tmp_path / "README.md").write_text("Changed standing intent")
    assert assessment()["assessment_due"] is True
    assert "README.md" in assessment()["changed_dependencies"]
    with pytest.raises(AssertionError, match="basis changed"):
        call(request=stale)

    path = workspace / "configuration-assessment.json"
    saved = json.loads(path.read_text())
    major = saved["runtime_version"].split(".")[0]
    for version, status in [("99.0.0", "newer-integration-preserved"), (major + ".99.0", "newer-integration-preserved")]:
        saved["runtime_version"] = version
        path.write_text(json.dumps(saved))
        before = path.read_bytes()
        current = assessment()
        assert current["status"] == status
        assert "record_request" not in current
        payload = call()["configuration_write"]["payload_discovery_request"]
        edit = next(
            row["request"]
            for row in call(request=payload)["configuration_write"]["payload_choices"]
            if row["source"] == ".agentic-workspace/OWNERSHIP.toml"
        )
        with pytest.raises(AssertionError, match="preserve package integration"):
            call(request=edit)
        assert path.read_bytes() == before
    path.write_text('{"kind":"future-format"}')
    assert assessment()["status"] == "unavailable"
    (workspace / "config.toml").write_text("[workspace]\nenabled=false\n")
    assert call()["status"] == "inactive"
    assert "setup_assessment" not in call(maintenance="configuration")["configuration_write"]


@pytest.mark.parametrize(
    "key,value,source_name",
    [
        ("workspace.agent_instructions_file", "GUIDE.md", "config.toml"),
        ("session_logging.path_mode", "redacted", "config.local.toml"),
        ("session_logging.detail", "metadata", "config.local.toml"),
        ("modules.enabled", ["memory"], "config.toml"),
    ],
)
def test_native_write_reports_affected_owner_behavior(tmp_path, shared_core_binary, native_cli, monkeypatch, key, value, source_name):
    source = tmp_path / ".agentic-workspace" / source_name
    source.parent.mkdir()
    source.write_text(
        '[session_logging]\nenabled=true\npath_mode="absolute"\n' if key.startswith("session_logging") else "[workspace]\nenabled=true\n"
    )
    (tmp_path / "GUIDE.md").write_text("Read this repository-owned instruction before affected work.\n")
    monkeypatch.setenv("AW_SESSION_LOGICAL_IDENTITY", "configuration-consequence-fixture")
    monkeypatch.delenv("AW_SESSION_LOGGING_DISABLE", raising=False)
    context = {"target": str(tmp_path), "task": TASK}

    def call(allow_failure=False, **extra):
        return consume("native", shared_core_binary, native_cli, {**context, **extra}, allow_failure=allow_failure)

    current = call()
    request = next(r for r in current["configuration_write"]["requests"] if r["arguments"]["key"] == key)
    request["arguments"]["value"] = value
    proposed = call(request=request)
    answer = proposed["decision_packet"]["decision_request"]["response_request"]
    answer["arguments"]["answer"] = "authorize-write"
    action = call(request=answer)["decision_packet"]["primary_action"]
    assert action["operation_id"] == "configuration.write"
    native = call(invocation=action)
    assert native["effect_outcome"]["status"] == "committed"
    behavior = native["configuration_behavior"]
    assert behavior["status"] == "observed"
    assert behavior["completion_authority"] is False
    observed = behavior["observation"]
    if key == "workspace.agent_instructions_file":
        assert observed["selected_source"] == "GUIDE.md"
        assert "GUIDE.md" in json.dumps(observed["current"])
        assert observed["current"]["status"] == "source-context-delivered"
        assert "Read this repository-owned instruction" in json.dumps(observed["current"]["response"])
    elif key.startswith("session_logging"):
        assert observed["effective_policy"] == {
            "enabled": True,
            "path_mode": "redacted" if key.endswith("path_mode") else "absolute",
            "detail": value if key.endswith("detail") else "full",
        }
        assert native["session_capture"]["status"] == "capturing"
        last = events(tmp_path)[-1]
        assert last["payload"]["entry"]["command"] == "agentic-workspace invoke"
        if key.endswith("path_mode"):
            assert str(tmp_path) not in json.dumps(last)
    else:
        assert observed["enabled"] == ["memory"]
        assert observed["memory"]["status"] == "absent"
        assert observed["memory"]["status"] != "ready"  # Missing module-owned admission stays a gap.
    before = source.read_bytes()
    stale = call(invocation=action, allow_failure=True)
    assert stale["effect_outcome"]["status"] == "rejected-before-effect"
    assert source.read_bytes() == before


def test_assignment_observation_does_not_acquire_a_requirement_writer(tmp_path, shared_core_binary, native_cli):
    source = tmp_path / ".agentic-workspace/config.local.toml"
    source.parent.mkdir()
    source.write_text(
        '[delegation]\nassignment_policy="required-best-fit"\nrequired_execution_guarantees=["history.non-persisted"]\n[delegation_targets.worker]\ntarget_id="host:worker"\nlocation="external"\ntransports=[{kind="manual"}]\n'
    )

    def call(**extra):
        return consume("native", shared_core_binary, native_cli, {"target": str(tmp_path), "task": TASK, **extra})

    request = call()["configuration_write"]["behavior_request"]
    request["arguments"]["concern"] = "assignment"
    current = call(request=request)
    behavior = current["configuration_behavior"]
    assert behavior["observation"]["write_boundary"]["status"] == "unavailable"
    assert "history.non-persisted" in json.dumps(behavior)
    assert behavior["completion_authority"] is False
    judgment = current["task_requirements"]["requests"][0]
    judgment["arguments"]["required_result_classes"] = ["read-only"]
    observation = current["configuration_write"]["behavior_request"]
    observation["arguments"]["concern"] = "assignment"
    judged = call(request=[judgment, observation])
    requirements = judged["configuration_behavior"]["observation"]["requirements"]
    assert requirements["result"]["requirements"]["required_execution_guarantees"] == ["history.non-persisted"]
    candidate = requirements["execution_configurations"]["configurations"]["candidates"][0]
    assert candidate["eligible"] is False
    assert "required-execution-guarantee-unavailable" in candidate["reasons"]
    assert not (tmp_path / ".agentic-workspace/local/effects").exists()
