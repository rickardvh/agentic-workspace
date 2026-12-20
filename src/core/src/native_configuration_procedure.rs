//! Selected Configuration consequence projection over fresh responsible owners.
//! This adds no source writer, applicability rule, evidence or completion grant.
use crate::CoreError;
use serde_json::{Value, json};
use std::path::Path;

pub(crate) const READ: &str = "configuration/observe-behavior/v1";
pub(crate) const JOB: &str = "configuration/setup-job/v1";
pub(crate) const CURRENT_JOB: &str = "configuration/current-setup-job/v1";
pub(crate) const ASSESS: &str = "configuration/assess-concern/v1";
const UNFINISHED: [&str; 4] = ["pending", "deferred", "blocked", "unavailable"];

pub(crate) fn job_declarations() -> Vec<Value> {
    let concerns = json!({"enum":crate::native_configuration_assessment::CONCERNS});
    vec![
        json!({"kind":JOB,"result_kind":"agentic-workspace/setup-job/v1","input_schema":{"$schema":"https://json-schema.org/draft/2020-12/schema","type":"object","additionalProperties":false,"required":["job"],"properties":{
            "job":{"enum":["refresh-payload","expose-skill","expose-plugin","configure-behavior","assess-setup","remove-adoption"]},
            "concern":concerns,"scope":{"enum":["repository","machine-local"]},"key":{"type":"string","maxLength":128},
            "choice":{"type":"string","minLength":1,"maxLength":4096}},
            "allOf":[{"if":{"properties":{"job":{"enum":["configure-behavior","assess-setup"]}}},"then":{"required":["concern"]}}]}}),
        json!({"kind":ASSESS,"result_kind":"agentic-workspace/setup-job/v1","input_schema":{"$schema":"https://json-schema.org/draft/2020-12/schema","type":"object","additionalProperties":false,"required":["concern","judgment","reason"],"properties":{
            "concern":concerns,"scope":{"enum":["repository","machine-local"]},
            "judgment":{"enum":["working","handled-by-owner","excluded","not-relevant","pending","deferred","blocked","unavailable"]},
            "reason":{"type":"string","minLength":1,"maxLength":4096},"resume":{"type":"string","minLength":1,"maxLength":4096},
            "dependencies":{"type":"array","maxItems":64,"uniqueItems":true,"items":{"type":"string","maxLength":4096}}}}}),
    ]
}

pub(crate) fn assessment_answer(behavior: &Value, properties: &Value) -> (Value, Value) {
    let settlement = if behavior["setup_witness"].is_object() {
        Some("working")
    } else if behavior["setup_settlement"]["terminal_disposition"] == "owner-managed" {
        Some("handled-by-owner")
    } else {
        None
    };
    let judgments: Vec<_> = settlement
        .into_iter()
        .chain(["excluded", "not-relevant"])
        .chain(UNFINISHED)
        .collect();
    let mut shape = json!({
        "judgment":settlement.unwrap_or("pending"),
        "reason":"<current consumer evidence or gap>"
    });
    if settlement.is_none() {
        shape["resume"] = json!("<next responsible owner and action>");
    }
    let schema = json!({
        "type":"object","required":["judgment","reason"],"additionalProperties":false,
        "properties":{"judgment":{"enum":judgments},"reason":properties["reason"],
            "resume":properties["resume"],"dependencies":properties["dependencies"]},
        "if":{"required":["judgment"],"properties":{"judgment":{"enum":UNFINISHED}}},
        "then":{"required":["resume"],"properties":{"resume":{"pattern":"\\S"}}}
    });
    (shape, schema)
}

/// Mechanical postimage preparation stays with Configuration. The caller only
/// supplies a bounded semantic judgment; existing publication admission remains.
pub(crate) fn assessment_proposal(
    target: &Path,
    task: &str,
    request: &Value,
    current: &Value,
) -> Result<Option<Value>, CoreError> {
    if request["request_kind"] != ASSESS {
        return Ok(None);
    }
    let args = &request["arguments"];
    let concern = args["concern"].as_str().unwrap();
    let scope = args["scope"].as_str().unwrap_or("repository");
    let assessment = &current["configuration_write"]["setup_assessment"];
    let mut proposed = assessment["record_request"].clone();
    if !proposed.is_object() {
        return Err(CoreError::new(assessment["migration_gap"]["reason"].as_str().unwrap_or("No supported writable setup assessment is available; reobserve the current Configuration gap.")));
    }
    let status = match args["judgment"].as_str().unwrap() {
        "working" => "effective",
        "handled-by-owner" => "owner-managed",
        "not-relevant" => "irrelevant",
        other => other,
    };
    let mut row =
        json!({"subject":concern,"concern":concern,"status":status,"reason":args["reason"]});
    if status == "effective" {
        let witness = crate::native_configuration_assessment::consumer_witness(
            target, concern, scope, current,
        )?;
        if witness.is_null() {
            return Err(CoreError::new(format!(
                "Cannot record 'working' for {concern}: no current consumer observation is available. Re-enter start for the current setup_context.next_step. Use an unfinished judgment with its next action when the concern remains applicable."
            )));
        }
        row["observation"] = witness;
    } else if status == "owner-managed" {
        if crate::native_configuration_assessment::settlement(concern)["terminal_disposition"]
            != "owner-managed"
        {
            return Err(CoreError::new(
                "This concern requires an actual consumer observation or an unfinished judgment",
            ));
        }
    } else if UNFINISHED.contains(&status) {
        let resume = args["resume"]
            .as_str()
            .filter(|s| !s.trim().is_empty())
            .ok_or_else(|| {
                CoreError::new(
                    "Unfinished setup needs its exact owner and next action in resume. Use the current setup_context.next_step.",
                )
            })?;
        row["resume"] = json!(resume);
    }
    let value = &mut proposed["arguments"]["value"];
    let mut rows = value["dispositions"]
        .as_array()
        .cloned()
        .unwrap_or_default();
    for affected in assessment["reassessment_concerns"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
    {
        if affected == concern
            || rows.iter().any(|row| {
                row["concern"] == affected
                    && matches!(
                        row["status"].as_str(),
                        Some("pending" | "deferred" | "blocked" | "unavailable")
                    )
            })
        {
            continue;
        }
        rows.retain(|row| row["concern"] != affected && row["subject"] != affected);
        rows.push(json!({"subject":affected,"concern":affected,"status":"pending","reassessment_required":true,
            "reason":"A setup dependency or consumer observation for this concern changed.",
            "resume":format!("Use the current Configuration assessment for {affected} in {scope} scope.")}));
    }
    rows.retain(|prior| prior["concern"] != concern && prior["subject"] != concern);
    rows.push(row);
    value["dispositions"] = json!(rows);
    value["coverage"] = json!(format!(
        "Bounded current {concern} consideration: {}. Changed concerns remain pending until reconsidered.",
        args["reason"].as_str().unwrap()
    ));
    if value["dispositions"].as_array().unwrap().iter().any(|r| {
        matches!(
            r["status"].as_str(),
            Some("pending" | "deferred" | "blocked" | "unavailable")
        )
    }) {
        let next = value["dispositions"]
            .as_array()
            .unwrap()
            .iter()
            .find(|r| {
                matches!(
                    r["status"].as_str(),
                    Some("pending" | "deferred" | "blocked" | "unavailable")
                )
            })
            .unwrap()["resume"]
            .clone();
        value["continuation"] = json!({"task":task,"next_action":next});
    } else {
        value["continuation"] = Value::Null;
    }
    if value["source_reassessment"].is_object() {
        value["source_reassessment"]["reason"] = args["reason"].clone();
    }
    if value["package_migration"]["assessment_revision"].is_string() {
        value["package_migration"]["reason"] = args["reason"].clone();
    }
    Ok(Some(proposed))
}

pub(crate) fn choice_subject(choice: &Value) -> Value {
    [
        &choice["subject"],
        &choice["setting"],
        &choice["request"]["arguments"]["source"],
        &choice["request"]["arguments"]["mode"],
        &choice["request"]["request_kind"],
    ]
    .into_iter()
    .find(|value| value.is_string())
    .cloned()
    .unwrap_or(Value::Null)
}

pub(crate) fn choice_request(choice: &Value) -> &Value {
    [
        "recovery_request",
        "request",
        "expose_request",
        "remove_request",
    ]
    .into_iter()
    .map(|key| &choice[key])
    .find(|request| request.is_object())
    .unwrap_or(&choice["request"])
}

pub(crate) fn setup_view(current: &Value, changed: &[String]) -> Result<Value, CoreError> {
    let configuration = &current["configuration_write"];
    let selected = &configuration["selected_setup_job"];
    let consumers: Vec<_> = current["material"]["items"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|row| {
            let material = &row["material"];
            let owner = material["setup_consumer"].as_str()?;
            Some(if crate::native_config::module_enabled(&current["configuration"], owner) {
                json!({"owner":owner,"status":"owner-follow-through","material_id":material["id"],
                    "source":material["source"]["reference"],"need":material["summary"],
                    "procedure":".agentic-workspace/skills/workspace-setup-jumpstart/references/consumers.md",
                    "use":"Continue this task through the selected owner's current operation. Reobserve its scoped result before dropping the need from current material."})
            } else {
                json!({"owner":owner,"status":"excluded","material_id":material["id"],
                    "reason":"Current module policy excludes this owner."})
            })
        })
        .collect();
    let mut needed = Vec::new();
    if configuration["managed_refresh"]["required"] == true {
        needed.push(json!({"job":"refresh-payload","reason":"Managed package files changed; existing setup choices stay in place."}));
    }
    for field in ["setup_assessment", "local_setup_assessment"] {
        let assessment = &configuration[field];
        if assessment["assessment_due"] == true {
            let assessment_need = json!({"job":"assess-setup","scope":assessment["scope"],
                "concerns":assessment["due_concerns"],"changed_dependencies":assessment["changed_dependencies"],
                "reassessment_concerns":assessment["reassessment_concerns"],
                "reason":"Current setup sources or consumer observations need consideration."});
            // A package transition requires the migration judgment before the
            // payload writer can admit refresh.
            if matches!(
                assessment["status"].as_str(),
                Some("major-transition" | "newer-integration-preserved")
            ) {
                needed.insert(0, assessment_need);
            } else {
                needed.push(assessment_need);
            }
        }
    }
    if !selected.is_object() {
        // A caller can name an intended guidance edit before the bytes change.
        // Carry the decision to revisit that source, even when today's review
        // is current. Only actual consumer evidence can establish a setup need.
        let guidance_in_scope = if consumers.is_empty()
            && configuration["setup_assessment"].is_object()
            && crate::native_config::module_enabled(&current["configuration"], "verification")
        {
            let config = &current["configuration"];
            let instructions = config["agent_instructions_file"]
                .as_str()
                .unwrap_or("AGENTS.md");
            changed.iter().find(|path| {
                path.as_str() == instructions
                    || config["system_intent"]["sources"]
                        .as_array()
                        .into_iter()
                        .flatten()
                        .any(|source| source.as_str() == Some(path.as_str()))
            })
        } else {
            None
        };
        if needed.is_empty() && consumers.is_empty() && guidance_in_scope.is_none() {
            return Ok(Value::Null);
        }
        let mut result = json!({"needed":needed,"readiness_authority":"The responsible consumer owner still establishes readiness."});
        if let Some(first) = needed.first() {
            let mut request = configuration["setup_job_request"].clone();
            request["id"] = json!(CURRENT_JOB);
            if first["job"] == "assess-setup" {
                result["concerns"] = first["concerns"].clone();
                request["arguments"] = json!({"job":"assess-setup","scope":first["scope"]});
                if first["concerns"]
                    .as_array()
                    .is_some_and(|concerns| concerns.len() == 1)
                {
                    request["arguments"]["concern"] = first["concerns"][0].clone();
                }
            }
            result["request"] = request;
        }
        if !consumers.is_empty() {
            result["consumer_needs"] = json!(consumers);
        }
        if let Some(source) = guidance_in_scope {
            let manifest_missing =
                current["verification"]["source"]["manifest_revision"] == "absent";
            result["changed_guidance_follow_through"] = json!({"source":source,
            "procedure":".agentic-workspace/skills/workspace-setup-jumpstart/references/consumers.md",
            "use":if manifest_missing {
                "If this work changes the guidance, re-enter start after writing it. This scope currently has no Verification manifest. If the task introduces a reusable check, nominate the documented check with --setup-consumer verification and use its admitted action before validation."
            } else {
                "If this work changes a documented check, re-enter start after writing it and compare the selected route's command and path scope with the new expectation. If they differ, nominate the gap with --setup-consumer verification and use the repaired route's admitted action."
            }});
        }
        return Ok(result);
    }
    let job = selected["job"].as_str().unwrap();
    let mut choices = Vec::new();
    match job {
        "refresh-payload" => {
            for row in configuration["payload_choices"]
                .as_array()
                .into_iter()
                .flatten()
            {
                if row["status"] != "current" || row["recovery_request"].is_object() {
                    choices.push(json!({"subject":row["source"],"status":row["status"],"request":if row["recovery_request"].is_object(){&row["recovery_request"]}else{&row["request"]},"gap":row["reason"]}));
                }
            }
        }
        "expose-skill" | "expose-plugin" => {
            let key = if job == "expose-skill" {
                "skill_exposure"
            } else {
                "plugin_exposure"
            };
            choices.extend(configuration[key].as_array().into_iter().flatten().map(|r| json!({
                "subject":if job=="expose-skill" {&r["state"]["name"]}else{&r["state"]["host"]},
                "status":if job=="expose-skill" {&r["state"]["observed"]["status"]}else{&r["state"]["status"]},
                "gap":r["state"]["gap"],"expose_request":r["expose_request"],
                "remove_request":r["remove_request"],"recovery_request":r["recovery_request"]})));
        }
        "remove-adoption" => {
            choices.extend(configuration["adoption_requests"].as_array().into_iter().flatten().filter(|r|r["arguments"]["mode"] == "remove").map(|r|json!({"request":r,"effect":"Remove only the owned repository footprint; preserve custom and domain state."})));
            choices.extend(
                configuration["recovery_requests"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .map(|r| json!({"request":r,"effect":"Recover the exact prior effect."})),
            );
        }
        "configure-behavior" => {
            let choice = &configuration["selected_choice"];
            if choice["edit_request"].is_object() {
                choices.push(json!({"setting":choice["key"],"value":choice["value"],
                    "value_schema":choice["schema"],"request":choice["edit_request"],
                    "question":"What value should this setting have? Answer only value; Configuration retains its exact source and key and asks for write authorization before effects."}));
            } else {
                choices.extend(
                    configuration["choice_requests"]
                        .as_array()
                        .into_iter()
                        .flatten()
                        .map(|r| json!({"setting":r["arguments"]["key"],"request":r})),
                );
            }
        }
        "assess-setup" if configuration["setup_assessment"]["record_request"].is_object() => {
            let question = if selected["concern"] == "instructions" {
                "What does the current startup-adapter observation establish about instruction delivery? Follow any documented check through Verification."
            } else {
                "What changed for this concern, what actually works, and what owner or action remains? Configuration supplies source bindings and consumer observations."
            };
            choices.push(
                json!({"request":configuration["concern_assessment_request"],"question":question}),
            );
        }
        _ => {}
    }
    if let Some(wanted) = selected["choice"].as_str() {
        choices.retain(|choice| choice_subject(choice) == wanted);
        if choices.len() != 1 {
            return Err(CoreError::new(
                "Setup choice is not uniquely available in the current selected job; reobserve the job.",
            ));
        }
    }
    let concern = selected["concern"].as_str();
    let consumer = concern.map(|c| consumer_view(c,current)).unwrap_or(json!({"status":"not-checked","message":"Package and exposure effects establish their exact footprint; capability behavior needs its consumer's evidence."}));
    let mut result = json!({"job":job,"concern":selected["concern"],"scope":selected["scope"],
        "status":configuration["status"],"choices":choices,"consumer_verification":consumer,
        "consideration_complete":configuration["setup_assessment"]["review_complete"],
        "readiness_authority":"This setup consideration certifies no Assignment, module, launch or machine readiness."});
    if job == "assess-setup" && configuration["setup_assessment"]["migration_gap"].is_object() {
        result["status"] = json!("preserved-blocked");
        result["gap"] = configuration["setup_assessment"]["migration_gap"].clone();
    }
    if choices.len() > 1 {
        result["selection_request"] = configuration["setup_job_request"].clone();
    }
    if !consumers.is_empty() {
        result["consumer_needs"] = json!(consumers);
    }
    Ok(result)
}

fn consumer_view(concern: &str, current: &Value) -> Value {
    let behavior = &current["configuration_behavior"];
    let observation = &behavior["observation"];
    match concern {
        "instructions" => {
            let adapter_status = &observation["current"]["status"];
            let mut consumer = json!({
                "owner":"startup-adapter","source":observation["selected_source"],
                "adapter_status":adapter_status
            });
            if adapter_status == "source-context-delivered" {
                consumer["status"] = json!("verified");
                consumer["message"] = json!("The selected instruction source was delivered.");
            } else {
                consumer["status"] = json!("owner-check-required");
                consumer["message"] =
                    json!("The current startup adapter has not established instruction delivery.");
                consumer["next_request"] =
                    current["configuration_write"]["behavior_request"].clone();
            }
            consumer
        }
        "preferences" if behavior["status"] == "observed" => {
            json!({"status":"verified","owner":"configuration","message":"The selected scope's effective preferences were observed.","scope":behavior["setup_scope"]})
        }
        _ => {
            json!({"status":"owner-check-required","owner":observation["owner"],"message":crate::native_configuration_assessment::settlement(concern)["boundary"],"next_request":current["configuration_write"]["behavior_request"]})
        }
    }
}

pub(crate) fn attach_setup(target: &Path, invocation: &Value, result: &mut Value) {
    if invocation["source_owner"] != "configuration" {
        return;
    }
    let operation = invocation["operation_id"].as_str().unwrap_or("");
    let args = &invocation["arguments"]["request"]["arguments"];
    let key = args["key"].as_str().unwrap_or("");
    let job = match operation {
        crate::native_skill_exposure::OP => "expose-skill",
        crate::native_plugin_exposure::OP => "expose-plugin",
        crate::native_adoption::OP if args["mode"] == "remove" => "remove-adoption",
        crate::native_adoption::OP => "refresh-payload",
        _ if key == crate::native_configuration_assessment::KEY => "assess-setup",
        _ if key == "package.payload" => "refresh-payload",
        _ => "configure-behavior",
    };
    let committed = result["effect_outcome"]["status"] == "committed";
    let current = &result["continuation"]["result"];
    let consumer = if result["continuation_status"] != "current" {
        json!({"status":"unknown","message":"The effect is retained; current consumer observation is unavailable. Use exact reentry or recovery.","retry_effect":false})
    } else if let Some(concern) = concern(key) {
        let mut observed = current.clone();
        observed["configuration_behavior"] =
            observe(target, concern, current).unwrap_or(Value::Null);
        observed["configuration_behavior"]["setup_scope"] = json!(if args["source"]
            == ".agentic-workspace/config.local.toml"
        {
            "machine-local"
        } else {
            "repository"
        });
        consumer_view(concern, &observed)
    } else if job == "assess-setup" {
        let assessment = &current["configuration_write"]["setup_assessment"];
        let rows:Vec<_> = assessment["record"]["dispositions"].as_array().into_iter().flatten().map(|r|{
            json!({"concern":r["concern"],"status":if assessment["review_complete"] == true && matches!(r["status"].as_str(),Some("effective"|"already-effective")){"verified"}else if r["status"] == "owner-managed"{"owner-check-required"}else{"not-established"},
                "message":r["reason"],"next_action":r["resume"]})
        }).collect();
        json!({"status":"consideration-saved","consumers":rows,"message":"Only the listed current consumer observations establish behavior; other owners still establish their readiness."})
    } else {
        json!({"status":"not-checked","message":"The exact owned footprint was changed. Runtime capability behavior has not been certified."})
    };
    let gaps:Vec<_> = current["decision_packet"]["blockers"].as_array().into_iter().flatten()
        .map(|r|json!({"consequence_id":r["consequence_id"],"owner":r["owner"],"message":r["message"],"affects":r["affects"],"resolution":r["resolution"]})).collect();
    result["setup_result"] = json!({"job":job,"effect":if committed{"committed"}else{"not-established"},
        "changed_subject":args.get("source").or_else(||args.get("name")).or_else(||args.get("host")).cloned().unwrap_or(json!("owned repository footprint")),"consumer_verification":consumer,
        "remaining_gaps":gaps,"host_actions":result["value"]["host_actions"],"reentry":result["continuation"]["reentry"],
        "task_completion":"A setup effect supplies no task completion or independent review."});
}
pub(crate) fn declaration() -> Value {
    json!({"kind":READ,"result_kind":"agentic-workspace/configuration-behavior/v1","input_schema":{"$schema":"https://json-schema.org/draft/2020-12/schema","type":"object","additionalProperties":false,"required":["concern"],"properties":{"concern":{"enum":["instructions","diagnostics","assignment","modules","invocation","preferences"]},"scope":{"enum":["repository","machine-local"],"default":"repository"}}}})
}
pub(crate) fn concern(key: &str) -> Option<&'static str> {
    match key {
        "workspace.agent_instructions_file" => Some("instructions"),
        "session_logging.enabled" | "session_logging.detail" | "session_logging.path_mode" => {
            Some("diagnostics")
        }
        "modules.enabled" | "modules.independent" => Some("modules"),
        "workspace.cli_invoke" | "workspace.enabled" => Some("invocation"),
        "clarification.mode" | "workspace.improvement_latitude" => Some("preferences"),
        _ => None,
    }
}
pub(crate) fn observe(target: &Path, concern: &str, current: &Value) -> Result<Value, CoreError> {
    let config = &current["configuration"];
    let observation = match concern {
        "instructions" => {
            json!({"owner":"startup-adapter","selected_source":config["agent_instructions_file"],"current":current["startup_adapter"]})
        }
        "diagnostics" => {
            json!({"owner":"session-logging","effective_policy":crate::maintainer_logging::effective_policy(target)?,"capture_boundary":"Transport reports actual capture separately. Effective enablement is not a successful diagnostic write."})
        }
        "assignment" => {
            json!({"owner":"assignment","current":current["task_requirements"]["assignment"],"requirements":current["task_requirements"],"policy":config["assignment_policy"],"configured_requirements":config["assignment_requirements"],"write_boundary":{"status":"unavailable","source":".agentic-workspace/config.local.toml","reason":"Required execution guarantees and target declarations are outside the current Configuration writer. Use their human/source owner; do not broaden a returned editable choice."}})
        }
        "modules" => {
            json!({"owner":"selected-module-owners","enabled":config["modules"],"memory":current["memory"],"planning":current["planning"],"verification":current["verification"],"independent":current["independent_owners"],"write_boundary":"Configuration controls only its declared module choices. Module manifests and state require their existing owner operations; unavailable writers remain explicit gaps."})
        }
        "invocation" => {
            json!({"owner":"configuration","enabled":config["enabled"],"cli_invoke":config["cli_invoke"],"runtime":current["runtime_compatibility"],"boundary":"A saved invocation string does not prove that another executable can be launched."})
        }
        "preferences" => {
            json!({"owner":"configuration","clarification":config["clarification"],"improvement_latitude":config["improvement_latitude"],"boundary":"Advisory procedure preferences never answer required owner decisions or authorize effects."})
        }
        _ => return Err(CoreError::new("unsupported Configuration behavior concern")),
    };
    Ok(
        json!({"kind":"agentic-workspace/configuration-behavior/v1","status":"observed","concern":concern,"work":current["current_work"],"configuration_revision":config["revision"],"observation":observation,"setup_settlement":crate::native_configuration_assessment::settlement(concern),"remaining_restrictions":current["decision_packet"]["blockers"],"remaining_judgment":"Determine whether the established consumer behavior satisfies the requested human outcome; source publication alone does not.","completion_authority":false}),
    )
}
pub(crate) fn attach(target: &Path, invocation: &Value, result: &mut Value) {
    if invocation["source_owner"] != "configuration" {
        return;
    }
    let key = invocation["arguments"]["request"]["arguments"]["key"]
        .as_str()
        .unwrap_or("");
    let Some(concern) = concern(key) else {
        return;
    };
    let observed = if result["continuation_status"] == "current" {
        observe(target, concern, &result["continuation"]["result"])
    } else {
        Err(CoreError::new(
            "fresh affected-owner continuation unavailable",
        ))
    };
    result["configuration_behavior"] = match observed {
        Ok(observed) => observed,
        Err(e) => {
            json!({"kind":"agentic-workspace/configuration-behavior/v1","status":"unavailable","concern":concern,"reason":e.to_string(),"retry_effect":false,"completion_authority":false})
        }
    };
}
