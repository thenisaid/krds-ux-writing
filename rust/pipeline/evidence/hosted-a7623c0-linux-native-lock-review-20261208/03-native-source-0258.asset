//! Integrity and source custody for the original platform process profiles.
//! This library is validation infrastructure; it never runs either product.
use base64::{Engine, engine::general_purpose::STANDARD};
use serde::Serialize;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{
    collections::BTreeSet,
    fs,
    path::{Component, Path},
};

pub const MAC_PROOF: &str = "rust/native-support/proof/switch-rs";
pub const LINUX_PROOF: &str = "rust/native-support/proof/switch-linux-rs";
pub const ORIGIN_PATH: &str = "rust/native-support/host-profiles/origins.json";
pub const ORIGIN_SHA256: &str = "e5992ebb8836a77f610eb464c15cba53de7d8469e5ab420d3508f3c205fd4c26";
pub const ORIGINAL_WORKSPACE: &str = "/Users/7457948/orca/workspaces/KRDS/rust-service-migration";

type Result<T> = std::result::Result<T, String>;

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct Selection {
    pub platform: String,
    pub proof: String,
    pub case_path: String,
    pub cases_sha256: String,
    pub case_count: usize,
    pub error_cases: usize,
    pub origin_sha256: String,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct Verification {
    pub passed: bool,
    pub mac_cases_sha256: String,
    pub linux_cases_sha256: String,
    pub original_capture_sha256: String,
    pub origin_sha256: String,
    pub case_count: usize,
    pub ok_cases: usize,
    pub error_cases: usize,
    pub raw_repeat_matches: bool,
    pub fn_args_and_order_match: bool,
    pub expectations_from_original_only: bool,
}

fn require(condition: bool, message: &str) -> Result<()> {
    if condition {
        Ok(())
    } else {
        Err(message.into())
    }
}

fn digest(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

fn fnv(bytes: &[u8]) -> String {
    let hash = bytes.iter().fold(0xcbf2_9ce4_8422_2325_u64, |hash, byte| {
        (hash ^ u64::from(*byte)).wrapping_mul(0x0100_0000_01b3)
    });
    format!("{hash:016x}")
}

fn read_regular(root: &Path, relative: &str) -> Result<(Vec<u8>, u32)> {
    let root_metadata = fs::symlink_metadata(root)
        .map_err(|error| format!("missing profile source root {}: {error}", root.display()))?;
    require(
        root_metadata.is_dir() && !root_metadata.file_type().is_symlink(),
        "profile source root must be an ordinary directory",
    )?;
    let relative = Path::new(relative);
    require(
        !relative.as_os_str().is_empty()
            && relative
                .components()
                .all(|component| matches!(component, Component::Normal(_))),
        "profile input path must be repository-relative",
    )?;
    let mut path = root.to_path_buf();
    for component in relative.components() {
        path.push(component);
        let metadata = fs::symlink_metadata(&path)
            .map_err(|error| format!("missing profile input {}: {error}", path.display()))?;
        require(
            !metadata.file_type().is_symlink(),
            "profile inputs cannot traverse a symlink",
        )?;
    }
    let metadata = fs::symlink_metadata(&path).map_err(|error| error.to_string())?;
    require(metadata.is_file(), "profile input is not an ordinary file")?;
    #[cfg(unix)]
    let mode = {
        use std::os::unix::fs::PermissionsExt;
        metadata.permissions().mode() & 0o7777
    };
    #[cfg(not(unix))]
    let mode = if metadata.permissions().readonly() {
        0o444
    } else {
        0o644
    };
    Ok((fs::read(&path).map_err(|error| error.to_string())?, mode))
}

fn read_sealed(root: &Path, row: &Value) -> Result<Vec<u8>> {
    let relative = row["path"].as_str().ok_or("profile input path missing")?;
    let (bytes, mode) = read_regular(root, relative)?;
    require(
        row["bytes"].as_u64() == Some(bytes.len() as u64)
            && row["sha256"].as_str() == Some(digest(&bytes).as_str())
            && row["mode"].as_u64() == Some(u64::from(mode)),
        &format!("profile input bytes, hash or mode changed: {relative}"),
    )?;
    Ok(bytes)
}

fn parse(bytes: &[u8], label: &str) -> Result<Value> {
    serde_json::from_slice(bytes).map_err(|error| format!("invalid {label}: {error}"))
}

fn records(bytes: &[u8]) -> Result<Vec<Value>> {
    require(bytes.ends_with(b"\n"), "profile corpus lacks its line end")?;
    let mut result = Vec::new();
    for line in bytes[..bytes.len() - 1].split(|byte| *byte == b'\n') {
        require(!line.is_empty(), "empty profile recording line")?;
        result.push(parse(line, "profile recording")?);
    }
    require(result.len() == 27, "every profile must retain all 27 cases")?;
    Ok(result)
}

fn exact(left: &Value, right: &Value, message: &str) -> Result<()> {
    // Value equality ignores object property order; compare serialized bytes.
    require(
        serde_json::to_vec(left).map_err(|error| error.to_string())?
            == serde_json::to_vec(right).map_err(|error| error.to_string())?,
        message,
    )
}

fn raw_stream(raw: &Value, wire: &Value, name: &str) -> Result<()> {
    let encoded = raw[format!("{name}Base64")]
        .as_str()
        .ok_or("original raw stream missing")?;
    let bytes = STANDARD
        .decode(encoded)
        .map_err(|error| format!("invalid original stream base64: {error}"))?;
    let text = wire[name].as_str().ok_or("original wire stream missing")?;
    require(
        bytes == text.as_bytes(),
        "original raw bytes differ from their recorded stream",
    )
}

/// Verify both immutable corpora against the sealed, paired original source
/// capture. No native-result field is read to construct or correct an oracle.
pub fn verify(root: &Path) -> Result<Verification> {
    let (origin_bytes, origin_mode) = read_regular(root, ORIGIN_PATH)?;
    require(
        digest(&origin_bytes) == ORIGIN_SHA256 && origin_mode == 0o644,
        "original-profile provenance manifest changed",
    )?;
    let origin = parse(&origin_bytes, "original-profile provenance")?;
    require(
        origin["schema"] == "krds/original-host-profiles@1"
            && origin["case_count"] == 27
            && origin["ok_cases"] == 26
            && origin["error_cases"] == 1,
        "original-profile provenance schema or counts changed",
    )?;
    let mac_bytes = read_sealed(root, &origin["mac"])?;
    let linux_bytes = read_sealed(root, &origin["linux"])?;
    let capture_bytes = read_sealed(root, &origin["capture"])?;
    let capture = parse(&capture_bytes, "original Linux capture")?;
    let staging = parse(&read_sealed(root, &origin["staging"])?, "source staging")?;
    require(
        capture["schema"] == "krds/original-switch-platform-characterization@1"
            && capture["complete"] == true
            && capture["platform"] == "linux"
            && capture["node"] == "v22.23.5"
            && capture["total"] == 27
            && capture["inputsUnchanged"] == true
            && capture["originalRepeatMatches"] == true
            && staging["source_unchanged"] == true
            && staging["git_head"] == origin["published_capture"]["merge"],
        "original capture or source staging is incomplete",
    )?;
    exact(
        &capture["sourceInputs"],
        &capture["sourceInputsAfter"],
        "original capture source inputs changed between repetitions",
    )?;
    let expected_sources = [
        "rust/native-support/proof/switch-rs/cases.jsonl",
        "rust/native-support/reference/original/scripts/switch-ai-mode.sh",
        "rust/native-support/reference/api-switch.js",
        "rust/native-support/reference/common.js",
        "rust/native-support/reference/switch-platform-probe.mjs",
    ];
    let sources = origin["sources"]
        .as_array()
        .ok_or("source origins missing")?;
    require(
        sources.len() == expected_sources.len(),
        "source origin inventory changed",
    )?;
    let mut source_api = Vec::new();
    for (index, (row, expected)) in sources.iter().zip(expected_sources).enumerate() {
        require(
            row["path"] == expected,
            "source origin order or path changed",
        )?;
        let source_bytes = read_sealed(root, row)?;
        exact(
            row,
            &json!({"path":expected,
            "bytes":staging["source_files"][expected]["bytes"],
            "sha256":staging["source_files"][expected]["sha256"],
            "mode":staging["source_files"][expected]["mode"]}),
            "original source differs from its sealed staging input",
        )?;
        if index < 4 {
            let captured = capture["sourceInputs"]
                .as_array()
                .and_then(|rows| rows.get(index))
                .ok_or("captured original source input missing")?;
            require(
                captured["path"] == format!("{ORIGINAL_WORKSPACE}/{expected}")
                    && captured["bytes"] == row["bytes"]
                    && captured["sha256"] == row["sha256"],
                "captured original source provenance differs",
            )?;
        }
        if index == 2 {
            source_api = source_bytes;
        }
    }
    let source_meta_path = origin["metadata"]["source_fingerprint_inherited_from"]
        .as_str()
        .ok_or("original source metadata path missing")?;
    let (source_meta_bytes, source_meta_mode) = read_regular(root, source_meta_path)?;
    require(
        digest(&source_meta_bytes) == origin["metadata"]["source_metadata_sha256"]
            && source_meta_mode == 0o644,
        "original Mac recording metadata changed",
    )?;
    let source_meta = parse(&source_meta_bytes, "original source fingerprint")?;
    let linux_meta = parse(
        &read_sealed(root, &origin["metadata"])?,
        "Linux source fingerprint",
    )?;
    let mut fingerprint_input = b"api-switch.js\0".to_vec();
    fingerprint_input.extend(source_api);
    fingerprint_input.push(0);
    let fingerprint = fnv(&fingerprint_input);
    require(
        source_meta["unit"] == "api-switch.js"
            && source_meta["files"] == 1
            && source_meta["fingerprint"] == fingerprint
            && source_meta["cases"] == 27
            && source_meta["cases_hash"] == fnv(&mac_bytes)
            && linux_meta["unit"] == source_meta["unit"]
            && linux_meta["files"] == source_meta["files"]
            && linux_meta["fingerprint"] == fingerprint
            && linux_meta["cases"] == 27
            && linux_meta["cases_hash"] == fnv(&linux_bytes),
        "recording source fingerprint or case hash differs",
    )?;
    let mac = records(&mac_bytes)?;
    let linux = records(&linux_bytes)?;
    let observed = capture["cases"]
        .as_array()
        .ok_or("original capture cases missing")?;
    let inputs = origin["inputs"]
        .as_array()
        .ok_or("input custody list missing")?;
    require(
        observed.len() == 27 && inputs.len() == 27,
        "original case inventory changed",
    )?;
    let mut ids = BTreeSet::new();
    let mut error_cases = 0;
    for (index, (mac, linux)) in mac.iter().zip(&linux).enumerate() {
        let input = &inputs[index];
        let observation = &observed[index];
        let id = mac["args"][0]["id"]
            .as_str()
            .ok_or("original input id missing")?;
        require(ids.insert(id), "duplicate original input id")?;
        require(
            mac["fn"] == "switchAi"
                && linux["fn"] == mac["fn"]
                && input["id"] == id
                && input["fn"] == mac["fn"]
                && observation["id"] == id,
            "original fn, input order or id differs",
        )?;
        exact(
            &mac["args"],
            &linux["args"],
            "Linux original arguments differ from Mac",
        )?;
        let arguments = json!({"fn":mac["fn"],"args":mac["args"]});
        require(
            digest(arguments.to_string().as_bytes()) == input["fn_args_sha256"],
            "original argument custody hash differs",
        )?;
        exact(
            &observation["original"],
            &observation["repeated"],
            "original repeated raw bytes, status or file metadata differs",
        )?;
        require(
            observation["originalDifferences"] == json!([]),
            "original repeat difference was retained",
        )?;
        let steps = observation["original"]
            .as_array()
            .ok_or("original steps missing")?;
        let input_steps = mac["args"][0]["steps"]
            .as_array()
            .ok_or("original input steps missing")?;
        require(
            steps.len() == input_steps.len(),
            "original input step was omitted",
        )?;
        if mac.get("error").is_some() {
            error_cases += 1;
            require(
                id == "argv-too-large" && steps.len() == 1,
                "original error case changed",
            )?;
            let raw = &steps[0]["raw"];
            let wire = &steps[0]["wire"];
            require(
                raw["error"]
                    == json!({"message":"spawnSync bash E2BIG","code":"E2BIG","errno":-7,"syscall":"spawnSync bash"})
                    && wire["launchErrorCode"] == raw["error"]["code"]
                    && raw["status"].is_null()
                    && raw["signal"].is_null()
                    && raw["stdoutBase64"].is_null()
                    && raw["stderrBase64"].is_null()
                    && linux.get("ok").is_none()
                    && linux["error"] == raw["error"]["message"]
                    && linux["error"] == mac["error"],
                "original E2BIG error boundary differs",
            )?;
            exact(
                &raw["files"],
                &wire["files"],
                "original failed-launch file metadata differs",
            )?;
        } else {
            require(
                mac.get("ok").is_some() && linux.get("error").is_none(),
                "original successful case changed kind",
            )?;
            let mut outputs = Vec::new();
            for step in steps {
                let raw = &step["raw"];
                let wire = &step["wire"];
                require(
                    raw["error"].is_null()
                        && raw["signal"].is_null()
                        && raw["status"] == wire["status"],
                    "original exit or signal differs",
                )?;
                exact(
                    &raw["files"],
                    &wire["files"],
                    "original file bytes or mode differs",
                )?;
                raw_stream(raw, wire, "stdout")?;
                raw_stream(raw, wire, "stderr")?;
                outputs.push(wire.clone());
            }
            exact(
                &linux["ok"],
                &Value::Array(outputs),
                "Linux expectation is not its unchanged original output",
            )?;
        }
    }
    require(error_cases == 1, "original argv error case was removed")?;
    Ok(Verification {
        passed: true,
        mac_cases_sha256: digest(&mac_bytes),
        linux_cases_sha256: digest(&linux_bytes),
        original_capture_sha256: digest(&capture_bytes),
        origin_sha256: ORIGIN_SHA256.into(),
        case_count: 27,
        ok_cases: 26,
        error_cases,
        raw_repeat_matches: true,
        fn_args_and_order_match: true,
        expectations_from_original_only: true,
    })
}

/// The requested profile must be the actual execution OS, before any process
/// or profile input is accessed. Unsupported or mistaken selection fails.
pub fn select(root: &Path, platform: &str) -> Result<Selection> {
    require(
        matches!(platform, "macos" | "linux"),
        "unsupported original process profile",
    )?;
    require(
        platform == std::env::consts::OS,
        "requested original profile is not the execution OS",
    )?;
    let verified = verify(root)?;
    let (proof, cases_sha256) = if platform == "macos" {
        (MAC_PROOF, verified.mac_cases_sha256)
    } else {
        (LINUX_PROOF, verified.linux_cases_sha256)
    };
    Ok(Selection {
        platform: platform.into(),
        proof: proof.into(),
        case_path: format!("{proof}/cases.jsonl"),
        cases_sha256,
        case_count: verified.case_count,
        error_cases: verified.error_cases,
        origin_sha256: verified.origin_sha256,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn source() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .ancestors()
            .nth(3)
            .unwrap()
            .to_path_buf()
    }

    fn staged() -> tempfile::TempDir {
        let root = source();
        let origin: Value =
            serde_json::from_slice(&fs::read(root.join(ORIGIN_PATH)).unwrap()).unwrap();
        let mut paths = BTreeSet::from([ORIGIN_PATH.to_string()]);
        for key in ["mac", "linux", "capture", "staging", "metadata"] {
            paths.insert(origin[key]["path"].as_str().unwrap().to_string());
        }
        paths.insert(
            origin["metadata"]["source_fingerprint_inherited_from"]
                .as_str()
                .unwrap()
                .to_string(),
        );
        for row in origin["sources"].as_array().unwrap() {
            paths.insert(row["path"].as_str().unwrap().to_string());
        }
        let view = tempfile::tempdir().unwrap();
        for path in paths {
            let destination = view.path().join(&path);
            fs::create_dir_all(destination.parent().unwrap()).unwrap();
            fs::copy(root.join(path), destination).unwrap();
        }
        view
    }

    #[test]
    fn original_linux_oracle_retains_every_input_and_launch_failure() {
        let view = staged();
        let report = verify(view.path()).unwrap();
        assert!(report.passed && report.raw_repeat_matches && report.fn_args_and_order_match);
        assert!(report.expectations_from_original_only);
        assert_eq!(
            (report.case_count, report.ok_cases, report.error_cases),
            (27, 26, 1)
        );
        assert_eq!(
            report.mac_cases_sha256,
            "b2c4c68373ef842492cc148251dcbe6f5d8d64ea1e5d31a6171f45cbf1c7d5eb"
        );
        assert_eq!(
            report.linux_cases_sha256,
            "67f5ae3ef6e75c06d76cc266c490141136dff82b9eff6db03efbf51b57c678fa"
        );
        assert_eq!(
            report.original_capture_sha256,
            "94ee56496e2f4d789b7385a2a1f13a59651d6d5ba96ceb8233f788d993f50804"
        );
        let profile = select(view.path(), std::env::consts::OS).unwrap();
        assert_eq!(profile.case_count, 27);
        assert_eq!(profile.error_cases, 1);
        assert_eq!(profile.platform, std::env::consts::OS);
        let expected = if std::env::consts::OS == "macos" {
            MAC_PROOF
        } else {
            LINUX_PROOF
        };
        assert_eq!(profile.proof, expected);
        assert_eq!(profile.case_path, format!("{expected}/cases.jsonl"));
    }

    #[test]
    fn wrong_host_is_rejected_before_reading_missing_source_inputs() {
        let other = if std::env::consts::OS == "macos" {
            "linux"
        } else {
            "macos"
        };
        let error = select(Path::new("/absent-original-source-view"), other).unwrap_err();
        assert_eq!(error, "requested original profile is not the execution OS");
    }

    #[test]
    fn unsupported_profile_is_rejected_before_reading_missing_source_inputs() {
        let error = select(Path::new("/absent-original-source-view"), "windows").unwrap_err();
        assert_eq!(error, "unsupported original process profile");
    }

    #[test]
    fn reordered_original_observation_properties_are_not_equal() {
        let first = parse(br#"{"status":0,"files":{}}"#, "ordered observation").unwrap();
        let second = parse(br#"{"files":{},"status":0}"#, "ordered observation").unwrap();
        assert_eq!(
            exact(&first, &second, "property order changed").unwrap_err(),
            "property order changed"
        );
    }

    #[test]
    fn missing_original_corpora_capture_and_source_fail_closed() {
        let view = staged();
        for relative in [
            ORIGIN_PATH,
            "rust/native-support/proof/switch-rs/cases.jsonl",
            "rust/native-support/proof/switch-linux-rs/cases.jsonl",
            "rust/native-support/proof/switch-linux-rs/recorded-from.json",
            "rust/native-support/proof/switch-rs/recorded-from.json",
            "rust/native-support/host-profiles/data/linux-original-capture.asset",
            "rust/native-support/host-profiles/data/linux-original-staging.asset",
            "rust/native-support/reference/original/scripts/switch-ai-mode.sh",
        ] {
            let path = view.path().join(relative);
            let retired = path.with_extension("withheld");
            fs::rename(&path, &retired).unwrap();
            let error = verify(view.path()).unwrap_err();
            assert!(
                error.contains("missing profile input"),
                "{relative}: {error}"
            );
            fs::rename(retired, path).unwrap();
        }
    }

    #[test]
    fn tampered_manifest_corpora_source_and_metadata_are_rejected() {
        let view = staged();
        for relative in [
            ORIGIN_PATH,
            "rust/native-support/proof/switch-rs/cases.jsonl",
            "rust/native-support/proof/switch-linux-rs/cases.jsonl",
            "rust/native-support/proof/switch-rs/recorded-from.json",
            "rust/native-support/proof/switch-linux-rs/recorded-from.json",
            "rust/native-support/host-profiles/data/linux-original-capture.asset",
            "rust/native-support/host-profiles/data/linux-original-staging.asset",
            "rust/native-support/reference/api-switch.js",
            "rust/native-support/reference/common.js",
            "rust/native-support/reference/switch-platform-probe.mjs",
        ] {
            let path = view.path().join(relative);
            let before = fs::read(&path).unwrap();
            let mut changed = before.clone();
            changed[0] ^= 1;
            fs::write(&path, changed).unwrap();
            assert!(verify(view.path()).is_err(), "{relative}");
            fs::write(path, before).unwrap();
        }
    }

    #[cfg(unix)]
    #[test]
    fn changed_permissions_cannot_normalize_the_original_source() {
        use std::os::unix::fs::PermissionsExt;
        let view = staged();
        let script = view
            .path()
            .join("rust/native-support/reference/original/scripts/switch-ai-mode.sh");
        fs::set_permissions(&script, fs::Permissions::from_mode(0o644)).unwrap();
        let error = verify(view.path()).unwrap_err();
        assert!(error.contains("bytes, hash or mode changed"));
    }

    #[cfg(unix)]
    #[test]
    fn identical_corpus_bytes_through_symlink_are_rejected() {
        use std::os::unix::fs::symlink;
        let view = staged();
        let path = view.path().join(MAC_PROOF).join("cases.jsonl");
        fs::remove_file(&path).unwrap();
        symlink(source().join(MAC_PROOF).join("cases.jsonl"), path).unwrap();
        let error = verify(view.path()).unwrap_err();
        assert_eq!(error, "profile inputs cannot traverse a symlink");
    }

    #[cfg(unix)]
    #[test]
    fn redirected_source_view_is_rejected() {
        use std::os::unix::fs::symlink;
        let view = staged();
        let container = tempfile::tempdir().unwrap();
        let alias = container.path().join("source");
        symlink(view.path(), &alias).unwrap();
        let error = verify(&alias).unwrap_err();
        assert_eq!(error, "profile source root must be an ordinary directory");
    }
}
