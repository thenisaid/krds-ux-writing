//! Qualify only the native lock transitions reviewed from the actual Linux producer.
use super::{Inputs, LOCKS, OriginalNativeLocks, lock_inputs, native_inputs, observe_after_lift};
use crate::{Result, files, lift_fixture_custody::ExecutedFixtureCustody, runner::Runner};
use serde_json::{Value, json};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::{Path, PathBuf},
};

const CONTRACT: &[u8] =
    include_bytes!("../../fixtures/native-lock-sync/reviewed-actual-native-lock-transition.json");
const CONTRACT_SHA256: &str = "001c39ad2e36640cedb556924a29a4d345cd86cb0e5480432caa1f79ba9b3c19";
const ADDITIONAL: &[&str] = &[
    "rust/app/Cargo.lock",
    "rust/server-rs/Cargo.lock",
    "rust/domain-core/Cargo.lock",
];
const RESOLVED: &[&str] = &["app", "server-rs", "domain-core", "package"];

fn require(condition: bool, error: impl Into<String>) -> Result<()> {
    if condition { Ok(()) } else { Err(error.into()) }
}

fn contract() -> Result<Value> {
    require(
        files::hash(CONTRACT) == CONTRACT_SHA256,
        "reviewed actual native lock contract changed",
    )?;
    let value: Value = serde_json::from_slice(CONTRACT).map_err(|error| error.to_string())?;
    require(
        value["schema"] == "krds/reviewed-actual-native-lock-transition@1"
            && value["published_source_head"] == "a7623c083f70c942c5574b1f55a88e2fff6357ff"
            && value["artifact_sha256"]
                == "94f6b78beb4ca8639b72efc8f22fcff1c1704cd089cea377f91c1f08b31bd901"
            && value["producer_source_archive_sha256"]
                == "deb0abb4775fc4a416744d22cac361e70b74a9abc4b1d88c0a8f7461cf79764f"
            && value["additional_rows"] == json!(ADDITIONAL),
        "native contract lost its actual producer provenance or exact scope",
    )?;
    Ok(value)
}

fn regular(root: &Path, relative: &Path) -> Result<(Vec<u8>, Value)> {
    require(files::safe_relative(relative), "unsafe native custody path")?;
    let root_metadata =
        fs::symlink_metadata(root).map_err(|error| format!("{}: {error}", root.display()))?;
    require(
        root_metadata.is_dir() && !root_metadata.file_type().is_symlink(),
        "native custody root must be an ordinary directory",
    )?;
    let mut path = root.to_path_buf();
    let components = relative.components().collect::<Vec<_>>();
    for (index, component) in components.iter().enumerate() {
        path.push(component.as_os_str());
        let metadata =
            fs::symlink_metadata(&path).map_err(|error| format!("{}: {error}", path.display()))?;
        require(
            !metadata.file_type().is_symlink()
                && if index + 1 == components.len() {
                    metadata.is_file()
                } else {
                    metadata.is_dir()
                },
            format!("native custody input must be ordinary: {}", path.display()),
        )?;
    }
    let bytes = files::read(&path)?;
    let seal = json!({"bytes":bytes.len(),"sha256":files::hash(&bytes),"mode":files::mode(&path)?});
    Ok((bytes, seal))
}

#[derive(Clone)]
struct Binding {
    root: PathBuf,
    relative: PathBuf,
    seal: Value,
}

impl Binding {
    fn capture(root: &Path, relative: &Path) -> Result<Self> {
        Ok(Self {
            root: root.to_path_buf(),
            relative: relative.to_path_buf(),
            seal: regular(root, relative)?.1,
        })
    }
    fn verify(&self) -> Result<()> {
        require(
            regular(&self.root, &self.relative)?.1 == self.seal,
            format!(
                "native custody bytes or mode changed: {}",
                self.root.join(&self.relative).display()
            ),
        )
    }
    fn report(&self) -> Value {
        json!({"root":self.root,"relative":self.relative,"seal":self.seal})
    }
}

fn manifest_inputs(source: &Path) -> Result<Inputs> {
    LOCKS
        .iter()
        .map(|(directory, _, _, _)| {
            let path = format!("rust/{directory}/Cargo.toml");
            Ok((path.clone(), regular(source, Path::new(&path))?.1))
        })
        .collect()
}

fn verify_bindings(bindings: &[Binding]) -> Result<()> {
    for binding in bindings {
        binding.verify()?;
    }
    Ok(())
}

fn bind_stream(runner: &Runner, event: &Value, kind: &str) -> Result<Binding> {
    bind_declared(runner, &event[kind])
}

fn bind_declared(runner: &Runner, declared: &Value) -> Result<Binding> {
    let path = declared["path"]
        .as_str()
        .ok_or("native metadata stream omitted its path")?;
    let relative = Path::new(path)
        .strip_prefix(&runner.out)
        .map_err(|_| "native stream belongs to another runner")?;
    let binding = Binding::capture(&runner.out, relative)?;
    require(
        binding.seal["bytes"] == declared["bytes"] && binding.seal["sha256"] == declared["sha256"],
        "native metadata stream disagrees with its actual runner event",
    )?;
    Ok(binding)
}

fn retain_fixture_streams(
    fixture: &ExecutedFixtureCustody,
    runner: &Runner,
    bindings: &mut Vec<Binding>,
) -> Result<()> {
    for attempt in fixture.report()["attempts"]
        .as_array()
        .ok_or("native fixture attempts omitted")?
    {
        bindings.push(bind_stream(runner, &attempt["event"], "stdout")?);
        bindings.push(bind_stream(runner, &attempt["event"], "stderr")?);
    }
    if fixture.report()["phase"] == "after-lift" {
        for resolved in fixture.report()["resolved_dependency_reports"]
            .as_array()
            .ok_or("native fixture full reports omitted")?
        {
            bindings.push(bind_declared(runner, &resolved["raw_report"])?);
        }
    }
    Ok(())
}

fn successful(event: &Value) -> bool {
    event["exit_code"] == 0 && event["timed_out"] == false && event["signal"].is_null()
}

fn fixture_binding(
    source: &Path,
    fixture: &ExecutedFixtureCustody,
    runner: &Runner,
    phase: &str,
) -> Result<Binding> {
    let report = fixture.report();
    require(
        report["schema"] == "krds/lift-fixture-custody@1"
            && report["source_root"] == json!(source)
            && report["phase"] == phase
            && report["passed"] == true
            && report["completed"] == true,
        "native lock custody requires the same-source opaque fixture proof",
    )?;
    let attempts = report["attempts"]
        .as_array()
        .ok_or("native fixture proof omitted attempts")?;
    let first = event_index(&report["first_event"])?;
    let next = event_index(&report["next_event"])?;
    require(
        next == first + attempts.len()
            && next <= runner.events.len()
            && attempts.len() == if phase == "before-lift" { 2 } else { 4 },
        "native fixture event interval is absent or incomplete",
    )?;
    for (index, attempt) in attempts.iter().enumerate() {
        require(
            event_index(&attempt["event_index"])? == first + index
                && attempt["event"] == runner.events[first + index]
                && successful(&attempt["event"]),
            "native fixture proof belongs to another or failed runner event",
        )?;
        bind_stream(runner, &attempt["event"], "stdout")?;
        bind_stream(runner, &attempt["event"], "stderr")?;
        let target = attempt["cargo_target_dir"]
            .as_str()
            .ok_or("native fixture target path missing")?;
        require(
            Path::new(target).starts_with(&runner.out),
            "native fixture target belongs to another runner",
        )?;
    }
    let name = if phase == "before-lift" {
        "lift-fixture-custody.json"
    } else {
        "lift-fixture-custody-after-lift.json"
    };
    let binding = Binding::capture(&runner.out, Path::new(name))?;
    let stored: Value = serde_json::from_slice(&regular(&runner.out, Path::new(name))?.0)
        .map_err(|error| error.to_string())?;
    require(
        &stored == report && binding.seal["mode"] == 0o644,
        "native fixture receipt changed or belongs to another source",
    )?;
    Ok(binding)
}

fn event_index(value: &Value) -> Result<usize> {
    value
        .as_u64()
        .and_then(|index| usize::try_from(index).ok())
        .ok_or_else(|| "native custody event index missing".into())
}

/// Only this preparation can freeze the original guard and complete source before a producer.
pub struct PreparedNativeCustody {
    source: PathBuf,
    out: PathBuf,
    protected: Inputs,
    inputs: Inputs,
    locks: Inputs,
    next_event: usize,
    bindings: Vec<Binding>,
    receipt: Binding,
}

pub fn before_lift(
    source: &Path,
    before: &OriginalNativeLocks,
    fixture: &ExecutedFixtureCustody,
    protected: &Inputs,
    runner: &mut Runner,
) -> Result<PreparedNativeCustody> {
    let reviewed = contract()?;
    require(
        source == before.source
            && json!(before.rows) == reviewed["original_locks"]
            && lock_inputs(source)? == before.rows,
        "native preparation lost its exact original six locks",
    )?;
    require(
        json!(manifest_inputs(source)?) == reviewed["original_manifests"],
        "native preparation changed an original manifest",
    )?;
    crate::app::verify_protected(source, protected)?;
    for (path, row) in &before.rows {
        require(
            protected.get(path) == Some(row),
            format!("native preparation lost an original protected row: {path}"),
        )?;
    }
    let inputs = native_inputs(source)?;
    let mut bindings = vec![fixture_binding(source, fixture, runner, "before-lift")?];
    retain_fixture_streams(fixture, runner, &mut bindings)?;
    let versions = runner
        .events
        .iter()
        .filter(|event| event["name"] == "exact app-lift infrastructure version")
        .collect::<Vec<_>>();
    require(
        versions.len() == 1
            && successful(versions[0])
            && versions[0]["program"] == "rust-anything"
            && versions[0]["args"] == json!(["--version"]),
        "native preparation lacks the actual pinned tool version event",
    )?;
    let version = bind_stream(runner, versions[0], "stdout")?;
    let bytes = regular(&version.root, &version.relative)?.0;
    require(
        std::str::from_utf8(&bytes).map(str::trim).ok() == Some("rust-anything 5.0.2"),
        "native preparation consumed another producer version",
    )?;
    bindings.push(version);
    bindings.push(bind_stream(runner, versions[0], "stderr")?);
    for (directory, _, _, _) in LOCKS {
        for leaf in ["Cargo.lock", "Cargo.toml"] {
            let relative = PathBuf::from(format!("rust/{directory}/{leaf}"));
            let retained = PathBuf::from("native-lock-inputs-before").join(&relative);
            files::copy(&source.join(&relative), &runner.out.join(&retained))?;
            let binding = Binding::capture(&runner.out, &retained)?;
            require(
                binding.seal == regular(source, &relative)?.1,
                "native before-input retention changed bytes or mode",
            )?;
            bindings.push(binding);
        }
    }
    require(
        native_inputs(source)? == inputs && lock_inputs(source)? == before.rows,
        "native source changed during before-producer custody",
    )?;
    let report = json!({"schema":"krds/native-lock-before-producer-custody@1","source":source,"out":runner.out,
        "passed":true,"original_native_locks":before.rows,"complete_native_inputs":inputs,
        "original_protected_inputs":protected,"next_event":runner.events.len(),"fixture_before":fixture.report(),
        "retained_bytes_and_modes":bindings.iter().map(Binding::report).collect::<Vec<_>>(),"reviewed_contract_sha256":CONTRACT_SHA256});
    files::json(
        &runner.out.join("lift-native-lock-before-producer.json"),
        &report,
    )?;
    let receipt = Binding::capture(
        &runner.out,
        Path::new("lift-native-lock-before-producer.json"),
    )?;
    Ok(PreparedNativeCustody {
        source: source.to_path_buf(),
        out: runner.out.clone(),
        protected: protected.clone(),
        inputs,
        locks: before.rows.clone(),
        next_event: runner.events.len(),
        bindings,
        receipt,
    })
}

fn package_key(package: &Value) -> Result<String> {
    let name = package["name"]
        .as_str()
        .filter(|name| !name.is_empty())
        .ok_or("native resolution package name missing")?;
    let version = package["version"]
        .as_str()
        .filter(|version| !version.is_empty())
        .ok_or("native resolution package version missing")?;
    require(
        package.get("source").is_some()
            && (package["source"].is_null() || package["source"].is_string()),
        "native resolution package source invalid",
    )?;
    serde_json::to_string(&json!([name, version, package["source"]]))
        .map_err(|error| error.to_string())
}

fn validate_resolution(
    source: &Path,
    directory: &str,
    expected: &Value,
    raw: &[u8],
    inputs: &Inputs,
) -> Result<Value> {
    super::validate_metadata(
        source,
        directory,
        expected["package"]
            .as_str()
            .ok_or("reviewed root package missing")?,
        raw,
    )?;
    let metadata: Value = serde_json::from_slice(raw).map_err(|error| error.to_string())?;
    let packages = metadata["packages"]
        .as_array()
        .ok_or("complete native packages missing")?;
    let reviewed = expected["packages"]
        .as_array()
        .ok_or("reviewed native package identities missing")?;
    let keys = reviewed
        .iter()
        .map(package_key)
        .collect::<Result<Vec<_>>>()?;
    require(
        keys.iter().collect::<BTreeSet<_>>().len() == keys.len() && packages.len() == keys.len(),
        "native full resolution omitted or duplicated a locked package",
    )?;
    let indices = keys
        .iter()
        .enumerate()
        .map(|(index, key)| (key.clone(), index))
        .collect::<BTreeMap<_, _>>();
    let mut ids = BTreeMap::new();
    let mut by_package = BTreeMap::new();
    for package in packages {
        let index = *indices
            .get(&package_key(package)?)
            .ok_or("native full resolution has an unreviewed locked package identity")?;
        let id = package["id"]
            .as_str()
            .filter(|id| !id.is_empty())
            .ok_or("native resolution package id missing")?;
        require(
            ids.insert(id.to_owned(), index).is_none()
                && by_package.insert(index, package).is_none(),
            "native package ids or identities are ambiguous",
        )?;
    }
    let nodes = metadata["resolve"]["nodes"]
        .as_array()
        .ok_or("complete native resolve nodes missing")?;
    let graph = expected["graph"]
        .as_array()
        .ok_or("reviewed native graph missing")?;
    require(
        nodes.len() == packages.len() && graph.len() == packages.len(),
        "native full resolution graph is incomplete",
    )?;
    let mut seen = BTreeSet::new();
    let mut edges = BTreeMap::new();
    for node in nodes {
        let id = node["id"].as_str().ok_or("native graph node id missing")?;
        let index = *ids
            .get(id)
            .ok_or("native graph contains an unknown package id")?;
        require(seen.insert(index), "native graph duplicated a package node")?;
        let raw_dependencies = node["dependencies"]
            .as_array()
            .ok_or("native graph dependencies omitted")?;
        let mut dependencies = raw_dependencies
            .iter()
            .map(|dependency| {
                let id = dependency
                    .as_str()
                    .ok_or("native graph dependency id invalid")?;
                ids.get(id).copied().ok_or_else(|| {
                    "native graph dependency does not resolve to a reviewed package".into()
                })
            })
            .collect::<Result<Vec<_>>>()?;
        dependencies.sort_unstable();
        require(
            dependencies.iter().collect::<BTreeSet<_>>().len() == dependencies.len(),
            "native graph duplicated a dependency",
        )?;
        let mut features = node["features"]
            .as_array()
            .ok_or("native graph features omitted")?
            .iter()
            .map(|feature| {
                feature
                    .as_str()
                    .map(str::to_owned)
                    .ok_or_else(|| "native graph feature invalid".into())
            })
            .collect::<Result<Vec<_>>>()?;
        features.sort();
        require(
            json!({"dependencies":dependencies,"features":features}) == graph[index],
            "native full resolved dependency graph or features changed",
        )?;
        edges.insert(index, dependencies);
    }
    let root_id = metadata["resolve"]["root"]
        .as_str()
        .ok_or("native graph root missing")?;
    let root = *ids.get(root_id).ok_or("native graph root is unreviewed")?;
    require(
        root == event_index(&expected["root_package"])?,
        "native graph consumed another root",
    )?;
    let mut pending = vec![root];
    let mut reachable = BTreeSet::new();
    while let Some(index) = pending.pop() {
        if reachable.insert(index) {
            pending.extend(edges.get(&index).ok_or("native graph node omitted")?);
        }
    }
    require(
        reachable.len() == packages.len(),
        "native full graph contains unreachable or missing locked packages",
    )?;
    let targets = expected["local_targets"]
        .as_array()
        .ok_or("reviewed native targets missing")?;
    let mut local = BTreeSet::new();
    for target_set in targets {
        let index = event_index(&target_set["package"])?;
        let package = by_package
            .get(&index)
            .ok_or("native local package missing")?;
        let owner = target_set["directory"]
            .as_str()
            .ok_or("native local target owner missing")?;
        let manifest = files::p(&source.join("rust").join(owner).join("Cargo.toml"))?;
        require(
            package["source"].is_null()
                && package["manifest_path"] == manifest
                && local.insert(index),
            "native local package targets belong to another source or are duplicated",
        )?;
        let mut actual = Vec::new();
        for target in package["targets"]
            .as_array()
            .ok_or("native local targets omitted")?
        {
            let mut target = target
                .as_object()
                .cloned()
                .ok_or("native target is not an object")?;
            let declared = target
                .get("src_path")
                .and_then(Value::as_str)
                .ok_or("native target source path missing")?;
            let relative = Path::new(declared)
                .strip_prefix(source)
                .map_err(|_| "native target source escapes the owned closure")?;
            require(
                files::safe_relative(relative)
                    && relative.starts_with(Path::new("rust").join(owner)),
                "native target has an aliased or wrong-owner path",
            )?;
            let canonical = files::p(relative)?.replace('\\', "/");
            require(
                files::p(&source.join(relative))? == declared,
                "native target spelling differs from its exact source input",
            )?;
            let row = inputs
                .get(&canonical)
                .ok_or("native target source omitted from complete input custody")?;
            let seal = regular(source, relative)?.1;
            require(
                matches!(row["kind"].as_str(), None | Some("file"))
                    && row["bytes"] == seal["bytes"]
                    && row["sha256"] == seal["sha256"]
                    && row["mode"] == seal["mode"],
                "native target consumed changed bytes or mode",
            )?;
            target.insert("src_path".into(), json!(canonical));
            actual.push(Value::Object(target));
        }
        actual.sort_by(|left, right| left["name"].as_str().cmp(&right["name"].as_str()));
        require(
            json!(actual) == target_set["targets"],
            "native local Cargo target set changed or omitted an original target",
        )?;
    }
    let actual_local = packages
        .iter()
        .filter(|package| package["source"].is_null())
        .map(|package| {
            indices
                .get(&package_key(package)?)
                .copied()
                .ok_or_else(|| "native local package identity is unreviewed".into())
        })
        .collect::<Result<BTreeSet<_>>>()?;
    require(
        local == actual_local,
        "native full resolution has an unqualified local dependency",
    )?;
    Ok(
        json!({"directory":directory,"packages":packages.len(),"reachable_nodes":reachable.len(),
        "exact_reviewed_package_identities_graph_features_and_targets":true,"stdout_sha256":files::hash(raw)}),
    )
}

/// This handle is returned only after an actual producer and all required same-run checks.
pub struct QualifiedNativeCustody {
    source: PathBuf,
    out: PathBuf,
    original_protected: Inputs,
    fixture_protected: Inputs,
    before_inputs: Inputs,
    inputs: Inputs,
    locks: Inputs,
    bindings: Vec<Binding>,
    report: Value,
    observations: Value,
}

fn derive(original: &Inputs, fixture: &Inputs, locks: &Inputs, before: &Inputs) -> Result<Inputs> {
    let mut expected_fixture = original.clone();
    for path in [
        "rust/generation-core/Cargo.lock",
        "rust/http-host/Cargo.lock",
    ] {
        require(
            original.get(path) == before.get(path) && before.contains_key(path),
            "native fixture projection lost an original lock row",
        )?;
        expected_fixture.insert(
            path.into(),
            locks
                .get(path)
                .cloned()
                .ok_or("qualified fixture lock missing")?,
        );
    }
    require(
        fixture == &expected_fixture,
        "native projection changed a row outside the opaque fixture scope",
    )?;
    let mut expected = fixture.clone();
    for path in ADDITIONAL {
        require(
            original.get(*path) == before.get(*path) && before.contains_key(*path),
            format!("native projection lost its exact original row: {path}"),
        )?;
        expected.insert(
            (*path).into(),
            locks
                .get(*path)
                .cloned()
                .ok_or("reviewed additional native lock missing")?,
        );
    }
    require(
        original.get("rust/package/Cargo.lock") == locks.get("rust/package/Cargo.lock"),
        "unchanged package lock lost its original guard",
    )?;
    Ok(expected)
}

impl QualifiedNativeCustody {
    pub fn report(&self) -> &Value {
        &self.report
    }
    pub fn observations(&self) -> &Value {
        &self.observations
    }
    fn verify_current(&self) -> Result<()> {
        require(
            self.report["schema"] == "krds/qualified-actual-native-lock-custody@1"
                && self.report["source"] == json!(self.source)
                && self.report["out"] == json!(self.out)
                && self.report["passed"] == true
                && self.report["completed"] == true,
            "native projection requires a successful opaque qualification",
        )?;
        verify_bindings(&self.bindings)?;
        require(
            native_inputs(&self.source)? == self.inputs && lock_inputs(&self.source)? == self.locks,
            "qualified complete native source, lock bytes or modes changed",
        )?;
        require(
            json!(self.locks) == contract()?["native_locks"],
            "qualified native identities are no longer reviewed",
        )
    }
    pub fn expected_protected_inputs(&self, original: &Inputs) -> Result<Inputs> {
        self.verify_current()?;
        require(
            original == &self.original_protected,
            "native projection lost the complete original protected manifest",
        )?;
        let before: Inputs = serde_json::from_value(contract()?["original_locks"].clone())
            .map_err(|error| error.to_string())?;
        derive(original, &self.fixture_protected, &self.locks, &before)
    }
    pub fn finish(&self, source: &Path, runner: &mut Runner) -> Result<Value> {
        require(
            source == self.source && runner.out == self.out,
            "final native custody belongs to another source or runner",
        )?;
        let expected = self.expected_protected_inputs(&self.original_protected)?;
        crate::app::verify_protected(source, &expected)?;
        let report = json!({"schema":"krds/native-lock-final-custody@1","passed":true,"completed":true,
            "source":source,"out":runner.out,"qualification":self.report,"complete_native_inputs_before_producer":self.before_inputs,
            "complete_native_inputs_after_all_app_checks":self.inputs,"native_locks_after_all_app_checks":self.locks,
            "original_protected_inputs":self.original_protected,"qualified_protected_inputs":expected,
            "every_other_original_row_unchanged":true,"all_consumed_receipt_stream_binary_bytes_and_modes_unchanged":true,
            "retained_bindings":self.bindings.iter().map(Binding::report).collect::<Vec<_>>()});
        files::json(
            &runner.out.join("lift-native-lock-final-custody.json"),
            &report,
        )?;
        self.verify_current()?;
        Ok(report)
    }
}

pub fn qualify_after_lift(
    source: &Path,
    before: &OriginalNativeLocks,
    prepared: &PreparedNativeCustody,
    fixture: &ExecutedFixtureCustody,
    runner: &mut Runner,
) -> Result<QualifiedNativeCustody> {
    let mut bindings = prepared.bindings.clone();
    let mut resolutions = Vec::new();
    let mut fixture_protected = None;
    let mut observed_value = None;
    let observed = (|| {
        require(
            source == prepared.source
                && source == before.source
                && runner.out == prepared.out
                && before.rows == prepared.locks,
            "native qualification lost its before-producer source or runner",
        )?;
        prepared.receipt.verify()?;
        verify_bindings(&bindings)?;
        bindings.push(fixture_binding(source, fixture, runner, "after-lift")?);
        retain_fixture_streams(fixture, runner, &mut bindings)?;
        let first = event_index(&fixture.report()["first_event"])?;
        require(
            first == prepared.next_event + 1,
            "native qualification lacks the immediate same-run producer boundary",
        )?;
        let event = runner
            .events
            .get(prepared.next_event)
            .ok_or("native qualification producer was not executed")?;
        require(
            event["name"] == "pinned automated app lift in exclusively owned original-path view"
                && event["program"] == "rust-anything"
                && event["args"] == json!(["app", "lift", files::p(source)?, "--json"])
                && successful(event),
            "native qualification producer failed or belongs to another source",
        )?;
        let stdout = bind_stream(runner, event, "stdout")?;
        bindings.push(stdout.clone());
        bindings.push(bind_stream(runner, event, "stderr")?);
        for name in ["lift-report.json", "lift-tool-observation.json"] {
            bindings.push(Binding::capture(&runner.out, Path::new(name))?);
        }
        let raw = regular(&runner.out, Path::new("lift-report.json"))?.0;
        require(
            files::hash(&raw) == stdout.seal["sha256"],
            "native qualification producer report differs from its consumed stream",
        )?;
        let tool: Value = serde_json::from_slice(
            &regular(&runner.out, Path::new("lift-tool-observation.json"))?.0,
        )
        .map_err(|error| error.to_string())?;
        require(
            tool["process"] == *event,
            "native qualification tool receipt belongs to another producer",
        )?;
        let producer: Value = serde_json::from_slice(&raw).map_err(|error| error.to_string())?;
        let cases = prepared
            .protected
            .keys()
            .filter(|path| path.starts_with("rust/app-cases/http/") && path.ends_with(".toml"))
            .count() as u64;
        crate::app::qualify(&producer, cases)?;
        observe_after_lift(source, before, fixture, runner)
    })();
    let inputs = native_inputs(source);
    let locks = lock_inputs(source);
    let validation = (|| -> Result<()> {
        let observed = observed.as_ref().map_err(Clone::clone)?;
        observed_value = Some(observed.clone());
        bindings.push(prepared.receipt.clone());
        bindings.push(Binding::capture(
            &runner.out,
            Path::new("lift-native-lock-observations.json"),
        )?);
        let stored: Value = serde_json::from_slice(
            &regular(&runner.out, Path::new("lift-native-lock-observations.json"))?.0,
        )
        .map_err(|error| error.to_string())?;
        require(
            &stored == observed
                && observed["qualification"] == false
                && observed["full_resolution_observed"] == true,
            "native observation receipt changed or a diagnostic was relabelled as qualification",
        )?;
        let reviewed = contract()?;
        require(
            json!(locks.as_ref().map_err(Clone::clone)?) == reviewed["native_locks"]
                && json!(manifest_inputs(source)?) == reviewed["native_manifests"],
            "actual native lock or manifest transition is outside the reviewed identities",
        )?;
        require(
            json!(inputs.as_ref().map_err(Clone::clone)?) == observed["phase_inputs"],
            "complete native input scope changed after resolved metadata",
        )?;
        let checks = observed["checks"]
            .as_array()
            .ok_or("native resolved metadata checks missing")?;
        let next = event_index(&fixture.report()["next_event"])?;
        require(
            checks.len() == RESOLVED.len() && runner.events.len() == next + RESOLVED.len(),
            "native full metadata interval is missing or ambiguous",
        )?;
        for (index, (directory, check)) in RESOLVED.iter().zip(checks).enumerate() {
            let event = runner
                .events
                .get(next + index)
                .ok_or("native full metadata event omitted")?;
            require(
                check["package"] == *directory
                    && event_index(&check["event_index"])? == next + index
                    && check["event"] == *event
                    && successful(event)
                    && event["program"] == "cargo"
                    && event["args"]
                        == json!([
                            format!("+{}", crate::RUST_VERSION),
                            "metadata",
                            "--locked",
                            "--format-version",
                            "1",
                            "--manifest-path",
                            files::p(&source.join("rust").join(directory).join("Cargo.toml"))?
                        ])
                    && check["before"] == observed["phase_inputs"]
                    && check["after"] == observed["phase_inputs"]
                    && check["all_six_native_packages_unchanged"] == true
                    && check["error"].is_null(),
                "native resolved metadata check failed, is stale or changed the complete source",
            )?;
            let stdout = bind_stream(runner, event, "stdout")?;
            let raw = regular(&stdout.root, &stdout.relative)?.0;
            resolutions.push(validate_resolution(
                source,
                directory,
                &reviewed["resolutions"][*directory],
                &raw,
                inputs.as_ref().map_err(Clone::clone)?,
            )?);
            bindings.push(stdout);
            bindings.push(bind_stream(runner, event, "stderr")?);
        }
        let projected = fixture.expected_protected_inputs(&prepared.protected)?;
        let expected = derive(
            &prepared.protected,
            &projected,
            locks.as_ref().map_err(Clone::clone)?,
            &prepared.locks,
        )?;
        crate::app::verify_protected(source, &expected)?;
        fixture_protected = Some(projected);
        for (directory, _, _, _) in LOCKS {
            for leaf in ["Cargo.lock", "Cargo.toml"] {
                let relative = PathBuf::from(format!("rust/{directory}/{leaf}"));
                let retained = PathBuf::from("native-lock-inputs-after").join(&relative);
                files::copy(&source.join(&relative), &runner.out.join(&retained))?;
                let binding = Binding::capture(&runner.out, &retained)?;
                require(
                    binding.seal == regular(source, &relative)?.1,
                    "native after-input retention changed bytes or mode",
                )?;
                bindings.push(binding);
            }
        }
        let producer = runner
            .events
            .get(prepared.next_event)
            .ok_or("native producer event disappeared")?;
        let report: Value =
            serde_json::from_slice(&regular(&runner.out, Path::new("lift-report.json"))?.0)
                .map_err(|error| error.to_string())?;
        require(
            successful(producer),
            "native producer event changed before qualification",
        )?;
        let binary = PathBuf::from(
            report["binary"]
                .as_str()
                .ok_or("native producer binary omitted")?,
        );
        let binary = if binary.is_absolute() {
            binary
        } else {
            source.join(binary)
        };
        let relative = binary
            .strip_prefix(source)
            .map_err(|_| "native producer target belongs to another source")?;
        let (bytes, seal) = regular(source, relative)?;
        require(
            bytes.starts_with(b"\x7fELF")
                && seal["mode"].as_u64().is_some_and(|mode| mode & 0o111 != 0),
            "native producer target is not the actual ordinary executable ELF",
        )?;
        bindings.push(Binding::capture(source, relative)?);
        verify_bindings(&bindings)?;
        require(
            &native_inputs(source)? == inputs.as_ref().map_err(Clone::clone)?
                && &lock_inputs(source)? == locks.as_ref().map_err(Clone::clone)?,
            "native source changed while sealing the qualification",
        )?;
        Ok(())
    })();
    let report = json!({"schema":"krds/qualified-actual-native-lock-custody@1","source":source,"out":runner.out,
        "passed":validation.is_ok(),"completed":validation.is_ok(),"error":validation.as_ref().err(),
        "before_producer_receipt":prepared.receipt.report(),"original_native_locks":prepared.locks,
        "actual_native_locks":locks.as_ref().ok(),"complete_native_inputs_before_producer":prepared.inputs,
        "complete_native_inputs_after_resolved_metadata":inputs.as_ref().ok(),"additional_transitions":ADDITIONAL,
        "raw_observation_remains_unqualified":true,"raw_observation":observed_value,
        "required_full_resolved_checks":RESOLVED,"resolved_reports":resolutions,
        "opaque_fixture_after":fixture.report(),"every_other_protected_row_frozen":true,
        "reviewed_contract_sha256":CONTRACT_SHA256,"retained_bindings":bindings.iter().map(Binding::report).collect::<Vec<_>>()});
    files::json(
        &runner.out.join("lift-native-lock-qualification.json"),
        &report,
    )?;
    validation?;
    bindings.push(Binding::capture(
        &runner.out,
        Path::new("lift-native-lock-qualification.json"),
    )?);
    let qualified = QualifiedNativeCustody {
        source: source.to_path_buf(),
        out: runner.out.clone(),
        original_protected: prepared.protected.clone(),
        fixture_protected: fixture_protected.ok_or("native fixture projection missing")?,
        before_inputs: prepared.inputs.clone(),
        inputs: inputs?,
        locks: locks?,
        bindings,
        report,
        observations: observed?,
    };
    qualified.verify_current()?;
    Ok(qualified)
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Model {
        source: tempfile::TempDir,
        out: tempfile::TempDir,
        before: Inputs,
        fixture: Inputs,
        qualified: QualifiedNativeCustody,
    }

    fn canonical_inputs() -> Vec<(&'static str, &'static [u8], &'static [u8])> {
        vec![
            (
                "app",
                include_bytes!("../../fixtures/native-lock-sync/app-original.Cargo.lock.asset"),
                include_bytes!("../../fixtures/native-lock-sync/app-original.Cargo.toml.asset"),
            ),
            (
                "server-rs",
                include_bytes!("../../../server-rs/Cargo.lock"),
                include_bytes!("../../../server-rs/Cargo.toml"),
            ),
            (
                "domain-core",
                include_bytes!("../../../domain-core/Cargo.lock"),
                include_bytes!("../../../domain-core/Cargo.toml"),
            ),
            (
                "generation-core",
                include_bytes!("../../../generation-core/Cargo.lock"),
                include_bytes!("../../../generation-core/Cargo.toml"),
            ),
            (
                "http-host",
                include_bytes!("../../../http-host/Cargo.lock"),
                include_bytes!("../../../http-host/Cargo.toml"),
            ),
            (
                "package",
                include_bytes!("../../../package/Cargo.lock"),
                include_bytes!("../../../package/Cargo.toml"),
            ),
        ]
    }

    type AfterInput = (&'static str, &'static [u8], Option<&'static [u8]>);

    fn after_inputs() -> Vec<AfterInput> {
        vec![
            (
                "app",
                include_bytes!("../../fixtures/native-lock-sync/app.Cargo.lock.asset"),
                Some(include_bytes!(
                    "../../fixtures/native-lock-sync/app.Cargo.toml.asset"
                )),
            ),
            (
                "server-rs",
                include_bytes!("../../fixtures/native-lock-sync/server-rs.Cargo.lock.asset"),
                Some(include_bytes!(
                    "../../fixtures/native-lock-sync/server-rs.Cargo.toml.asset"
                )),
            ),
            (
                "domain-core",
                include_bytes!("../../fixtures/native-lock-sync/domain-core.Cargo.lock.asset"),
                Some(include_bytes!(
                    "../../fixtures/native-lock-sync/domain-core.Cargo.toml.asset"
                )),
            ),
            (
                "generation-core",
                include_bytes!("../../fixtures/native-lock-sync/generation-core.Cargo.lock.asset"),
                None,
            ),
            (
                "http-host",
                include_bytes!("../../fixtures/native-lock-sync/http-host.Cargo.lock.asset"),
                None,
            ),
        ]
    }

    impl Model {
        fn new() -> Self {
            let source = tempfile::tempdir().unwrap();
            let out = tempfile::tempdir().unwrap();
            let reviewed = contract().unwrap();
            for (directory, lock, manifest) in canonical_inputs() {
                files::create(
                    &source
                        .path()
                        .join("rust")
                        .join(directory)
                        .join("Cargo.lock"),
                    lock,
                )
                .unwrap();
                files::create(
                    &source
                        .path()
                        .join("rust")
                        .join(directory)
                        .join("Cargo.toml"),
                    manifest,
                )
                .unwrap();
            }
            for leaf in ["MAP.md", "RULES.md", "DECISIONS.md"] {
                files::create(
                    &source.path().join("rust").join(leaf),
                    b"private custody model\n",
                )
                .unwrap();
            }
            for resolution in reviewed["resolutions"].as_object().unwrap().values() {
                for local in resolution["local_targets"].as_array().unwrap() {
                    for target in local["targets"].as_array().unwrap() {
                        let path = source.path().join(target["src_path"].as_str().unwrap());
                        if !path.exists() {
                            files::create(&path, b"private native target source\n").unwrap();
                        }
                    }
                }
            }
            let recording = source.path().join("rust/app/fixtures/private-record.json");
            files::create(&recording, b"{\"private\":true}\n").unwrap();
            let mut before = lock_inputs(source.path()).unwrap();
            before.insert(
                "rust/app/fixtures/private-record.json".into(),
                regular(
                    source.path(),
                    Path::new("rust/app/fixtures/private-record.json"),
                )
                .unwrap()
                .1,
            );
            let before_inputs = native_inputs(source.path()).unwrap();
            for (directory, lock, manifest) in after_inputs() {
                fs::write(
                    source
                        .path()
                        .join("rust")
                        .join(directory)
                        .join("Cargo.lock"),
                    lock,
                )
                .unwrap();
                if let Some(manifest) = manifest {
                    fs::write(
                        source
                            .path()
                            .join("rust")
                            .join(directory)
                            .join("Cargo.toml"),
                        manifest,
                    )
                    .unwrap();
                }
            }
            let locks = lock_inputs(source.path()).unwrap();
            assert_eq!(json!(locks), reviewed["native_locks"]);
            let mut fixture = before.clone();
            for path in [
                "rust/generation-core/Cargo.lock",
                "rust/http-host/Cargo.lock",
            ] {
                fixture.insert(path.into(), locks[path].clone());
            }
            let report = json!({"schema":"krds/qualified-actual-native-lock-custody@1","source":source.path(),"out":out.path(),"passed":true,"completed":true,
                "policy":"private algorithm control only; this constructor is unavailable to production callers and does not qualify a producer"});
            files::json(&out.path().join("private-qualification.json"), &report).unwrap();
            let binary = source
                .path()
                .join("rust/app/target/debug/private-native-control");
            files::create(&binary, b"\x7fELFprivate target bytes\n").unwrap();
            let bindings = vec![
                Binding::capture(out.path(), Path::new("private-qualification.json")).unwrap(),
                Binding::capture(
                    source.path(),
                    Path::new("rust/app/target/debug/private-native-control"),
                )
                .unwrap(),
            ];
            let qualified = QualifiedNativeCustody {
                source: source.path().to_path_buf(),
                out: out.path().to_path_buf(),
                original_protected: before.clone(),
                fixture_protected: fixture.clone(),
                before_inputs,
                inputs: native_inputs(source.path()).unwrap(),
                locks,
                bindings,
                report,
                observations: json!({"qualification":false,"private_control":true}),
            };
            Self {
                source,
                out,
                before,
                fixture,
                qualified,
            }
        }

        fn metadata(&self, directory: &str) -> Value {
            let reviewed = contract().unwrap();
            let expected = &reviewed["resolutions"][directory];
            let identities = expected["packages"].as_array().unwrap();
            let ids = (0..identities.len())
                .map(|index| format!("private-native-package-{index}"))
                .collect::<Vec<_>>();
            let mut packages = identities
                .iter()
                .enumerate()
                .map(|(index, identity)| {
                    let mut package = identity.clone();
                    package["id"] = json!(ids[index]);
                    package["manifest_path"] =
                        json!("private registry manifest; not a local input");
                    package["targets"] = json!([]);
                    package
                })
                .collect::<Vec<_>>();
            for local in expected["local_targets"].as_array().unwrap() {
                let index = event_index(&local["package"]).unwrap();
                packages[index]["manifest_path"] = json!(
                    self.source
                        .path()
                        .join("rust")
                        .join(local["directory"].as_str().unwrap())
                        .join("Cargo.toml")
                );
                packages[index]["targets"] = json!(
                    local["targets"]
                        .as_array()
                        .unwrap()
                        .iter()
                        .map(|target| {
                            let mut target = target.clone();
                            target["src_path"] = json!(
                                self.source
                                    .path()
                                    .join(target["src_path"].as_str().unwrap())
                            );
                            target
                        })
                        .collect::<Vec<_>>()
                );
            }
            let nodes = expected["graph"].as_array().unwrap().iter().enumerate().map(|(index,node)| {
                json!({"id":ids[index],"features":node["features"],"dependencies":node["dependencies"].as_array().unwrap().iter()
                    .map(|dependency| ids[event_index(dependency).unwrap()].clone()).collect::<Vec<_>>()})
            }).collect::<Vec<_>>();
            let root = ids[event_index(&expected["root_package"]).unwrap()].clone();
            json!({"packages":packages,"resolve":{"root":root,"nodes":nodes},"workspace_members":[root],
                "workspace_root":self.source.path().join("rust").join(directory)})
        }

        fn validate(&self, directory: &str, metadata: &Value) -> Result<Value> {
            validate_resolution(
                self.source.path(),
                directory,
                &contract()?["resolutions"][directory],
                &serde_json::to_vec(metadata).unwrap(),
                &self.qualified.inputs,
            )
        }
    }

    #[test]
    fn actual_sealed_models_and_each_complete_resolved_graph_qualify_the_private_boundary() {
        let model = Model::new();
        assert_eq!(
            json!(manifest_inputs(model.source.path()).unwrap()),
            contract().unwrap()["native_manifests"]
        );
        for directory in RESOLVED {
            let result = model
                .validate(directory, &model.metadata(directory))
                .unwrap();
            assert_eq!(result["packages"], result["reachable_nodes"]);
            assert_eq!(
                result["exact_reviewed_package_identities_graph_features_and_targets"],
                true
            );
        }
    }

    #[test]
    fn projection_changes_only_the_five_reviewed_locks_and_keeps_the_complete_original_guard() {
        let model = Model::new();
        let projected = model
            .qualified
            .expected_protected_inputs(&model.before)
            .unwrap();
        assert_eq!(projected.len(), model.before.len());
        assert_eq!(model.fixture, model.qualified.fixture_protected);
        let changes = projected
            .iter()
            .filter(|(path, row)| model.before.get(*path) != Some(*row))
            .map(|(path, _)| path.clone())
            .collect::<BTreeSet<_>>();
        assert_eq!(
            changes,
            [
                "rust/app/Cargo.lock",
                "rust/server-rs/Cargo.lock",
                "rust/domain-core/Cargo.lock",
                "rust/generation-core/Cargo.lock",
                "rust/http-host/Cargo.lock"
            ]
            .map(str::to_owned)
            .into_iter()
            .collect()
        );
        assert_eq!(
            projected["rust/package/Cargo.lock"],
            model.before["rust/package/Cargo.lock"]
        );
        assert_eq!(
            projected["rust/app/fixtures/private-record.json"],
            model.before["rust/app/fixtures/private-record.json"]
        );
        crate::app::verify_protected(model.source.path(), &projected).unwrap();
    }

    #[test]
    fn changed_additional_or_unchanged_package_lock_bytes_refuse_after_qualification() {
        for directory in ["app", "server-rs", "domain-core", "package"] {
            let model = Model::new();
            let path = model
                .source
                .path()
                .join("rust")
                .join(directory)
                .join("Cargo.lock");
            let mut bytes = fs::read(&path).unwrap();
            bytes.push(b'\n');
            fs::write(&path, bytes).unwrap();
            assert!(
                model
                    .qualified
                    .expected_protected_inputs(&model.before)
                    .is_err(),
                "changed lock {directory} must refuse"
            );
        }
    }

    #[test]
    fn changed_native_manifest_source_or_new_fixture_refuses_the_complete_scope() {
        for relative in [
            "rust/app/Cargo.toml",
            "rust/domain-core/src/lib.rs",
            "rust/server-rs/fixtures/new-private.json",
        ] {
            let model = Model::new();
            let path = model.source.path().join(relative);
            if path.exists() {
                fs::write(path, b"changed private source\n").unwrap();
            } else {
                files::create(&path, b"new private source fixture\n").unwrap();
            }
            assert!(
                model
                    .qualified
                    .expected_protected_inputs(&model.before)
                    .is_err(),
                "changed complete scope {relative} must refuse"
            );
        }
    }

    #[test]
    fn unchanged_json_with_changed_receipt_bytes_and_output_collision_still_refuse() {
        let model = Model::new();
        let path = model.out.path().join("private-qualification.json");
        let original = fs::read(&path).unwrap();
        assert!(files::json(&path, &model.qualified.report).is_err());
        assert_eq!(fs::read(&path).unwrap(), original);
        let mut changed = original.clone();
        changed.push(b'\n');
        fs::write(&path, &changed).unwrap();
        assert_eq!(
            serde_json::from_slice::<Value>(&changed).unwrap(),
            serde_json::from_slice::<Value>(&original).unwrap()
        );
        assert!(
            model
                .qualified
                .expected_protected_inputs(&model.before)
                .is_err()
        );
    }

    #[test]
    fn changed_binary_outside_source_snapshot_still_refuses_its_bound_custody() {
        let model = Model::new();
        fs::write(
            model
                .source
                .path()
                .join("rust/app/target/debug/private-native-control"),
            b"\x7fELFchanged private target\n",
        )
        .unwrap();
        assert_eq!(
            native_inputs(model.source.path()).unwrap(),
            model.qualified.inputs
        );
        assert!(
            model
                .qualified
                .expected_protected_inputs(&model.before)
                .is_err()
        );
    }

    #[test]
    fn missing_duplicate_unreviewed_or_incomplete_package_graph_features_and_targets_refuse() {
        let model = Model::new();
        let metadata = model.metadata("app");
        let local = metadata["packages"]
            .as_array()
            .unwrap()
            .iter()
            .position(|package| package["source"].is_null())
            .unwrap();
        for mutation in 0..10 {
            let mut changed = metadata.clone();
            match mutation {
                0 => {
                    changed["packages"].as_array_mut().unwrap().pop();
                }
                1 => {
                    let duplicate = changed["packages"][0].clone();
                    changed["packages"][1] = duplicate;
                }
                2 => {
                    changed["packages"][0]["version"] = json!("0.0.0-unreviewed");
                }
                3 => {
                    changed["resolve"]["nodes"].as_array_mut().unwrap().pop();
                }
                4 => {
                    let duplicate = changed["resolve"]["nodes"][0].clone();
                    changed["resolve"]["nodes"][1] = duplicate;
                }
                5 => {
                    changed["resolve"]["nodes"][0]["dependencies"] =
                        json!(["missing-private-package"]);
                }
                6 => {
                    changed["resolve"]["nodes"][0]["features"] =
                        json!(["unreviewed-private-feature"]);
                }
                7 => {
                    changed["packages"][local]["targets"]
                        .as_array_mut()
                        .unwrap()
                        .pop();
                }
                8 => {
                    changed["packages"][local]["targets"][0]["src_path"] =
                        json!(model.source.path().join("rust/wrong-owner/src/lib.rs"));
                }
                9 => {
                    changed["packages"][local]["manifest_path"] =
                        json!(model.out.path().join("unconsumed/Cargo.toml"));
                }
                _ => unreachable!(),
            }
            assert!(
                model.validate("app", &changed).is_err(),
                "unqualified native metadata mutation {mutation} must refuse"
            );
        }
    }

    #[test]
    fn a_missing_changed_or_added_original_guard_and_unqualified_fixture_projection_refuse() {
        let model = Model::new();
        for mutation in 0..3 {
            let mut changed = model.before.clone();
            match mutation {
                0 => {
                    changed.remove("rust/app/fixtures/private-record.json");
                }
                1 => {
                    changed.insert(
                        "rust/app/Cargo.lock".into(),
                        json!({"mode":0o644,"bytes":1,"sha256":"unqualified"}),
                    );
                }
                2 => {
                    changed.insert(
                        "rust/private/additional-guard.json".into(),
                        json!({"mode":0o644,"bytes":1,"sha256":"unqualified"}),
                    );
                }
                _ => unreachable!(),
            }
            assert!(model.qualified.expected_protected_inputs(&changed).is_err());
        }
        let mut changed = model.fixture.clone();
        changed.insert(
            "rust/app/Cargo.lock".into(),
            model.qualified.locks["rust/app/Cargo.lock"].clone(),
        );
        assert!(
            derive(
                &model.before,
                &changed,
                &model.qualified.locks,
                &lock_inputs_from_contract()
            )
            .is_err()
        );
    }

    fn lock_inputs_from_contract() -> Inputs {
        serde_json::from_value(contract().unwrap()["original_locks"].clone()).unwrap()
    }

    #[test]
    fn incomplete_failed_or_wrong_source_qualification_cannot_project() {
        for field in ["passed", "completed", "source", "out", "schema"] {
            let mut model = Model::new();
            model.qualified.report[field] = json!(false);
            assert!(
                model
                    .qualified
                    .expected_protected_inputs(&model.before)
                    .is_err()
            );
        }
    }

    #[cfg(unix)]
    #[test]
    fn changed_source_receipt_or_binary_modes_and_native_aliases_refuse() {
        use std::os::unix::fs::{PermissionsExt, symlink};
        for path in [
            "rust/app/Cargo.lock",
            "rust/server-rs/src/lib.rs",
            "rust/app/target/debug/private-native-control",
        ] {
            let model = Model::new();
            let input = model.source.path().join(path);
            fs::set_permissions(&input, fs::Permissions::from_mode(0o444)).unwrap();
            assert!(
                model
                    .qualified
                    .expected_protected_inputs(&model.before)
                    .is_err()
            );
        }
        let model = Model::new();
        fs::set_permissions(
            model.out.path().join("private-qualification.json"),
            fs::Permissions::from_mode(0o444),
        )
        .unwrap();
        assert!(
            model
                .qualified
                .expected_protected_inputs(&model.before)
                .is_err()
        );
        let model = Model::new();
        let lock = model.source.path().join("rust/app/Cargo.lock");
        fs::remove_file(&lock).unwrap();
        symlink("../server-rs/Cargo.lock", &lock).unwrap();
        assert!(
            model
                .qualified
                .expected_protected_inputs(&model.before)
                .is_err()
        );
        let model = Model::new();
        let receipt = model.out.path().join("private-qualification.json");
        let retained = model.out.path().join("aliased-private-qualification.json");
        fs::rename(&receipt, &retained).unwrap();
        symlink(&retained, &receipt).unwrap();
        assert!(
            model
                .qualified
                .expected_protected_inputs(&model.before)
                .is_err()
        );
    }
}
