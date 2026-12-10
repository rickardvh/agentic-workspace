//! Current Verification source and evidence visibility. This reader does not
//! authenticate producers, publish receipts, execute checks, or grant claims.
use crate::{CoreError, digest, prepare_request_value};
use cap_std::{ambient_authority, fs::Dir};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{io::Read, path::Path};

inventory::submit! { crate::native_enclave::Registration { declarations: enclave } }
pub(crate) fn enclave() -> Value {
    serde_json::from_str(include_str!("contracts/enclave.json"))
        .expect("Verification enclave contract")
}

const MANIFEST: &str = ".agentic-workspace/verification/manifest.toml";
const RECEIPTS: &str = ".agentic-workspace/proof/receipts";

/// Carry a native producer's exact evidence into fresh owner admission. This
/// prepares evidence consideration, never a sufficiency or completion answer.
pub(crate) fn proof_continuation(
    invocation: &Value,
    outcome: &Value,
    current: &Value,
) -> Option<Value> {
    if invocation["operation_id"] != "proof.report"
        || invocation["arguments"]["execute_selected"] != true
        || outcome["status"] != "applied"
    {
        return None;
    }
    let reference = outcome["value"]["publication"]["reference"].as_str()?;
    let selection = &invocation["arguments"]["selection"];
    let mut requests = Vec::new();
    let rebind = |prior: &Value, template: &Value| {
        if template.is_object()
            && [
                "kind",
                "id",
                "owner",
                "owner_revision",
                "source_revision",
                "task_identity",
                "request_kind",
            ]
            .iter()
            .all(|field| prior[*field] == template[*field])
        {
            let mut current = template.clone();
            current["arguments"] = prior["arguments"].clone();
            current
        } else {
            prior.clone()
        }
    };
    // Exact scope judgments remain source-bound. A changed source produces the
    // owner's ordinary stale/unresolved result rather than a refreshed waiver.
    if selection["strategy"]["assurance_request"].is_object() {
        requests.push(rebind(
            &selection["strategy"]["assurance_request"],
            &current["verification"]["assurance_request"],
        ));
    }
    if selection["strategy_request"].is_object() {
        requests.push(rebind(
            &selection["strategy_request"],
            &current["verification"]["strategy_request"],
        ));
    }
    let mut evidence = current["verification"]["requests"][0].clone();
    if !evidence.is_object() {
        return None;
    }
    let mut refs = selection["evidence_refs"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .map(str::to_owned)
        .collect::<Vec<_>>();
    refs.push(reference.to_owned());
    refs.sort();
    refs.dedup();
    evidence["arguments"]["evidence_refs"] = json!(refs);
    requests.push(evidence);
    Some(json!(requests))
}

pub(crate) const MAX_SOURCE_BYTES: usize = 1_048_576;
pub(crate) fn read(root: &Dir, path: &str) -> Result<Option<Vec<u8>>, String> {
    if path.is_empty()
        || path.contains('\\')
        || path
            .split('/')
            .any(|v| matches!(v, "" | "." | "..") || v.contains(':'))
    {
        return Err("source path is not repository-relative".into());
    }
    let mut prefix = std::path::PathBuf::new();
    for part in path.split('/') {
        prefix.push(part);
        match root.symlink_metadata(&prefix) {
            Ok(meta) => {
                #[cfg(windows)]
                let linked = {
                    use cap_std::fs::MetadataExt;
                    meta.file_attributes() & 0x400 != 0
                };
                #[cfg(not(windows))]
                let linked = meta.is_symlink();
                if linked {
                    return Err("Verification source cannot traverse links".into());
                }
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
            Err(_) => return Err("Verification source is unreadable".into()),
        }
    }
    let mut bytes = Vec::new();
    root.open(path)
        .map_err(|_| "Verification source is unreadable")?
        .take((MAX_SOURCE_BYTES + 1) as u64)
        .read_to_end(&mut bytes)
        .map_err(|_| "Verification source is unreadable")?;
    if bytes.len() > MAX_SOURCE_BYTES {
        return Err("Verification source exceeds bounded read".into());
    }
    Ok(Some(bytes))
}

fn sha(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

fn bounded_git_output(
    command: &mut std::process::Command,
    budget: std::time::Duration,
) -> Result<(std::process::ExitStatus, Vec<u8>), String> {
    bounded_git_output_with_limit(command, budget, 4096)
}

pub(crate) fn bounded_git_output_with_limit(
    command: &mut std::process::Command,
    budget: std::time::Duration,
    limit: usize,
) -> Result<(std::process::ExitStatus, Vec<u8>), String> {
    use std::process::Stdio;
    let deadline = std::time::Instant::now() + budget;
    let mut child = command
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|_| "git-observation-unavailable")?;
    let stdout = child.stdout.take().expect("piped stdout");
    let (sender, receiver) = std::sync::mpsc::sync_channel(1);
    std::thread::spawn(move || {
        let mut bytes = Vec::new();
        let result = stdout
            .take(limit.saturating_add(1) as u64)
            .read_to_end(&mut bytes)
            .map(|_| bytes);
        let _ = sender.send(result);
    });
    let result = loop {
        if std::time::Instant::now() >= deadline {
            break Err("git-observation-timeout".into());
        }
        match child.try_wait() {
            Ok(Some(status)) => {
                break match receiver
                    .recv_timeout(deadline.saturating_duration_since(std::time::Instant::now()))
                {
                    Ok(Ok(bytes)) if bytes.len() <= limit => Ok((status, bytes)),
                    Ok(Ok(_)) => Err("git-observation-output-exceeds-bound".into()),
                    Ok(Err(_)) => Err("git-observation-read-failed".into()),
                    Err(_) => Err("git-observation-timeout".into()),
                };
            }
            Err(_) => break Err("git-observation-process-state-unavailable".into()),
            Ok(None) => std::thread::sleep(
                std::time::Duration::from_millis(10)
                    .min(deadline.saturating_duration_since(std::time::Instant::now())),
            ),
        }
    };
    if result.is_err() {
        let _ = child.kill();
        let _ = child.wait();
    }
    result
}

fn authenticate_review(root: &Dir, target: &Path, reference: &str) -> Value {
    let rejected =
        |reason: &str| json!({"status":"unadmitted","reason":reason,"authority_effect":"none"});
    let Some(id) = reference.strip_prefix("independent-review-host-result:") else {
        return rejected("invalid-host-result-reference");
    };
    if id.is_empty()
        || !id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
    {
        return rejected("invalid-host-result-reference");
    }
    let directory = ".agentic-workspace/local/independent-review-host-results";
    let parse =
        |path: &str| -> Option<Value> { serde_json::from_slice(&read(root, path).ok()??).ok() };
    let Some(index) = parse(&format!("{directory}/index.json")) else {
        return rejected("host-result-index-unavailable");
    };
    if index["kind"] != "agentic-workspace/independent-review-host-result-index/v1" {
        return rejected("host-result-index-invalid");
    }
    let entry = &index["results"][id];
    if !entry.is_object() {
        return rejected("host-result-not-indexed");
    }
    let default_path = format!("{id}.json");
    let path = entry["path"].as_str().unwrap_or(&default_path);
    if path.starts_with('.') || path.contains(['/', '\\', ':']) {
        return rejected("host-result-index-path-invalid");
    }
    let Some(host) = parse(&format!("{directory}/{path}")) else {
        return rejected("host-result-unavailable");
    };
    if let Some(expected) = entry["host_result_digest"]
        .as_str()
        .filter(|s| !s.is_empty())
    {
        let Ok(encoded) = crate::proof_subject::compact_json(&host) else {
            return rejected("host-result-encoding-unproven");
        };
        if sha(encoded.as_bytes()) != expected {
            return rejected("host-result-index-digest-mismatch");
        }
    }
    // Git is optional host observation glue, never a product semantic fallback.
    // Missing Git on a repository cannot be mistaken for a path-only identity.
    let mut command = std::process::Command::new("git");
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        command.creation_flags(0x08000000);
    }
    command.args([
        "-C",
        &target.to_string_lossy(),
        "config",
        "--get",
        "remote.origin.url",
    ]);
    let observed = bounded_git_output(&mut command, std::time::Duration::from_secs(2));
    let remote = match observed {
        Ok((status, bytes)) if status.success() => {
            String::from_utf8_lossy(&bytes).trim().replace('\\', "/")
        }
        Ok((status, _)) if status.code() == Some(1) => String::new(),
        Err(reason)
            if reason == "git-observation-timeout"
                || reason == "git-observation-output-exceeds-bound" =>
        {
            return rejected(&reason);
        }
        _ if target.ancestors().any(|path| path.join(".git").exists()) => {
            return rejected("current-workspace-identity-observation-unavailable");
        }
        _ => String::new(),
    };
    let workspace = if remote.is_empty() {
        let observed = target.to_string_lossy();
        let path = if let Some(unc) = observed.strip_prefix(r"\\?\UNC\") {
            format!(r"\\{unc}")
        } else {
            observed
                .strip_prefix(r"\\?\")
                .unwrap_or(&observed)
                .to_owned()
        };
        format!("workspace:path:{path}")
    } else {
        let remote = remote.strip_suffix(".git").unwrap_or(&remote);
        let normalized = if let Some((host, path)) =
            remote.strip_prefix("git@").and_then(|v| v.split_once(':'))
        {
            format!("https://{host}/{path}")
        } else {
            remote.to_owned()
        };
        format!(
            "workspace:git:{}",
            normalized.trim_end_matches('/').to_lowercase()
        )
    };
    let Ok(now) = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH) else {
        return rejected("current-host-clock-unavailable");
    };
    let verdict = match crate::review_authentication::view(
        json!({"host_result_ref":reference,"host_result":host,"workspace_ref":workspace,"now_unix_micros":now.as_micros() as i64,"public_keys":null}),
    ) {
        Ok(value) if value["status"] == "admitted" => value,
        _ => return rejected("release-pinned-host-authentication-rejected"),
    };
    json!({"status":"authenticated","verdict":verdict,"authority_effect":"host-result-authentication-only",
        "remaining_gaps":["current-assignment-and-proof-subject-admission-required","current-strategy-and-runtime-evidence-required"],
        "claim_boundary":"Authentic signed host result does not itself establish current independent review or satisfy a claim."})
}

// Verification and instruction sources consume the same path selector semantics.
pub(crate) fn matches(pattern: &str, path: &str) -> bool {
    crate::instruction_applicability::matches(pattern, path)
}

// Historical publication transport uses Python json.dumps(sort_keys=True,
// ensure_ascii=True), including spaces. This is compatibility encoding, not
// another semantic identity. Exponent/large float representations fail closed.
fn publication_json(value: &Value) -> Result<String, &'static str> {
    Ok(match value {
        Value::Null => "null".into(),
        Value::Bool(value) => value.to_string(),
        Value::Number(value) => {
            let text = value.to_string();
            if value.is_f64()
                && (text.contains(['e', 'E'])
                    || value
                        .as_f64()
                        .is_none_or(|v| v != 0.0 && !(0.0001..1e16).contains(&v.abs())))
            {
                return Err("publication-number-encoding-compatibility-unproven");
            }
            text
        }
        Value::String(value) => {
            let mut text = String::from("\"");
            for ch in value.chars() {
                match ch {
                    '"' => text.push_str("\\\""),
                    '\\' => text.push_str("\\\\"),
                    '\n' => text.push_str("\\n"),
                    '\r' => text.push_str("\\r"),
                    '\t' => text.push_str("\\t"),
                    '\u{8}' => text.push_str("\\b"),
                    '\u{c}' => text.push_str("\\f"),
                    c if !(' '..='~').contains(&c) => {
                        for unit in c.encode_utf16(&mut [0; 2]) {
                            text.push_str(&format!("\\u{unit:04x}"));
                        }
                    }
                    c => text.push(c),
                }
            }
            text.push('"');
            text
        }
        Value::Array(items) => format!(
            "[{}]",
            items
                .iter()
                .map(publication_json)
                .collect::<Result<Vec<_>, _>>()?
                .join(", ")
        ),
        Value::Object(items) => {
            let mut keys: Vec<_> = items.keys().collect();
            keys.sort();
            format!(
                "{{{}}}",
                keys.into_iter()
                    .map(|key| Ok(format!(
                        "{}: {}",
                        publication_json(&json!(key))?,
                        publication_json(&items[key])?
                    )))
                    .collect::<Result<Vec<_>, &'static str>>()?
                    .join(", ")
            )
        }
    })
}

fn publication_admission(root: &Dir, id: &str, receipt: &Value) -> Value {
    let rejected = |reason: &str| json!({"status":"rejected","reason":reason});
    let index = read(root, &format!("{RECEIPTS}/index.json"))
        .ok()
        .flatten()
        .and_then(|bytes| {
            serde_json::from_slice::<Value>(
                bytes.strip_prefix(&[0xef, 0xbb, 0xbf]).unwrap_or(&bytes),
            )
            .ok()
        });
    let Some(index) = index else {
        return rejected("publication-index-unavailable-or-invalid");
    };
    let entry = &index["receipts"][id];
    if index["kind"] != "agentic-workspace/trusted-producer-receipt-index/v1" || !entry.is_object()
    {
        return rejected("publication-not-indexed");
    }
    if entry["path"] != format!("{id}.json") {
        return rejected("publication-index-path-mismatch");
    }
    let superseded = match &entry["superseded_by"] {
        Value::Null => false,
        Value::Bool(value) => *value,
        Value::Number(value) => value.as_f64() != Some(0.0),
        Value::String(value) => !value.is_empty(),
        Value::Array(value) => !value.is_empty(),
        Value::Object(value) => !value.is_empty(),
    };
    if (!entry["status"].is_null() && !entry["status"].is_string())
        || !matches!(
            entry["status"].as_str().unwrap_or("current"),
            "current" | "fresh" | "accepted"
        )
        || superseded
    {
        return rejected("publication-stale-or-superseded");
    }
    if entry["producer_class"] != "aw-proof"
        || receipt["producer_class"] != "aw-proof"
        || receipt["receipt_id"] != id
        || entry["revision"] != receipt["revision"]
        || entry["source_ref"] != receipt["source_ref"]
    {
        return rejected("publication-owner-index-mismatch");
    }
    if receipt["kind"] != "agentic-workspace/proof-receipt/v1" {
        return rejected("publication-contract-invalid");
    }
    let expected = match publication_identity(receipt) {
        Ok(value) => value,
        Err(error) => return rejected(&error.to_string()),
    };
    if &expected[..16] != id || receipt["publication_id"] != id {
        return rejected("publication-content-identity-mismatch");
    }
    json!({"status":"admitted","reason":"current-indexed-owner-publication","authority_effect":"publication-only"})
}

pub(crate) fn publication_identity(receipt: &Value) -> Result<String, CoreError> {
    if crate::repository_proof::is_repository(receipt) {
        crate::repository_proof::validate(receipt)?;
        return receipt["receipt_id"]
            .as_str()
            .map(str::to_owned)
            .ok_or_else(|| CoreError::new("repository proof identity missing"));
    }
    let identity = crate::proof_receipt::publication_identity(receipt);
    let rendered = publication_json(&identity).map_err(CoreError::new)?;
    Ok(sha(rendered.as_bytes())[..16].to_owned())
}

fn receipt_view(
    root: &Dir,
    target: &Path,
    strategy: &Value,
    reference: &str,
    task: &str,
    changed: &[String],
    work: &Value,
) -> Value {
    let work_ref = &work["id"];
    let work_revision = &work["revision"];
    let mut gaps = Vec::<String>::new();
    let local = reference.starts_with("proof://local/");
    let id = reference
        .strip_prefix(if local {
            "proof://local/"
        } else {
            "proof://receipts/"
        })
        .unwrap_or("");
    if id.is_empty()
        || !id
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'))
    {
        return json!({"reference":reference,"status":"unadmitted","gaps":["invalid-receipt-reference"]});
    }
    let receipt = if local {
        crate::native_proof::local_receipt(target, reference).ok()
    } else {
        match read(root, &format!("{RECEIPTS}/{id}.json")) {
            Ok(Some(bytes)) => serde_json::from_slice::<Value>(
                bytes.strip_prefix(&[0xef, 0xbb, 0xbf]).unwrap_or(&bytes),
            )
            .ok(),
            _ => None,
        }
    };
    let Some(receipt) = receipt else {
        return json!({"reference":reference,"status":"unadmitted","gaps":["receipt-unavailable-or-invalid"]});
    };
    let retained = local
        .then(|| {
            crate::native_proof::committed_publication(target, &receipt)
                .ok()
                .flatten()
        })
        .flatten();
    let publication = if local {
        json!({"status":"admitted","reason":"exact-local-execution-custody","scope":"retained-execution","portable":false,
            "native_publication":retained.as_ref().map(|record|&record["outcome"]["value"]["publication"])})
    } else {
        publication_admission(root, id, &receipt)
    };
    let timestamp_valid = receipt["recorded_at"]
        .as_str()
        .and_then(|value| value.parse::<toml::value::Datetime>().ok())
        .is_some_and(|value| {
            value.date.is_some() && value.time.is_some() && value.offset.is_some()
        });
    let binding = crate::proof_receipt::assignment_binding(&receipt).ok();
    let admission = crate::proof_receipt::admit(&receipt, timestamp_valid, binding.as_deref());
    if admission["admitted"] != true {
        gaps.push(
            admission["reason"]
                .as_str()
                .unwrap_or("receipt-shape-unadmitted")
                .into(),
        );
    } else if admission["proof_sufficient"] != true {
        gaps.push("receipt-result-does-not-satisfy-proof".into());
    }
    if publication["status"] != "admitted" {
        gaps.push(
            publication["reason"]
                .as_str()
                .unwrap_or("publication-unadmitted")
                .into(),
        );
    }
    if receipt["kind"] != "agentic-workspace/proof-receipt/v1" {
        gaps.push("receipt-contract-invalid".into());
    }
    let freshness_started = std::time::Instant::now();
    let mut freshness = crate::native_proof::freshness(target,task,changed,&json!({"id":work_ref,"revision":work_revision}),strategy,&receipt)
        .unwrap_or_else(|error| json!({"status":"unproven","strategy_coverage":"unproven","reason":error.to_string()}));
    let mut detail = json!({"status":"not-required"});
    if receipt["proof_subject"]["runtime"]["implementation"] == "native-aw-proof" {
        let artifact = &receipt["execution_artifact"];
        let current = publication["status"] == "admitted"
            && (crate::repository_proof::is_repository(&receipt)
                && crate::repository_proof::validate(&receipt).is_ok()
                || artifact["path"].as_str().is_some_and(|path| {
                    path.starts_with(".agentic-workspace/local/proof-receipts/runs/native-")
                        && path.ends_with("/run.json.command.json")
                        && read(root, path)
                            .ok()
                            .flatten()
                            .is_some_and(|bytes| artifact["sha256"] == sha(&bytes))
                }));
        detail = json!({"status":if current {"current"} else {"unavailable-or-stale"},"artifact":artifact});
        if !current {
            freshness["status"] = json!("unproven");
            gaps.push("native-proof-detail-unavailable-or-stale".into());
        }
    }
    freshness["validation_duration_us"] = json!(freshness_started.elapsed().as_micros());
    let judgment = crate::task_judgment::view(json!({
        "action":"classify", "task":task, "changed_paths":changed, "work_ref":work_ref, "work_revision":work_revision,
        "observations":[{"receipt":receipt, "publication_current":publication["status"] == "admitted",
            "proof_sufficient":admission["proof_sufficient"] == true, "evidence_freshness":freshness["status"]}],
        "manual_required":false,"manual_status":"", "independent_required":false,"independent_status":""
    }));
    let judgment = match judgment {
        Ok(value) => value,
        Err(error) => {
            json!({"status":"unresolved", "classifications":[{"reasons":[error.to_string()]}]})
        }
    };
    let subject = &receipt["proof_subject"];
    if subject["kind"] != "agentic-workspace/proof-subject/v1"
        || subject["identity_complete"] != true
    {
        gaps.push("proof-subject-incomplete".into());
    }
    if let Some(inputs) = subject["source_inputs"].as_array() {
        for input in inputs {
            let current = input["path"]
                .as_str()
                .and_then(|path| crate::proof_subject::source_input(root, path).ok());
            if current.as_ref() != Some(input) {
                gaps.push("proof-semantic-input-stale-or-unavailable".into());
                break;
            }
        }
    } else {
        gaps.push("proof-semantic-inputs-unavailable".into());
    }
    // A current indexed publication still does not establish its runtime,
    // strategy coverage, or independent judgment producer.
    if freshness["status"] != "reusable" {
        gaps.push("proof-runtime-compatibility-unproven".into());
    }
    if freshness["strategy_coverage"] == "unproven" {
        gaps.push("current-strategy-coverage-unproven".into());
    }
    // Keep the actual strategy failure on the evidence item so compact
    // continuation and claim material expose the same reason as full detail.
    gaps.extend(
        freshness["remaining_gaps"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(Value::as_str)
            .map(str::to_owned),
    );
    gaps.extend(
        freshness["changed_dependencies"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(Value::as_str)
            .map(|reference| format!("proof-dependency-changed:{reference}")),
    );
    let checked_scope = if publication["status"] == "admitted"
        && admission["proof_sufficient"] == true
        && admission["result_class"] == "passed"
        && freshness["status"] == "reusable"
        && freshness["strategy_coverage"] == "selected-command-covered"
        && detail["status"] == "current"
        && subject["runtime"]["implementation"] == "native-aw-proof"
        && !gaps
            .iter()
            .any(|gap| gap.starts_with("proof-semantic-input"))
    {
        json!({"task":task,"source_inputs":subject["source_inputs"],"claim":"selected-command-passed","command":freshness["command_coverage"]["command"],"completion_authority":false})
    } else {
        Value::Null
    };
    let observed_detail = if !checked_scope.is_null() {
        receipt["execution_artifact"]["path"]
            .as_str()
            .and_then(|path| read(root, path).ok().flatten())
            .filter(|bytes| receipt["execution_artifact"]["sha256"] == sha(bytes))
            .and_then(|bytes| serde_json::from_slice::<Value>(&bytes).ok())
            .unwrap_or(Value::Null)
    } else {
        Value::Null
    };
    let measurement_observations = crate::native_measurement::observations(&observed_detail);
    let future_value_candidate = crate::native_memory_learning::signal(&observed_detail);
    let guarantee = if subject["runtime"]["executor"]["kind"] == crate::proof_executor::KIND {
        "immutable-readonly-snapshot"
    } else if subject["runtime"]["implementation"] == "native-aw-proof" {
        "live-checkout-launch-and-return-only"
    } else {
        "unproven"
    };
    let mut limits = vec!["nested-tool-runtime-unobserved"];
    if guarantee == "live-checkout-launch-and-return-only" {
        limits.push("live-tree-transient-mutation-unobserved");
    }
    json!({"reference":reference,"status":if checked_scope.is_null(){"unadmitted"}else{"admitted"},"admission_scope":"selected-command","limits":limits,
        "observation":{"status":receipt["execution"]["status"],"recorded_result":receipt["result"],"recorded_at":receipt["recorded_at"],"subject":subject["id"],"command":receipt["command"],"changed_paths":receipt["changed_paths"],
            "subject_guarantee":guarantee,"current_use":freshness["status"],"execution_artifact":receipt["execution_artifact"],
            "assessment_artifact":retained.as_ref().map(|record|&record["outcome"]["value"]["assessment_artifact"])},
        "measurement_observations":measurement_observations,"future_value_candidate":future_value_candidate,"publication_admission":publication,"receipt_admission":admission,"checked_scope":checked_scope,
        "task_judgment":judgment,"detail":detail,"runtime_admission":freshness,"evidence_freshness":freshness["status"],"strategy_coverage":freshness["strategy_coverage"],"independent_review":"not-established-by-publication",
        "proof_subject":subject["id"],"gaps":gaps})
}

/// Verification owns operational route/profile declarations in its manifest.
fn admit_manifest(manifest: &Value) -> Result<(), CoreError> {
    if manifest.is_null() {
        return Ok(());
    }
    let mut schema: Value = serde_json::from_str(include_str!("contracts/manifest.schema.json"))
        .expect("Verification manifest schema");
    schema["properties"]["assurance"] =
        serde_json::from_str(include_str!("contracts/assurance.schema.json"))
            .expect("Verification assurance schema");
    crate::schema_validator(&schema, "Verification manifest")?.validate(manifest).map_err(|e| CoreError::new(format!("invalid Verification declaration at {MANIFEST}; repair source without weakening requirements: {e}")))?;
    let references =
        |row: &Value, field: &str, target: &Value, source: &str| -> Result<(), CoreError> {
            for reference in row[field]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(Value::as_str)
            {
                if target.get(reference).is_none() {
                    return Err(CoreError::new(format!(
                        "{MANIFEST}#{source}.{field}: missing declaration {reference}"
                    )));
                }
            }
            Ok(())
        };
    let assurance = &manifest["assurance"];
    for family in ["protocols", "proof_routes", "scenarios"] {
        for (id, row) in manifest[family].as_object().into_iter().flatten() {
            let source = format!("{family}.{id}");
            references(row, "protocol_refs", &manifest["protocols"], &source)?;
            references(row, "scenario_refs", &manifest["scenarios"], &source)?;
            references(row, "proof_profiles", &assurance["proof_profiles"], &source)?;
            references(
                row,
                "assurance_requirement_refs",
                &assurance["requirements"],
                &source,
            )?;
            if let Some(protocol) = row["protocol_id"].as_str()
                && manifest["protocols"].get(protocol).is_none()
            {
                return Err(CoreError::new(format!(
                    "{MANIFEST}#{source}.protocol_id: missing protocol {protocol}"
                )));
            }
        }
    }
    for family in ["requirements", "subsystem_profiles", "domain_proof_lanes"] {
        for (id, row) in assurance[family].as_object().into_iter().flatten() {
            let source = format!("assurance.{family}.{id}");
            references(row, "proof_profiles", &assurance["proof_profiles"], &source)?;
            references(
                row,
                "applies_to_proof_profiles",
                &assurance["proof_profiles"],
                &source,
            )?;
            references(
                row,
                "assurance_requirement_refs",
                &assurance["requirements"],
                &source,
            )?;
            if let Some(profile) = row["proof_profile"].as_str()
                && assurance["proof_profiles"].get(profile).is_none()
            {
                return Err(CoreError::new(format!(
                    "{MANIFEST}#{source}.proof_profile: missing profile {profile}"
                )));
            }
        }
    }
    for (id, profile) in assurance["proof_profiles"]
        .as_object()
        .into_iter()
        .flatten()
    {
        let mut commands = std::collections::BTreeSet::new();
        for field in [
            "required_commands",
            "optional_commands",
            "disallowed_commands",
        ] {
            for command in profile[field]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(Value::as_str)
            {
                if !commands.insert(command) {
                    return Err(CoreError::new(format!(
                        "{MANIFEST}#assurance.proof_profiles.{id}: contradictory command roles for {command}"
                    )));
                }
            }
        }
    }
    Ok(())
}

fn strategy_sources(config: &Value, manifest: &Value) -> Result<Value, CoreError> {
    admit_manifest(manifest)?;
    let Some(owned) = manifest.get("assurance") else {
        return Ok(config.clone());
    };
    let schema: Value = serde_json::from_str(include_str!("contracts/assurance.schema.json"))
        .expect("checked Verification owner schema");
    crate::schema_validator(&schema, "Verification strategy source")?
        .validate(owned)
        .map_err(|error| {
            CoreError::new(format!(
                "invalid Verification strategy source; preserve unsupported owner fields: {error}"
            ))
        })?;
    let mut result = config.clone();
    for (field, value) in owned.as_object().unwrap() {
        result["assurance"][field] = value.clone();
    }
    Ok(result)
}

/// Project existing subsystem scope into the same assurance owner. Ownership
/// paths establish applicability only; they confer no state custody or proof.
fn subsystem_requirements(
    root: &Dir,
    config: &mut Value,
    source: &str,
) -> Result<String, CoreError> {
    let profiles = config["assurance"]["subsystem_profiles"]
        .as_object()
        .cloned()
        .unwrap_or_default();
    if profiles.is_empty() {
        return Ok("absent".into());
    }
    if profiles.len() > 128 {
        return Err(CoreError::new("subsystem assurance exceeds bounded source"));
    }
    const OWNERSHIP: &str = ".agentic-workspace/OWNERSHIP.toml";
    let bytes = read(root, OWNERSHIP)
        .map_err(CoreError::new)?
        .ok_or_else(|| {
            CoreError::new("subsystem assurance requires its current Ownership source")
        })?;
    let parsed: toml::Value = std::str::from_utf8(&bytes)
        .map_err(|_| CoreError::new("invalid Ownership source encoding"))?
        .parse()
        .map_err(|_| CoreError::new("invalid Ownership source TOML"))?;
    let ownership = serde_json::to_value(parsed).map_err(|e| CoreError::new(e.to_string()))?;
    let subsystems = ownership["subsystems"]
        .as_array()
        .filter(|rows| rows.len() <= 128)
        .ok_or_else(|| CoreError::new("Ownership requires a bounded subsystem declaration"))?;
    for (id, profile) in profiles {
        if profile.as_object().is_none_or(|fields| {
            fields.keys().any(|key| {
                !matches!(
                    key.as_str(),
                    "assurance_level"
                        | "scope_refs"
                        | "requirement_refs"
                        | "required_evidence"
                        | "proof_profile"
                        | "review_owner"
                        | "force"
                        | "blocked_without_evidence"
                        | "claim_boundary"
                        | "notes"
                )
            })
        }) {
            return Err(CoreError::new(format!(
                "subsystem assurance has unsupported semantics: {id}"
            )));
        }
        let matched: Vec<_> = subsystems.iter().filter(|row| row["id"] == id).collect();
        if matched.len() != 1 {
            return Err(CoreError::new(format!(
                "subsystem assurance requires one current Ownership declaration: {id}"
            )));
        }
        let paths = matched[0]["paths"]
            .as_array()
            .filter(|paths| !paths.is_empty() && paths.len() <= 128)
            .ok_or_else(|| {
                CoreError::new(format!("subsystem scope requires bounded paths: {id}"))
            })?;
        if paths.iter().any(|path| {
            path.as_str().is_none_or(|path| {
                path.is_empty()
                    || path.starts_with('/')
                    || path.contains('\\')
                    || path.contains(':')
                    || path.split('/').any(|part| matches!(part, ".." | "." | ""))
            })
        }) {
            return Err(CoreError::new(format!(
                "subsystem scope has unsupported paths: {id}"
            )));
        }
        if profile["scope_refs"]
            .as_array()
            .into_iter()
            .flatten()
            .any(|scope| {
                scope != &json!(format!("ownership.subsystems.{id}"))
                    && scope != &json!(format!("subsystem:{id}"))
            })
        {
            return Err(CoreError::new(format!(
                "subsystem assurance scope requires owner resolution: {id}"
            )));
        }
        let key = format!("subsystem:{id}");
        if config["assurance"]["requirements"].get(&key).is_some() {
            return Err(CoreError::new(format!(
                "subsystem assurance requirement identity collides: {id}"
            )));
        }
        let mut requirement = profile.clone();
        requirement
            .as_object_mut()
            .unwrap()
            .remove("assurance_level");
        requirement["level"] = profile["assurance_level"].clone();
        requirement["applies_to_paths"] = json!(paths);
        requirement["source_ref"] = json!(format!("{source}#assurance.subsystem_profiles.{id}"));
        requirement["authority_refs"] = json!([format!("{OWNERSHIP}#subsystems.{id}")]);
        if let Some(value) = requirement
            .as_object_mut()
            .unwrap()
            .remove("blocked_without_evidence")
        {
            requirement["blocking_claims"] = value;
        }
        config["assurance"]["requirements"][key] = requirement;
    }
    Ok(sha(&bytes))
}

/// Current domain-lane commands are execution candidates, not proof sufficiency.
/// Source metadata stays on the selected route; discovery uses bounded descriptors.
fn domain_routes(
    config: &Value,
    changed: &[String],
    source: &str,
    scope: &Value,
) -> Result<(Value, Value), CoreError> {
    let mut routes = serde_json::Map::new();
    let mut descriptors = Vec::new();
    let mut omitted = 0;
    for (id, lane) in config["assurance"]["domain_proof_lanes"]
        .as_object()
        .into_iter()
        .flatten()
    {
        let matched: Vec<&String> = changed
            .iter()
            .filter(|path| {
                lane["applies_to_paths"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .filter_map(Value::as_str)
                    .any(|pattern| matches(pattern, path))
            })
            .collect();
        let status = &scope[format!("domain:{id}")]["status"];
        if status == "not-applicable" {
            continue;
        }
        let source_ref = format!("{source}#assurance.domain_proof_lanes.{id}");
        let revision = digest(lane)?;
        let descriptor = json!({"route_id":format!("domain:{id}"),"source_ref":source_ref,"source_revision":revision,"applicability":if !matched.is_empty(){"path-matched"}else if status=="applicable"{"current-task-judgment-applicable"}else{"current-task-judgment-unresolved"},"command_count":lane["commands"].as_array().map_or(0,Vec::len),"metadata":"retained-in-source-and-selected-strategy","claim_boundary":"candidate-not-strategy-sufficiency"});
        if descriptors.len() < 32
            && serde_json::to_vec(&descriptor).is_ok_and(|bytes| bytes.len() <= 2048)
        {
            descriptors.push(descriptor);
        } else {
            omitted += 1;
        }
        if status == "applicable" {
            let mut route = lane.clone();
            route["source_kind"] = json!("config-domain-lane");
            route["source_ref"] = json!(source_ref);
            route["source_revision"] = json!(revision);
            route["matched_paths"] = json!(matched);
            routes.insert(format!("domain:{id}"), route);
        }
    }
    Ok((
        json!(routes),
        json!({"lanes":descriptors,"omitted_descriptor_count":omitted,"source":format!("{source}#assurance.domain_proof_lanes"),"boundary":"Exact path matches offer source commands. Semantic applicability, lane composition, escalation, manual evidence and claim sufficiency remain current owner obligations."}),
    ))
}
fn visible_strategy(strategy: &Value, selected: Option<&Value>) -> Value {
    let mut result = strategy.clone();
    if let Some(routes) = result["proof_routes"].as_object_mut() {
        routes.retain(|id, route| {
            !matches!(
                route["source_kind"].as_str(),
                Some("config-domain-lane" | "config-proof-profile")
            ) || selected.is_some_and(|choice| choice["route_id"] == *id)
        });
    }
    result
}

pub(crate) fn contract() -> Result<Value, CoreError> {
    let schema = crate::source_schema();
    let mut arguments_schema = schema["$defs"]["verification_claim_request"].clone();
    arguments_schema["$schema"] = schema["$schema"].clone();
    let declarations = json!([{"kind":"verification/claim/v1","result_kind":"agentic-workspace/native-verification-view/v1",
        "input_schema":arguments_schema}, crate::verification_requirements::declaration(), crate::review_authentication::declaration(), crate::native_claim_review::declaration(), crate::assurance_applicability::declaration(), crate::native_proof::declaration(), crate::native_proof::record_declaration(), crate::verification_strategy::declaration()]);
    let owner_revision = digest(&declarations)?;
    let mut contract = json!({"kind":"agentic-workspace/capability-contract/v1","revision":"pending",
        "owners":[{"owner":"verification","revision":owner_revision,"requests":declarations}],
        "restriction_authorities":[{"owner":"verification","affects":["claim:complete","claim:claim-slice-complete","claim:claim-work-complete","claim:close-parent-lane"]}]});
    contract["owners"][0]["domains"] = json!(["verification"]);
    contract["owners"][0]["effects"] = json!([{"id":"proof-execution","domain":"verification"}]);
    contract["owners"][0]["operations"] = json!([crate::native_proof::operation()]);
    crate::native_source_reconciliation::extend_contract(&mut contract["owners"][0])?;
    crate::current_evidence::extend_contract(&mut contract["owners"][0])?;
    crate::manual_review::extend_contract(&mut contract["owners"][0]);
    contract["restriction_authorities"][0]["affects"]
        .as_array_mut()
        .unwrap()
        .push(json!("effect:proof-execution"));
    contract["owners"][0]["requests"]
        .as_array_mut()
        .unwrap()
        .extend(crate::native_proof_retention::declarations());
    contract["owners"][0]["operations"]
        .as_array_mut()
        .unwrap()
        .extend(crate::native_proof_retention::operations());
    contract["owners"][0]["revision"] = json!(digest(&json!([
        contract["owners"][0]["requests"],
        contract["owners"][0]["operations"]
    ]))?);
    contract["revision"] = json!(digest(&contract)?);
    Ok(contract)
}

/// Host-only inputs are supplied by the current-work and Planning owners. A
/// public caller can request a claim judgment, never supply source admission.
pub fn view(
    target: &Path,
    task: &str,
    changed: &[String],
    current_work: &Value,
    planning_subject: Option<&Value>,
    request: Option<Value>,
) -> Result<Value, CoreError> {
    view_with_applicability(
        target,
        task,
        changed,
        current_work,
        planning_subject,
        request,
        ApplicabilityContext {
            detail: true,
            proof: true,
            facts: &Value::Null,
            request: None,
            contract: None,
            invocation: None,
        },
    )
}

pub(crate) struct ApplicabilityContext<'a> {
    pub detail: bool,
    pub proof: bool,
    pub facts: &'a Value,
    pub request: Option<Value>,
    pub contract: Option<&'a Value>,
    pub invocation: Option<&'a Value>,
}

pub(crate) fn view_with_applicability(
    target: &Path,
    task: &str,
    changed: &[String],
    current_work: &Value,
    planning_subject: Option<&Value>,
    request: Option<Value>,
    applicability: ApplicabilityContext<'_>,
) -> Result<Value, CoreError> {
    #[cfg(test)]
    crate::native_frontier::built("verification-contribution");
    let root = Dir::open_ambient_dir(target, ambient_authority())
        .map_err(|e| CoreError::new(e.to_string()))?;
    let (config, _config_revision) = crate::native_config::load(
        &root,
        ".agentic-workspace/config.toml",
        include_str!("../../../contracts/schemas/workspace_config.schema.json"),
    )
    .map_err(CoreError::new)?
    .unwrap_or((json!({}), "absent".into()));
    let mut relevant_config = config.clone();
    if let Some(fields) = relevant_config.as_object_mut() {
        fields.remove("execution_posture");
    }
    let config_revision = digest(&relevant_config)?;

    let mut gaps = Vec::<String>::new();
    let (manifest, manifest_revision) = match read(&root, MANIFEST) {
        Ok(Some(bytes)) => {
            let parsed = std::str::from_utf8(&bytes)
                .ok()
                .and_then(|text| {
                    toml::from_str::<toml::Value>(text.trim_start_matches('\u{feff}')).ok()
                })
                .and_then(|value| serde_json::to_value(value).ok());
            let value = parsed.unwrap_or(Value::Null);
            if value["schema_version"] != "agentic-workspace/verification-manifest/v1" {
                gaps.push("verification-manifest-invalid".into());
            }
            (value, sha(&bytes))
        }
        Ok(None) => (Value::Null, "absent".into()),
        Err(reason) => {
            gaps.push(reason);
            (Value::Null, "unreadable".into())
        }
    };
    if !manifest.is_null()
        && ["protocols", "proof_routes"]
            .iter()
            .any(|field| manifest.get(*field).is_some_and(|value| !value.is_object()))
    {
        gaps.push("verification-manifest-owner-sections-invalid".into());
    }
    let instruction_view = crate::native_instructions::resolve(
        target,
        changed,
        &json!({}),
        config["assurance"]["instruction_revision"]
            .as_str()
            .unwrap_or(""),
    )?;
    let mut config = strategy_sources(&config, &manifest)?;
    let subsystem_source = if manifest["assurance"].get("subsystem_profiles").is_some() {
        MANIFEST
    } else {
        ".agentic-workspace/config.toml"
    };
    let ownership_revision = subsystem_requirements(&root, &mut config, subsystem_source)?;
    let assurance_revision = digest(
        &json!({"config":config_revision,"manifest":manifest_revision,"ownership":ownership_revision}),
    )?;
    let mut assurance_input = crate::assurance_applicability::native_input(
        &config,
        &assurance_revision,
        task,
        changed,
        current_work,
        planning_subject,
        applicability.facts,
    )?;

    // Named proof scopes use the existing source-bound applicability judgment.
    // They are selectors, never assurance evidence requirements or waivers.
    let mut scope_ids = std::collections::BTreeSet::new();
    for (kind, declarations) in [
        ("protocol", &manifest["protocols"]),
        ("domain", &config["assurance"]["domain_proof_lanes"]),
    ] {
        for (id, source) in declarations.as_object().into_iter().flatten() {
            let id = format!("{kind}:{id}");
            scope_ids.insert(id.clone());
            let mut row = json!({"id":id,"force":"informational"});
            for selector in ["applies_to_paths", "applies_to_task_markers"] {
                if let Some(value) = source.get(selector) {
                    row[selector] = value.clone();
                }
            }
            assurance_input["requirements"]
                .as_array_mut()
                .unwrap()
                .push(row);
        }
    }
    let retained_scope = applicability
        .invocation
        .and_then(|i| i["arguments"]["selection"]["strategy"].get("assurance_request"))
        .filter(|v| !v.is_null())
        .cloned();
    let requests: Vec<Value> = request
        .into_iter()
        .flat_map(|value| value.as_array().cloned().unwrap_or_else(|| vec![value]))
        .chain(applicability.request)
        .chain(retained_scope)
        .collect();
    let mut current_scope_request = Value::Null;
    for request in &requests {
        if request["request_kind"] == "verification/assurance-applicability/v1" {
            if !current_scope_request.is_null() && current_scope_request != *request {
                return Err(CoreError::new(
                    "conflicting assurance applicability judgments",
                ));
            }
            current_scope_request = request.clone();
            assurance_input["judgment"] = json!({"source_revision":request["source_revision"],
                "task_identity":if request["task_identity"]==*current_work {assurance_input["task_identity"].clone()} else {request["task_identity"].clone()},
                "current_work":request["task_identity"],"decisions":request["arguments"]["decisions"]});
        }
    }
    // Public contract admission still runs below before any result is returned.
    let mut assurance = crate::assurance_applicability::view(assurance_input.clone())?;
    let mut proof_scope = serde_json::Map::new();
    assurance["requirements"]
        .as_array_mut()
        .unwrap()
        .retain(|row| {
            let id = row["id"].as_str().unwrap();
            if scope_ids.contains(id) {
                proof_scope.insert(id.to_owned(), row.clone());
                false
            } else {
                true
            }
        });
    let proof_scope = json!(proof_scope);

    let profile_source = if manifest["assurance"].get("proof_profiles").is_some() {
        MANIFEST
    } else {
        ".agentic-workspace/config.toml"
    };
    let domain_source = if manifest["assurance"].get("domain_proof_lanes").is_some() {
        MANIFEST
    } else {
        ".agentic-workspace/config.toml"
    };
    let strategy_policy = crate::verification_strategy::policy(&config, profile_source)?;
    let (domain, domain_descriptors) =
        domain_routes(&config, changed, domain_source, &proof_scope)?;
    let domain_revision = digest(&json!({"routes":domain,"descriptors":domain_descriptors}))?;
    let source_revision = digest(
        &json!({"instruction_sources":instruction_view["sources"].as_array().unwrap().iter().filter(|r|r["applicable"]==true && !r["metadata"]["checks"].as_array().unwrap().is_empty()).collect::<Vec<_>>(),"manifest_revision":manifest_revision,"domain_revision":domain_revision,"strategy_policy":strategy_policy["revision"],"assurance_source":assurance_input["source_revision"],
        "proof_scope":proof_scope,"strict_closeout":config["assurance"]["strict_closeout"],"planning_subject":planning_subject.map(|s| json!({"id":s["id"],"revision":s["revision"]}))}),
    )?;
    let mut protocols = serde_json::Map::new();
    let mut selector_gaps = Vec::new();
    if let Some(all) = manifest["protocols"].as_object() {
        for (id, protocol) in all {
            if let Some(patterns) = protocol["applies_to_paths"].as_array() {
                if patterns.iter().any(|p| p.as_str().is_none()) {
                    selector_gaps.push(format!("unsupported-path-selector:{id}"));
                }
            } else if !protocol["applies_to_paths"].is_null() {
                gaps.push(format!("invalid-path-selectors:{id}"));
            }
            if proof_scope[format!("protocol:{id}")]["status"] == "applicable" {
                protocols.insert(id.clone(), protocol.clone());
            } else if proof_scope[format!("protocol:{id}")]["status"] == "unresolved" {
                selector_gaps.push(format!(
                    "protocol-semantic-scope-requires-owner-judgment:{id}"
                ));
            }
        }
    }
    let mut routes = serde_json::Map::new();
    if let Some(all) = manifest["proof_routes"].as_object() {
        for (id, route) in all {
            if route["protocol_refs"].as_array().is_some_and(|refs| {
                refs.iter()
                    .filter_map(Value::as_str)
                    .any(|r| protocols.contains_key(r))
            }) {
                routes.insert(id.clone(), route.clone());
            }
        }
    }
    // A protocol command is a declared candidate, never a passing obligation.
    for (id, protocol) in &protocols {
        let commands: Vec<Value> = protocol["commands"]
            .as_array()
            .into_iter()
            .flatten()
            .filter(|command| {
                !routes.values().any(|route| {
                    route["protocol_refs"]
                        .as_array()
                        .is_some_and(|refs| refs.contains(&json!(id)))
                        && route["commands"]
                            .as_array()
                            .is_some_and(|commands| commands.contains(command))
                })
            })
            .cloned()
            .collect();
        if !commands.is_empty() {
            let route_id = format!("protocol:{id}");
            if routes.contains_key(&route_id) {
                return Err(CoreError::new("protocol command route identity collision"));
            }
            routes.insert(route_id, json!({"protocol_refs":[id],"commands":commands,"scenario_refs":protocol["scenario_refs"]}));
        }
    }
    let mut instruction_checks = Vec::new();
    for row in instruction_view["sources"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|r| r["applicable"] == true)
    {
        let reference = row["source"]["reference"].as_str().unwrap();
        for check in row["metadata"]["checks"].as_array().unwrap() {
            if check
                .as_str()
                .is_some_and(|c| c.starts_with("requirement:"))
            {
                continue;
            }
            let id = format!("instruction:{}", &digest(&json!([reference, check]))?[7..]);
            let mut required = json!({"id":id,"source":row["source"],"check":check,"status":"source-admission-required"});
            if row["binding_admission"]["status"] == "current" {
                if let Some(command) = check["run"].as_str() {
                    routes.insert(id.clone(),json!({"commands":[command],"protocol_refs":[],"source_kind":"instruction-check","source_ref":reference,"source_revision":row["source"]["revision"],"authority_refs":[reference]}));
                    required["route_id"] = json!(id);
                    required["status"] = json!("evidence-required");
                } else if let Some(name) = check.as_str() {
                    if let Some(route) = manifest["proof_routes"].get(name) {
                        routes.insert(name.to_owned(), route.clone());
                        for id in route["protocol_refs"]
                            .as_array()
                            .into_iter()
                            .flatten()
                            .filter_map(Value::as_str)
                        {
                            if let Some(protocol) = manifest["protocols"].get(id) {
                                protocols.insert(id.to_owned(), protocol.clone());
                            }
                        }
                        required["route_id"] = json!(name);
                        required["status"] = json!("evidence-required");
                    } else {
                        required["status"] = json!("named-check-unavailable");
                    }
                }
            }
            instruction_checks.push(required);
        }
    }
    let mut scenarios = serde_json::Map::new();
    for item in protocols.values().chain(routes.values()) {
        if let Some(refs) = item["scenario_refs"].as_array() {
            for id in refs.iter().filter_map(Value::as_str) {
                if let Some(scenario) = manifest["scenarios"].get(id) {
                    scenarios.insert(id.to_owned(), scenario.clone());
                } else {
                    gaps.push(format!("referenced-verification-scenario-unavailable:{id}"));
                }
            }
        }
    }
    for (id, route) in domain.as_object().unwrap() {
        if routes.insert(id.clone(), route.clone()).is_some() {
            return Err(CoreError::new(
                "domain proof route identity collides with manifest route",
            ));
        }
    }
    let mut strategy = json!({"source":MANIFEST,"protocols":protocols,"proof_routes":routes,"scenarios":scenarios});
    if !manifest["execution"].is_null() {
        strategy["execution"] = crate::proof_executor::configuration(target)?;
    }
    for row in assurance["requirements"].as_array().unwrap() {
        if row["status"] != "applicable" {
            continue;
        }
        let requirement = &row["source_requirement"];
        if let Some(command) = requirement["measurement"]["producer_command"].as_str() {
            let id = format!("measurement:{}", row["id"].as_str().unwrap());
            let route = json!({"source_kind":"measurement-requirement","requirement":requirement,"commands":[command],"protocol_refs":[]});
            if strategy["proof_routes"]
                .as_object_mut()
                .unwrap()
                .insert(id, route)
                .is_some()
            {
                return Err(CoreError::new("measurement proof route identity collision"));
            }
        }
    }
    let direct_subject = crate::direct_task::subject(task, changed)?;
    let subject = planning_subject.unwrap_or(&direct_subject);
    let work_ref = subject["id"].clone();
    let work_revision = subject["revision"].clone();
    let contract = contract()?;
    let owner_revision = contract["owners"][0]["revision"].clone();
    let admission_contract = applicability.contract.unwrap_or(&contract);
    let template = json!({"kind":"agentic-workspace/public-request/v1","id":"verification/claim/v1","owner":"verification",
        "owner_revision":owner_revision,"source_revision":source_revision,"capability_revision":admission_contract["revision"],
        "task_identity":current_work,"request_kind":"verification/claim/v1","arguments":{"claim_class":"slice_complete","evidence_refs":[]}});
    let mut authentication_request = template.clone();
    authentication_request["id"] = json!("verification/authenticate-host-review/v1");
    authentication_request["request_kind"] = json!("verification/authenticate-host-review/v1");
    authentication_request["arguments"] =
        json!({"host_result_ref":"independent-review-host-result:<current-indexed-ref>"});
    let mut assurance_request = template.clone();
    assurance_request["id"] = json!("verification/assurance-applicability/v1");
    assurance_request["request_kind"] = json!("verification/assurance-applicability/v1");
    assurance_request["source_revision"] = assurance_input["source_revision"].clone();
    assurance_request["arguments"] = json!({"decisions":{}});
    let mut strategy_assessment = applicability
        .invocation
        .and_then(|i| i["arguments"]["selection"]["strategy"].get("assessment"))
        .filter(|v| !v.is_null())
        .cloned();
    let mut evidence_refs = applicability
        .invocation
        .and_then(|i| i["arguments"]["selection"]["evidence_refs"].as_array())
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .map(str::to_owned)
        .collect::<Vec<_>>();
    let mut proof_choice = applicability
        .invocation
        .map(|i| i["arguments"]["selection"]["choice"].clone());
    let mut reported_observation = applicability
        .invocation
        .and_then(|i| i["arguments"]["selection"].get("reported_observation"))
        .filter(|v| !v.is_null())
        .cloned();
    let mut authentication = Value::Null;
    let mut evidence = Vec::new();
    let mut requested = false;
    let mut claim_review_request = None;
    let mut repeat_request = None;
    for request in requests {
        prepare_request_value(
            json!({"request":request,"current_work":request["task_identity"],"capability_contract":admission_contract}),
        )?;
        if request["owner"] != "verification" {
            return Err(CoreError::new("Verification request names another owner"));
        }
        let scope_request = request["request_kind"] == "verification/assurance-applicability/v1";
        let claim_request = !scope_request && request["request_kind"] != "verification/strategy/v1";
        requested |= claim_request;
        if scope_request {
            // The shared applicability owner validates its separately bound source.
        } else if request["task_identity"] != *current_work
            || request["source_revision"] != source_revision
        {
            gaps.push("verification-request-stale".into());
        } else if request["request_kind"] == "verification/strategy/v1" {
            strategy_assessment = Some(request["arguments"].clone());
        } else if request["request_kind"] == "verification/execute-selected/v1" {
            proof_choice = Some(request["arguments"].clone());
            if let Some(reference) = request["arguments"]["repeat"]["evidence_ref"].as_str() {
                repeat_request = Some(request.clone());
                let receipt = crate::native_proof::local_receipt(target, reference)?;
                let committed = crate::native_proof::committed_publication(target, &receipt)?
                    .ok_or_else(|| CoreError::new("proof-repeat-terminal-custody-required"))?;
                evidence_refs.extend(
                    committed["invocation"]["arguments"]["selection"]["evidence_refs"]
                        .as_array()
                        .into_iter()
                        .flatten()
                        .filter_map(Value::as_str)
                        .map(str::to_owned),
                );
                evidence_refs.push(reference.to_owned());
            }
        } else if request["request_kind"] == "verification/record-receipt/v1" {
            proof_choice = Some(
                json!({"route_id":request["arguments"]["route_id"],"command":request["arguments"]["command"]}),
            );
            reported_observation = Some(request["arguments"].clone());
        } else if request["request_kind"] == "verification/authenticate-host-review/v1" {
            authentication = authenticate_review(
                &root,
                target,
                request["arguments"]["host_result_ref"].as_str().unwrap(),
            );
        } else if request["request_kind"] == crate::native_claim_review::REQUEST {
            // Candidates belong to bounded work; support selection belongs to
            // this proposed judgment. Narrowing support must not erase a known
            // contradiction before the owner can assess it.
            evidence_refs.extend(
                request["arguments"]["evidence_refs"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .filter_map(Value::as_str)
                    .map(str::to_owned),
            );
            evidence_refs.extend(
                request["arguments"]["candidate_refs"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .filter_map(Value::as_str)
                    .map(str::to_owned),
            );
            claim_review_request = Some(request.clone());
        } else if let Some(refs) = request["arguments"]["evidence_refs"].as_array() {
            evidence_refs.extend(refs.iter().filter_map(Value::as_str).map(str::to_owned));
        }
    }
    let mut strategy_control = crate::verification_strategy::view(
        &strategy_policy,
        &assurance,
        planning_subject,
        strategy_assessment.as_ref(),
        applicability.detail,
    )?;
    for (id, route) in strategy_control["routes"].as_object().unwrap() {
        if strategy["proof_routes"]
            .as_object_mut()
            .unwrap()
            .insert(id.clone(), route.clone())
            .is_some()
        {
            return Err(CoreError::new(
                "profile proof route collides with source route",
            ));
        }
    }
    strategy["assessment"] = json!(strategy_assessment);
    strategy["assurance_source_revision"] = assurance_input["source_revision"].clone();
    strategy["assurance_request"] = current_scope_request;
    strategy["proof_scope"] = proof_scope.clone();
    strategy["disallowed_commands"] = strategy_control["disallowed_commands"].clone();
    strategy["selection_blocked"] = strategy_control["execution_blocked"].clone();
    strategy["selected_profile_identity"] = strategy_control["selected_profiles"].clone();
    let strategy_revision = digest(&strategy)?;
    evidence_refs.sort();
    evidence_refs.dedup();
    if evidence_refs.len() > 64 {
        return Err(CoreError::new(
            "bounded Verification work exceeds 64 candidate references; reduce the explicit work scope without discarding material observations",
        ));
    }
    evidence.extend(evidence_refs.iter().map(|reference| {
        receipt_view(
            &root,
            target,
            &strategy,
            reference,
            task,
            changed,
            &json!({"id":work_ref,"revision":work_revision}),
        )
    }));
    let measurement_admissions: serde_json::Map<String, Value> = assurance["requirements"]
        .as_array()
        .unwrap()
        .iter()
        .map(|row| {
            (
                row["id"].as_str().unwrap().to_owned(),
                crate::native_measurement::admit(row, &evidence),
            )
        })
        .collect();
    // Raw producer output stays in the hashed private execution artifact.
    for item in &mut evidence {
        item.as_object_mut()
            .unwrap()
            .remove("measurement_observations");
    }
    for check in &mut instruction_checks {
        if check["status"] == "evidence-required" {
            let commands =
                &strategy["proof_routes"][check["route_id"].as_str().unwrap()]["commands"];
            if commands.as_array().is_some_and(|commands| {
                !commands.is_empty()
                    && commands.iter().all(|command| {
                        evidence.iter().any(|e| {
                            e["checked_scope"]["claim"] == "selected-command-passed"
                                && e["runtime_admission"]["command_coverage"]["route_id"]
                                    == check["route_id"]
                                && e["runtime_admission"]["command_coverage"]["command"] == *command
                        })
                    })
            }) {
                check["status"] = json!("current");
            }
        }
    }
    let mut strategy_request = template.clone();
    strategy_request["id"] = json!("verification/strategy/v1");
    strategy_request["request_kind"] = json!("verification/strategy/v1");
    strategy_request["arguments"] = json!({"level":strategy_control["effective_level"],"profile_ids":[],"reason":"Assess the current task's sufficient proof strategy without waiving source obligations."});
    if let Some(assessment) = strategy_assessment.as_ref() {
        strategy_request["arguments"] = assessment.clone();
    }
    let mut execution = crate::native_proof::select_mode(
        target,
        task,
        changed,
        subject,
        &strategy,
        proof_choice.as_ref(),
        crate::native_proof::SelectionMode {
            report: reported_observation.as_ref(),
            alternatives: applicability.detail
                || (applicability.proof && proof_choice.is_none() && !requested),
        },
    )?;
    if execution["status"] == "selected"
        && reported_observation.is_none()
        && execution["selection"]["proof_subject"]["runtime"]["executor"]["kind"]
            != crate::proof_executor::KIND
        && instruction_view["sources"]
            .as_array()
            .into_iter()
            .flatten()
            .any(|source| {
                source["valid"] == true
                    && source["applicability"]["route_applies"] == true
                    && source["metadata"]["protect"]
                        .as_array()
                        .is_some_and(|p| !p.is_empty())
            })
    {
        execution["status"] = json!("blocked");
        execution["reason"] = json!("proof-execution-scope-unresolved");
        execution["recovery"] = crate::proof_executor::missing_declaration_recovery();
    }
    if execution["status"] == "selected" {
        evidence_refs.sort();
        evidence_refs.dedup();
        if execution["selection"]["repeat_of"].is_null() {
            execution["selection"]["evidence_refs"] = json!(evidence_refs);
        }
        execution["selection"]["strategy_request"] = if strategy_assessment.is_some() {
            strategy_request.clone()
        } else {
            Value::Null
        };
    }
    let mut execution_actions = crate::native_proof::action(
        target,
        task,
        changed,
        &execution,
        &admission_contract["revision"],
    )?;
    if let Some(request) = repeat_request {
        for action in execution_actions.as_array_mut().unwrap() {
            action["source_requests"] = json!([request]);
        }
    }
    let execution_request = |choice: Value| {
        let mut request = template.clone();
        request["request_kind"] = json!("verification/execute-selected/v1");
        request["id"] = json!("verification/execute-selected/v1");
        request["arguments"] = choice;
        request
    };
    let execution_requests: Vec<Value> = execution["choices"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|_| applicability.detail || applicability.proof)
        .cloned()
        .map(&execution_request)
        .collect();
    let mut record_requests: Vec<Value> = execution_requests
        .iter()
        .filter(|_| applicability.detail)
        .map(|request| {
            #[cfg(test)]
            crate::native_frontier::built("proof-report");
            let mut request = request.clone();
            request["request_kind"] = json!("verification/record-receipt/v1");
            request["id"] = json!("verification/record-receipt/v1");
            request["arguments"]["result"] = json!("failed");
            request
        })
        .collect();
    let mut report_request = template.clone();
    report_request["id"] = json!("verification/record-receipt/v1");
    report_request["request_kind"] = json!("verification/record-receipt/v1");
    report_request["arguments"] =
        json!({"route_id":"unresolved","command":"<reported-command>","result":"failed"});
    if applicability.detail {
        record_requests.push(report_request);
    }
    let mut prerequisite_requests = Vec::new();
    if strategy_assessment.is_some() {
        prerequisite_requests.push(strategy_request.clone());
    }
    if !strategy["assurance_request"].is_null() {
        prerequisite_requests.push(strategy["assurance_request"].clone());
    }
    let with_context = |request: Value| -> Value {
        if prerequisite_requests.is_empty() {
            return request;
        }
        let mut requests = prerequisite_requests.clone();
        requests.push(request);
        json!(requests)
    };
    let execution_requests: Vec<Value> =
        execution_requests.into_iter().map(&with_context).collect();
    let repeat_requests: Vec<Value> = evidence.iter()
        .filter(|e| e["reference"].as_str().is_some_and(|r| r.starts_with("proof://local/"))
            && e["runtime_admission"]["status"] == "reusable")
        .map(|e| {
            let mut choice = e["runtime_admission"]["command_coverage"].clone();
            choice["repeat"] = json!({"evidence_ref":e["reference"],
                "reason":"Inspect this completed observation and state why another measurement is needed."});
            with_context(execution_request(choice))
        }).collect();
    let contextual_execution_request = |choice: Value| with_context(execution_request(choice));
    let record_requests: Vec<Value> = record_requests.into_iter().map(&with_context).collect();
    let visible_strategy = visible_strategy(
        &strategy,
        if execution["status"] == "selected" {
            proof_choice.as_ref()
        } else {
            None
        },
    );
    let scoped_commands = visible_strategy["proof_routes"]
        .as_object()
        .into_iter()
        .flatten()
        .filter(|(_, route)| route["source_kind"].is_null())
        .flat_map(|(id, route)| {
            route["commands"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(Value::as_str)
                .map(move |command| (id, command))
        });
    const COMPACT_SCOPE_LIMIT: usize = 4;
    let scoped_execution: Vec<_> = if !changed.is_empty() && proof_choice.is_none() {
        scoped_commands.take(COMPACT_SCOPE_LIMIT + 1).collect()
    } else {
        Vec::new()
    };
    if !domain.as_object().unwrap().is_empty() {
        gaps.push("domain-lane-strategy-sufficiency-unresolved".into());
    }
    // A repository closeout floor also covers work without a selected protocol.
    // Only the existing source-bound claim judgment can discharge this floor.
    let strict_closeout = config["assurance"]["strict_closeout"] == true;
    let applicable = strict_closeout
        || requested
        || !protocols.is_empty()
        || !gaps.is_empty()
        || !selector_gaps.is_empty();
    if applicable {
        gaps.extend(selector_gaps.clone());
        gaps.push("current-task-claim-judgment-not-admitted".into());
        if protocols.is_empty() {
            gaps.push("current-task-strategy-requires-owner-judgment".into());
        }
    }
    let mut packet = (applicable && applicability.detail).then(|| json!({"task":task,"changed_paths":changed,"claim_class":"slice_complete",
        "task_identity":current_work,"task_claim_identity":direct_subject,"work_ref":work_ref,"work_revision":work_revision,"planning_subject":planning_subject,
        "acceptance_source":{"source":"current-task","requested_outcome":task},
        "strategy":visible_strategy,"strategy_revision":strategy_revision,
        "judgment_required":"Does this exact requested outcome and changed scope satisfy the current claim and applicable strategy?",
        "admitted_automated_evidence":evidence.iter().filter(|item| item["publication_admission"]["status"] == "admitted" && item["receipt_admission"]["proof_sufficient"] == true && item["evidence_freshness"] == "reusable").collect::<Vec<_>>(),"candidate_evidence":evidence,"known_uncertainty":gaps,
        "required_authority":"Use each selected protocol's review_owner and authority_refs; authenticate any independent producer through the existing Verification owner.",
        "judgment_ingress":"Existing Verification receipt admission; this read-only native view does not admit returned judgments.",
        "returned_judgment_requirements":["exact claim and current work/subject","current strategy and evidence references","judgment and unresolved reasons","required producer authority and independence"]}));
    let mut blockers = if applicable {
        json!([{"code":"verification-evidence-unresolved","message":"Verification has not attested this task's evidence and judgment. A query does not add a task acceptance requirement.","affects":["attestation:verification"],
            "basis":crate::restriction_basis("attestation-limit",&json!(source_revision),MANIFEST,&json!({"requested":requested,"protocols":protocols}))}])
    } else {
        json!([])
    };
    let negative_evidence = crate::native_claim_review::negative_evidence(
        &evidence,
        &strategy,
        &strategy_control["obligations"],
        &instruction_checks,
        claim_review_request.as_ref(),
    );
    for row in &negative_evidence {
        let task_failure = matches!(
            row["status"].as_str(),
            Some("required-failure" | "material-failure")
        );
        if matches!(
            row["status"].as_str(),
            Some("superseded" | "not-material" | "historical-or-unproven")
        ) {
            continue;
        }
        blockers.as_array_mut().unwrap().push(json!({"code":if task_failure {"current-check-failed"} else {"negative-evidence-relevance-unresolved"},
            "message":if task_failure {"A required check or explicitly material current observation failed. Selecting other support does not discharge it; assess a current source-supported correction or supersession."} else {"A current failed observation needs domain relevance judgment. Command availability or selection alone adds no task requirement."},
            "affects":if task_failure {json!(["claim:complete","claim:claim-work-complete","claim:claim-slice-complete"])} else {json!(["attestation:verification"])},
            "recovery":"public-request:verification/review-claim/v1",
            "basis":crate::restriction_basis(if task_failure {"task-requirement"} else {"attestation-limit"}, &json!(source_revision), row["reference"].as_str().unwrap(), row)}));
    }
    if execution["status"] == "blocked" && execution["recovery"]["kind"] == "capability-gap" {
        blockers.as_array_mut().unwrap().push(
            json!({"code":format!("verification:{}",execution["reason"].as_str().unwrap()),
            "message":execution["recovery"]["detail"],
            "recovery":execution["recovery"]["detail"],"affects":["effect:proof-execution"]}),
        );
    }
    if strict_closeout {
        blockers.as_array_mut().unwrap().push(json!({"code":"strict-closeout-judgment-required","message":"Shared strict closeout requires a current task-bound Verification claim judgment.","affects":["claim:complete","claim:claim-work-complete","claim:claim-slice-complete"],"disclose_at_claim":true,
            "basis":crate::restriction_basis("task-requirement",&json!(source_revision),"effective-assurance-policy#strict_closeout",&config["assurance"])}));
    }
    for (id, protocol) in &protocols {
        if protocol.get("review_owner").is_some()
            || protocol["independent_required"] == true
            || protocol["manual_required"] == true
        {
            blockers.as_array_mut().unwrap().push(json!({"code":format!("protocol-review-required:{id}"),
                "message":"Verification has not established the separate review named by this protocol. Apply the actual source review policy and available external evidence; an owner label is not a missing task requirement or a demand for an additional AW certificate.",
                "affects":["attestation:verification"],
                "basis":crate::restriction_basis("attestation-limit",&json!(source_revision),&format!("{MANIFEST}#protocols.{id}"),protocol)}));
        }
    }
    let assurance_rows = assurance["requirements"].as_array().unwrap();
    let derived_profile_gaps: std::collections::BTreeSet<_> = assurance_rows
        .iter()
        .filter_map(crate::verification_strategy::applicability_gap)
        .collect();
    for gap in strategy_control["gaps"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .filter(|gap| !derived_profile_gaps.contains(*gap))
    {
        blockers.as_array_mut().unwrap().push(json!({"code":gap,"message":"Current Verification strategy control remains unresolved; no profile or evidence waiver is inferred.","affects":["claim:complete","claim:claim-work-complete","claim:claim-slice-complete"]}));
    }
    for obligation in strategy_control["obligations"]
        .as_array_mut()
        .into_iter()
        .flatten()
    {
        let profile = obligation["profile_id"].as_str().unwrap();
        let mut missing = Vec::new();
        let mut references = std::collections::BTreeSet::new();
        for command in obligation["required_commands"].as_array().unwrap() {
            let supporting = evidence.iter().find(|item| {
                crate::native_proof::covers_profile(item, &strategy, profile, command)
            });
            if let Some(item) = supporting {
                references.insert(item["reference"].as_str().unwrap());
            } else {
                missing.push(command.clone());
            }
        }
        obligation["missing_commands"] = json!(missing);
        obligation["evidence_refs"] = json!(references);
        if missing.is_empty() {
            obligation["status"] = json!("current-command-evidence-satisfied");
            continue;
        }
        blockers.as_array_mut().unwrap().push(json!({"code":format!("profile-proof-required:{}",obligation["profile_id"].as_str().unwrap()),"message":"Selected proof profile requires current admitted command evidence; selection is not proof.","affects":["claim:complete","claim:claim-work-complete","claim:claim-slice-complete"]}));
    }
    let mut decisions = serde_json::Map::new();
    for (id, row) in proof_scope.as_object().unwrap() {
        if row["status"] == "unresolved" {
            decisions.insert(id.clone(), json!("unresolved"));
            blockers.as_array_mut().unwrap().push(json!({"code":format!("proof-scope-unresolved:{id}"),"message":"Named proof scope requires current applicability judgment; selection grants no proof or claim authority.","affects":["claim:complete","claim:claim-work-complete","claim:claim-slice-complete"]}));
        }
    }
    for row in assurance_rows {
        let unresolved = row["status"] == "unresolved";
        let id = row["id"].as_str().unwrap();
        if unresolved {
            decisions.insert(id.into(), json!("unresolved"));
        }
        let profile_gap = crate::verification_strategy::applicability_gap(row);
        let mut affects = std::collections::BTreeSet::new();
        if profile_gap.is_some() {
            affects.extend(
                [
                    "claim:complete",
                    "claim:claim-work-complete",
                    "claim:claim-slice-complete",
                ]
                .map(str::to_owned),
            );
        }
        if row["status"] != "not-applicable"
            && matches!(
                row["force"].as_str(),
                Some("blocking" | "required-before-closeout")
            )
        {
            affects.extend(
                row["blocking_claims"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .filter_map(Value::as_str)
                    .map(|claim| format!("claim:{claim}")),
            );
        }
        if !affects.is_empty() {
            let message = if profile_gap.is_some() {
                "Judge this source requirement's applicability once for both assurance and its proof profile. The judgment does not establish proof or claim authority."
            } else if unresolved {
                "Current source assurance applicability needs agent judgment; evidence cannot resolve scope."
            } else {
                "Current assurance evidence/measurement/review admission remains required; applicability does not prove satisfaction."
            };
            let message = match row["source_requirement"]["review_owner"].as_str() {
                Some(owner) => format!(
                    "{message} If this requirement applies, arrange the review owned by {owner} before the dependent work."
                ),
                None => message.to_owned(),
            };
            blockers.as_array_mut().unwrap().push(json!({
                "code":format!("assurance:{id}:{}",row["status"].as_str().unwrap()),
                "message":message,"affects":affects,
                "disclose_at_claim":!unresolved && row["force"] == "required-before-closeout"
                    && row["source_requirement"].get("review_owner").is_none()
                    && row["source_requirement"]["required_evidence"].as_array().is_none_or(Vec::is_empty)
                    && row["source_requirement"]["proof_profile"].is_null(),
                "basis":crate::restriction_basis("task-requirement",&json!(source_revision),MANIFEST,row)
            }));
        }
    }
    if decisions.is_empty() {
        assurance_request = Value::Null;
    } else {
        assurance_request["arguments"]["decisions"] = json!(decisions);
    }
    let current_config = crate::native_config::view(target)?;
    let claim_review = crate::native_claim_review::view(
        crate::native_claim_review::Context {
            target,
            task,
            work: current_work,
            subject,
            changed,
            config: &current_config,
            instructions: &instruction_view,
            strategy: &strategy,
            evidence: &evidence,
            negative_evidence: &negative_evidence,
            execution_request: &contextual_execution_request,
            source_revision: &source_revision,
            contract: admission_contract,
        },
        claim_review_request.as_ref(),
    )?;
    if claim_review["status"] == "current" {
        gaps.retain(|gap| {
            !matches!(
                gap.as_str(),
                "current-task-claim-judgment-not-admitted"
                    | "current-task-strategy-requires-owner-judgment"
                    | "domain-lane-strategy-sufficiency-unresolved"
            )
        });
        blockers.as_array_mut().unwrap().retain(|b| {
            b["code"] != "strict-closeout-judgment-required"
                && (b["code"] != "verification-evidence-unresolved" || !gaps.is_empty())
        });
    }
    if claim_review["status"] == "insufficient"
        && claim_review["claim"]["judgment"] == "insufficient"
    {
        blockers.as_array_mut().unwrap().push(json!({"code":"task-outcome-insufficient",
            "message":"The admitted task judgment identifies unfinished acceptance. Native bookkeeping cannot make that outcome complete.",
            "affects":["claim:complete","claim:claim-work-complete","claim:claim-slice-complete"],
            "basis":crate::restriction_basis("task-requirement",&json!(source_revision),"current-task-acceptance",&claim_review["claim"])}));
    }
    if let Some(packet) = &mut packet {
        packet["known_uncertainty"] = json!(gaps);
    }
    let assurance_gaps: Vec<Value> = assurance["requirements"].as_array().unwrap().iter().filter(|row| row["status"]!="not-applicable").map(|row| {
        let source = &row["source_requirement"];
        let profile = source["proof_profile"].as_str();
        let labels = source["required_evidence"].as_array();
        let mut missing = Vec::new();
        let mut references = std::collections::BTreeSet::new();
        // A profile declares command obligations. Other evidence labels and
        // producer requirements retain their own authority; passing commands
        // cannot attest arbitrary prose, a reviewer or source reconciliation.
        if labels.is_some_and(|labels| !labels.is_empty())
            || (profile.is_none()
                && source.get("measurement").is_none()
                && source.get("review_owner").is_none())
        {
            missing.push("required-evidence-not-admitted");
        }
        if let Some(profile) = profile {
            let declared = &strategy["proof_routes"][format!("profile:{profile}")];
            if let Some(commands) = declared["required_commands"].as_array() {
                for command in commands {
                    if let Some(item) = evidence.iter().find(|item| crate::native_proof::covers_assurance(item, &strategy, row["id"].as_str().unwrap(), profile, command)) {
                        references.insert(item["reference"].as_str().unwrap());
                    } else if !missing.contains(&"profile-command-evidence-not-admitted") {
                        missing.push("profile-command-evidence-not-admitted");
                    }
                }
            } else {
                missing.push("proof-profile-source-unavailable");
            }
        }
        let measurement = &measurement_admissions[row["id"].as_str().unwrap()];
        if source.get("measurement").is_some() {
            if measurement["status"] != "current-measurement-satisfied" { missing.push("measurement-owner-result-unavailable"); }
            else if labels.is_none_or(|labels| labels.iter().all(|label| *label == source["measurement"]["evidence_label"])) { missing.retain(|gap| *gap != "required-evidence-not-admitted"); }
        }
        if source.get("review_owner").is_some() { missing.push("required-reviewer-result-not-admitted"); }
        let external = missing.iter().any(|gap| matches!(*gap,
            "required-evidence-not-admitted" | "required-reviewer-result-not-admitted" | "source-intent-reconciliation-not-admitted"));
        let recovery = external.then(|| json!({"status":"owner-resolution-unavailable",
            "required_owner":source["review_owner"],"evidence_owner":source["evidence_owner"],"detail_route":source["detail_route"],
            "reason":"Obtain the distinct source-declared producer result. This command and semantic-claim path supplies no admission for the remaining evidence, reviewer or source-owner authority; a confirmation cannot waive it."}));
        json!({"requirement_id":row["id"],"status":if missing.is_empty(){"current-evidence-satisfied"}else{"owner-evidence-not-admitted"},"source_requirement":source,"measurement_admission":measurement,"evidence_refs":references,"missing_admissions":missing,"recovery":recovery,"rule":"Only source-linked current command evidence covers profile commands; semantic confirmation and distinct evidence/measurement/reviewer/source-owner authority remain separate."})
    }).collect();
    for row in &assurance_gaps {
        if row["status"] == "current-evidence-satisfied" {
            let code = format!(
                "assurance:{}:applicable",
                row["requirement_id"].as_str().unwrap()
            );
            blockers
                .as_array_mut()
                .unwrap()
                .retain(|blocker| blocker["code"] != code);
        }
    }
    let assurance_gaps: Vec<_> = assurance_gaps
        .into_iter()
        .filter(|row| row["status"] != "current-evidence-satisfied")
        .collect();
    let sole = sole_required_choice(
        &strategy,
        &strategy_control,
        &strategy_policy,
        &instruction_checks,
        &evidence,
        !assurance_request.is_null()
            || gaps.iter().any(|g| {
                !matches!(
                    g.as_str(),
                    "current-task-claim-judgment-not-admitted"
                        | "current-task-strategy-requires-owner-judgment"
                )
            }),
    );
    let required_execution = if let Some(choice) = sole {
        let mut request = template.clone();
        request["id"] = json!("verification/execute-selected/v1");
        request["request_kind"] = json!("verification/execute-selected/v1");
        request["arguments"] = choice;
        json!({"status":"unique-required-action","request":with_context(request),
            "authority":"Selection is settled by current Verification requirements; native action admission and remaining claim judgment still apply."})
    } else {
        json!({"status":"not-settled","request":null})
    };
    // Verification chooses the relevant next request. Presentation must not
    // infer recovery from an inventory of unrelated requests owned by us.
    for blocker in blockers.as_array_mut().unwrap() {
        let code = blocker["code"].as_str().unwrap_or("");
        let kind = if code.starts_with("proof-scope-unresolved:")
            || (code.starts_with("assurance:") && code.ends_with(":unresolved"))
        {
            Some("verification/assurance-applicability/v1")
        } else if strategy_control["gaps"]
            .as_array()
            .is_some_and(|g| g.contains(&json!(code)))
        {
            Some("verification/strategy/v1")
        } else if matches!(
            code,
            "verification-evidence-unresolved" | "strict-closeout-judgment-required"
        ) {
            if !assurance_request.is_null() {
                Some("verification/assurance-applicability/v1")
            } else if strategy_control["gaps"]
                .as_array()
                .is_some_and(|g| !g.is_empty())
            {
                Some("verification/strategy/v1")
            } else {
                Some(crate::native_claim_review::REQUEST)
            }
        } else {
            None
        };
        if let Some(kind) = kind {
            blocker["recovery"] = json!(format!("public-request:{kind}"));
        }
    }
    let status = if claim_review["status"] == "current"
        && gaps.is_empty()
        && assurance_gaps.is_empty()
        && instruction_checks
            .iter()
            .all(|check| check["status"] == "current")
        && blockers.as_array().unwrap().is_empty()
    {
        "current"
    } else if applicable || !assurance_gaps.is_empty() {
        "unresolved"
    } else {
        "not-applicable"
    };
    let mut result = json!({"kind":"agentic-workspace/native-verification-view/v1","status":status,
        "source":{"reference":MANIFEST,"revision":source_revision,"manifest_revision":manifest_revision},"strategy":visible_strategy,"strategy_revision":strategy_revision,
        "required_execution":required_execution,"strategy_control":crate::verification_strategy::public_view(&strategy_control),"strategy_request":if strategy_policy["configured"]==true {strategy_request}else{Value::Null},"domain_proof_candidates":domain_descriptors,"claim_review":claim_review,"execution":execution,"instruction_checks":instruction_checks,"execution_requests":execution_requests,"repeat_requests":repeat_requests,"record_requests":record_requests,"requests":[template],"assurance_applicability":assurance,"assurance_owner_gaps":assurance_gaps,"assurance_request":assurance_request,"authentication_request":authentication_request,"host_authentication":authentication,"capability_contract":contract,"evidence":evidence,"evidence_gaps":gaps,"selector_gaps":selector_gaps,
        "applicability_boundary":"Existing manifest path selectors only; task-marker and other configured owner applicability require current owner judgment, not native prose inference.",
        "judgment_request":packet,"claim_judgment_required":strict_closeout,"contribution":{"owner":"verification","revision":source_revision,
            "restriction_basis":crate::restriction_basis("task-requirement",&json!(source_revision),MANIFEST,&json!({"strategy":strategy_policy,"assurance":assurance,"proof_scope":proof_scope,"strict_closeout":strict_closeout})),
            "decisions":claim_review["decisions"],"blockers":blockers,"actions":execution_actions},
        "authority_effect":"read-only-no-claim-grants"});
    if !scoped_execution.is_empty() && scoped_execution.len() <= COMPACT_SCOPE_LIMIT {
        result["scoped_execution_requests"] = json!(
            scoped_execution
                .into_iter()
                .map(|(route, command)| {
                    contextual_execution_request(json!({"route_id":route,"command":command}))
                })
                .collect::<Vec<_>>()
        );
    }
    if repeat_requests.is_empty() {
        result.as_object_mut().unwrap().remove("repeat_requests");
    }
    if !negative_evidence.is_empty() {
        result["negative_evidence"] = json!(negative_evidence);
    }
    Ok(result)
}

// This is Verification policy, not a skill-side interpretation of rendered
// choices. Inspect complete current routes, including alternatives omitted by
// presentation limits. Required means an admitted instruction check or a
// selected profile obligation, never merely one protocol candidate.
fn sole_required_choice(
    strategy: &Value,
    control: &Value,
    policy: &Value,
    checks: &[Value],
    evidence: &[Value],
    unresolved: bool,
) -> Option<Value> {
    if unresolved
        || control["execution_blocked"] == true
        || control["gaps"].as_array().is_none_or(|v| !v.is_empty())
        || checks
            .iter()
            .any(|c| !matches!(c["status"].as_str(), Some("current" | "evidence-required")))
    {
        return None;
    }
    // An unselected profile is a possible strategy choice; do not equate the
    // selected catalogue with the complete source universe.
    if policy["profiles"]
        .as_object()
        .into_iter()
        .flatten()
        .any(|(id, _)| {
            !control["selected_profiles"]
                .as_array()
                .into_iter()
                .flatten()
                .any(|p| p["id"] == *id)
        })
    {
        return None;
    }
    let mut required = std::collections::BTreeSet::<(String, String)>::new();
    for obligation in control["obligations"].as_array().into_iter().flatten() {
        for command in obligation["missing_commands"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(Value::as_str)
        {
            required.insert((
                format!("profile:{}", obligation["profile_id"].as_str()?),
                command.to_owned(),
            ));
        }
    }
    for check in checks.iter().filter(|c| c["status"] == "evidence-required") {
        let route = check["route_id"].as_str()?;
        for command in strategy["proof_routes"][route]["commands"]
            .as_array()?
            .iter()
            .filter_map(Value::as_str)
        {
            if !evidence.iter().any(|e| {
                e["checked_scope"]["claim"] == "selected-command-passed"
                    && e["runtime_admission"]["command_coverage"]
                        == json!({"route_id":route,"command":command})
            }) {
                required.insert((route.to_owned(), command.to_owned()));
            }
        }
    }
    if required.len() != 1 {
        return None;
    }
    let (route, command) = required.into_iter().next()?;
    // Stop at the first different candidate; no alternative objects are built.
    if strategy["proof_routes"]
        .as_object()?
        .iter()
        .any(|(id, row)| {
            row["commands"]
                .as_array()
                .into_iter()
                .flatten()
                .any(|c| *id != route || *c != command)
        })
    {
        return None;
    }
    Some(json!({"route_id":route,"command":command}))
}

pub(crate) fn disabled(target: &std::path::Path) -> Result<Value, CoreError> {
    crate::native_config::disabled_owner(
        target,
        "verification",
        &[
            MANIFEST,
            &format!("{RECEIPTS}/index.json"),
            ".agentic-workspace/local/independent-review-host-results/index.json",
        ],
        &["effect:proof-execution", "claim:complete"],
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[ignore = "subprocess fixture for the bounded Git observation test"]
    fn git_probe_slow_fixture() {
        std::thread::sleep(std::time::Duration::from_secs(5));
    }

    #[test]
    fn git_observation_times_out_and_reaps_the_child() {
        let mut command = std::process::Command::new(std::env::current_exe().unwrap());
        command.args([
            "--exact",
            "native_verification::tests::git_probe_slow_fixture",
            "--ignored",
        ]);
        let started = std::time::Instant::now();
        let result = bounded_git_output(&mut command, std::time::Duration::from_millis(30));
        assert_eq!(result.unwrap_err(), "git-observation-timeout");
        assert!(started.elapsed() < std::time::Duration::from_secs(2));
    }
    use std::sync::atomic::{AtomicU64, Ordering};
    static SEQUENCE: AtomicU64 = AtomicU64::new(0);
    struct Repo(std::path::PathBuf);
    impl Repo {
        fn new() -> Self {
            let path = std::env::temp_dir().join(format!(
                "aw-native-verification-{}-{}",
                std::process::id(),
                SEQUENCE.fetch_add(1, Ordering::Relaxed)
            ));
            std::fs::create_dir_all(&path).unwrap();
            Self(path)
        }
        fn write(&self, path: &str, text: &str) {
            let path = self.0.join(path);
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(path, text).unwrap();
        }
    }
    impl Drop for Repo {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }
    fn work() -> Value {
        json!({"kind":"current-work","id":"host-current-task-identity"})
    }
    fn get(repo: &Repo, paths: &[&str], request: Option<Value>) -> Value {
        view(
            &repo.0,
            "current exact task",
            &paths.iter().map(|s| (*s).into()).collect::<Vec<_>>(),
            &work(),
            None,
            request,
        )
        .unwrap()
    }
    #[test]
    fn absent_and_unrelated_direct_work_stay_quiet() {
        let repo = Repo::new();
        assert_eq!(get(&repo, &["notes.txt"], None)["status"], "not-applicable");
        repo.write(
            MANIFEST,
            "schema_version='agentic-workspace/verification-manifest/v1'\n[protocols.source]\napplies_to_paths=['src/**']\n[proof_routes.source]\nprotocol_refs=['source']\ncommands=['echo current']\n",
        );
        let result = get(&repo, &["unrelated/user-note.txt"], None);
        assert_eq!(result["status"], "not-applicable");
        assert!(result["judgment_request"].is_null());
        assert!(
            result["contribution"]["blockers"]
                .as_array()
                .unwrap()
                .is_empty()
        );
    }
    #[test]
    fn actual_manifest_retains_strategy_authority_and_no_claim_grant() {
        let repo = Repo::new();
        repo.write(
            MANIFEST,
            include_str!("../../../../../.agentic-workspace/verification/manifest.toml"),
        );
        let result = get(&repo, &["AGENTS.md"], None);
        assert_eq!(result["status"], "unresolved");
        let packet = &result["judgment_request"];
        assert_eq!(packet["task_identity"], work());
        assert_eq!(
            packet["work_ref"],
            crate::direct_task::subject("current exact task", &["AGENTS.md".into()]).unwrap()["id"]
        );
        assert_eq!(packet["work_revision"], packet["work_ref"]);
        assert!(
            packet["strategy"]["protocols"]["aw_context_consistency"]["authority_refs"].is_array()
        );
        assert!(packet["strategy"]["protocols"]["aw_context_consistency"]["stale_when"].is_array());
        assert!(result["capability_contract"]["claim_authorities"].is_null());
        let decision = crate::compile_value(json!({"intent":{},"capability_contract":result["capability_contract"],"contributions":[result["contribution"]]})).unwrap();
        assert!(
            decision["claim_boundary"]["allowed"]
                .as_array()
                .unwrap()
                .is_empty()
        );
    }
    #[test]
    fn public_claim_request_is_exact_and_cannot_supply_authority() {
        let repo = Repo::new();
        let quiet = get(&repo, &[], None);
        let request = quiet["requests"][0].clone();
        assert_eq!(
            get(&repo, &[], Some(request.clone()))["status"],
            "unresolved"
        );
        let mut other = request.clone();
        other["task_identity"]["id"] = json!("other-task");
        assert!(
            get(&repo, &[], Some(other))["evidence_gaps"]
                .as_array()
                .unwrap()
                .contains(&json!("verification-request-stale"))
        );
        let mut forged = request;
        forged["arguments"]["authenticated"] = json!(true);
        assert!(
            view(
                &repo.0,
                "current exact task",
                &[],
                &work(),
                None,
                Some(forged)
            )
            .is_err()
        );
    }
    #[test]
    fn receipt_source_freshness_is_not_producer_or_task_authority() {
        let repo = Repo::new();
        repo.write("a.txt", "one");
        let receipt = json!({"kind":"agentic-workspace/proof-receipt/v1","result":"passed",
            "task_claim_judgment":{"work_ref":"legacy-python-other-task","work_revision":"legacy-revision","claim_class":"slice_complete","status":"sufficient"},
            "proof_subject":{"kind":"agentic-workspace/proof-subject/v1","id":"proof-subject:example","identity_complete":true,
                "source_inputs":[{"path":"a.txt","sha256":sha(b"one")}]}});
        repo.write(&format!("{RECEIPTS}/example.json"), &receipt.to_string());
        let mut request = get(&repo, &["a.txt"], None)["requests"][0].clone();
        request["arguments"]["evidence_refs"] = json!(["proof://receipts/example"]);
        let current = get(&repo, &["a.txt"], Some(request.clone()));
        let gaps = current["evidence"][0]["gaps"].as_array().unwrap();
        assert!(
            current["evidence"][0]["task_judgment"]["classifications"][0]["reasons"]
                .as_array()
                .unwrap()
                .contains(&json!("task-claim-mismatch-or-missing-identity"))
        );
        assert!(gaps.contains(&json!("publication-index-unavailable-or-invalid")));
        assert!(!gaps.contains(&json!("proof-semantic-input-stale-or-unavailable")));
        repo.write("a.txt", "two");
        let stale = get(&repo, &["a.txt"], Some(request));
        assert!(
            stale["evidence"][0]["gaps"]
                .as_array()
                .unwrap()
                .contains(&json!("proof-semantic-input-stale-or-unavailable"))
        );
        assert_eq!(current["strategy_revision"], stale["strategy_revision"]);
    }
    #[test]
    fn planning_subject_is_preserved_and_material_revision_stales_request() {
        let repo = Repo::new();
        let subject = json!({"id":"planning:current","revision":"semantic-one","state":"returned"});
        let first = view(&repo.0, "task", &[], &work(), Some(&subject), None).unwrap();
        let request = first["requests"][0].clone();
        let mut same = subject.clone();
        same["state"] = json!("integration-pending");
        let same = view(
            &repo.0,
            "task",
            &[],
            &work(),
            Some(&same),
            Some(request.clone()),
        )
        .unwrap();
        assert_eq!(same["judgment_request"]["work_ref"], subject["id"]);
        assert_eq!(
            same["judgment_request"]["work_revision"],
            subject["revision"]
        );
        assert!(
            !same["evidence_gaps"]
                .as_array()
                .unwrap()
                .contains(&json!("verification-request-stale"))
        );
        let mut changed = subject;
        changed["revision"] = json!("semantic-two");
        let stale = view(&repo.0, "task", &[], &work(), Some(&changed), Some(request)).unwrap();
        assert!(
            stale["evidence_gaps"]
                .as_array()
                .unwrap()
                .contains(&json!("verification-request-stale"))
        );
    }
    #[test]
    fn invalid_manifest_cannot_disappear() {
        let repo = Repo::new();
        repo.write(MANIFEST, "not valid TOML");
        assert_eq!(get(&repo, &[], None)["status"], "unresolved");
    }

    #[test]
    fn actual_python_owner_publication_admits_without_granting_evidence() {
        let fixture: Value = serde_json::from_str(include_str!(
            "../../../../../tests/fixtures/native_verification_publication.json"
        ))
        .unwrap();
        let repo = Repo::new();
        repo.write("a.txt", "one");
        let id = fixture["publication_id"].as_str().unwrap();
        let path = format!("{RECEIPTS}/{id}.json");
        repo.write(&path, &fixture["receipt"].to_string());
        repo.write(
            &format!("{RECEIPTS}/index.json"),
            &fixture["index"].to_string(),
        );
        let root = Dir::open_ambient_dir(&repo.0, ambient_authority()).unwrap();
        let reference = format!("proof://receipts/{id}");
        let result = receipt_view(
            &root,
            &repo.0,
            &Value::Null,
            &reference,
            "Current fixture task",
            &["a.txt".into()],
            &json!({"id":"planning:current","revision":"semantic-one"}),
        );
        assert_eq!(result["publication_admission"]["status"], "admitted");
        assert_eq!(result["status"], "unadmitted");
        assert_eq!(result["evidence_freshness"], "unproven");
        assert_eq!(result["task_judgment"]["matched_judgment_count"], 0); // Former Planning judgment has no exact task binding.
        assert_eq!(result["task_judgment"]["current_judgment_count"], 0);
        assert_eq!(result["strategy_coverage"], "unproven");
        let unrelated = receipt_view(
            &root,
            &repo.0,
            &Value::Null,
            &reference,
            "Current fixture task",
            &["a.txt".into()],
            &json!({"id":"other-task","revision":"semantic-one"}),
        );
        assert_eq!(unrelated["publication_admission"]["status"], "admitted");
        assert!(
            unrelated["task_judgment"]["classifications"][0]["reasons"]
                .as_array()
                .unwrap()
                .contains(&json!("task-claim-mismatch-or-missing-identity"))
        );
        repo.write("a.txt", "changed");
        let stale = receipt_view(
            &root,
            &repo.0,
            &Value::Null,
            &reference,
            "Current fixture task",
            &["a.txt".into()],
            &json!({"id":"planning:current","revision":"semantic-one"}),
        );
        assert_eq!(stale["publication_admission"]["status"], "admitted");
        assert!(
            stale["gaps"]
                .as_array()
                .unwrap()
                .contains(&json!("proof-semantic-input-stale-or-unavailable"))
        );
        let mut tampered = fixture["receipt"].clone();
        tampered["result"] = json!("failed");
        repo.write(&path, &tampered.to_string());
        assert_eq!(
            publication_admission(&root, id, &tampered)["reason"],
            "publication-content-identity-mismatch"
        );
        for (field, value, reason) in [
            (
                "revision",
                json!("other"),
                "publication-owner-index-mismatch",
            ),
            (
                "path",
                json!("../other.json"),
                "publication-index-path-mismatch",
            ),
            (
                "superseded_by",
                json!("new-publication"),
                "publication-stale-or-superseded",
            ),
            (
                "superseded_by",
                json!(true),
                "publication-stale-or-superseded",
            ),
            ("status", json!(true), "publication-stale-or-superseded"),
        ] {
            let mut index = fixture["index"].clone();
            index["receipts"][id][field] = value;
            repo.write(&format!("{RECEIPTS}/index.json"), &index.to_string());
            assert_eq!(
                publication_admission(&root, id, &fixture["receipt"])["reason"],
                reason
            );
        }
    }

    #[test]
    fn historical_identity_encoding_is_exact_and_unsupported_numbers_are_gaps() {
        let fixture: Value = serde_json::from_str(include_str!(
            "../../../../../tests/fixtures/native_verification_publication.json"
        ))
        .unwrap();
        let identity: Value =
            serde_json::from_str(fixture["publication_identity_json"].as_str().unwrap()).unwrap();
        assert_eq!(
            publication_json(&identity).unwrap(),
            fixture["publication_identity_json"].as_str().unwrap()
        );
        assert_eq!(
            publication_json(&json!([0, -12, true, false, null, 1.25, -0.0, "\u{7f}🙂"])).unwrap(),
            "[0, -12, true, false, null, 1.25, -0.0, \"\\u007f\\ud83d\\ude42\"]"
        );
        assert!(publication_json(&json!(1e30)).is_err());
        assert!(publication_json(&json!(0.000001)).is_err());
    }
}
