//! Verification's proposed source assessments and exact publication authority.
//! Domain judgment retains an assessment, never attesting human review or truth.
use crate::{CoreError, digest, native_planning};
use cap_std::{
    ambient_authority,
    fs::{Dir, OpenOptions},
};
use serde_json::{Value, json};
use std::{
    cell::RefCell,
    collections::{BTreeMap, BTreeSet},
    io::Write,
    path::Path,
    process::Command,
    time::Duration,
};

pub(crate) const REQUEST: &str = "verification/reconcile-sources/v1";
pub(crate) const OP: &str = "verification.record-source-reconciliation";
const EFFECT: &str = "proof-execution";
const SEMANTICS: &str = "source-reconciliation/v5";
const GROUP_SIZE: usize = 64;

fn err(e: impl std::fmt::Display) -> CoreError {
    CoreError::new(e.to_string())
}
fn strings(value: &Value) -> Vec<String> {
    value
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .map(str::to_owned)
        .collect()
}

pub(crate) fn extend_contract(owner: &mut Value) -> Result<(), CoreError> {
    owner["requests"].as_array_mut().unwrap().push(json!({
        "kind":REQUEST,"result_kind":"agentic-workspace/source-reconciliation/v1",
        "input_schema":{"$schema":"https://json-schema.org/draft/2020-12/schema","type":"object","additionalProperties":false,
            "properties":{"relation_id":{"type":"string"},"binding_revision":{"type":"string"},"proposal_revision":{"type":"string"},"answer":{"enum":["confirm","defer"]},"read_references":{"type":"array","minItems":1,"maxItems":16,"uniqueItems":true,"items":{"type":"string"}},
                "consumer_references":{"type":"array","minItems":1,"maxItems":GROUP_SIZE,"uniqueItems":true,"items":{"type":"string"}},
                "judgments":{"type":"object","maxProperties":64,
                "additionalProperties":{"type":"object","additionalProperties":false,
                    "properties":{"disposition":{"enum":["updated","reviewed-current"]},"reason":{"type":"string","minLength":1,"maxLength":4096}},
                    "required":["disposition","reason"]}}},"required":["binding_revision","judgments"]}}));
    owner["operations"].as_array_mut().unwrap().push(json!({"id":OP,"semantic_revision":SEMANTICS,
        "input_schema":{"$schema":"https://json-schema.org/draft/2020-12/schema","type":"object","additionalProperties":false,"properties":{
            "target":{"type":"string"},"request":{"type":"object"},"binding":{"type":"object"},"receipt_ref":{"type":"string"}},
            "required":["target","request","binding","receipt_ref"]},
        "result_kind":"agentic-workspace/source-reconciliation/v1","effects":[EFFECT],"reads":["verification"]}));
    owner["revision"] = json!(digest(&json!([owner["requests"], owner["operations"]]))?);
    Ok(())
}

fn observe(
    root: &Dir,
    path: &str,
    observations: &RefCell<BTreeMap<String, Value>>,
) -> Result<Value, CoreError> {
    if let Some(observed) = observations.borrow().get(path) {
        return Ok(observed.clone());
    }
    let used: u64 = observations
        .borrow()
        .values()
        .filter_map(|value| value["bytes"].as_u64())
        .sum();
    let observed = match crate::dependency_binding::observe_raw(
        root,
        path,
        (128 * 1024 * 1024u64).saturating_sub(used),
    ) {
        Ok(Some((revision, bytes))) => {
            json!({"status":"present","revision":revision,"bytes":bytes})
        }
        Ok(None) => json!({"status":"absent"}),
        Err(error) => json!({"status":"unavailable","reason":error.to_string(),
            "recovery":if error.to_string().contains("resolution-bound") {
                "Narrow this relation's declared observation scope within the 128 MiB resolution budget, then reobserve; dependent actions remain blocked."
            } else {"Restore a readable confined regular source within the 32 MiB identity budget, then reobserve this relation. Dependent reconciliation and proof remain blocked."}}),
    };
    observations
        .borrow_mut()
        .insert(path.to_owned(), observed.clone());
    Ok(observed)
}

// Reobserve the applicable declared path set, including newly created files.
// No prior AW event stream or comprehensive caller change list is freshness.
pub(crate) fn scope_files(root: &Dir, patterns: &[String]) -> Result<BTreeSet<String>, CoreError> {
    discover_scope(root, patterns, &[], &[], &[], DiscoveryBudget::Traversal)
}

pub(crate) fn selected_scope_files(
    root: &Dir,
    patterns: &[String],
) -> Result<BTreeSet<String>, CoreError> {
    discover_scope(root, patterns, &[], &[], &[], DiscoveryBudget::Selection)
}

fn excluded(path: &str, exclusions: &[String]) -> bool {
    ancestors(path).any(|path| matches_scope(exclusions, path))
}

fn ancestors(path: &str) -> impl Iterator<Item = &str> {
    std::iter::successors(Some(path), |path| path.rsplit_once('/').map(|(dir, _)| dir))
}

fn prune_discovery(
    path: &str,
    exclusions: &[String],
    submodule: Option<&str>,
    directory_scope: Option<&[String]>,
) -> Result<bool, CoreError> {
    if exclusions.is_empty() {
        return Ok(false);
    }
    let mut matches = ancestors(path).filter(|path| matches_scope(exclusions, path));
    let Some(submodule) = submodule else {
        return Ok(matches.next().is_some());
    };
    if let Some(nested) =
        matches.find(|candidate| within(candidate, submodule) && !within(submodule, candidate))
    {
        if directory_scope.is_some_and(|patterns| !subtree_intersects(path, patterns)) {
            return Ok(true);
        }
        return Err(err(format!(
            "source reconciliation cannot apply reconcile_exclude to {nested} inside tracked submodule {submodule} from the enclosing Git index. Narrow this relation to the intended source paths, or reconcile the submodule as its own workspace."
        )));
    }
    Ok(false)
}

fn matches_scope(patterns: &[String], path: &str) -> bool {
    patterns
        .iter()
        .any(|pattern| crate::native_verification::matches(pattern, path))
}

fn private_scope(path: &str) -> bool {
    path.split('/').any(|part| part == ".git")
        || [".agentic-workspace/local", ".agentic-workspace/proof"]
            .iter()
            .any(|prefix| {
                path == *prefix
                    || path
                        .strip_prefix(prefix)
                        .is_some_and(|p| p.starts_with('/'))
            })
}

fn discovery_root(pattern: &str) -> Option<&str> {
    let prefix = crate::instruction_applicability::literal_prefix(pattern);
    (prefix != pattern).then(|| prefix.rsplit_once('/').map_or("", |(dir, _)| dir))
}

fn index_scope(patterns: &[String]) -> BTreeSet<&str> {
    let scope: BTreeSet<_> = patterns
        .iter()
        .filter_map(|pattern| discovery_root(pattern))
        .collect();
    if scope.contains("") {
        BTreeSet::from([""])
    } else {
        scope
    }
}

fn within(path: &str, directory: &str) -> bool {
    #[cfg(windows)]
    let (path, directory) = (&*path.to_lowercase(), &*directory.to_lowercase());
    directory.is_empty()
        || path == directory
        || path
            .strip_prefix(directory)
            .is_some_and(|tail| tail.starts_with('/'))
}

struct IndexedPath {
    path: String,
    gitlink: bool,
}

pub(crate) fn index_queries(scope: &BTreeSet<&str>) -> Vec<Vec<String>> {
    if scope.contains("") {
        return vec![Vec::new()];
    }
    let case = if cfg!(windows) { ",icase" } else { "" };
    let literal = |path: &str| format!(":(literal{case}){path}");
    let mut queries = vec![scope.iter().map(|path| literal(path)).collect()];
    let mut ancestors = BTreeMap::<usize, BTreeSet<&str>>::new();
    for root in scope {
        let mut path = *root;
        while let Some((parent, _)) = path.rsplit_once('/') {
            // A root already being queried covers this ancestor.
            if scope.iter().any(|dir| within(parent, dir)) {
                break;
            }
            ancestors
                .entry(parent.split('/').count())
                .or_default()
                .insert(parent);
            path = parent;
        }
    }
    // Exclude descendants of each ancestor without excluding the separately
    // selected subtree. Different depths cannot share a negative pathspec.
    for parents in ancestors.into_values() {
        let mut specs = Vec::new();
        for parent in parents {
            let mut escaped = String::new();
            for ch in parent.chars() {
                if matches!(ch, '*' | '?' | '[' | ']' | '\\') {
                    escaped.push('\\');
                }
                escaped.push(ch);
            }
            specs.push(literal(parent));
            specs.push(format!(":(exclude,glob{case}){escaped}/**"));
        }
        queries.push(specs);
    }
    queries
}

fn tracked_paths(target: &Path, scope: &BTreeSet<&str>) -> Result<Vec<IndexedPath>, CoreError> {
    let failure = |reason: &str| {
        err(format!(
            "source reconciliation cannot apply reconcile_exclude without a bounded observation of tracked paths ({reason}). Restore Git index observation or narrow this relation's declared discovery scope before retrying."
        ))
    };
    let queries = index_queries(scope);
    if queries.iter().any(|specs| {
        specs
            .iter()
            .map(|path| path.encode_utf16().count() + 3)
            .sum::<usize>()
            > 12_000
    }) {
        return Err(failure("Git pathspec bound exceeded"));
    }
    let deadline = std::time::Instant::now() + Duration::from_secs(5);
    let mut remaining_bytes = 8 * 1024 * 1024;
    let mut paths = BTreeMap::new();
    for specs in queries {
        let remaining_time = deadline.saturating_duration_since(std::time::Instant::now());
        if remaining_time.is_zero() {
            return Err(failure("Git index observation timed out"));
        }
        let mut command = Command::new("git");
        command
            .arg("-C")
            .arg(target)
            .args([
                "-c",
                "core.fsmonitor=false",
                "ls-files",
                "--stage",
                "-z",
                "--",
            ])
            .args(specs)
            .env("GIT_OPTIONAL_LOCKS", "0")
            .env("GIT_LITERAL_PATHSPECS", "0")
            .env("GIT_GLOB_PATHSPECS", "0")
            .env("GIT_NOGLOB_PATHSPECS", "0")
            .env("GIT_ICASE_PATHSPECS", "0")
            .env_remove("GIT_INDEX_FILE")
            .env_remove("GIT_DIR")
            .env_remove("GIT_COMMON_DIR")
            .env_remove("GIT_WORK_TREE");
        let (status, output) = crate::native_verification::bounded_git_output_with_limit(
            &mut command,
            remaining_time,
            remaining_bytes,
        )
        .map_err(|reason| failure(&reason))?;
        if !status.success() {
            return Err(failure("git ls-files failed"));
        }
        remaining_bytes -= output.len();
        let output = std::str::from_utf8(&output).map_err(|_| failure("non-UTF-8 index path"))?;
        for row in output.split_terminator('\0') {
            let (header, path) = row
                .split_once('\t')
                .ok_or_else(|| failure("invalid index entry"))?;
            let gitlink = header.starts_with("160000 ");
            paths
                .entry(path.to_owned())
                .and_modify(|value| *value |= gitlink)
                .or_insert(gitlink);
        }
    }
    Ok(paths
        .into_iter()
        .map(|(path, gitlink)| IndexedPath { path, gitlink })
        .collect())
}

pub(crate) fn subtree_intersects(path: &str, patterns: &[String]) -> bool {
    let mut prefix = String::new();
    for character in path.chars() {
        match character {
            '*' => prefix.push_str("[*]"),
            '?' => prefix.push_str("[?]"),
            '[' => prefix.push_str("[[]"),
            other => prefix.push(other),
        }
    }
    prefix.push_str("/*");
    patterns
        .iter()
        .any(|pattern| crate::instruction_applicability::patterns_overlap(pattern, &prefix))
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum DiscoveryBudget {
    Traversal,
    Selection,
}

fn discover_scope(
    root: &Dir,
    patterns: &[String],
    exclusions: &[String],
    tracked: &[IndexedPath],
    explicit: &[String],
    budget: DiscoveryBudget,
) -> Result<BTreeSet<String>, CoreError> {
    const ENTRY_LIMIT: usize = 4096;
    const SELECTION_SCAN_LIMIT: usize = 65_536;
    let check_selection = budget == DiscoveryBudget::Selection;
    let walk_limit = if check_selection {
        SELECTION_SCAN_LIMIT
    } else {
        ENTRY_LIMIT
    };
    let selection_over_budget = || {
        err(format!(
            "Selected checkout inputs exceed the {ENTRY_LIMIT} file limit. Narrow the changed paths to compare them with the reviewed commit."
        ))
    };
    let over_budget = |directory: &str| {
        if check_selection {
            return err(format!(
                "Checkout observation exceeded its {walk_limit} entry scan bound at {directory:?}. Narrow the changed paths to compare them with the reviewed commit."
            ));
        }
        err(format!(
            "source reconciliation scope exceeds bounded discovery: limit {ENTRY_LIMIT} directory entries, \
             directory {directory:?}, patterns {:?} ({} total). No complete scope was produced; \
             narrow the owner's declared discovery scope. No larger-budget override is supported.",
            &patterns[..patterns.len().min(8)],
            patterns.len()
        ))
    };
    let mut paths = BTreeSet::new();
    let mut visited = BTreeSet::new();
    let mut pending = Vec::new();
    for pattern in patterns {
        if let Some(directory) = discovery_root(pattern) {
            pending.push(directory.to_owned());
            if check_selection
                && root
                    .symlink_metadata(pattern)
                    .is_ok_and(|meta| meta.is_file())
            {
                // A selector can also name a literal file such as [id].tsx.
                crate::decision_source::relative(pattern)?;
                paths.insert(pattern.clone());
            }
        } else {
            crate::decision_source::relative(pattern)?;
            paths.insert(pattern.clone());
        }
    }
    if check_selection && paths.len() > ENTRY_LIMIT {
        return Err(selection_over_budget());
    }
    // The enclosing index records a gitlink, not the submodule's files. Keep
    // ordinary confined discovery inside that tracked tree. If pruning hides
    // the route to it, start there directly without walking disposable siblings.
    let submodules: Vec<_> = tracked
        .iter()
        .filter(|entry| entry.gitlink && subtree_intersects(&entry.path, patterns))
        .map(|entry| entry.path.as_str())
        .collect();
    let containing_submodule =
        |path: &str| submodules.iter().copied().find(|root| within(path, root));
    for &submodule in &submodules {
        if excluded(submodule, exclusions) && pending.iter().any(|root| within(submodule, root)) {
            pending.push(submodule.to_owned());
        }
    }
    let mut count = 0;
    // Recover governed tracked files from the index when we prune an output tree.
    // Other indexed paths can still mask governed descendants if replaced by a directory.
    for IndexedPath { path, gitlink } in tracked {
        if *gitlink || private_scope(path) || !excluded(path, exclusions) {
            continue;
        }
        let matched = matches_scope(patterns, path);
        if !matched
            && !pending
                .iter()
                .any(|root| within(path, root) || within(root, path))
        {
            continue;
        }
        crate::decision_source::relative(path)?;
        if matched {
            count += 1;
            if count > ENTRY_LIMIT {
                return Err(over_budget(path));
            }
        }
        match root.symlink_metadata(path) {
            Ok(metadata)
                if metadata.is_dir() && (matched || subtree_intersects(path, patterns)) =>
            {
                return Err(err(format!(
                    "source reconciliation exclusion would prune tracked directory {path}; revise reconcile_exclude"
                )));
            }
            Ok(_) if matched => {
                paths.insert(path.clone());
            }
            Ok(_) => {}
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            Err(error) => return Err(err(error)),
        }
    }
    // The caller may explicitly name a matching ignored file, including a
    // deletion. Exclusions only apply to what the discovery walk infers.
    for path in explicit {
        if crate::instruction_applicability::literal_prefix(path) == path
            && !private_scope(path)
            && excluded(path, exclusions)
            && matches_scope(patterns, path)
        {
            paths.insert(path.clone());
        }
    }
    while let Some(directory) = pending.pop() {
        if !visited.insert(directory.clone()) {
            continue;
        }
        if !directory.is_empty() {
            crate::decision_source::relative(&directory)?;
            // Check every prefix without opening a directory as a file.
            crate::dependency_binding::observe_raw(
                root,
                &format!("{directory}/.aw-scope-confinement"),
                crate::dependency_binding::MAX_OBSERVATION_BYTES,
            )?;
            if prune_discovery(
                &directory,
                exclusions,
                containing_submodule(&directory),
                Some(patterns),
            )? {
                continue;
            }
        }
        let entries = match root.read_dir(if directory.is_empty() {
            "."
        } else {
            &directory
        }) {
            Ok(entries) => entries,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => continue,
            Err(e) => return Err(err(e)),
        };
        for entry in entries {
            count += 1;
            if count > walk_limit {
                return Err(over_budget(&directory));
            }
            let entry = entry.map_err(err)?;
            let name = entry
                .file_name()
                .into_string()
                .map_err(|_| err("scope filename must be UTF-8"))?;
            let path = if directory.is_empty() {
                name
            } else {
                format!("{directory}/{name}")
            };
            if private_scope(&path) {
                continue;
            }
            let meta = root.symlink_metadata(&path).map_err(err)?;
            if crate::native_routes::linked(&meta) {
                return Err(err("source reconciliation cannot traverse a linked scope"));
            }
            if meta.is_dir() {
                if (!check_selection || subtree_intersects(&path, patterns))
                    && !prune_discovery(
                        &path,
                        exclusions,
                        containing_submodule(&path),
                        Some(patterns),
                    )?
                {
                    pending.push(path);
                }
            } else if matches_scope(patterns, &path)
                && !prune_discovery(&path, exclusions, containing_submodule(&path), None)?
            {
                paths.insert(path);
                if check_selection && paths.len() > ENTRY_LIMIT {
                    return Err(selection_over_budget());
                }
            }
        }
    }
    Ok(paths)
}

fn assessment_semantics(binding: &Value) -> Value {
    // Historical custody must be verified under the semantics it recorded.
    // It is not reusable current coverage when its producer/basis changed.
    let mut semantics = json!({
        "assessment_role":"untrusted-caller-proposal",
        "decision_role":"authorize-exact-proposal-publication",
        "scope":{"relation_id":binding["relation_id"],
            "sources":binding["sources"].as_object().unwrap().keys().collect::<Vec<_>>(),
            "work_references":binding["work_postimages"].as_object().unwrap().keys().collect::<Vec<_>>(),
            "publication_scope":"this-group-only",
            "wider_completion":"not-authorized; consult current aggregate coverage"},
        "limits":{"identity_authentication":"not-claimed","assessment_authorship":"not-authenticated",
            "personal_source_review":"not-attested","semantic_truth":"judgment-not-mechanically-proven",
            "independent_review":"not-granted","completion_authority":false},
        "consequences":{"confirm":"Authorize publication of this exact proposed assessment for this group; no personal correctness attestation or independent acceptance.",
            "defer":"Do not publish this proposal; leave this group unresolved."}
    });
    if binding["semantics"] == SEMANTICS {
        semantics["decision_role"] = json!("confirm-exact-domain-assessment");
        semantics["consequences"]["confirm"] = json!(
            "Record the caller's exact assessment for this group; no human authorization, personal correctness attestation or independent acceptance."
        );
    }
    semantics
}

fn result(binding: &Value, request: &Value) -> Result<Value, CoreError> {
    let judgments = request["arguments"]["judgments"]
        .as_object()
        .ok_or_else(|| err("source judgments missing"))?;
    let expected: BTreeSet<_> = binding["sources"].as_object().unwrap().keys().collect();
    if expected != judgments.keys().collect() {
        return Err(err("judge exactly the owner-issued source set"));
    }
    if request["arguments"]["answer"] != "confirm" {
        return Err(err(
            "source judgment requires the exact bounded confirmation",
        ));
    }
    let authority = binding.get("decision_authority").cloned().unwrap_or_else(|| {
        let mut basis = json!({"kind":"exact-bounded-human-answer","request_revision":digest(request).unwrap(),"proposal_revision":request["arguments"]["proposal_revision"],"identity_authentication":"not-claimed"});
        if binding["semantics"] == SEMANTICS {
            basis["kind"] = json!("exact-bounded-domain-judgment");
            basis["human_authorization"] = json!(false);
        }
        basis
    });
    Ok(
        json!({"kind":"agentic-workspace/source-reconciliation/v1","binding_revision":digest(binding)?,
        "judgments":judgments,"assessment_semantics":assessment_semantics(binding),
        "authority_basis":authority,
        "completion_authority":false,"semantic_truth":"judgment-not-mechanically-proven"}),
    )
}

// Retained checkout evidence must not publish machine paths. Fingerprints retain
// exact target binding; local custody remains authoritative after restoration.
const TARGET_FIELDS: [&str; 3] = [
    "/invocation/arguments/target",
    "/custody/attempt/target",
    "/custody/committed/target",
];
fn portable_record(mut record: Value) -> Result<Value, CoreError> {
    let mut targets = serde_json::Map::new();
    for field in TARGET_FIELDS {
        let value = record
            .pointer_mut(field)
            .ok_or_else(|| err("reconciliation target absent"))?;
        targets.insert(field.to_owned(), json!(digest(value)?));
        *value = json!(".");
    }
    record["target_revisions"] = json!(targets);
    Ok(record)
}
fn restore_record(target: &Path, mut record: Value) -> Result<Option<Value>, CoreError> {
    let Some(expected) = record.get("target_revisions").cloned() else {
        return Ok(Some(record));
    };
    let canonical = std::fs::canonicalize(target).map_err(err)?;
    let candidates = [json!(target), json!(canonical)];
    for field in TARGET_FIELDS {
        if record.pointer(field) != Some(&json!(".")) {
            return Err(err("reconciliation relative target invalid"));
        }
    }
    let revisions = candidates
        .iter()
        .map(digest)
        .collect::<Result<Vec<_>, _>>()?;
    if !TARGET_FIELDS.iter().all(|field| {
        expected[field]
            .as_str()
            .is_some_and(|v| revisions.iter().any(|r| r == v))
    }) {
        let foreign = expected[TARGET_FIELDS[0]].as_str().filter(|value| {
            value.strip_prefix("sha256:").is_some_and(|hash| {
                hash.len() == 64 && hash.bytes().all(|byte| byte.is_ascii_hexdigit())
            })
        });
        if foreign.is_some()
            && TARGET_FIELDS
                .iter()
                .all(|field| expected[field].as_str() == foreign)
        {
            // Imported history grants neither current evidence nor local custody.
            // Preserve it while the existing owner obtains a fresh judgment.
            return Ok(None);
        }
        return Err(err("reconciliation custody belongs to a different target"));
    }
    for field in TARGET_FIELDS {
        let restored = candidates
            .iter()
            .find(|value| digest(value).ok().as_deref() == expected[field].as_str())
            .ok_or_else(|| err("reconciliation custody belongs to a different target"))?;
        *record.pointer_mut(field).unwrap() = restored.clone();
    }
    Ok(Some(record))
}

fn retained(target: &Path, path: &str, binding: &Value) -> Result<Option<Value>, CoreError> {
    let root = Dir::open_ambient_dir(target, ambient_authority()).map_err(err)?;
    let published = native_planning::read(&root, path)?;
    let temporary = native_planning::read(&root, &format!("{path}.tmp"))?;
    if published.is_some() && temporary.is_some() && published != temporary {
        return Err(err("conflicting source reconciliation temporary preserved"));
    }
    let Some(bytes) = published.as_ref().or(temporary.as_ref()) else {
        return Ok(None);
    };
    let Some(record) = restore_record(target, serde_json::from_slice(bytes).map_err(err)?)? else {
        return Ok(None);
    };
    let invocation = &record["invocation"];
    if invocation["operation_id"] != OP
        || invocation["source_owner"] != "verification"
        || invocation["arguments"]["binding"] != *binding
        || invocation["arguments"]["receipt_ref"] != path
    {
        return Err(err("unowned source reconciliation receipt preserved"));
    }
    let request = &invocation["arguments"]["request"];
    if request["arguments"]["binding_revision"] != digest(binding)?
        || record["value"] != result(binding, request)?
    {
        return Err(err(
            "source reconciliation basis differs from the exact answer",
        ));
    }
    let attempt_ref: crate::attempt_store::Evidence =
        serde_json::from_value(record["custody"]["attempt"].clone()).map_err(err)?;
    let committed_ref: crate::attempt_store::Evidence =
        serde_json::from_value(record["custody"]["committed"].clone()).map_err(err)?;
    let expected_paths = crate::attempt_store::write_paths(invocation)?;
    if attempt_ref.path != expected_paths[0]
        || committed_ref.path != expected_paths[1]
        || attempt_ref.owner != "verification"
        || committed_ref.owner != "verification"
    {
        return Err(err("source reconciliation publication custody differs"));
    }
    if published.is_some()
        && temporary.is_none()
        && !crate::attempt_store::source_present(target.to_str().unwrap(), &attempt_ref)?
        && !crate::attempt_store::source_present(target.to_str().unwrap(), &committed_ref)?
    {
        // A pathname can be reused by a fresh checkout. Without either exact
        // local carrier, this checked-in receipt supplies no publication custody.
        return Ok(None);
    }
    let attempt = crate::attempt_store::read_source(target.to_str().unwrap(), &attempt_ref)?;
    if attempt["invocation"] != *invocation {
        return Err(err(
            "source reconciliation publication has different producer custody",
        ));
    }
    let mut outcome = json!({"status":"applied","effects":[EFFECT],"value":record["value"]});
    if let Some(plan) = record.get("retention") {
        outcome["value"]["retention_revision"] = json!(digest(plan)?);
    }
    let prepared = crate::attempt_store::prepare_commit(
        target.to_str().unwrap(),
        record["custody"].clone(),
        outcome,
    )?;
    if prepared["custody"] != record["custody"] {
        return Err(err("source reconciliation result custody differs"));
    }
    let mut record = record;
    record["published"] = json!(published.is_some());
    record["committed"] = json!(
        crate::attempt_store::inspect_committed(
            target.to_str().unwrap(),
            record["custody"].clone()
        )
        .is_ok()
    );
    Ok(Some(record))
}

#[derive(Clone, Copy)]
pub(crate) struct Context<'a> {
    pub changed: &'a [String],
    pub executing: bool,
}

type TrackedPathCache = BTreeMap<BTreeSet<String>, Result<Vec<IndexedPath>, CoreError>>;

#[derive(Default)]
struct Observations {
    sources: RefCell<BTreeMap<String, Value>>,
    tracked: RefCell<TrackedPathCache>,
}

pub(crate) fn view(
    target: &Path,
    work: &Value,
    instructions: &Value,
    configuration: &Value,
    contract: &Value,
    request: Option<&Value>,
    context: Context<'_>,
) -> Result<Value, CoreError> {
    let observations = Observations::default();
    let mut relations = Vec::new();
    let mut ordinary = instructions.clone();
    ordinary["sources"] = json!(
        instructions["sources"]
            .as_array()
            .into_iter()
            .flatten()
            .filter(|row| !strings(&row["reconcile"]).is_empty())
            .collect::<Vec<_>>()
    );
    if ordinary["sources"]
        .as_array()
        .is_some_and(|rows| !rows.is_empty())
    {
        relations.push(("canonical-sources".to_owned(), ordinary));
    }
    for row in instructions["sources"].as_array().into_iter().flatten() {
        if strings(&row["governed_by"]).is_empty() {
            continue;
        }
        let mut relation = instructions.clone();
        let mut source = row.clone();
        source["reconcile"] = row["governed_by"].clone();
        // Governance is an explicit relation, not an inversion of read.
        source["relation_kind"] = json!("governed-scope");
        relation["sources"] = json!([source]);
        relations.push((
            row["source"]["reference"].as_str().unwrap().to_owned(),
            relation,
        ));
    }
    if relations.is_empty() {
        return relation_view(
            target,
            work,
            (instructions, &observations),
            configuration,
            contract,
            request,
            context,
        );
    }
    let selected_id = request.and_then(|r| r["arguments"]["relation_id"].as_str());
    let mut outputs = Vec::new();
    let mut selected = None;
    for (id, mut relation) in relations {
        relation["relation_id"] = json!(id);
        let current_request = request.filter(|_| selected_id.unwrap_or("canonical-sources") == id);
        let mut output = relation_view(
            target,
            work,
            (&relation, &observations),
            configuration,
            contract,
            current_request,
            Context {
                executing: context.executing && current_request.is_some(),
                ..context
            },
        )?;
        output["relation_id"] = json!(id);
        if current_request.is_some() {
            selected = Some(outputs.len());
        }
        outputs.push(output);
    }
    if request.is_some() && selected.is_none() {
        return Err(err("source relation is no longer applicable"));
    }
    let index = selected.unwrap_or_else(|| {
        outputs
            .iter()
            .position(|v| v["status"] != "current")
            .unwrap_or(0)
    });
    let mut output = outputs[index].clone();
    if output["status"] == "current" && outputs.iter().any(|v| v["status"] != "current") {
        output["status"] = json!("partial");
    }
    output["relations"] = json!(outputs.iter().map(|v| {
        let mut relation = json!({"relation_id":v["relation_id"],"status":v["status"],"coverage":v["coverage"],"obligations":v["obligations"]});
        for field in ["reason", "unavailable_sources", "discovery_exclusions"] {
            if let Some(value) = v.get(field) { relation[field] = value.clone(); }
        }
        relation
    }).collect::<Vec<_>>());
    Ok(output)
}

fn relation_view(
    target: &Path,
    work: &Value,
    inputs: (&Value, &Observations),
    configuration: &Value,
    contract: &Value,
    request: Option<&Value>,
    context: Context<'_>,
) -> Result<Value, CoreError> {
    let (instructions, observed) = inputs;
    let observations = &observed.sources;
    let mut view = json!({"status":"not-required","obligations":[],"requests":[],"action":null,"decisions":[]});
    let mut sources = BTreeMap::new();
    let mut dependencies = BTreeMap::new();
    let mut declarations = Vec::new();
    let mut exclusions = BTreeSet::new();
    let mut scope = BTreeSet::new();
    let root = Dir::open_ambient_dir(target, ambient_authority()).map_err(err)?;
    for row in instructions["sources"].as_array().into_iter().flatten() {
        let refs = strings(&row["reconcile"]);
        if refs.is_empty() {
            continue;
        }
        for source in &refs {
            sources.insert(source.clone(), observe(&root, source, observations)?);
        }
        for dependency in strings(&row["read"]) {
            dependencies.insert(
                dependency.clone(),
                observe(&root, &dependency, observations)?,
            );
        }
        // Admission is checked afresh; its transport (for example a Git
        // commit pointer) is not semantic evidence. The exact declaration
        // content below binds its requirements and authority.
        let mut declaration = json!({"source":row["source"],"admission":{"status":row["binding_admission"]["status"]},"relation_kind":row["relation_kind"],"sources":refs,"paths":row["metadata"]["paths"]});
        let excluded = if row["binding_admission"]["status"] == "current" {
            strings(&row["metadata"]["reconcile_exclude"])
        } else {
            Vec::new()
        };
        if !excluded.is_empty() {
            declaration["reconcile_exclude"] = json!(excluded);
            exclusions.extend(excluded.iter().cloned());
        }
        declarations.push(declaration);
        let patterns = strings(&row["metadata"]["paths"]);
        let global = ["**".to_owned()];
        // Global really means global, including discovery after opaque entry.
        let patterns = if patterns.is_empty() {
            &global[..]
        } else {
            &patterns[..]
        };
        let tracked_scope = index_scope(patterns);
        let discovered = if excluded.is_empty() || tracked_scope.is_empty() {
            scope_files(&root, patterns)
        } else {
            observed
                .tracked
                .borrow_mut()
                .entry(
                    tracked_scope
                        .iter()
                        .map(|root| (*root).to_owned())
                        .collect(),
                )
                .or_insert_with(|| tracked_paths(target, &tracked_scope))
                .as_ref()
                .map_err(Clone::clone)
                .and_then(|tracked| {
                    discover_scope(
                        &root,
                        patterns,
                        &excluded,
                        tracked,
                        context.changed,
                        DiscoveryBudget::Traversal,
                    )
                })
        };
        match discovered {
            Ok(paths) => scope.extend(paths),
            Err(error) => {
                if request.is_some() {
                    return Err(error);
                }
                view["status"] = json!("scope-observation-required");
                view["obligations"] = json!(sources.keys().collect::<Vec<_>>());
                view["reason"] = json!(error.to_string());
                if !exclusions.is_empty() {
                    view["discovery_exclusions"] = json!(exclusions);
                }
                return Ok(view);
            }
        }
    }
    if sources.is_empty() {
        if request.is_some() {
            return Err(err(
                "source reconciliation request no longer has current obligations",
            ));
        }
        return Ok(view);
    }
    view["obligations"] = json!(sources.keys().collect::<Vec<_>>());
    let unavailable = sources.iter().filter(|(_, source)| source["status"] != "present")
        .chain(dependencies.iter().filter(|(_, source)| source["status"] != "present"))
        .map(|(path, source)| {
            let mut source = source.clone();
            if source["status"] == "absent" {
                source["reason"] = json!("source-observation-missing");
                source["recovery"] = json!("Restore this declared source and reobserve the affected relation; dependent actions remain blocked.");
            }
            (path.clone(), source)
        })
        .collect::<BTreeMap<_, _>>();
    if !unavailable.is_empty() {
        view["status"] = json!(
            if sources.values().any(|source| source["status"] == "absent") {
                "source-admission-required"
            } else {
                "source-observation-required"
            }
        );
        view["unavailable_sources"] = json!(unavailable);
        return Ok(view);
    }
    if declarations
        .iter()
        .any(|d| d["admission"]["status"] != "current")
        || sources.values().any(|s| s["status"] != "present")
    {
        view["status"] = json!("source-admission-required");
        return Ok(view);
    }
    let mut postimages = BTreeMap::new();
    for path in scope {
        postimages.insert(path.clone(), observe(&root, &path, observations)?);
    }
    let unavailable = postimages
        .iter()
        .filter(|(_, source)| source["status"] == "unavailable")
        .map(|(path, source)| (path.clone(), source.clone()))
        .collect::<BTreeMap<_, _>>();
    if !unavailable.is_empty() {
        view["status"] = json!("source-observation-required");
        view["unavailable_sources"] = json!(unavailable);
        return Ok(view);
    }
    let binding = json!({"semantics":SEMANTICS,"relation_id":instructions["relation_id"],"declarations":declarations,
        "sources":sources,"dependencies":dependencies,"work_postimages":postimages});
    // Retained semantic judgment is valid only under its actual producer as
    // well as current sources. No old receipt can survive an implementation
    // change merely because its repository dependencies stayed unchanged.
    let mut binding = binding;
    // A fresh checkout must publish beside imported immutable receipts, rather
    // than collide with the same semantic assessment's former destination.
    binding["publication_target_revision"] =
        json!(digest(&json!(std::fs::canonicalize(target).map_err(err)?))?);
    static PRODUCER: std::sync::LazyLock<String> = std::sync::LazyLock::new(|| {
        digest(&json!([
            include_str!("native_source_reconciliation.rs"),
            include_str!("../../dependency_binding.rs"),
            include_str!("../../current_projection.rs"),
            include_str!("../../native_decision_authority.rs")
        ]))
        .unwrap()
    });
    binding["producer_revision"] = json!(&*PRODUCER);
    let mut result = grouped_view(
        Inputs {
            target,
            work,
            instructions,
            observations: observed,
            configuration,
            contract,
        },
        request,
        context,
        binding,
    )?;
    if !exclusions.is_empty() {
        result["discovery_exclusions"] = json!(exclusions);
    }
    Ok(result)
}

fn bind_authority(binding: &mut Value, configuration: &Value) {
    binding
        .as_object_mut()
        .unwrap()
        .remove("decision_authority");
    let mut judgment_paths: Vec<String> = binding["sources"]
        .as_object()
        .unwrap()
        .keys()
        .cloned()
        .collect();
    judgment_paths.extend(
        binding["work_postimages"]
            .as_object()
            .unwrap()
            .keys()
            .cloned(),
    );
    judgment_paths.sort();
    judgment_paths.dedup();
    if let Some(mut authority) =
        crate::native_decision_authority::delegated(configuration, "verification", &judgment_paths)
    {
        // Only the matching grant determines retained judgment authority.
        // Fresh requests/actions still bind the aggregate capability contract.
        authority.as_object_mut().unwrap().remove("policy_revision");
        binding["decision_authority"] = authority;
    }
}

#[derive(Clone, Copy)]
struct Inputs<'a> {
    target: &'a Path,
    work: &'a Value,
    instructions: &'a Value,
    observations: &'a Observations,
    configuration: &'a Value,
    contract: &'a Value,
}

// Only this owner-local current projection is operational. Historical immutable
// receipts are never enumerated. Absence grants no coverage; malformed or missing
// referenced evidence is an explicit gap, not a reason to resurrect history.
pub(crate) fn projection_path(binding: &Value) -> Result<String, CoreError> {
    Ok(format!(
        ".agentic-workspace/proof/current/source-reconciliation-{}.json",
        &digest(&binding["relation_id"])?[7..]
    ))
}
fn current_groups(root: &Dir, binding: &Value) -> Result<Vec<String>, CoreError> {
    let Some(value) = crate::current_projection::read(root, &projection_path(binding)?)? else {
        return Ok(Vec::new());
    };
    let paths: Vec<String> = serde_json::from_value(value).map_err(err)?;
    if paths.len() > 4096 || paths.iter().collect::<BTreeSet<_>>().len() != paths.len() {
        return Err(err("invalid bounded current reconciliation projection"));
    }
    for path in &paths {
        if !path.starts_with(".agentic-workspace/proof/receipts/source-reconciliation-")
            || !path.ends_with(".json")
        {
            return Err(err("invalid current reconciliation reference"));
        }
        crate::decision_source::relative(path)?;
    }
    Ok(paths)
}
fn group_plan(root: &Dir, target: &Path, binding: &Value, path: &str) -> Result<Value, CoreError> {
    let configuration = crate::native_config::view(target)?;
    let mut candidates = Vec::new();
    let mut paths = Vec::new();
    let observations = RefCell::new(BTreeMap::new());
    for old_path in current_groups(root, binding)? {
        let bytes = native_planning::read(root, &old_path)?
            .or(native_planning::read(root, &format!("{old_path}.tmp"))?)
            .ok_or_else(|| err("current reconciliation receipt unavailable"))?;
        let record: Value = serde_json::from_slice(&bytes).map_err(err)?;
        let old = &record["invocation"]["arguments"]["binding"];
        let Some(held) = retained(target, &old_path, old)? else {
            // Only the operational projection is replaced. Foreign history is
            // not an authenticated retirement candidate in this checkout.
            continue;
        };
        let group = old["work_postimages"]
            .as_object()
            .ok_or_else(|| err("invalid current group"))?;
        let mut projected = binding.clone();
        projected["work_postimages"] = Value::Object(
            group
                .keys()
                .map(|key| Ok((key.clone(), observe(root, key, &observations)?)))
                .collect::<Result<_, CoreError>>()?,
        );
        bind_authority(&mut projected, &configuration);
        // A new source/policy basis supersedes all old groups. An overlapping
        // group supersedes the whole prior judgment, never individual subjects.
        if same_basis(&projected, old)?
            && !group
                .keys()
                .any(|key| binding["work_postimages"].get(key).is_some())
        {
            paths.push(old_path);
        } else if held["committed"] == true
            && old_path != path
            && !binding.to_string().contains(&old_path)
        {
            candidates.push(old_path);
        }
    }
    paths.push(path.to_owned());
    if paths.len() > 4096 {
        return Err(err(
            "current reconciliation projection exceeds subject bound",
        ));
    }
    let projection = projection_path(binding)?;
    let plan = crate::native_proof_retention::automatic_plan(
        root,
        &candidates,
        &[
            path.to_owned(),
            format!("{path}.tmp"),
            projection.clone(),
            format!("{projection}.tmp"),
        ],
    )?;
    Ok(
        json!({"retirement":plan,"projection":projection,"before":native_planning::read(root,&projection)?.map(|b|crate::native_intent::hash(&b)),"paths":paths}),
    )
}
fn publish_group(root: &Dir, plan: &Value, recovering: bool) -> Result<(), CoreError> {
    crate::native_proof_retention::automatic_check(root, &plan["retirement"], recovering)?;
    let projection = plan["projection"]
        .as_str()
        .ok_or_else(|| err("Reconciliation projection missing"))?;
    let current = native_planning::read(root, projection)?;
    let after = serde_json::to_vec(&plan["paths"]).map_err(err)?;
    if current.as_deref() != Some(after.as_slice()) {
        if current
            .as_ref()
            .map(|b| json!(crate::native_intent::hash(b)))
            .unwrap_or(Value::Null)
            != plan["before"]
        {
            return Err(err(
                "Reconciliation projection changed; preserve retirement",
            ));
        }
        crate::current_projection::write(root, projection, &plan["paths"])?;
    }
    crate::native_proof_retention::automatic_remove(root, &plan["retirement"])
}

fn grouped_view(
    inputs: Inputs<'_>,
    request: Option<&Value>,
    context: Context<'_>,
    binding: Value,
) -> Result<Value, CoreError> {
    let Inputs { target, .. } = inputs;
    let root = Dir::open_ambient_dir(target, ambient_authority()).map_err(err)?;
    let all = binding["work_postimages"].as_object().unwrap();
    let membership = digest(&json!(all.keys().collect::<Vec<_>>()))?;
    let mut uncovered: BTreeSet<String> = all.keys().cloned().collect();
    let mut evidence = Vec::new();
    let mut group_status = Vec::new();
    let mut selected = None;
    for path in current_groups(&root, &binding)? {
        let bytes = native_planning::read(&root, &path)?
            .or(native_planning::read(&root, &format!("{path}.tmp"))?)
            .ok_or_else(|| err("current reconciliation receipt unavailable"))?;
        let record: Value = serde_json::from_slice(&bytes).map_err(err)?;
        let old = &record["invocation"]["arguments"]["binding"];
        let group = old["work_postimages"]
            .as_object()
            .ok_or_else(|| err("invalid current group"))?;
        let mut projected = binding.clone();
        projected["work_postimages"] = Value::Object(
            group
                .keys()
                .filter_map(|key| all.get(key).map(|v| (key.clone(), v.clone())))
                .collect(),
        );
        bind_authority(&mut projected, inputs.configuration);
        if !same_basis(&projected, old)? {
            group_status.push(json!({"receipt_ref":path,"status":"non-current","reason":"semantic-dependency-or-authority-changed"}));
            continue;
        }
        let prior = retained(target, &path, old)?;
        if request
            .is_some_and(|r| r["arguments"]["binding_revision"] == digest(old).unwrap_or_default())
        {
            selected = Some(old.clone());
        }
        if let Some(prior) = prior.filter(|p| p["committed"] == true && p["published"] == true) {
            for key in group.keys() {
                uncovered.remove(key);
            }
            evidence.push(prior["value"].clone());
            group_status.push(json!({"receipt_ref":path,"status":"current","reason":"exact-source-assessment-reused"}));
        }
    }
    let total = all.len();
    let covered = total - uncovered.len();
    let mut group = binding.clone();
    group["work_postimages"] = Value::Object(
        uncovered
            .iter()
            .take(GROUP_SIZE)
            .map(|key| (key.clone(), all[key].clone()))
            .collect(),
    );
    let consumer_references = request.and_then(|r| r["arguments"].get("consumer_references"));
    let mut selection_seed = None;
    if let Some(references) = consumer_references {
        if binding["relation_id"] == "canonical-sources" {
            return Err(err("consumer selection requires a governed-scope relation"));
        }
        bind_authority(&mut group, inputs.configuration);
        selection_seed = Some(digest(&group)?);
        let references = strings(references);
        if references.is_empty()
            || references.len() > GROUP_SIZE
            || references
                .iter()
                .any(|reference| !all.contains_key(reference))
        {
            return Err(err(
                "select one to 64 current consumers of this governed relation",
            ));
        }
        let repeats_current_group = selected.as_ref().is_some_and(|prior| {
            let postimages = prior["work_postimages"].as_object().unwrap();
            postimages.keys().collect::<BTreeSet<_>>() == references.iter().collect()
        });
        if !repeats_current_group
            && references
                .iter()
                .any(|reference| !uncovered.contains(reference))
        {
            return Err(err(
                "selected consumer already has current coverage; select only pending consumers",
            ));
        }
        group["work_postimages"] = Value::Object(
            references
                .into_iter()
                .map(|reference| {
                    let postimage = all[&reference].clone();
                    (reference, postimage)
                })
                .collect(),
        );
    } else if let Some(selected) = selected {
        group = selected;
    }
    bind_authority(&mut group, inputs.configuration);
    let mut output = if uncovered.is_empty()
        && !evidence.is_empty()
        && request.is_none()
        && !context.executing
    {
        json!({"status":"current","obligations":binding["sources"].as_object().unwrap().keys().collect::<Vec<_>>(),"requests":[],"action":null,"decisions":[],"evidence":evidence[0]})
    } else {
        group_view(
            inputs,
            request,
            context,
            group,
            &membership,
            selection_seed.as_deref(),
        )?
    };
    if output["status"] == "current" && !uncovered.is_empty() {
        output["status"] = json!("partial");
    }
    output["coverage"] = json!({"status":if uncovered.is_empty() && !evidence.is_empty(){"current"}else if covered>0{"partial"}else{"unassessed"},"total":total,"accepted":covered,"pending":uncovered.len(),"membership_revision":membership,"complete_enumeration":true,"group_limit":GROUP_SIZE,"accepted_groups":evidence.len()});
    output["coverage"]["groups"] = json!(group_status);
    output["assessment_basis"] = json!({"kind":"repository-source-assessment","relation_id":binding["relation_id"],
        "semantics":binding["semantics"],"producer_revision":binding["producer_revision"],
        "task_identity_role":"invocation-and-task-claim-only"});
    Ok(output)
}

// Domain adapters supply observations and conclusion metadata to the common
// comparison; accepted publication custody is checked separately by retained.
fn same_basis(current: &Value, accepted: &Value) -> Result<bool, CoreError> {
    use crate::dependency_binding::{Basis, Currentness, Observation, Scheme};
    let adapt = |value: &Value| -> Result<_, CoreError> {
        let mut identity = value.clone();
        let mut dependencies = Vec::new();
        let mut absent_consumers = BTreeSet::new();
        for field in ["sources", "dependencies", "work_postimages"] {
            for (path, observation) in value[field]
                .as_object()
                .ok_or_else(|| err("invalid dependency basis"))?
            {
                // An exact absent consumer is an assessable postimage (for
                // example, a removed file). Missing governing/read sources
                // still cannot establish currentness.
                if field == "work_postimages" && *observation == json!({"status":"absent"}) {
                    absent_consumers.insert(path.clone());
                    continue;
                }
                dependencies.push(Observation {
                    identity: format!("{field}:{path}"),
                    scheme: Scheme::RawBytes,
                    revision: observation["revision"].as_str().map(str::to_owned),
                    status: if observation["status"] == "present" {
                        Currentness::Current
                    } else {
                        Currentness::Missing
                    },
                });
            }
            identity.as_object_mut().unwrap().remove(field);
        }
        identity["absent_consumers"] = json!(absent_consumers);
        Ok((identity, dependencies))
    };
    let (current_identity, current_observations) = adapt(current)?;
    let (accepted_identity, accepted_observations) = adapt(accepted)?;
    Ok(crate::dependency_binding::compare(
        Basis {
            conclusion: &current_identity,
            dependencies: &current_observations,
        },
        Some(Basis {
            conclusion: &accepted_identity,
            dependencies: &accepted_observations,
        }),
    )
    .status
        == Currentness::Current)
}

fn publication_path(target: &Path, binding: &Value) -> Result<String, CoreError> {
    let root = Dir::open_ambient_dir(target, ambient_authority()).map_err(err)?;
    let mut identity = digest(binding)?;
    for _ in 0..32 {
        let path = format!(
            ".agentic-workspace/proof/receipts/source-reconciliation-{}.json",
            &identity[7..]
        );
        let published = native_planning::read(&root, &path)?;
        if published.is_none() {
            return Ok(path);
        }
        match retained(target, &path, binding) {
            Ok(None) => (),
            // Keep existing recovery and malformed-carrier handling in group_view.
            Ok(Some(_)) | Err(_) => return Ok(path),
        }
        // Fresh exact authorization publishes beside imported immutable history.
        // Binding the occupied bytes makes destination changes stale the action;
        // no checkout registry or inferred deletion authority is needed.
        identity = digest(&json!([
            binding,
            path,
            crate::native_intent::hash(&published.unwrap())
        ]))?;
    }
    Err(err(
        "source reconciliation publication collision limit reached",
    ))
}

fn group_view(
    inputs: Inputs<'_>,
    request: Option<&Value>,
    context: Context<'_>,
    binding: Value,
    membership: &str,
    selection_seed: Option<&str>,
) -> Result<Value, CoreError> {
    let Inputs {
        target,
        work,
        instructions,
        observations,
        configuration,
        contract,
    } = inputs;
    let executing = context.executing;
    let sources = binding["sources"].as_object().unwrap();
    let mut view = json!({"status":"unassessed","obligations":sources.keys().collect::<Vec<_>>(),"requests":[],"action":null,"decisions":[]});
    let revision = digest(&binding)?;
    let source_revision = digest(&json!([revision, membership]))?;
    view["source_revision"] = json!(source_revision);
    let path = publication_path(target, &binding)?;
    let mut issued = json!({"kind":"agentic-workspace/public-request/v1","owner":"verification","id":REQUEST,"request_kind":REQUEST,
        "owner_revision":contract["owners"].as_array().unwrap().iter().find(|o|o["owner"]=="verification").unwrap()["revision"],
        "source_revision":source_revision,"capability_revision":contract["revision"],"task_identity":work,
        "arguments":{"relation_id":binding["relation_id"],"binding_revision":revision,"judgments":{}}});
    if selection_seed.is_some() {
        issued["arguments"]["consumer_references"] = json!(
            binding["work_postimages"]
                .as_object()
                .unwrap()
                .keys()
                .collect::<Vec<_>>()
        );
    }
    let mut material_request = issued.clone();
    material_request["arguments"]["read_references"] = json!(
        sources
            .keys()
            .chain(binding["work_postimages"].as_object().unwrap().keys())
            .take(16)
            .collect::<BTreeSet<_>>()
    );
    view["material_request"] = material_request;
    if let Some(request) = request.filter(|r| r["arguments"]["read_references"].is_array()) {
        crate::prepare_request_value(
            json!({"request":request,"current_work":work,"capability_contract":contract}),
        )?;
        let mut expected = issued.clone();
        expected["arguments"] = request["arguments"].clone();
        let mut read_revision = revision.as_str();
        if let Some(seed) =
            selection_seed.filter(|seed| request["arguments"]["binding_revision"] == *seed)
        {
            // Only a material read may select consumers from the default group
            // offer. Judgments must use the newly issued selected binding.
            expected["source_revision"] = json!(digest(&json!([seed, membership]))?);
            read_revision = seed;
        }
        if *request != expected
            || request["arguments"]["binding_revision"] != read_revision
            || request["arguments"]["judgments"] != json!({})
            || request["arguments"].get("answer").is_some()
            || request["arguments"].get("proposal_revision").is_some()
        {
            return Err(err(
                "source material request is stale or differs from the exact owner request",
            ));
        }
        let root = Dir::open_ambient_dir(target, ambient_authority()).map_err(err)?;
        let mut material = Vec::new();
        let mut size = 0;
        for reference in strings(&request["arguments"]["read_references"]) {
            let observation = sources
                .get(&reference)
                .or_else(|| binding["work_postimages"].get(&reference))
                .ok_or_else(|| err("material outside current group"))?;
            if observation["bytes"].as_u64().is_some_and(|bytes| {
                bytes > crate::decision_source::MAX_SOURCE_BYTES as u64 - size as u64
            }) {
                material.push(json!({"reference":reference,"revision":observation["revision"],"bytes":observation["bytes"],
                    "delivery":"inspect-by-reference","recovery":"Read this exact repository-relative source with ordinary file tools in the current target. Inspect its complete meaning for the requested judgment; a hash or preview is not review. Submit the existing source-judgment request; changed bytes invalidate it."}));
                continue;
            }
            let bytes = crate::dependency_binding::read(&root, &reference)?
                .ok_or_else(|| err("group material disappeared"))?;
            size += bytes.len();
            if size > crate::decision_source::MAX_SOURCE_BYTES {
                return Err(err(
                    "group material exceeds bounded read; select fewer references",
                ));
            }
            if observation["revision"]
                != crate::dependency_binding::revision(
                    &bytes,
                    crate::dependency_binding::Scheme::RawBytes,
                )?
            {
                return Err(err("group material changed during read"));
            }
            material.push(json!({"reference":reference,"revision":observation["revision"],"text":String::from_utf8(bytes).map_err(err)?}));
        }
        view["status"] = json!("judgment-material-required");
        view["requests"] = json!([issued]);
        view["proposal"] = binding;
        view["material"] = json!(material);
        return Ok(view);
    }
    let prior = match retained(target, &path, &binding) {
        Ok(prior) => prior,
        Err(error) => {
            if request.is_some() || executing {
                return Err(error);
            }
            view["status"] = json!("publication-review-required");
            view["reason"] = json!(error.to_string());
            return Ok(view);
        }
    };
    if prior.as_ref().is_some_and(|p| p["committed"] == true) {
        let root = Dir::open_ambient_dir(target, ambient_authority()).map_err(err)?;
        if !current_groups(&root, &binding)?.contains(&path) {
            view["status"] = json!("publication-review-required");
            view["reason"] = json!(
                "Committed source assessment is absent from the current projection; historical bytes grant no current coverage."
            );
            return Ok(view);
        }
    }
    if request.is_none()
        && !executing
        && let Some(prior) = prior
            .as_ref()
            .filter(|p| p["committed"] == true && p["published"] == true)
    {
        view["status"] = json!("current");
        view["evidence"] = prior["value"].clone();
        view["receipt_ref"] = json!(path);
        return Ok(view);
    }
    let selected = request.or_else(|| {
        prior
            .as_ref()
            .map(|p| &p["invocation"]["arguments"]["request"])
    });
    view["proposal"] = binding.clone();
    if let Some(request) = selected {
        crate::prepare_request_value(
            json!({"request":request,"current_work":work,"capability_contract":contract}),
        )?;
        let mut expected = issued.clone();
        expected["arguments"] = request["arguments"].clone();
        // Bounded decisions use a compiler-issued answer identity. Its fixed
        // arguments and source binding are validated below, never an actor label.
        expected["id"] = request["id"].clone();
        if *request != expected {
            return Err(err(
                "source-reconciliation-stale: source reconciliation answer is stale or differs from the exact owner request identity; reenter verification/reconcile-sources/v1 for current material and its exact confirmation",
            ));
        }
        if request["arguments"]["binding_revision"].is_null() {
            return Err(err(
                "source-reconciliation-request-shape: missing binding in the confirmation envelope; use the full returned confirmation_request or the source-reconciliation decision reference with current reentry",
            ));
        }
        if request["arguments"]["binding_revision"] != revision {
            return Err(err(
                "source-reconciliation-stale: source reconciliation answer is stale or differs from the exact owner request binding; reenter verification/reconcile-sources/v1 and assess current sources",
            ));
        }
        let judgments = &request["arguments"]["judgments"];
        if judgments
            .as_object()
            .unwrap()
            .keys()
            .collect::<BTreeSet<_>>()
            != sources.keys().collect()
        {
            return Err(err("judge exactly the owner-issued source set"));
        }
        let proposal = json!({"binding":binding,"judgments":judgments,"destination":path,
            "assessment_semantics":assessment_semantics(&binding),
            "completion_authority":false,"semantic_truth":"judgment-not-mechanically-proven"});
        let proposal_revision = digest(&proposal)?;
        view["proposal"] = proposal;
        let mut arguments = json!({"relation_id":binding["relation_id"],"binding_revision":revision,"judgments":judgments,"proposal_revision":proposal_revision});
        if selection_seed.is_some() {
            arguments["consumer_references"] = issued["arguments"]["consumer_references"].clone();
        }
        let decisions = json!([{"id":"source-reconciliation","question":"Confirm your source assessment for this exact group after checking the supplied sources and resulting work, or defer if the evidence is insufficient. This is an agent/domain judgment; no human approval is required and no independent review is granted.",
                "material":view["proposal"],
                "basis":crate::restriction_basis("task-requirement", &json!(source_revision), REQUEST, &view["proposal"]),
                "response_request":{"request_kind":REQUEST,"arguments":arguments},
                "choices":[{"id":"confirm","label":"Record this exact domain assessment"},{"id":"defer","label":"Do not publish; leave this group unresolved"}],"affects":["claim:complete"]}]);
        let compiled = crate::compile_value(
            json!({"intent":{"current_work":work},"capability_contract":contract,
            "contributions":[{"owner":"verification","revision":source_revision,"decisions":decisions}]}),
        )?;
        let mut exact =
            compiled["pending_consequences"]["decisions"][0]["response_request"].clone();
        if request["arguments"]["answer"].is_null() {
            if request["id"] != REQUEST {
                return Err(err(
                    "judgment material must use the issued material request",
                ));
            }
            if binding.get("decision_authority").is_some() {
                let mut authorized = exact;
                authorized["arguments"]["answer"] = json!("confirm");
                return relation_view(
                    target,
                    work,
                    (instructions, observations),
                    configuration,
                    contract,
                    Some(&authorized),
                    context,
                );
            }
            view["status"] = json!("bounded-domain-judgment-required");
            // The inner decision contribution is a compiler template, not a
            // public answer envelope. Expose the actual next request directly.
            view["confirmation_request"] = exact;
            view["decisions"] = decisions;
            return Ok(view);
        }
        if request["arguments"]["proposal_revision"].is_null() {
            return Err(err(
                "source-reconciliation-request-shape: missing proposal revision; use the full returned confirmation_request or the source-reconciliation decision reference with only confirm/defer and current reentry",
            ));
        }
        if request["arguments"]["proposal_revision"] != proposal_revision {
            return Err(err(
                "source-reconciliation-stale: source reconciliation proposal changed; obtain current material through verification/reconcile-sources/v1 and answer its exact decision reference",
            ));
        }
        exact["arguments"]["answer"] = request["arguments"]["answer"].clone();
        if exact != *request {
            return Err(err(
                "source-reconciliation-request-shape: answer differs from the exact owner-issued bounded request; use the full returned confirmation_request or the source-reconciliation decision reference with only confirm/defer and current reentry. No publication was admitted",
            ));
        }
        if request["arguments"]["answer"] == "defer" {
            view["status"] = json!("deferred");
            return Ok(view);
        }
        let _ = result(&binding, request)?;
        if prior
            .as_ref()
            .is_some_and(|r| r["committed"] == true && r["published"] == true)
            && !executing
        {
            if prior.as_ref().unwrap()["invocation"]["arguments"]["request"] != *request {
                return Err(err(
                    "current judgment already published for another exact answer",
                ));
            }
            view["status"] = json!("current");
            view["evidence"] = prior.unwrap()["value"].clone();
            view["receipt_ref"] = json!(path);
            return Ok(view);
        }
        view["status"] = json!("publication-required");
        view["action"] = json!({"operation_id":OP,"dependency_revision":digest(&json!([binding,request]))?,
            "arguments":{"target":target,"request":request,"binding":binding,"receipt_ref":path},"effects":[EFFECT],"source_requests":[request]});
    } else {
        view["status"] = json!("judgment-material-required");
        view["requests"] = json!([issued]);
        view["question"] = json!(
            "For each exact current canonical source, confirm updated or reviewed-current against the resulting work and give the bounded reason."
        );
    }
    Ok(view)
}

pub(crate) fn execute(
    target: &Path,
    decision: &Value,
    invocation: &Value,
    mut revalidate: impl FnMut() -> Result<(), CoreError>,
) -> Result<Value, CoreError> {
    let binding = &invocation["arguments"]["binding"];
    let value = result(binding, &invocation["arguments"]["request"])?;
    // Bound the fully escaped material, not character counts in the answer.
    // Custody has two fixed-shape references; reserve their path/target strings
    // and fixed metadata before acquiring any admission or writing a carrier.
    let carrier =
        serde_json::to_vec(&json!({"invocation":invocation,"value":value,"custody":null}))
            .map_err(err)?;
    let custody_budget = 8192 + 4 * serde_json::to_vec(&target).map_err(err)?.len();
    if carrier.len().saturating_add(custody_budget) > crate::decision_source::MAX_SOURCE_BYTES {
        return Err(err(
            "source reconciliation carrier exceeds bounded recovery size; shorten judgment reasons or narrow the declaration",
        ));
    }
    let root = Dir::open_ambient_dir(target, ambient_authority()).map_err(err)?;
    let _publication = crate::proof_publication::retention_lock(&root)?;
    let _lock = retention_lock(&root)?;
    let path = invocation["arguments"]["receipt_ref"].as_str().unwrap();
    let prior = retained(target, path, binding)?;
    if prior
        .as_ref()
        .is_some_and(|p| p["invocation"] != *invocation)
    {
        return Err(err("source reconciliation attempt collision preserved"));
    }
    revalidate()?;
    let mut custody = prior.as_ref().map(|p| p["custody"].clone());
    if prior.as_ref().is_some_and(|p| p["committed"] != true) {
        custody.as_mut().unwrap()["committed"] = Value::Null;
    }
    let admission = crate::attempt_store::admit(
        json!({"target":target,"decision":decision,"invocation":invocation,
        "custody":custody}),
    )?;
    let plan = if let Some(plan) = prior.as_ref().and_then(|p| p.get("retention")) {
        plan.clone()
    } else {
        group_plan(&root, target, binding, path)?
    };
    let mut outcome = json!({"status":"applied","effects":[EFFECT],"value":value});
    outcome["value"]["retention_revision"] = json!(digest(&plan)?);
    let prepared = crate::attempt_store::prepare_commit(
        target.to_str().unwrap(),
        admission["custody"].clone(),
        outcome.clone(),
    )?;
    let record = json!({"invocation":invocation,"value":value,"custody":prepared["custody"],"retention":plan});
    let bytes = serde_json::to_vec(&portable_record(record)?).map_err(err)?;
    if bytes.len() > crate::decision_source::MAX_SOURCE_BYTES {
        return Err(err(
            "source reconciliation receipt exceeds bounded recovery size",
        ));
    }
    revalidate()?;
    let temporary = format!("{path}.tmp");
    if prior.is_none() {
        native_planning::read(&root, path)?;
        root.create_dir_all(".agentic-workspace/proof/receipts")
            .map_err(err)?;
        native_planning::read(&root, path)?;
        let mut file = root
            .open_with(&temporary, OpenOptions::new().write(true).create_new(true))
            .map_err(err)?;
        file.write_all(&bytes).map_err(err)?;
        file.sync_all().map_err(err)?;
    }
    revalidate()?;
    if prior.as_ref().is_none_or(|p| p["published"] != true) {
        root.hard_link(&temporary, &root, path).map_err(err)?;
    }
    if native_planning::read(&root, &temporary)?.is_some() {
        root.remove_file(&temporary).map_err(err)?;
    }
    revalidate()?;
    publish_group(&root, &plan, prior.is_some())?;
    let committed = crate::attempt_store::commit(
        json!({"target":target,"custody":admission["custody"],"outcome":outcome}),
    )?;
    Ok(json!({"outcome":outcome,"custody":committed["custody"],"post_effect_changed_paths":[path]}))
}

pub(crate) fn retention_committed(
    target: &Path,
    path: &str,
    record: &Value,
) -> Result<bool, CoreError> {
    Ok(
        retained(target, path, &record["invocation"]["arguments"]["binding"])?
            .is_some_and(|p| p["committed"] == true),
    )
}
pub(crate) fn retention_lock(root: &Dir) -> Result<std::fs::File, CoreError> {
    let lock_path = ".agentic-workspace/local/effects/source-reconciliation.lock";
    native_planning::read(root, lock_path)?;
    root.create_dir_all(".agentic-workspace/local/effects")
        .map_err(err)?;
    native_planning::read(root, lock_path)?;
    let lock = root
        .open_with(
            lock_path,
            OpenOptions::new().read(true).write(true).create(true),
        )
        .map_err(err)?
        .into_std();
    if lock.metadata().map_err(err)?.len() != 0 {
        return Err(err("unowned reconciliation lock preserved"));
    }
    lock.try_lock().map_err(err)?;
    Ok(lock)
}

pub(crate) fn retention_write_scope(action: &Value) -> Result<Vec<String>, CoreError> {
    let target = Path::new(
        action["arguments"]["target"]
            .as_str()
            .ok_or_else(|| err("Reconciliation target missing"))?,
    );
    let root = Dir::open_ambient_dir(target, ambient_authority()).map_err(err)?;
    let path = action["arguments"]["receipt_ref"].as_str().unwrap();
    let binding = &action["arguments"]["binding"];
    let plan = if let Some(record) = retained(target, path, binding)? {
        record.get("retention").cloned().unwrap_or(Value::Null)
    } else {
        group_plan(&root, target, binding, path)?
    };
    let mut paths: Vec<String> = plan["retirement"]["sources"]
        .as_object()
        .into_iter()
        .flat_map(|o| o.keys().cloned())
        .collect();
    paths.push(".agentic-workspace/proof/receipts/publication.lock".into());
    Ok(paths)
}

#[cfg(test)]
mod basis_tests {
    use super::*;

    #[test]
    fn reusable_assessment_keeps_producer_authority_and_dependency_boundaries() {
        let accepted = json!({"semantics":SEMANTICS,"relation_id":"instruction:example",
            "producer_revision":"producer-a","declarations":[],
            "sources":{"guide.md":{"status":"present","revision":"guide-a"}},
            "dependencies":{"context.md":{"status":"present","revision":"context-a"}},
            "work_postimages":{"consumer.md":{"status":"present","revision":"consumer-a"}}});
        assert!(same_basis(&accepted, &accepted).unwrap());
        for (pointer, value) in [
            ("/producer_revision", json!("producer-b")),
            ("/semantics", json!("different-semantics")),
            ("/sources/guide.md/revision", json!("guide-b")),
            ("/dependencies/context.md/revision", json!("context-b")),
            ("/work_postimages/consumer.md/status", json!("absent")),
        ] {
            let mut changed = accepted.clone();
            *changed.pointer_mut(pointer).unwrap() = value;
            assert!(!same_basis(&changed, &accepted).unwrap(), "{pointer}");
        }
        let mut delegated = accepted.clone();
        delegated["decision_authority"] =
            json!({"kind":"exact-policy-delegated-decision","grant":"new"});
        assert!(!same_basis(&delegated, &accepted).unwrap());
        let request = json!({"arguments":{"judgments":{"guide.md":{"disposition":"reviewed-current","reason":"Checked."}},"answer":"confirm","proposal_revision":"proposal"}});
        let current = result(&accepted, &request).unwrap();
        assert_eq!(
            current["authority_basis"]["kind"],
            "exact-bounded-domain-judgment"
        );
        assert_eq!(current["authority_basis"]["human_authorization"], false);
        let mut historical = accepted.clone();
        historical["semantics"] = json!("source-reconciliation/v4");
        let old = result(&historical, &request).unwrap();
        assert_eq!(old["authority_basis"]["kind"], "exact-bounded-human-answer");
        assert!(old["authority_basis"].get("human_authorization").is_none());
        assert!(!same_basis(&historical, &accepted).unwrap());
        let mut absent = accepted.clone();
        absent["work_postimages"]["consumer.md"] = json!({"status":"absent"});
        assert!(same_basis(&absent, &absent).unwrap());
        assert!(!same_basis(&absent, &accepted).unwrap());
        assert!(!same_basis(&accepted, &absent).unwrap());
        absent["sources"]["guide.md"] = json!({"status":"absent"});
        assert!(!same_basis(&absent, &absent).unwrap());
    }
}
