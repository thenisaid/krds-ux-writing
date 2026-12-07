use crate::{Result, files, runner::require_complete, stage};
use krds_host_profiles::{LINUX_PROOF, MAC_PROOF, Selection, Verification};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::{Component, Path},
};

pub const INVENTORY_SHA256: &str =
    "b58a7df9a257fe4042cd2a0ef3c9b988a0316bff18c6c9f0f631c3dc89e9b02f";
pub const ORIGIN_SHA256: &str = "e5992ebb8836a77f610eb464c15cba53de7d8469e5ab420d3508f3c205fd4c26";
pub const LINUX_CASES_SHA256: &str =
    "67f5ae3ef6e75c06d76cc266c490141136dff82b9eff6db03efbf51b57c678fa";
pub const CAPTURE_SHA256: &str = "94ee56496e2f4d789b7385a2a1f13a59651d6d5ba96ceb8233f788d993f50804";
pub const UNITS: usize = 33;
pub const CASES: usize = 6239;
pub const RECORDING_CLOCK: &str = "rust/web-common/tooling/native-rs/src/recording-clock.json";
const INVENTORY: &[u8] = include_bytes!("../proofs/original-inventory.json");
pub const GATE_CHECKS: &[&str] = &[
    "fmt",
    "clippy",
    "cargo test",
    "unsafe",
    "lockfile",
    "ported",
    "size",
    "literals",
    "tests",
    "error cases",
    "panics",
    "build",
    "coverage",
    "api",
    "behavior",
];

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Corpus {
    pub proof: String,
    pub case_path: String,
    pub cases: usize,
    pub error_cases: usize,
    pub case_bytes: usize,
    pub cases_sha256: String,
    pub unit: String,
    pub language: String,
    pub kind: String,
    pub exports: Vec<String>,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Inventory {
    pub schema: String,
    pub published_source_head: String,
    pub units: usize,
    pub cases: usize,
    pub proofs: Vec<Corpus>,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct Slot {
    pub original: Corpus,
    pub selected_proof: String,
    pub case_path: String,
    pub cases_sha256: String,
    pub cases: usize,
    pub error_cases: usize,
    pub required_host: String,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct FileSeal {
    pub bytes: usize,
    pub sha256: String,
    pub mode: u32,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct ProofInputs {
    pub proof: String,
    pub files: BTreeMap<String, FileSeal>,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct Plan {
    pub inventory_sha256: String,
    pub original: Inventory,
    pub verification: Verification,
    pub selection: Selection,
    pub slots: Vec<Slot>,
    pub original_inputs: Vec<ProofInputs>,
    pub selected_inputs: Vec<ProofInputs>,
    pub counterpart_inputs: ProofInputs,
    pub counterpart_required_host: String,
    pub gate_processes_started: usize,
}

fn require(condition: bool, message: &str) -> Result<()> {
    if condition {
        Ok(())
    } else {
        Err(message.into())
    }
}

pub fn verify_inventory_seal(bytes: &[u8]) -> Result<()> {
    let consumed = files::hash(bytes);
    if consumed != INVENTORY_SHA256 {
        return Err(format!(
            "original inventory seal changed; expected SHA-256 {INVENTORY_SHA256}, consumed SHA-256 {consumed}, consumed bytes {}",
            bytes.len()
        ));
    }
    Ok(())
}

pub fn expected_inventory() -> Result<Inventory> {
    verify_inventory_seal(INVENTORY)?;
    let inventory: Inventory = serde_json::from_slice(INVENTORY).map_err(|e| e.to_string())?;
    validate_shape(&inventory)?;
    Ok(inventory)
}

fn validate_shape(inventory: &Inventory) -> Result<()> {
    require(
        inventory.schema == "krds/original-proof-inventory@1"
            && inventory.units == UNITS
            && inventory.proofs.len() == UNITS
            && inventory.cases == CASES
            && inventory.proofs.iter().map(|p| p.cases).sum::<usize>() == CASES,
        "the complete original 33-unit/6239-case inventory is required",
    )?;
    let mut names = BTreeSet::new();
    for proof in &inventory.proofs {
        require(names.insert(&proof.proof), "duplicate original proof slot")?;
        require(
            files::safe_relative(Path::new(&proof.proof))
                && proof.case_path == format!("{}/cases.jsonl", proof.proof)
                && proof.cases > 0
                && proof.case_bytes > 0
                && proof.error_cases <= proof.cases
                && !proof.exports.is_empty()
                && proof.proof != LINUX_PROOF,
            "malformed or supplemental original proof slot",
        )?;
    }
    let original = inventory
        .proofs
        .iter()
        .find(|p| p.proof == MAC_PROOF)
        .ok_or("the original Mac switch slot is missing")?;
    require(
        original.cases == 27 && original.error_cases == 1,
        "the original switch slot must retain all 26 successful cases and its E2BIG case",
    )
}

pub fn validate_original(inventory: &Inventory) -> Result<()> {
    validate_shape(inventory)?;
    require(
        inventory == &expected_inventory()?,
        "original proof inventory, corpus bytes, source metadata or case counts changed",
    )
}

fn regular(root: &Path, relative: &str) -> Result<Vec<u8>> {
    let relative = Path::new(relative);
    require(
        files::safe_relative(relative),
        "proof input path must be repository-relative",
    )?;
    let mut path = root.to_path_buf();
    for component in relative.components() {
        let Component::Normal(name) = component else {
            return Err("unsafe proof path".into());
        };
        path.push(name);
        let metadata =
            fs::symlink_metadata(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        require(
            !metadata.file_type().is_symlink(),
            "proof source/corpus aliases are refused",
        )?;
    }
    require(
        path.is_file(),
        "a required proof input is not a regular file",
    )?;
    files::read(&path)
}

fn config(root: &Path, proof: &str) -> Result<Value> {
    let bytes = regular(root, &format!("{proof}/rust-anything.json"))?;
    let config: Value = serde_json::from_slice(&bytes).map_err(|e| e.to_string())?;
    require(
        config["schema"] == "rust-anything/bridge@1",
        "selected proof is not a real bridge",
    )?;
    Ok(config)
}

fn corpus(root: &Path, proof: &str, config: &Value) -> Result<Corpus> {
    let case_path = format!("{proof}/cases.jsonl");
    let bytes = regular(root, &case_path)?;
    let mut cases = 0;
    let mut error_cases = 0;
    for line in bytes
        .split(|b| *b == b'\n')
        .filter(|l| l.iter().any(|b| !b.is_ascii_whitespace()))
    {
        let case: Value = serde_json::from_slice(line).map_err(|e| e.to_string())?;
        require(
            case.is_object() && case["fn"].is_string() && case["args"].is_array(),
            "malformed immutable proof record",
        )?;
        cases += 1;
        error_cases += usize::from(case.get("error").is_some());
    }
    let exports = config["exports"]
        .as_array()
        .ok_or("proof exports are missing")?
        .iter()
        .map(|e| {
            e["name"]
                .as_str()
                .map(str::to_owned)
                .ok_or("proof export name is missing".into())
        })
        .collect::<Result<Vec<_>>>()?;
    let text = |key: &str| -> Result<String> {
        config[key]
            .as_str()
            .map(str::to_owned)
            .ok_or_else(|| format!("proof {key} is missing"))
    };
    Ok(Corpus {
        proof: proof.into(),
        case_path,
        cases,
        error_cases,
        case_bytes: bytes.len(),
        cases_sha256: files::hash(&bytes),
        unit: text("unit")?,
        language: text("language")?,
        kind: text("kind")?,
        exports,
    })
}

pub fn observe_original(root: &Path) -> Result<Inventory> {
    let expected = expected_inventory()?;
    let mut proofs = Vec::new();
    let inputs = stage::inputs(root)?;
    for relative in inputs.keys().filter(|p| p.ends_with("/rust-anything.json")) {
        let proof = relative
            .strip_suffix("/rust-anything.json")
            .ok_or("proof path missing")?;
        // Only this separately sealed counterpart is outside the original inventory.
        if proof == LINUX_PROOF {
            continue;
        }
        let bytes = regular(root, relative)?;
        let config: Value = serde_json::from_slice(&bytes).map_err(|e| e.to_string())?;
        if config["schema"] == "rust-anything/bridge@1" {
            proofs.push(corpus(root, proof, &config)?);
        }
    }
    Ok(Inventory {
        schema: expected.schema,
        published_source_head: expected.published_source_head,
        units: proofs.len(),
        cases: proofs.iter().map(|p| p.cases).sum(),
        proofs,
    })
}

pub fn discover_original(root: &Path) -> Result<Inventory> {
    let inventory = observe_original(root)?;
    validate_original(&inventory)?;
    Ok(inventory)
}

// This pure scheduling function does not execute a profile or a proof. The
// actual runner always obtains Selection through the host-checked shared API.
pub fn plan_slots(
    inventory: &Inventory,
    verified: &Verification,
    selection: &Selection,
) -> Result<Vec<Slot>> {
    validate_original(inventory)?;
    require(
        verified.passed
            && verified.origin_sha256 == ORIGIN_SHA256
            && verified.linux_cases_sha256 == LINUX_CASES_SHA256
            && verified.original_capture_sha256 == CAPTURE_SHA256
            && verified.case_count == 27
            && verified.ok_cases == 26
            && verified.error_cases == 1
            && verified.raw_repeat_matches
            && verified.fn_args_and_order_match
            && verified.expectations_from_original_only
            && selection.origin_sha256 == verified.origin_sha256
            && selection.case_count == 27
            && selection.error_cases == 1,
        "original source/capture custody or the full switch case inventory is incomplete",
    )?;
    let mac = inventory
        .proofs
        .iter()
        .find(|p| p.proof == MAC_PROOF)
        .ok_or("Mac switch slot missing")?;
    require(
        mac.cases_sha256 == verified.mac_cases_sha256,
        "the verified original Mac corpus differs from the frozen inventory",
    )?;
    let (proof, hash) = match selection.platform.as_str() {
        "macos" => (MAC_PROOF, &verified.mac_cases_sha256),
        "linux" => (LINUX_PROOF, &verified.linux_cases_sha256),
        _ => return Err("unsupported proof execution host".into()),
    };
    require(
        selection.proof == proof
            && selection.case_path == format!("{proof}/cases.jsonl")
            && selection.cases_sha256 == *hash,
        "selected proof/corpus does not match its verified host profile",
    )?;
    let slots = inventory
        .proofs
        .iter()
        .map(|original| {
            let switch = original.proof == MAC_PROOF;
            Slot {
                original: original.clone(),
                selected_proof: if switch {
                    selection.proof.clone()
                } else {
                    original.proof.clone()
                },
                case_path: if switch {
                    selection.case_path.clone()
                } else {
                    original.case_path.clone()
                },
                cases_sha256: if switch {
                    selection.cases_sha256.clone()
                } else {
                    original.cases_sha256.clone()
                },
                cases: original.cases,
                error_cases: original.error_cases,
                required_host: if switch {
                    selection.platform.clone()
                } else {
                    "macos or linux; original unchanged".into()
                },
            }
        })
        .collect::<Vec<_>>();
    require(
        slots.len() == UNITS && slots.iter().map(|s| s.cases).sum::<usize>() == CASES,
        "a supplemental switch run cannot replace the full original proof suite",
    )?;
    Ok(slots)
}

fn add_seal(root: &Path, relative: &str, seals: &mut BTreeMap<String, FileSeal>) -> Result<()> {
    let bytes = regular(root, relative)?;
    seals.insert(
        relative.into(),
        FileSeal {
            bytes: bytes.len(),
            sha256: files::hash(&bytes),
            mode: files::mode(&root.join(relative))?,
        },
    );
    Ok(())
}

fn rust_sources(
    root: &Path,
    directory: &Path,
    seals: &mut BTreeMap<String, FileSeal>,
) -> Result<()> {
    let entries = fs::read_dir(root.join(directory)).map_err(|e| e.to_string())?;
    for entry in entries {
        let entry = entry.map_err(|e| e.to_string())?;
        let path = directory.join(entry.file_name());
        let metadata = fs::symlink_metadata(root.join(&path)).map_err(|e| e.to_string())?;
        require(
            !metadata.file_type().is_symlink(),
            "proof source aliases are refused",
        )?;
        if metadata.is_dir() {
            rust_sources(root, &path, seals)?;
        } else if path.extension().is_some_and(|e| e == "rs") {
            add_seal(root, &files::p(&path)?, seals)?;
        }
    }
    Ok(())
}

pub fn snapshot_proof(root: &Path, slot: &Slot) -> Result<ProofInputs> {
    let config = config(root, &slot.selected_proof)?;
    let actual = corpus(root, &slot.selected_proof, &config)?;
    require(
        actual.case_path == slot.case_path
            && actual.cases == slot.cases
            && actual.error_cases == slot.error_cases
            && actual.cases_sha256 == slot.cases_sha256
            && actual.unit == slot.original.unit
            && actual.language == slot.original.language
            && actual.kind == slot.original.kind
            && actual.exports == slot.original.exports,
        "selected proof source metadata or corpus differs from the scheduled slot",
    )?;
    let source = Path::new(
        config["root"]
            .as_str()
            .ok_or("proof original source root is missing")?,
    );
    require(
        fs::canonicalize(source)
            .map_err(|e| {
                format!(
                    "proof original source root {} for {}: {e}",
                    source.display(),
                    slot.selected_proof
                )
            })?
            .starts_with(root),
        "proof original source is outside the private execution view",
    )?;
    let mut files = BTreeMap::new();
    for name in [
        "Cargo.toml",
        "Cargo.lock",
        "rust-anything.json",
        "cases.jsonl",
        "src/lib.rs",
        "src/port.rs",
    ] {
        add_seal(root, &format!("{}/{name}", slot.selected_proof), &mut files)?;
    }
    let build = format!("{}/build.rs", slot.selected_proof);
    if root.join(&build).exists() {
        add_seal(root, &build, &mut files)?;
    }
    let recorded = format!("{}/recorded-from.json", slot.selected_proof);
    if root.join(&recorded).exists() {
        add_seal(root, &recorded, &mut files)?;
    }
    rust_sources(
        root,
        Path::new(&slot.selected_proof).join("src").as_path(),
        &mut files,
    )?;
    if slot.selected_proof == "rust/web-common/tooling/native-rs" {
        add_seal(root, RECORDING_CLOCK, &mut files)?;
    }
    let tests = Path::new(&slot.selected_proof).join("tests");
    match fs::symlink_metadata(root.join(&tests)) {
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
        Err(error) => return Err(error.to_string()),
        Ok(metadata) => {
            require(
                metadata.is_dir() && !metadata.file_type().is_symlink(),
                "proof test source aliases or non-directory inputs are refused",
            )?;
            rust_sources(root, &tests, &mut files)?;
        }
    }
    Ok(ProofInputs {
        proof: slot.selected_proof.clone(),
        files,
    })
}

pub fn prepare_plan(root: &Path, original: &Inventory) -> Result<Plan> {
    validate_original(original)?;
    let selection = krds_host_profiles::select(root, std::env::consts::OS)?;
    let verification = krds_host_profiles::verify(root)?;
    let slots = plan_slots(original, &verification, &selection)?;
    let original_slots = original
        .proofs
        .iter()
        .map(|original| Slot {
            original: original.clone(),
            selected_proof: original.proof.clone(),
            case_path: original.case_path.clone(),
            cases_sha256: original.cases_sha256.clone(),
            cases: original.cases,
            error_cases: original.error_cases,
            required_host: "original corpus; switch requires macos".into(),
        })
        .collect::<Vec<_>>();
    let original_inputs = original_slots
        .iter()
        .map(|s| snapshot_proof(root, s))
        .collect::<Result<Vec<_>>>()?;
    let selected_inputs = slots
        .iter()
        .map(|s| snapshot_proof(root, s))
        .collect::<Result<Vec<_>>>()?;
    let mac = original
        .proofs
        .iter()
        .find(|p| p.proof == MAC_PROOF)
        .ok_or("Mac switch slot missing")?;
    let counterpart = Slot {
        original: mac.clone(),
        selected_proof: LINUX_PROOF.into(),
        case_path: format!("{LINUX_PROOF}/cases.jsonl"),
        cases_sha256: verification.linux_cases_sha256.clone(),
        cases: 27,
        error_cases: 1,
        required_host: "linux".into(),
    };
    let counterpart_inputs = snapshot_proof(root, &counterpart)?;
    Ok(Plan {
        inventory_sha256: INVENTORY_SHA256.into(),
        original: original.clone(),
        verification,
        selection,
        slots,
        original_inputs,
        selected_inputs,
        counterpart_inputs,
        counterpart_required_host: "linux; execute only through actual-host selection".into(),
        gate_processes_started: 0,
    })
}

pub fn plan(root: &Path) -> Result<Plan> {
    let original = discover_original(root)?;
    prepare_plan(root, &original)
}

pub fn input_changes<T: PartialEq + Serialize>(
    before: &BTreeMap<String, T>,
    after: &BTreeMap<String, T>,
) -> BTreeMap<String, Value> {
    before
        .keys()
        .chain(after.keys())
        .collect::<BTreeSet<_>>()
        .into_iter()
        .filter(|path| before.get(*path) != after.get(*path))
        .map(|path| {
            (
                path.clone(),
                json!({
                    "before_present":before.contains_key(path),
                    "after_present":after.contains_key(path),
                    "before":before.get(path),"after":after.get(path)
                }),
            )
        })
        .collect()
}

/// Retain the tool's failures and absent mandatory checks without replacing
/// any process, complete-matrix or immutable-input acceptance requirement.
pub fn gate_diagnostics(gate: &Value) -> Value {
    let checks = gate["checks"].as_array().map(Vec::as_slice).unwrap_or(&[]);
    let names = checks
        .iter()
        .filter_map(|check| check["name"].as_str())
        .collect::<BTreeSet<_>>();
    let failed = checks
        .iter()
        .filter(|check| check["passed"] != true)
        .collect::<Vec<_>>();
    let missing = GATE_CHECKS
        .iter()
        .copied()
        .filter(|name| !names.contains(*name))
        .collect::<Vec<_>>();
    json!({"failed_checks":failed,"missing_checks":missing})
}

pub fn validate_gate(gate: &Value, cases: usize) -> Result<()> {
    require_complete(gate, "required proof gate")?;
    require(
        gate["passed"] == true,
        "the required proof gate did not pass",
    )?;
    let checks = gate["checks"].as_array().ok_or("gate omitted its checks")?;
    let mut names = BTreeSet::new();
    for check in checks {
        let name = check["name"].as_str().ok_or("gate check name is missing")?;
        require(
            names.insert(name) && check["passed"] == true,
            "duplicate or failing required gate check",
        )?;
    }
    require(
        GATE_CHECKS.iter().all(|n| names.contains(n)),
        "pinned gate omitted a required check",
    )?;
    let behavior = checks
        .iter()
        .find(|c| c["name"] == "behavior")
        .ok_or("gate behavior check missing")?;
    let detail = behavior["detail"]
        .as_str()
        .ok_or("gate behavior case count missing")?;
    let counts = detail
        .strip_suffix(" recorded cases match")
        .ok_or("gate behavior result is incomplete")?;
    let (matched, total) = counts
        .split_once('/')
        .ok_or("gate behavior totals missing")?;
    require(
        matched.parse::<usize>().ok() == Some(cases) && total.parse::<usize>().ok() == Some(cases),
        "gate did not match every case in the selected immutable corpus",
    )
}
