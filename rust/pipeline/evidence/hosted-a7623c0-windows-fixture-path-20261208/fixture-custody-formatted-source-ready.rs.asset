//! Required custody of the original native test targets and contained fixtures.
use crate::{Result, files, runner::Runner, stage};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    io::Write,
    path::{Component, Path, PathBuf},
};

const PARENT: &str = "ba129077b9572ee94983487795f2b9e54a6b5ff1";
const SCHEMA: &str = "krds/retained-rust-test-fixtures@1";

struct Anchor<'a> {
    directory: &'a str,
    package: &'a str,
    contract_sha256: &'a str,
    manifest_sha256: &'a str,
    targets: &'a [&'a str],
    fixtures: usize,
    lock_bytes: u64,
    lock_sha256: &'a str,
    native_lock_bytes: u64,
    native_lock_sha256: &'a str,
}

const ANCHORS: &[Anchor<'_>] = &[
    Anchor {
        directory: "rust/generation-core",
        package: "krds-generation-core",
        contract_sha256: "389c635f1360fdd81fa5a8ac5012d97849250282e847c890fecdafe9e3d427a7",
        manifest_sha256: "733237c397753fa43639eb909e891913e8fd9c6d0e9516ff7137a1387a8a9722",
        targets: &["deep_json", "json_records"],
        fixtures: 5,
        lock_bytes: 35734,
        lock_sha256: "4a94e4e15042896f3b44781c005cf6e1cb8746e16e8b6e45c5b4dd9de5b82821",
        native_lock_bytes: 35717,
        native_lock_sha256: "319ba3e72c840439202932648cac60efd709abff9d6ce84b166c53e2f3a4c3e5",
    },
    Anchor {
        directory: "rust/http-host",
        package: "krds-http-host",
        contract_sha256: "0a2b3d207ab7dd048b897f7bb04168ce329e5c353529a262a37e435fbbcab0ac",
        manifest_sha256: "550ab526078c4c88289b99e35cc838673148e1e5170183acb45719e302f84dbe",
        targets: &["asset_root", "body_order", "settings", "transport"],
        fixtures: 4,
        lock_bytes: 46995,
        lock_sha256: "0693d27f802a82fb33e7cd5d83466acf08124cd598bb5f7be97ba27f994b238b",
        native_lock_bytes: 46978,
        native_lock_sha256: "07dcb31e026b069d2e6382d5dd4d53fb14578246c2b18adc36b1083dd8b9639e",
    },
];

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct TestTarget {
    name: String,
    original: String,
    shipped: String,
    cargo_path: String,
    bytes: u64,
    sha256: String,
    mode: u32,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Fixture {
    original: String,
    shipped: String,
    bytes: u64,
    sha256: String,
    mode: u32,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Contract {
    schema: String,
    package: String,
    parent: String,
    original_test_targets: Vec<TestTarget>,
    fixtures: Vec<Fixture>,
    policy: String,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
struct Seal {
    bytes: u64,
    sha256: String,
    mode: u32,
}

#[derive(Clone, Serialize)]
struct PackageInputs {
    package: String,
    directory: String,
    contract: Contract,
    inputs: BTreeMap<String, Seal>,
    copied_fixture_records: Vec<Value>,
    #[serde(skip_serializing)]
    lock_bytes: Vec<u8>,
}

#[derive(Deserialize)]
struct CargoMetadata {
    packages: Vec<CargoPackage>,
    workspace_members: Vec<String>,
    workspace_root: PathBuf,
    version: u64,
}

#[derive(Deserialize)]
struct CargoPackage {
    id: String,
    name: String,
    manifest_path: PathBuf,
    targets: Vec<CargoTarget>,
}

#[derive(Deserialize)]
struct CargoTarget {
    name: String,
    kind: Vec<String>,
    src_path: PathBuf,
    test: bool,
}

fn require(condition: bool, error: impl Into<String>) -> Result<()> {
    if condition { Ok(()) } else { Err(error.into()) }
}

fn relative(path: &str) -> Result<&Path> {
    require(
        !path.contains('\\')
            && !path.contains("//")
            && path
                .split('/')
                .all(|part| !part.is_empty() && part != "." && part != "..")
            && files::safe_relative(Path::new(path)),
        format!("retained fixture path is not ordinary and confined: {path}"),
    )?;
    Ok(Path::new(path))
}

fn ordinary_root(root: &Path) -> Result<()> {
    let metadata =
        fs::symlink_metadata(root).map_err(|error| format!("{}: {error}", root.display()))?;
    require(
        root.is_absolute()
            && metadata.is_dir()
            && !metadata.file_type().is_symlink()
            && fs::canonicalize(root)
                .map_err(|error| error.to_string())?
                .as_os_str()
                == root.as_os_str(),
        "retained fixture source root must be an ordinary canonical directory",
    )
}

fn ordinary_file(root: &Path, name: &str) -> Result<(Vec<u8>, Seal)> {
    ordinary_root(root)?;
    let declared = relative(name)?;
    let mut path = root.to_path_buf();
    let mut components = declared.components().peekable();
    while let Some(component) = components.next() {
        let Component::Normal(part) = component else {
            return Err(format!("retained fixture path escaped: {name}"));
        };
        path.push(part);
        let metadata = fs::symlink_metadata(&path)
            .map_err(|error| format!("{}: {error}; declared fixture: {name}", path.display()))?;
        require(
            !metadata.file_type().is_symlink(),
            format!("retained fixture alias: {name}"),
        )?;
        require(
            if components.peek().is_some() {
                metadata.is_dir()
            } else {
                metadata.is_file()
            },
            format!("retained fixture needs ordinary parents and file: {name}"),
        )?;
        #[cfg(unix)]
        if metadata.is_file() {
            use std::os::unix::fs::MetadataExt;
            require(
                metadata.nlink() == 1,
                format!("retained fixture hard-link alias: {name}"),
            )?;
        }
    }
    require(
        fs::canonicalize(&path)
            .map_err(|error| error.to_string())?
            .as_os_str()
            == path.as_os_str(),
        format!("retained fixture path aliases another input: {name}"),
    )?;
    let bytes = files::read(&path)?;
    let seal = Seal {
        bytes: bytes.len() as u64,
        sha256: files::hash(&bytes),
        mode: files::mode(&path)?,
    };
    Ok((bytes, seal))
}

fn exact_file(
    root: &Path,
    name: &str,
    bytes: u64,
    hash: &str,
    mode: u32,
    inputs: &mut BTreeMap<String, Seal>,
) -> Result<Vec<u8>> {
    let (observed, seal) = ordinary_file(root, name)?;
    require(
        seal.bytes == bytes && seal.sha256 == hash && seal.mode == mode,
        format!(
            "retained fixture seal changed: {name}; expected {bytes} bytes, SHA256 {hash}, mode {mode:o}; consumed {} bytes, SHA256 {}, mode {:o}",
            seal.bytes, seal.sha256, seal.mode
        ),
    )?;
    inputs.insert(name.into(), seal);
    Ok(observed)
}

fn capture(source: &Path, anchor: &Anchor<'_>) -> Result<PackageInputs> {
    capture_phase(source, anchor, false)
}

fn lock_seal(anchor: &Anchor<'_>, native: bool) -> Seal {
    Seal {
        bytes: if native {
            anchor.native_lock_bytes
        } else {
            anchor.lock_bytes
        },
        sha256: if native {
            anchor.native_lock_sha256
        } else {
            anchor.lock_sha256
        }
        .into(),
        mode: 0o644,
    }
}

fn capture_phase(source: &Path, anchor: &Anchor<'_>, native: bool) -> Result<PackageInputs> {
    let contract_path = format!("{}/tests/fixture-contract.json", anchor.directory);
    let manifest_path = format!("{}/Cargo.toml", anchor.directory);
    let (bytes, contract_seal) = ordinary_file(source, &contract_path)?;
    require(
        contract_seal.sha256 == anchor.contract_sha256 && contract_seal.mode == 0o644,
        format!("retained fixture contract seal changed: {contract_path}"),
    )?;
    let contract: Contract =
        serde_json::from_slice(&bytes).map_err(|error| format!("{contract_path}: {error}"))?;
    require(
        contract.schema == SCHEMA
            && contract.parent == PARENT
            && contract.package == anchor.directory
            && !contract.policy.is_empty(),
        format!("retained fixture contract identity changed: {contract_path}"),
    )?;
    let (manifest_bytes, manifest_seal) = ordinary_file(source, &manifest_path)?;
    require(
        manifest_seal.sha256 == anchor.manifest_sha256
            && manifest_seal.mode == 0o644
            && !manifest_bytes.is_empty(),
        format!("retained fixture native manifest seal changed: {manifest_path}"),
    )?;
    let lock_path = format!("{}/Cargo.lock", anchor.directory);
    let (lock_bytes, lock_seal_observed) = ordinary_file(source, &lock_path)?;
    let expected_lock = lock_seal(anchor, native);
    require(
        lock_seal_observed == expected_lock,
        format!(
            "retained Cargo lock identity changed: {lock_path}; expected {expected_lock:?}; consumed {lock_seal_observed:?}"
        ),
    )?;
    let mut inputs = BTreeMap::from([
        (contract_path, contract_seal),
        (manifest_path, manifest_seal),
        (lock_path, lock_seal_observed),
    ]);
    let expected_names: BTreeSet<_> = anchor.targets.iter().copied().collect();
    let names: BTreeSet<_> = contract
        .original_test_targets
        .iter()
        .map(|row| row.name.as_str())
        .collect();
    require(
        names == expected_names
            && names.len() == contract.original_test_targets.len()
            && contract.fixtures.len() == anchor.fixtures,
        format!(
            "retained fixture targets or fixture inventory omitted/duplicated: {}",
            anchor.directory
        ),
    )?;
    let contained = Path::new(anchor.directory).join("tests");
    let mut declared = BTreeSet::new();
    let mut fixture_records = Vec::new();
    for target in &contract.original_test_targets {
        require(
            relative(&target.original)?.starts_with(&contained)
                && relative(&target.shipped)?.starts_with(&contained)
                && Path::new(anchor.directory).join(relative(&target.cargo_path)?)
                    == Path::new(&target.shipped),
            format!(
                "retained Cargo source is not the declared contained target: {}",
                target.name
            ),
        )?;
        require(
            declared.insert(target.original.clone())
                && (target.shipped == target.original || declared.insert(target.shipped.clone())),
            format!("duplicate retained test source: {}", target.name),
        )?;
        let original = exact_file(
            source,
            &target.original,
            target.bytes,
            &target.sha256,
            target.mode,
            &mut inputs,
        )?;
        let shipped = exact_file(
            source,
            &target.shipped,
            target.bytes,
            &target.sha256,
            target.mode,
            &mut inputs,
        )?;
        require(
            original == shipped,
            format!("retained test bytes differ: {}", target.name),
        )?;
    }
    for fixture in &contract.fixtures {
        relative(&fixture.original)?;
        require(
            relative(&fixture.shipped)?.starts_with(&contained)
                && fixture.shipped != fixture.original
                && declared.insert(fixture.original.clone())
                && declared.insert(fixture.shipped.clone()),
            format!(
                "duplicate or unconfined retained fixture: {}",
                fixture.shipped
            ),
        )?;
        let original = exact_file(
            source,
            &fixture.original,
            fixture.bytes,
            &fixture.sha256,
            fixture.mode,
            &mut inputs,
        )?;
        let shipped = exact_file(
            source,
            &fixture.shipped,
            fixture.bytes,
            &fixture.sha256,
            fixture.mode,
            &mut inputs,
        )?;
        require(
            original == shipped,
            format!("retained fixture bytes differ: {}", fixture.shipped),
        )?;
        if fixture.shipped.ends_with("cases.jsonl") {
            let records = shipped
                .split(|byte| *byte == b'\n')
                .filter(|line| line.iter().any(|byte| !byte.is_ascii_whitespace()))
                .count();
            fixture_records.push(
                json!({"original":fixture.original,"shipped":fixture.shipped,
                "bytes":fixture.bytes,"sha256":fixture.sha256,"mode":fixture.mode,
                "records":records,"qualified_bridge_cases":false}),
            );
        }
    }
    Ok(PackageInputs {
        package: anchor.package.into(),
        directory: anchor.directory.into(),
        contract,
        inputs,
        copied_fixture_records: fixture_records,
        lock_bytes,
    })
}

fn validate_metadata(source: &Path, inputs: &PackageInputs, bytes: &[u8]) -> Result<Value> {
    let metadata: CargoMetadata = serde_json::from_slice(bytes)
        .map_err(|error| format!("retained Cargo metadata: {error}"))?;
    require(
        metadata.version == 1 && metadata.packages.len() == 1,
        "retained Cargo metadata omitted or duplicated its exact package",
    )?;
    let package = &metadata.packages[0];
    let package_root = source.join(&inputs.directory);
    require(
        package.name == inputs.package
            && !package.id.is_empty()
            && metadata.workspace_members == vec![package.id.clone()]
            && metadata.workspace_root.as_os_str() == package_root.as_os_str()
            && package.manifest_path.as_os_str() == package_root.join("Cargo.toml").as_os_str(),
        "retained Cargo metadata consumed a different package, workspace or manifest",
    )?;
    let mut seen = BTreeSet::new();
    let expected: BTreeMap<_, _> = inputs
        .contract
        .original_test_targets
        .iter()
        .map(|row| (row.name.as_str(), row))
        .collect();
    let mut actual = BTreeSet::new();
    let mut targets = Vec::new();
    for target in &package.targets {
        require(
            seen.insert((target.name.clone(), target.kind.clone())),
            format!("duplicate retained Cargo target: {}", target.name),
        )?;
        require(
            !target.kind.is_empty()
                && target.src_path.starts_with(&package_root)
                && fs::canonicalize(&target.src_path)
                    .map_err(|error| error.to_string())?
                    .as_os_str()
                    == target.src_path.as_os_str(),
            format!(
                "retained Cargo target source aliases or escapes its crate: {}",
                target.name
            ),
        )?;
        let source_name = target
            .src_path
            .strip_prefix(source)
            .map_err(|error| error.to_string())?
            .components()
            .map(|part| match part {
                Component::Normal(name) => name
                    .to_str()
                    .map(str::to_owned)
                    .ok_or_else(|| "non-UTF-8 retained Cargo source path".to_owned()),
                _ => Err("retained Cargo source path escaped".into()),
            })
            .collect::<Result<Vec<_>>>()?
            .join("/");
        ordinary_file(source, &source_name)?;
        if target.kind.iter().any(|kind| kind == "test") {
            require(
                target.kind == ["test"] && target.test && actual.insert(target.name.as_str()),
                format!("ambiguous or disabled retained Cargo test: {}", target.name),
            )?;
            let declared = expected
                .get(target.name.as_str())
                .ok_or_else(|| format!("unexpected retained Cargo test target: {}", target.name))?;
            require(
                target.src_path.as_os_str() == source.join(&declared.shipped).as_os_str(),
                format!(
                    "retained Cargo test consumed wrong source: {}; expected {}; consumed {}",
                    target.name,
                    source.join(&declared.shipped).display(),
                    target.src_path.display()
                ),
            )?;
            let (_, observed) = ordinary_file(source, &declared.shipped)?;
            require(
                inputs.inputs.get(&declared.shipped) == Some(&observed),
                format!(
                    "retained Cargo source changed during metadata: {}",
                    declared.shipped
                ),
            )?;
            targets.push(json!({"name":target.name,"src_path":target.src_path,"source":observed}));
        } else {
            require(
                !expected.contains_key(target.name.as_str()),
                format!("ambiguous retained Cargo target kind: {}", target.name),
            )?;
        }
    }
    require(
        actual == expected.keys().copied().collect(),
        format!(
            "retained Cargo targets omitted: expected {:?}, consumed {:?}",
            expected.keys().collect::<Vec<_>>(),
            actual
        ),
    )?;
    Ok(json!({"package":package.name,"manifest_path":package.manifest_path,"test_targets":targets}))
}

fn checked<T>(checks: &mut Vec<Value>, name: &str, outcome: Result<T>) -> Result<T> {
    checks.push(json!({"name":name,"passed":outcome.is_ok(),"error":outcome.as_ref().err()}));
    outcome
}

#[derive(Serialize)]
struct Recaptured {
    inputs: BTreeMap<String, Seal>,
    errors: BTreeMap<String, String>,
    changed_inputs: Vec<Value>,
}

fn recapture(source: &Path, before: &PackageInputs) -> Recaptured {
    recapture_files(source, &before.inputs)
}

fn recapture_files(source: &Path, before: &BTreeMap<String, Seal>) -> Recaptured {
    let mut inputs = BTreeMap::new();
    let mut errors = BTreeMap::new();
    let mut changed_inputs = Vec::new();
    for (path, expected) in before {
        match ordinary_file(source, path) {
            Ok((_, observed)) => {
                if &observed != expected {
                    changed_inputs
                        .push(json!({"path":path,"expected":expected,"consumed":observed}));
                }
                inputs.insert(path.clone(), observed);
            }
            Err(error) => {
                changed_inputs
                    .push(json!({"path":path,"expected":expected,"consumed":null,"error":error}));
                errors.insert(path.clone(), error);
            }
        }
    }
    Recaptured {
        inputs,
        errors,
        changed_inputs,
    }
}

fn unchanged_package(before: &PackageInputs, after: &Recaptured) -> Result<()> {
    require(
        after.errors.is_empty() && before.inputs == after.inputs,
        format!(
            "retained package inputs changed: {}",
            after
                .changed_inputs
                .iter()
                .filter_map(|row| row["path"].as_str())
                .collect::<Vec<_>>()
                .join(", ")
        ),
    )
}

fn recapture_packages(source: &Path, before: &[PackageInputs]) -> BTreeMap<String, Recaptured> {
    before
        .iter()
        .map(|package| (package.directory.clone(), recapture(source, package)))
        .collect()
}

fn unchanged_packages(
    before: &[PackageInputs],
    after: &BTreeMap<String, Recaptured>,
) -> Result<()> {
    require(
        before.len() == after.len(),
        "retained package recapture omitted or duplicated a package",
    )?;
    for package in before {
        unchanged_package(
            package,
            after.get(&package.directory).ok_or_else(|| {
                format!("retained package recapture missing: {}", package.directory)
            })?,
        )?;
    }
    Ok(())
}

fn native_lock_bytes(before: &[u8]) -> Result<Vec<u8>> {
    let header = b"[[package]]\nname = \"domain-core\"\n";
    let starts: Vec<_> = before
        .windows(header.len())
        .enumerate()
        .filter_map(|(index, bytes)| (bytes == header).then_some(index))
        .collect();
    require(
        starts.len() == 1,
        "native lock cleanup needs one exact domain-core package",
    )?;
    let start = starts[0];
    let tail = &before[start + header.len()..];
    let end = tail
        .windows(b"[[package]]\n".len())
        .position(|bytes| bytes == b"[[package]]\n")
        .map_or(before.len(), |offset| start + header.len() + offset);
    let section = &before[start..end];
    require(
        section
            .windows(b"version = \"0.1.0\"\n".len())
            .any(|bytes| bytes == b"version = \"0.1.0\"\n"),
        "native lock cleanup changed domain-core version",
    )?;
    let dependencies = b"dependencies = [\n";
    let deps = section
        .windows(dependencies.len())
        .position(|bytes| bytes == dependencies)
        .ok_or("native lock cleanup omitted domain-core dependencies")?;
    let close = section[deps + dependencies.len()..]
        .windows(2)
        .position(|bytes| bytes == b"]\n")
        .map(|offset| deps + dependencies.len() + offset)
        .ok_or("native lock cleanup dependencies are incomplete")?;
    let edge = b" \"wasm-bindgen\",\n";
    let matches: Vec<_> = section
        .windows(edge.len())
        .enumerate()
        .filter_map(|(index, bytes)| (bytes == edge).then_some(index))
        .collect();
    require(
        matches.len() == 1 && matches[0] >= deps + dependencies.len() && matches[0] < close,
        "native lock cleanup needs only the domain-core wasm-bindgen edge",
    )?;
    let position = start + matches[0];
    let mut after = before[..position].to_vec();
    after.extend_from_slice(&before[position + edge.len()..]);
    Ok(after)
}

fn qualified_native_packages(
    before: &[PackageInputs],
    after: &BTreeMap<String, Recaptured>,
) -> Result<(Vec<PackageInputs>, Vec<Value>)> {
    require(
        before.len() == ANCHORS.len() && after.len() == ANCHORS.len(),
        "native lock cleanup requires both complete original fixture packages",
    )?;
    let mut native = Vec::new();
    let mut transitions = Vec::new();
    for anchor in ANCHORS {
        let packages: Vec<_> = before
            .iter()
            .filter(|package| package.directory == anchor.directory)
            .collect();
        require(
            packages.len() == 1,
            "native lock cleanup duplicated or omitted a fixture package",
        )?;
        let original = packages[0];
        let path = format!("{}/Cargo.lock", anchor.directory);
        let original_seal = lock_seal(anchor, false);
        let native_seal = lock_seal(anchor, true);
        require(
            original.inputs.get(&path) == Some(&original_seal)
                && original.lock_bytes.len() as u64 == original_seal.bytes
                && files::hash(&original.lock_bytes) == original_seal.sha256,
            format!("native lock cleanup lost original locked input custody: {path}"),
        )?;
        let bytes = native_lock_bytes(&original.lock_bytes)?;
        require(
            bytes.len() as u64 == native_seal.bytes && files::hash(&bytes) == native_seal.sha256,
            format!(
                "native lock cleanup differs from the independently sealed one-edge candidate: {path}"
            ),
        )?;
        let mut expected = original.clone();
        expected.inputs.insert(path.clone(), native_seal.clone());
        expected.lock_bytes = bytes;
        unchanged_package(
            &expected,
            after
                .get(anchor.directory)
                .ok_or("native lock cleanup missing its complete recapture")?,
        )?;
        transitions.push(
            json!({"path":path,"original":original_seal,"qualified_native":native_seal,
            "cleanup":"domain-core -> wasm-bindgen only","all_other_lock_bytes_unchanged":true,
            "all_versions_sources_checksums_and_other_edges_unchanged":true,
            "proposal_sha256":"5a083bd5782915d4388de2da4b0fc545adee30c05fb5aa3f39f114721633f436"}),
        );
        native.push(expected);
    }
    Ok((native, transitions))
}

fn native_manifest_inputs(source: &Path) -> Result<BTreeMap<String, Seal>> {
    let mut inputs = BTreeMap::new();
    for directory in [
        "app",
        "server-rs",
        "domain-core",
        "generation-core",
        "http-host",
        "package",
    ] {
        let path = format!("rust/{directory}/Cargo.toml");
        let (_, observed) = ordinary_file(source, &path)?;
        require(
            observed.mode == 0o644,
            format!("resolved native manifest mode changed: {path}"),
        )?;
        inputs.insert(path, observed);
    }
    Ok(inputs)
}

fn unchanged_manifests(before: &BTreeMap<String, Seal>, after: &Recaptured) -> Result<()> {
    require(
        after.errors.is_empty() && before == &after.inputs,
        format!(
            "resolved native manifest source changed during metadata: {:?}",
            after.changed_inputs
        ),
    )
}

fn validate_resolved_metadata(
    source: &Path,
    inputs: &PackageInputs,
    bytes: &[u8],
) -> Result<Value> {
    let full: Value = serde_json::from_slice(bytes).map_err(|error| error.to_string())?;
    let packages = full["packages"]
        .as_array()
        .ok_or("full resolved metadata packages missing")?;
    let roots: Vec<_> = packages
        .iter()
        .filter(|package| {
            package["name"] == inputs.package
                && package["manifest_path"]
                    == json!(source.join(&inputs.directory).join("Cargo.toml"))
        })
        .collect();
    require(
        roots.len() == 1,
        "full resolved metadata omitted or duplicated its actual root package",
    )?;
    let subset = json!({"version":full["version"],"workspace_root":full["workspace_root"],
        "workspace_members":full["workspace_members"],"packages":[roots[0]]});
    let targets = validate_metadata(
        source,
        inputs,
        &serde_json::to_vec(&subset).map_err(|error| error.to_string())?,
    )?;
    require(
        full["resolve"]["root"] == roots[0]["id"],
        "full resolved metadata consumed a different root",
    )?;
    let mut ids = BTreeMap::new();
    for package in packages {
        let id = package["id"]
            .as_str()
            .filter(|id| !id.is_empty())
            .ok_or("resolved package identity missing")?;
        require(
            ids.insert(id, package).is_none(),
            "resolved package identity duplicated",
        )?;
    }
    let nodes = full["resolve"]["nodes"]
        .as_array()
        .ok_or("full dependency resolution is absent")?;
    let mut node_ids = BTreeSet::new();
    for node in nodes {
        let id = node["id"]
            .as_str()
            .ok_or("resolved dependency node identity missing")?;
        require(
            ids.contains_key(id) && node_ids.insert(id),
            "resolved dependency node is unknown or duplicated",
        )?;
        for dependency in node["dependencies"]
            .as_array()
            .ok_or("resolved node dependencies missing")?
        {
            require(
                dependency.as_str().is_some_and(|id| ids.contains_key(id)),
                "resolved dependency identity is unknown",
            )?;
        }
    }
    require(
        node_ids == ids.keys().copied().collect(),
        "full resolved metadata omitted dependency nodes",
    )?;
    let domains: Vec<_> = packages
        .iter()
        .filter(|package| package["name"] == "domain-core")
        .collect();
    require(
        domains.len() == 1
            && domains[0]["version"] == "0.1.0"
            && domains[0]["source"].is_null()
            && domains[0]["manifest_path"] == json!(source.join("rust/domain-core/Cargo.toml")),
        "resolved domain-core source or version is ambiguous or changed",
    )?;
    let (_, manifest) = ordinary_file(source, "rust/domain-core/Cargo.toml")?;
    let domain_nodes: Vec<_> = nodes
        .iter()
        .filter(|node| node["id"] == domains[0]["id"])
        .collect();
    require(
        domain_nodes.len() == 1,
        "resolved domain-core node missing or duplicated",
    )?;
    let dependencies = domain_nodes[0]["deps"]
        .as_array()
        .ok_or("resolved domain-core dependency edges missing")?;
    let mut names = BTreeSet::new();
    for dependency in dependencies {
        let id = dependency["pkg"]
            .as_str()
            .ok_or("resolved domain dependency identity missing")?;
        let package = ids.get(id).ok_or("resolved domain dependency is unknown")?;
        let name = package["name"]
            .as_str()
            .ok_or("resolved domain dependency name missing")?;
        require(
            names.insert(name),
            "resolved domain dependency edge duplicated",
        )?;
    }
    let expected = BTreeSet::from(["aho-corasick", "regress", "serde", "serde_json"]);
    require(
        names == expected && dependencies.len() == expected.len(),
        "resolved native domain-core graph is stale or differs from the one-edge cleanup",
    )?;
    Ok(
        json!({"root":roots[0]["id"],"target_custody":targets,"resolved_packages":packages.len(),
        "resolved_nodes":nodes.len(),"domain_core_manifest":manifest,"domain_core_dependencies":names,
        "wasm_bindgen_edge_removed":true,"fully_resolved_locked_metadata_required":true}),
    )
}

pub struct BridgeAccounting {
    pub files: Vec<String>,
    pub records: usize,
    pub other_guarded_case_files: Vec<String>,
}

/// Counts only the selected sealed original slots, including the Linux counterpart.
pub fn bridge_accounting(
    source: &Path,
    plan: &crate::proofs::Plan,
    protected: &BTreeMap<String, Value>,
) -> Result<BridgeAccounting> {
    crate::app::validate_lift_profile(plan)?;
    let mut selected = BTreeSet::new();
    let mut records = 0;
    for slot in &plan.slots {
        require(
            selected.insert(slot.case_path.clone()),
            "duplicate selected original bridge corpus",
        )?;
        let (bytes, observed) = ordinary_file(source, &slot.case_path)?;
        let count = bytes
            .split(|byte| *byte == b'\n')
            .filter(|line| line.iter().any(|byte| !byte.is_ascii_whitespace()))
            .count();
        require(
            count == slot.cases
                && observed.sha256 == slot.cases_sha256
                && protected.get(&slot.case_path).is_some_and(|row| {
                    row["sha256"] == observed.sha256
                        && row["bytes"] == observed.bytes
                        && row["mode"] == observed.mode
                }),
            format!(
                "app lift lost its selected original bridge corpus: {}",
                slot.case_path
            ),
        )?;
        records += count;
    }
    require(
        selected.len() == crate::proofs::UNITS && records == crate::proofs::CASES,
        "app lift requires all 33 original bridge slots and 6239 cases",
    )?;
    let other_guarded_case_files = protected
        .keys()
        .filter(|path| path.ends_with("cases.jsonl") && !selected.contains(*path))
        .cloned()
        .collect();
    Ok(BridgeAccounting {
        files: selected.into_iter().collect(),
        records,
        other_guarded_case_files,
    })
}

/// Executes new pinned metadata commands; a stored sidecar cannot satisfy it.
pub struct ExecutedFixtureCustody {
    report: Value,
    source: PathBuf,
    out: PathBuf,
    inputs: Vec<PackageInputs>,
    receipt_sha256: String,
}

impl ExecutedFixtureCustody {
    pub fn report(&self) -> &Value {
        &self.report
    }

    /// Projects only the two independently qualified native fixture locks.
    /// Every other protected row remains exactly as supplied by its owner.
    pub fn expected_protected_inputs(
        &self,
        original: &BTreeMap<String, Value>,
    ) -> Result<BTreeMap<String, Value>> {
        require(
            self.report["phase"] == "after-lift"
                && self.report["passed"] == true
                && self.report["completed"] == true
                && self.report["native_lock_cleanup_qualified"] == true
                && self.report["resolved_dependency_reports"]
                    .as_array()
                    .is_some_and(|rows| rows.len() == ANCHORS.len()),
            "native protected rows require the successful opaque after-lift dependency proof",
        )?;
        let mut expected = original.clone();
        for anchor in ANCHORS {
            let path = format!("{}/Cargo.lock", anchor.directory);
            require(
                original.get(&path) == Some(&json!(lock_seal(anchor, false))),
                format!("native guard projection lost its exact original lock row: {path}"),
            )?;
            let native = lock_seal(anchor, true);
            let packages: Vec<_> = self
                .inputs
                .iter()
                .filter(|package| package.directory == anchor.directory)
                .collect();
            require(
                packages.len() == 1
                    && packages[0].inputs.get(&path) == Some(&native)
                    && ordinary_file(&self.source, &path)?.1 == native,
                format!("native guard projection lost its consumed after-lift lock row: {path}"),
            )?;
            expected.insert(path, json!(native));
        }
        Ok(expected)
    }
}

pub fn run(source: &Path, runner: &mut Runner) -> Result<ExecutedFixtureCustody> {
    run_phase(source, runner, "before-lift", None)
}

pub fn after_lift(
    source: &Path,
    before: &ExecutedFixtureCustody,
    runner: &mut Runner,
) -> Result<ExecutedFixtureCustody> {
    run_phase(source, runner, "after-lift", Some(before))
}

fn previous_run(source: &Path, executed: &ExecutedFixtureCustody, runner: &Runner) -> Result<()> {
    require(
        executed.source.as_os_str() == source.as_os_str()
            && executed.out.as_os_str() == runner.out.as_os_str(),
        "before-lift fixture proof belongs to another source or runner",
    )?;
    let previous = &executed.report;
    require(
        previous["schema"] == "krds/lift-fixture-custody@1"
            && previous["phase"] == "before-lift"
            && previous["passed"] == true
            && previous["completed"] == true
            && previous["source_root"] == json!(source),
        "after-lift fixture check requires the successful same-run before-lift check",
    )?;
    let first = previous["first_event"]
        .as_u64()
        .and_then(|value| usize::try_from(value).ok())
        .ok_or("before-lift fixture event interval missing")?;
    let next = previous["next_event"]
        .as_u64()
        .and_then(|value| usize::try_from(value).ok())
        .ok_or("before-lift fixture event interval missing")?;
    require(
        next == first + ANCHORS.len() && next <= runner.events.len(),
        "before-lift fixture commands were not executed by this runner",
    )?;
    for (index, (anchor, event)) in ANCHORS.iter().zip(&runner.events[first..next]).enumerate() {
        require(
            event["name"]
                == format!(
                    "required retained Cargo fixture metadata: {}",
                    anchor.directory
                )
                && event["exit_code"] == 0
                && event["timed_out"] == false
                && event["signal"].is_null()
                && previous["attempts"][index]["event"] == *event,
            "before-lift fixture metadata event was absent or failed",
        )?;
    }
    let lifts: Vec<_> = runner.events[next..]
        .iter()
        .filter(|event| {
            event["name"] == "pinned automated app lift in exclusively owned original-path view"
        })
        .collect();
    require(
        lifts.len() == 1
            && lifts[0]["program"] == "rust-anything"
            && lifts[0]["args"] == json!(["app", "lift", files::p(source)?, "--json"])
            && lifts[0]["exit_code"] == 0
            && lifts[0]["timed_out"] == false
            && lifts[0]["signal"].is_null(),
        "after-lift fixture metadata requires the successful same-run pinned lift producer",
    )?;
    let bytes = ordinary_file(&runner.out, "lift-fixture-custody.json")?.0;
    let stored: Value = serde_json::from_slice(&bytes).map_err(|error| error.to_string())?;
    require(
        &stored == previous && files::hash(&bytes) == executed.receipt_sha256,
        "before-lift fixture receipt changed or belongs to another run",
    )
}

fn run_phase(
    source: &Path,
    runner: &mut Runner,
    phase: &str,
    previous: Option<&ExecutedFixtureCustody>,
) -> Result<ExecutedFixtureCustody> {
    ordinary_root(&runner.out)?;
    let receipt_path = runner.out.join(if phase == "before-lift" {
        "lift-fixture-custody.json"
    } else {
        "lift-fixture-custody-after-lift.json"
    });
    match fs::symlink_metadata(&receipt_path) {
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => (),
        _ => return Err("retained fixture receipt collision; prior evidence is preserved".into()),
    }
    let first_event = runner.events.len();
    let before = stage::guarded(source);
    let mut checks = Vec::new();
    let mut packages = Vec::new();
    let mut attempts = Vec::new();
    let mut captured = Vec::new();
    let previous_recapture = previous.map(|proof| recapture_packages(source, &proof.inputs));
    let mut native_transitions = Vec::new();
    let mut manifest_inputs = None;
    let mut resolved_reports = Vec::new();
    let validation = (|| {
        if let Some(previous) = previous {
            checked(
                &mut checks,
                "successful same-run before-lift fixture prerequisite",
                previous_run(source, previous, runner),
            )?;
            let (_, transitions) = checked(
                &mut checks,
                "complete frozen fixture inputs and exact native lock cleanup after pinned lift",
                qualified_native_packages(
                    &previous.inputs,
                    previous_recapture
                        .as_ref()
                        .ok_or("missing after-lift recapture")?,
                ),
            )?;
            native_transitions = transitions;
            manifest_inputs = Some(checked(
                &mut checks,
                "full resolved native manifest source custody",
                native_manifest_inputs(source),
            )?);
        }
        before.as_ref().map_err(Clone::clone)?;
        ordinary_root(source)?;
        for anchor in ANCHORS {
            captured.push(checked(
                &mut checks,
                &format!("{} exact contracts and files", anchor.directory),
                if previous.is_some() {
                    capture_phase(source, anchor, true)
                } else {
                    capture(source, anchor)
                },
            )?);
        }
        for (anchor, inputs) in ANCHORS.iter().zip(&captured) {
            let args = vec![
                format!("+{}", crate::RUST_VERSION),
                "metadata".into(),
                "--locked".into(),
                "--no-deps".into(),
                "--format-version".into(),
                "1".into(),
                "--manifest-path".into(),
                files::p(&source.join(anchor.directory).join("Cargo.toml"))?,
            ];
            let event_index = runner.events.len();
            let mut target = None;
            let output = (|| {
                target = Some(files::reserve(
                    &runner
                        .out
                        .join(format!("lift-fixture-{phase}-target-{}", anchor.package)),
                )?);
                let mut command = runner.command("cargo", &args, source)?;
                command
                    .env(
                        "CARGO_TARGET_DIR",
                        target.as_ref().ok_or("missing fresh fixture target")?,
                    )
                    .env("RUSTUP_TOOLCHAIN", crate::RUST_VERSION);
                runner.observe(
                    &format!(
                        "required retained Cargo fixture metadata: {}",
                        anchor.directory
                    ),
                    &mut command,
                )
            })();
            attempts.push(json!({"package":anchor.package,"args":args,"cargo_target_dir":target,
                "event_index":event_index,"event":runner.events.get(event_index),"process_error":output.as_ref().err()}));
            // Every producer must preserve both complete maps, including the other package.
            let inputs_after = recapture_packages(source, &captured);
            let manifests_after = manifest_inputs
                .as_ref()
                .map(|inputs| recapture_files(source, inputs));
            let package_unchanged = checked(
                &mut checks,
                &format!(
                    "complete retained package maps after {} metadata",
                    anchor.directory
                ),
                unchanged_packages(&captured, &inputs_after).and_then(|()| {
                    match (&manifest_inputs, &manifests_after) {
                        (Some(before), Some(after)) => unchanged_manifests(before, after),
                        (None, None) => Ok(()),
                        _ => Err("resolved native manifest recapture absent".into()),
                    }
                }),
            );
            let metadata = output.and_then(|output| {
                require(
                    output.exit_code == Some(0) && !output.timed_out && output.signal.is_none(),
                    format!(
                        "retained Cargo metadata failed: {}; exit {:?}, timeout {}",
                        anchor.directory, output.exit_code, output.timed_out
                    ),
                )?;
                validate_metadata(source, inputs, &output.stdout.decode()?)
            });
            let metadata = checked(
                &mut checks,
                &format!("{} locked Cargo targets", anchor.directory),
                metadata,
            );
            packages.push(
                json!({"sources":inputs,"complete_recapture_after_metadata":inputs_after,
                "complete_native_manifest_recapture_after_metadata":manifests_after,
                "package_source_error":package_unchanged.as_ref().err(),
                "metadata":metadata.as_ref().ok(),"metadata_error":metadata.as_ref().err()}),
            );
            metadata?;
            package_unchanged?;
        }
        if previous.is_some() {
            for (anchor, inputs) in ANCHORS.iter().zip(&captured) {
                let args = vec![
                    format!("+{}", crate::RUST_VERSION),
                    "metadata".into(),
                    "--locked".into(),
                    "--format-version".into(),
                    "1".into(),
                    "--manifest-path".into(),
                    files::p(&source.join(anchor.directory).join("Cargo.toml"))?,
                ];
                let event_index = runner.events.len();
                let mut target = None;
                let output = (|| {
                    target = Some(files::reserve(&runner.out.join(format!(
                        "lift-fixture-{phase}-resolved-target-{}",
                        anchor.package
                    )))?);
                    let mut command = runner.command("cargo", &args, source)?;
                    command
                        .env(
                            "CARGO_TARGET_DIR",
                            target
                                .as_ref()
                                .ok_or("missing fresh resolved fixture target")?,
                        )
                        .env("RUSTUP_TOOLCHAIN", crate::RUST_VERSION);
                    runner.observe(
                        &format!(
                            "required resolved locked native fixture dependencies: {}",
                            anchor.directory
                        ),
                        &mut command,
                    )
                })();
                attempts.push(json!({"package":anchor.package,"args":args,"cargo_target_dir":target,
                    "event_index":event_index,"event":runner.events.get(event_index),"process_error":output.as_ref().err()}));
                let inputs_after = recapture_packages(source, &captured);
                let manifests_after = manifest_inputs
                    .as_ref()
                    .map(|inputs| recapture_files(source, inputs));
                let unchanged = checked(
                    &mut checks,
                    &format!(
                        "complete retained maps after {} full resolved metadata",
                        anchor.directory
                    ),
                    unchanged_packages(&captured, &inputs_after).and_then(|()| {
                        unchanged_manifests(
                            manifest_inputs
                                .as_ref()
                                .ok_or("resolved native manifest snapshot missing")?,
                            manifests_after
                                .as_ref()
                                .ok_or("resolved native manifest recapture missing")?,
                        )
                    }),
                );
                let mut raw_report = None;
                let metadata = output.and_then(|output| {
                    let bytes = output.stdout.decode()?;
                    let path = runner.out.join(format!("lift-fixture-{phase}-resolved-{}.json", anchor.package));
                    files::create(&path, &bytes)?;
                    raw_report = Some(json!({"path":path,"bytes":bytes.len(),"sha256":files::hash(&bytes)}));
                    require(output.exit_code == Some(0) && !output.timed_out && output.signal.is_none(),
                        format!("full resolved locked native metadata failed: {}; exit {:?}, timeout {}", anchor.directory, output.exit_code, output.timed_out))?;
                    validate_resolved_metadata(source, inputs, &bytes)
                });
                let metadata = checked(
                    &mut checks,
                    &format!("{} full resolved locked dependencies", anchor.directory),
                    metadata,
                );
                resolved_reports.push(json!({"package":anchor.package,"raw_report":raw_report,
                    "summary":metadata.as_ref().ok(),"error":metadata.as_ref().err(),
                    "complete_package_recapture_after_metadata":inputs_after,"native_manifest_recapture_after_metadata":manifests_after,
                    "source_error":unchanged.as_ref().err()}));
                metadata?;
                unchanged?;
            }
        }
        Ok(())
    })();
    let after = stage::guarded(source);
    let final_recapture = recapture_packages(source, &captured);
    let final_manifests = manifest_inputs
        .as_ref()
        .map(|inputs| recapture_files(source, inputs));
    let guarded_unchanged = before
        .as_ref()
        .is_ok_and(|inputs| after.as_ref().is_ok_and(|other| inputs == other));
    let unchanged = guarded_unchanged
        && captured.len() == ANCHORS.len()
        && unchanged_packages(&captured, &final_recapture).is_ok()
        && match (&manifest_inputs, &final_manifests) {
            (Some(before), Some(after)) => unchanged_manifests(before, after).is_ok(),
            (None, None) => previous.is_none(),
            _ => false,
        };
    let source_validation = checked(
        &mut checks,
        "all retained source inputs unchanged",
        require(
            unchanged,
            "retained fixture metadata changed or lost required source inputs",
        ),
    );
    let validation = validation.and(source_validation);
    let passed = validation.is_ok()
        && packages.len() == ANCHORS.len()
        && checks.len() == 7 + 7 * usize::from(previous.is_some())
        && checks.iter().all(|row| row["passed"] == true)
        && runner.events.len()
            == first_event + ANCHORS.len() * (1 + usize::from(previous.is_some()))
        && resolved_reports.len() == ANCHORS.len() * usize::from(previous.is_some());
    let report = json!({"schema":"krds/lift-fixture-custody@1","phase":phase,"source_root":source,
        "completed":passed,"passed":passed,"error":validation.as_ref().err(),"checks":checks,
        "required_contracts":2,"required_original_test_targets":6,"required_fixture_inputs":9,
        "packages":packages,"attempts":attempts,"first_event":first_event,"next_event":runner.events.len(),
        "complete_package_inputs_before":captured,"complete_package_inputs_after":final_recapture,
        "complete_package_inputs_after_pinned_lift":previous_recapture,
        "native_lock_transitions":native_transitions,
        "native_lock_cleanup_qualified":previous.is_some() && native_transitions.len() == ANCHORS.len(),
        "original_fixture_lock_inputs_unchanged":if passed { json!(previous.is_none()) } else { Value::Null },
        "source_input_identity_scope":"unchanged across this phase's metadata commands; qualified native locks are explicit transformed inputs",
        "native_manifest_inputs_before_metadata":manifest_inputs,"native_manifest_inputs_after_metadata":final_manifests,
        "resolved_dependency_reports":resolved_reports,
        "source_inputs_before":before.as_ref().ok(),"source_inputs_after":after.as_ref().ok(),
        "source_before_error":before.as_ref().err(),"source_after_error":after.as_ref().err(),
        "changed_source_inputs":before.as_ref().ok().zip(after.as_ref().ok()).map(|(old,new)| crate::proofs::input_changes(old,new)),
        "guarded_source_inputs_unchanged":guarded_unchanged,
        "source_inputs_unchanged":unchanged,"native_checks_and_original_replay_still_required":true});
    let bytes = serde_json::to_vec_pretty(&report).map_err(|error| error.to_string())?;
    let mut file = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&receipt_path)
        .map_err(|error| format!("{}: {error}", receipt_path.display()))?;
    file.write_all(&bytes).map_err(|error| error.to_string())?;
    if !passed {
        return Err(format!(
            "required retained lift fixture custody failed: {}; receipt {}",
            validation
                .err()
                .unwrap_or_else(|| "incomplete executed checks".into()),
            receipt_path.display()
        ));
    }
    Ok(ExecutedFixtureCustody {
        report,
        source: source.to_path_buf(),
        out: runner.out.clone(),
        inputs: captured,
        receipt_sha256: files::hash(&bytes),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Model {
        _private: tempfile::TempDir,
        root: PathBuf,
        contract: Contract,
        contract_hash: String,
        manifest_hash: String,
        lock_hash: String,
    }

    impl Model {
        fn new() -> Self {
            let private = tempfile::tempdir().unwrap();
            let source = private.path().join("source");
            fs::create_dir(&source).unwrap();
            let root = fs::canonicalize(&source).unwrap();
            let directory = ANCHORS[0].directory;
            let mut targets = Vec::new();
            for name in ANCHORS[0].targets {
                let bytes = format!("#[test]\nfn {name}() {{ assert_eq!(1, 1); }}\n").into_bytes();
                let original = format!("{directory}/tests/{name}.rs");
                let shipped = format!("{directory}/tests/shipped/src/{name}.rs");
                for path in [&original, &shipped] {
                    files::create(&root.join(path), &bytes).unwrap();
                }
                targets.push(TestTarget {
                    name: (*name).into(),
                    original,
                    shipped,
                    cargo_path: format!("tests/shipped/src/{name}.rs"),
                    bytes: bytes.len() as u64,
                    sha256: files::hash(&bytes),
                    mode: 0o644,
                });
            }
            let mut fixtures = Vec::new();
            for number in 0..5 {
                let bytes = format!("unchanged private fixture {number}\n").into_bytes();
                let original = format!("reference/fixture-{number}.json");
                let shipped = format!("{directory}/tests/fixtures/fixture-{number}.json");
                for path in [&original, &shipped] {
                    files::create(&root.join(path), &bytes).unwrap();
                }
                fixtures.push(Fixture {
                    original,
                    shipped,
                    bytes: bytes.len() as u64,
                    sha256: files::hash(&bytes),
                    mode: 0o644,
                });
            }
            let contract = Contract {
                schema: SCHEMA.into(),
                package: directory.into(),
                parent: PARENT.into(),
                original_test_targets: targets,
                fixtures,
                policy:
                    "Private rejection model only; no original program or Cargo producer executes"
                        .into(),
            };
            let contract_bytes = serde_json::to_vec_pretty(&contract).unwrap();
            let manifest = b"[package]\nname='krds-generation-core'\nversion='0.1.0'\nautotests=false\n[workspace]\n";
            files::create(
                &root.join(format!("{directory}/tests/fixture-contract.json")),
                &contract_bytes,
            )
            .unwrap();
            files::create(&root.join(format!("{directory}/Cargo.toml")), manifest).unwrap();
            files::create(
                &root.join(format!("{directory}/Cargo.lock")),
                b"private model lock\n",
            )
            .unwrap();
            Self {
                _private: private,
                root,
                contract,
                contract_hash: files::hash(&contract_bytes),
                manifest_hash: files::hash(manifest),
                lock_hash: files::hash(b"private model lock\n"),
            }
        }

        fn anchor(&self) -> Anchor<'_> {
            Anchor {
                directory: ANCHORS[0].directory,
                package: ANCHORS[0].package,
                contract_sha256: &self.contract_hash,
                manifest_sha256: &self.manifest_hash,
                targets: ANCHORS[0].targets,
                fixtures: 5,
                lock_bytes: 19,
                lock_sha256: &self.lock_hash,
                native_lock_bytes: 19,
                native_lock_sha256: &self.lock_hash,
            }
        }

        fn inputs(&self) -> PackageInputs {
            capture(&self.root, &self.anchor()).unwrap()
        }

        fn metadata(&self) -> Value {
            json!({"version":1,"workspace_root":self.root.join(ANCHORS[0].directory),
                "workspace_members":["private-model-package"],"packages":[{"id":"private-model-package",
                "name":ANCHORS[0].package,"manifest_path":self.root.join(ANCHORS[0].directory).join("Cargo.toml"),
                "targets":self.contract.original_test_targets.iter().map(|row|
                    json!({"name":row.name,"kind":["test"],"test":true,"src_path":self.root.join(&row.shipped)}))
                    .collect::<Vec<_>>() }]})
        }
    }

    #[test]
    fn complete_private_sources_and_exact_consumed_metadata_are_required() {
        let model = Model::new();
        let inputs = model.inputs();
        let metadata = validate_metadata(
            &model.root,
            &inputs,
            &serde_json::to_vec(&model.metadata()).unwrap(),
        )
        .unwrap();
        assert_eq!(metadata["test_targets"].as_array().unwrap().len(), 2);
        assert!(unchanged_package(&inputs, &recapture(&model.root, &inputs)).is_ok());
        assert!(capture(&model.root, &ANCHORS[0]).is_err());
    }

    #[test]
    fn missing_or_changed_original_shipped_and_fixture_files_refuse() {
        let model = Model::new();
        let inputs = model.inputs();
        for name in inputs.inputs.keys() {
            let path = model.root.join(name);
            let bytes = fs::read(&path).unwrap();
            fs::remove_file(&path).unwrap();
            assert!(capture(&model.root, &model.anchor()).is_err(), "{name}");
            assert!(unchanged_package(&inputs, &recapture(&model.root, &inputs)).is_err());
            fs::write(&path, &bytes).unwrap();
            if !name.ends_with("Cargo.lock") {
                fs::write(&path, b"changed private source\n").unwrap();
                assert!(capture(&model.root, &model.anchor()).is_err(), "{name}");
                fs::write(&path, &bytes).unwrap();
            }
        }
    }

    #[test]
    fn aliases_escapes_nonordinary_files_and_modes_refuse() {
        let model = Model::new();
        assert!(ordinary_file(&model.root, "../outside").is_err());
        assert!(ordinary_file(&model.root, "/outside").is_err());
        assert!(ordinary_file(&model.root, "rust//generation-core/Cargo.toml").is_err());
        let shipped = model
            .root
            .join(&model.contract.original_test_targets[0].shipped);
        let bytes = fs::read(&shipped).unwrap();
        fs::remove_file(&shipped).unwrap();
        fs::create_dir(&shipped).unwrap();
        assert!(capture(&model.root, &model.anchor()).is_err());
        fs::remove_dir(&shipped).unwrap();
        fs::write(&shipped, &bytes).unwrap();
        #[cfg(unix)]
        {
            use std::os::unix::fs::{PermissionsExt, symlink};
            fs::set_permissions(&shipped, fs::Permissions::from_mode(0o444)).unwrap();
            assert!(capture(&model.root, &model.anchor()).is_err());
            fs::set_permissions(&shipped, fs::Permissions::from_mode(0o644)).unwrap();
            let saved = model.root.join("saved-source");
            fs::rename(&shipped, &saved).unwrap();
            symlink(&saved, &shipped).unwrap();
            assert!(capture(&model.root, &model.anchor()).is_err());
            fs::remove_file(&shipped).unwrap();
            fs::rename(&saved, &shipped).unwrap();
            fs::remove_file(&shipped).unwrap();
            fs::hard_link(
                model
                    .root
                    .join(&model.contract.original_test_targets[0].original),
                &shipped,
            )
            .unwrap();
            assert!(capture(&model.root, &model.anchor()).is_err());
        }
    }

    #[test]
    fn omitted_duplicate_disabled_or_ambiguous_cargo_targets_refuse() {
        let model = Model::new();
        let inputs = model.inputs();
        let original = model.metadata();
        let mut candidates = Vec::new();
        let mut omitted = original.clone();
        omitted["packages"][0]["targets"]
            .as_array_mut()
            .unwrap()
            .pop();
        candidates.push(omitted);
        let mut duplicate = original.clone();
        let target = duplicate["packages"][0]["targets"][0].clone();
        duplicate["packages"][0]["targets"]
            .as_array_mut()
            .unwrap()
            .push(target);
        candidates.push(duplicate);
        let mut disabled = original.clone();
        disabled["packages"][0]["targets"][0]["test"] = json!(false);
        candidates.push(disabled);
        let mut ambiguous = original.clone();
        ambiguous["packages"][0]["targets"][0]["kind"] = json!(["test", "bin"]);
        candidates.push(ambiguous);
        let mut duplicate_package = original.clone();
        let package = duplicate_package["packages"][0].clone();
        duplicate_package["packages"]
            .as_array_mut()
            .unwrap()
            .push(package);
        candidates.push(duplicate_package);
        let mut wrong_package = original;
        wrong_package["packages"][0]["name"] = json!("different-package");
        candidates.push(wrong_package);
        for candidate in candidates {
            assert!(
                validate_metadata(
                    &model.root,
                    &inputs,
                    &serde_json::to_vec(&candidate).unwrap()
                )
                .is_err()
            );
        }
    }

    #[test]
    fn cargo_paths_must_consume_the_exact_contained_source() {
        let model = Model::new();
        let inputs = model.inputs();
        let canonical_source = model
            .root
            .join(&model.contract.original_test_targets[0].shipped);
        let joined_dot_source = model
            .root
            .join("rust/generation-core/tests/shipped/src/./deep_json.rs");
        // Windows verbatim PathBuf joining normalizes dot components. Preserve
        // this negative fixture's native spelling before constructing a PathBuf.
        let mut native_source = model.root.as_os_str().to_owned();
        for component in [
            "rust",
            "generation-core",
            "tests",
            "shipped",
            "src",
            ".",
            "deep_json.rs",
        ] {
            native_source.push(std::path::MAIN_SEPARATOR_STR);
            native_source.push(component);
        }
        let noncanonical_source = PathBuf::from(native_source);
        assert_ne!(
            noncanonical_source.as_os_str(),
            canonical_source.as_os_str()
        );
        let native_units = |path: &Path| {
            #[cfg(windows)]
            {
                use std::os::windows::ffi::OsStrExt;
                json!(path.as_os_str().encode_wide().collect::<Vec<_>>())
            }
            #[cfg(not(windows))]
            {
                json!(path.as_os_str().as_encoded_bytes())
            }
        };
        eprintln!(
            "Retained private fixture path spelling: {}",
            json!({
                "schema":"krds/private-fixture-path-spelling@1", "platform":std::env::consts::OS,
                "canonical_source":canonical_source, "historical_joined_dot_source":joined_dot_source,
                "supplied_noncanonical_source":noncanonical_source,
                "historical_join_erased_dot":joined_dot_source.as_os_str() == canonical_source.as_os_str(),
                "native_unit_encoding":if cfg!(windows) { "UTF-16 code units" } else { "OsStr encoded bytes" },
                "canonical_native_units":native_units(&canonical_source),
                "historical_join_native_units":native_units(&joined_dot_source),
                "supplied_native_units":native_units(&noncanonical_source)
            })
        );
        for wrong in [
            model
                .root
                .join(&model.contract.original_test_targets[0].original),
            model.root.join("outside.rs"),
            noncanonical_source,
        ] {
            let mut metadata = model.metadata();
            metadata["packages"][0]["targets"][0]["src_path"] = json!(wrong);
            assert!(
                validate_metadata(
                    &model.root,
                    &inputs,
                    &serde_json::to_vec(&metadata).unwrap()
                )
                .is_err()
            );
        }
    }

    #[test]
    fn complete_recapture_rejects_manifest_contract_and_lock_changes_at_producer_boundaries() {
        let model = Model::new();
        let inputs = model.inputs();
        for boundary in ["metadata producer", "successful lift producer"] {
            for name in [
                "rust/generation-core/Cargo.toml",
                "rust/generation-core/tests/fixture-contract.json",
                "rust/generation-core/Cargo.lock",
            ] {
                let path = model.root.join(name);
                let original = fs::read(&path).unwrap();
                fs::write(&path, format!("changed by private {boundary}\n")).unwrap();
                let after = recapture(&model.root, &inputs);
                assert!(unchanged_package(&inputs, &after).is_err());
                let change = after
                    .changed_inputs
                    .iter()
                    .find(|row| row["path"] == name)
                    .unwrap();
                assert_eq!(change["expected"]["sha256"], files::hash(&original));
                assert_eq!(
                    change["consumed"]["sha256"],
                    files::hash(&fs::read(&path).unwrap())
                );
                fs::write(&path, original).unwrap();
            }
        }
    }

    #[test]
    fn every_metadata_producer_rechecks_both_complete_package_maps() {
        let model = Model::new();
        let first = model.inputs();
        // A second private map models inputs deliberately omitted by the unchanged stage guard.
        let mut second = first.clone();
        second.directory = ANCHORS[1].directory.into();
        second.package = ANCHORS[1].package.into();
        second.inputs.clear();
        for suffix in ["Cargo.toml", "tests/fixture-contract.json"] {
            let path = format!("{}/{suffix}", second.directory);
            files::create(
                &model.root.join(&path),
                b"unchanged second private package input\n",
            )
            .unwrap();
            second
                .inputs
                .insert(path.clone(), ordinary_file(&model.root, &path).unwrap().1);
        }
        let packages = vec![first, second];
        let guarded = stage::guarded(&model.root).unwrap();
        for producer in ["first metadata producer", "second metadata producer"] {
            for package in &packages {
                for suffix in ["Cargo.toml", "tests/fixture-contract.json"] {
                    let name = format!("{}/{suffix}", package.directory);
                    let path = model.root.join(&name);
                    let original = fs::read(&path).unwrap();
                    fs::write(&path, format!("private mutation during {producer}\n")).unwrap();
                    assert_eq!(stage::guarded(&model.root).unwrap(), guarded);
                    let after = recapture_packages(&model.root, &packages);
                    assert!(unchanged_packages(&packages, &after).is_err());
                    let changes = &after[&package.directory].changed_inputs;
                    assert_eq!(changes.len(), 1);
                    assert_eq!(changes[0]["path"], name);
                    assert_eq!(changes[0]["expected"]["sha256"], files::hash(&original));
                    assert_eq!(
                        changes[0]["consumed"]["sha256"],
                        files::hash(&fs::read(&path).unwrap())
                    );
                    fs::write(path, original).unwrap();
                }
            }
        }
    }

    #[test]
    fn private_after_lift_model_refuses_missing_producer_changed_receipt_manifest_and_contract() {
        for suffix in ["Cargo.toml", "tests/fixture-contract.json"] {
            let model = Model::new();
            let private = tempfile::tempdir().unwrap();
            let mut runner = Runner::new(&private.path().join("out"), None).unwrap();
            // Only the private execution-handle boundary is modeled; no lift or Cargo gate executes.
            for anchor in ANCHORS {
                runner.events.push(json!({"name":format!("required retained Cargo fixture metadata: {}", anchor.directory),
                    "exit_code":0,"timed_out":false,"signal":null}));
            }
            let report = json!({"schema":"krds/lift-fixture-custody@1","phase":"before-lift",
                "passed":true,"completed":true,"source_root":model.root,"first_event":0,"next_event":2,
                "attempts":runner.events.iter().map(|event| json!({"event":event})).collect::<Vec<_>>()});
            let receipt = runner.out.join("lift-fixture-custody.json");
            files::json(&receipt, &report).unwrap();
            let receipt_bytes = fs::read(&receipt).unwrap();
            let proof = ExecutedFixtureCustody {
                report,
                source: model.root.clone(),
                out: runner.out.clone(),
                inputs: vec![model.inputs()],
                receipt_sha256: files::hash(&receipt_bytes),
            };
            assert!(previous_run(&model.root, &proof, &runner).is_err());
            runner.events.push(
                json!({"name":"pinned automated app lift in exclusively owned original-path view",
                "program":"rust-anything","args":["app","lift",model.root,"--json"],
                "exit_code":1,"timed_out":false,"signal":null}),
            );
            assert!(previous_run(&model.root, &proof, &runner).is_err());
            runner.events[2]["exit_code"] = json!(0);
            assert!(previous_run(&model.root, &proof, &runner).is_ok());
            let mut rewritten = receipt_bytes.clone();
            rewritten.push(b'\n');
            fs::write(&receipt, &rewritten).unwrap();
            assert!(previous_run(&model.root, &proof, &runner).is_err());
            fs::write(&receipt, &receipt_bytes).unwrap();
            let name = format!("{}/{suffix}", ANCHORS[0].directory);
            fs::write(
                model.root.join(&name),
                b"changed during the private lift boundary\n",
            )
            .unwrap();
            assert!(after_lift(&model.root, &proof, &mut runner).is_err());
            assert_eq!(runner.events.len(), 3);
            assert_eq!(fs::read(&receipt).unwrap(), receipt_bytes);
            let after: Value = serde_json::from_slice(
                &fs::read(runner.out.join("lift-fixture-custody-after-lift.json")).unwrap(),
            )
            .unwrap();
            assert_eq!(after["passed"], false);
            let changes = after["complete_package_inputs_after_pinned_lift"][ANCHORS[0].directory]
                ["changed_inputs"]
                .as_array()
                .unwrap();
            assert_eq!(changes.len(), 1);
            assert_eq!(changes[0]["path"], name);
            assert_eq!(
                changes[0]["consumed"]["sha256"],
                files::hash(&fs::read(model.root.join(name)).unwrap())
            );
        }
    }

    #[test]
    fn failed_missing_or_stale_checks_cannot_be_reused_or_overwrite_receipts() {
        let model = Model::new();
        let private = tempfile::tempdir().unwrap();
        let mut runner = Runner::new(&private.path().join("out"), None).unwrap();
        assert!(run(&model.root, &mut runner).is_err());
        let path = runner.out.join("lift-fixture-custody.json");
        let bytes = fs::read(&path).unwrap();
        let report: Value = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(report["passed"], false);
        assert_eq!(report["completed"], false);
        let failed = ExecutedFixtureCustody {
            report,
            source: model.root.clone(),
            out: runner.out.clone(),
            inputs: Vec::new(),
            receipt_sha256: files::hash(&bytes),
        };
        assert!(after_lift(&model.root, &failed, &mut runner).is_err());
        let after: Value = serde_json::from_slice(
            &fs::read(runner.out.join("lift-fixture-custody-after-lift.json")).unwrap(),
        )
        .unwrap();
        assert_eq!(after["passed"], false);
        assert_eq!(fs::read(&path).unwrap(), bytes);
        assert!(run(&model.root, &mut runner).is_err());
        assert_eq!(fs::read(&path).unwrap(), bytes);
        let another = Runner::new(&private.path().join("another"), None).unwrap();
        assert!(previous_run(&model.root, &failed, &another).is_err());
    }

    fn original_lock_model() -> (Model, Vec<PackageInputs>) {
        let model = Model::new();
        let template = model.inputs();
        let originals: [&[u8]; 2] = [
            include_bytes!("../../generation-core/Cargo.lock"),
            include_bytes!("../../http-host/Cargo.lock"),
        ];
        let mut packages = Vec::new();
        for (anchor, bytes) in ANCHORS.iter().zip(originals) {
            let mut package = template.clone();
            package.directory = anchor.directory.into();
            package.package = anchor.package.into();
            package.inputs.remove("rust/generation-core/Cargo.lock");
            let path = format!("{}/Cargo.lock", anchor.directory);
            let file = model.root.join(&path);
            if file.exists() {
                fs::write(&file, bytes).unwrap();
            } else {
                files::create(&file, bytes).unwrap();
            }
            package.inputs.insert(path, lock_seal(anchor, false));
            package.lock_bytes = bytes.to_vec();
            packages.push(package);
        }
        (model, packages)
    }

    fn write_native_lock_model(model: &Model, packages: &[PackageInputs]) {
        for package in packages {
            fs::write(
                model.root.join(&package.directory).join("Cargo.lock"),
                native_lock_bytes(&package.lock_bytes).unwrap(),
            )
            .unwrap();
        }
    }

    #[test]
    fn native_fixture_locks_require_exact_one_edge_cleanup_and_all_other_frozen_inputs() {
        let (model, before) = original_lock_model();
        assert!(
            qualified_native_packages(&before, &recapture_packages(&model.root, &before)).is_err()
        );
        write_native_lock_model(&model, &before);
        let (native, transitions) =
            qualified_native_packages(&before, &recapture_packages(&model.root, &before)).unwrap();
        assert_eq!(transitions.len(), 2);
        for (anchor, package) in ANCHORS.iter().zip(&native) {
            let path = model.root.join(anchor.directory).join("Cargo.lock");
            assert_eq!(
                package.inputs[&format!("{}/Cargo.lock", anchor.directory)],
                lock_seal(anchor, true)
            );
            assert_eq!(
                package.lock_bytes.len() + 17,
                before
                    .iter()
                    .find(|row| row.directory == anchor.directory)
                    .unwrap()
                    .lock_bytes
                    .len()
            );
            let actual = fs::read(&path).unwrap();
            fs::write(
                &path,
                String::from_utf8(actual.clone()).unwrap().replacen(
                    "version =",
                    "changed_version =",
                    1,
                ),
            )
            .unwrap();
            assert!(
                qualified_native_packages(&before, &recapture_packages(&model.root, &before))
                    .is_err()
            );
            fs::write(&path, &actual).unwrap();
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                fs::set_permissions(&path, fs::Permissions::from_mode(0o444)).unwrap();
                assert!(
                    qualified_native_packages(&before, &recapture_packages(&model.root, &before))
                        .is_err()
                );
                fs::set_permissions(&path, fs::Permissions::from_mode(0o644)).unwrap();
            }
        }
        for path in [
            "rust/generation-core/Cargo.toml",
            "rust/generation-core/tests/fixture-contract.json",
            "rust/generation-core/tests/shipped/src/deep_json.rs",
            "reference/fixture-0.json",
        ] {
            let file = model.root.join(path);
            let original = fs::read(&file).unwrap();
            fs::write(&file, b"changed frozen private input\n").unwrap();
            assert!(
                qualified_native_packages(&before, &recapture_packages(&model.root, &before))
                    .is_err()
            );
            fs::write(file, original).unwrap();
        }
        let mut omitted = before.clone();
        omitted.pop();
        assert!(
            qualified_native_packages(&omitted, &recapture_packages(&model.root, &omitted))
                .is_err()
        );
        let mut duplicate = before.clone();
        duplicate[1] = duplicate[0].clone();
        assert!(
            qualified_native_packages(&duplicate, &recapture_packages(&model.root, &duplicate))
                .is_err()
        );
    }

    #[test]
    fn opaque_native_guard_projection_changes_only_the_two_qualified_fixture_rows() {
        let (model, before) = original_lock_model();
        write_native_lock_model(&model, &before);
        let (native, _) =
            qualified_native_packages(&before, &recapture_packages(&model.root, &before)).unwrap();
        // The private handle model exercises projection only; it is not actual producer qualification.
        let mut proof = ExecutedFixtureCustody {
            report: json!({"phase":"after-lift","passed":true,"completed":true,
                "native_lock_cleanup_qualified":true,"resolved_dependency_reports":[{},{}]}),
            source: model.root.clone(),
            out: model.root.clone(),
            inputs: native,
            receipt_sha256: "private model".into(),
        };
        let mut original = BTreeMap::new();
        for anchor in ANCHORS {
            original.insert(
                format!("{}/Cargo.lock", anchor.directory),
                json!(lock_seal(anchor, false)),
            );
        }
        original.insert(
            "rust/app/Cargo.lock".into(),
            json!({"bytes":1,"sha256":"still unqualified","mode":0o644}),
        );
        let projected = proof.expected_protected_inputs(&original).unwrap();
        assert_eq!(projected.len(), original.len());
        assert_eq!(
            projected["rust/app/Cargo.lock"],
            original["rust/app/Cargo.lock"]
        );
        for anchor in ANCHORS {
            assert_eq!(
                projected[&format!("{}/Cargo.lock", anchor.directory)],
                json!(lock_seal(anchor, true))
            );
        }
        assert!(proof.expected_protected_inputs(&projected).is_err());
        proof.report["passed"] = json!(false);
        assert!(proof.expected_protected_inputs(&original).is_err());
        proof.report["passed"] = json!(true);
        proof.report["resolved_dependency_reports"] = json!([]);
        assert!(proof.expected_protected_inputs(&original).is_err());
    }

    #[test]
    fn full_resolved_dependency_metadata_refuses_stale_missing_duplicate_or_changed_native_graphs()
    {
        let model = Model::new();
        let inputs = model.inputs();
        files::create(
            &model.root.join("rust/domain-core/Cargo.toml"),
            b"private native domain manifest\n",
        )
        .unwrap();
        let mut full = model.metadata();
        let root_id = full["packages"][0]["id"].clone();
        let names = ["aho-corasick", "regress", "serde", "serde_json"];
        full["packages"].as_array_mut().unwrap().push(json!({"id":"private-domain","name":"domain-core",
            "version":"0.1.0","source":null,"manifest_path":model.root.join("rust/domain-core/Cargo.toml")}));
        for name in names {
            full["packages"]
                .as_array_mut()
                .unwrap()
                .push(json!({"id":name,"name":name}));
        }
        let mut nodes = vec![
            json!({"id":root_id,"dependencies":["private-domain"],"deps":[]}),
            json!({"id":"private-domain","dependencies":names,"deps":names.iter().map(|name| json!({"pkg":name})).collect::<Vec<_>>()}),
        ];
        nodes.extend(
            names
                .iter()
                .map(|name| json!({"id":name,"dependencies":[],"deps":[]})),
        );
        full["resolve"] = json!({"root":root_id,"nodes":nodes});
        assert!(
            validate_resolved_metadata(&model.root, &inputs, &serde_json::to_vec(&full).unwrap())
                .is_ok()
        );
        let mut missing = full.clone();
        missing["resolve"] = Value::Null;
        assert!(
            validate_metadata(
                &model.root,
                &inputs,
                &serde_json::to_vec(&model.metadata()).unwrap()
            )
            .is_ok()
        );
        assert!(
            validate_resolved_metadata(
                &model.root,
                &inputs,
                &serde_json::to_vec(&missing).unwrap()
            )
            .is_err()
        );
        let mut duplicate = full.clone();
        let node = duplicate["resolve"]["nodes"][1].clone();
        duplicate["resolve"]["nodes"]
            .as_array_mut()
            .unwrap()
            .push(node);
        assert!(
            validate_resolved_metadata(
                &model.root,
                &inputs,
                &serde_json::to_vec(&duplicate).unwrap()
            )
            .is_err()
        );
        let mut stale = full.clone();
        stale["resolve"]["nodes"][1]["deps"][0]["pkg"] = json!(root_id);
        assert!(
            validate_resolved_metadata(&model.root, &inputs, &serde_json::to_vec(&stale).unwrap())
                .is_err()
        );
        let mut changed = full.clone();
        changed["packages"][1]["version"] = json!("9.0.0");
        assert!(
            validate_resolved_metadata(
                &model.root,
                &inputs,
                &serde_json::to_vec(&changed).unwrap()
            )
            .is_err()
        );
        let mut omitted = full;
        omitted["resolve"]["nodes"].as_array_mut().unwrap().pop();
        assert!(
            validate_resolved_metadata(
                &model.root,
                &inputs,
                &serde_json::to_vec(&omitted).unwrap()
            )
            .is_err()
        );
    }

    #[test]
    fn copied_native_cases_do_not_replace_or_inflate_original_bridge_accounting() {
        use krds_host_profiles::{LINUX_PROOF, MAC_PROOF, Selection, Verification};
        let original = crate::proofs::expected_inventory().unwrap();
        let mac_hash = original
            .proofs
            .iter()
            .find(|row| row.proof == MAC_PROOF)
            .unwrap()
            .cases_sha256
            .clone();
        let verification = Verification {
            passed: true,
            mac_cases_sha256: mac_hash,
            linux_cases_sha256: crate::proofs::LINUX_CASES_SHA256.into(),
            original_capture_sha256: crate::proofs::CAPTURE_SHA256.into(),
            origin_sha256: crate::proofs::ORIGIN_SHA256.into(),
            case_count: 27,
            ok_cases: 26,
            error_cases: 1,
            raw_repeat_matches: true,
            fn_args_and_order_match: true,
            expectations_from_original_only: true,
        };
        let selection = Selection {
            platform: "linux".into(),
            proof: LINUX_PROOF.into(),
            case_path: format!("{LINUX_PROOF}/cases.jsonl"),
            cases_sha256: crate::proofs::LINUX_CASES_SHA256.into(),
            case_count: 27,
            error_cases: 1,
            origin_sha256: crate::proofs::ORIGIN_SHA256.into(),
        };
        let slots = crate::proofs::plan_slots(&original, &verification, &selection).unwrap();
        let plan = crate::proofs::Plan {
            inventory_sha256: crate::proofs::INVENTORY_SHA256.into(),
            original,
            verification,
            selection,
            slots,
            original_inputs: Vec::new(),
            selected_inputs: Vec::new(),
            counterpart_inputs: crate::proofs::ProofInputs {
                proof: LINUX_PROOF.into(),
                files: BTreeMap::new(),
            },
            counterpart_required_host: "linux".into(),
            gate_processes_started: 0,
        };
        let private = tempfile::tempdir().unwrap();
        let root = fs::canonicalize(private.path()).unwrap();
        let source = Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .unwrap()
            .parent()
            .unwrap();
        let mut protected = BTreeMap::new();
        for slot in &plan.slots {
            let bytes = files::read(&source.join(&slot.case_path)).unwrap();
            files::create(&root.join(&slot.case_path), &bytes).unwrap();
            protected.insert(
                slot.case_path.clone(),
                json!({"bytes":bytes.len(),"sha256":files::hash(&bytes),"mode":0o644}),
            );
        }
        let extra = "rust/generation-core/tests/copied-fixture/cases.jsonl";
        let bytes = files::read(&root.join(&plan.slots[0].case_path)).unwrap();
        files::create(&root.join(extra), &bytes).unwrap();
        protected.insert(
            extra.into(),
            json!({"bytes":bytes.len(),"sha256":files::hash(&bytes),"mode":0o644}),
        );
        let accounted = bridge_accounting(&root, &plan, &protected).unwrap();
        assert_eq!(accounted.files.len(), 33);
        assert_eq!(accounted.records, 6239);
        assert_eq!(accounted.other_guarded_case_files, vec![extra]);
        let mut missing = plan.clone();
        missing.slots.pop();
        assert!(bridge_accounting(&root, &missing, &protected).is_err());
        fs::remove_file(root.join(&plan.slots[0].case_path)).unwrap();
        assert!(bridge_accounting(&root, &plan, &protected).is_err());
    }
}
