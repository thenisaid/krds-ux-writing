pub mod process;

use serde::Serialize;
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::ffi::{OsStr, OsString};
use std::fs::{self, File, OpenOptions};
use std::io::{self, BufRead, BufReader, Read, Write};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;

pub const RUST_VERSION: &str = "1.99.1";
pub const SMOKE_BOUND: Duration = Duration::from_secs(35);
pub const RUNNER_SOURCE_SHA256: &str =
    "f6bb571f1700d082a1f83055522ce55f8b4962a1759bfced6522374e74c4042a";

// The exact allowlist from the initial failing pipeline Runner::command.
const PIPELINE_FIELDS: &[&str] = &[
    "PATH",
    "RUSTUP_HOME",
    "CARGO_HOME",
    "SDKROOT",
    "DEVELOPER_DIR",
    "CC",
    "CXX",
    "AR",
    "LIB",
    "INCLUDE",
    "LIBPATH",
    "VCINSTALLDIR",
    "VSINSTALLDIR",
    "VCTOOLSINSTALLDIR",
    "WindowsSdkDir",
    "WindowsSDKVersion",
    "SystemRoot",
    "SYSTEMROOT",
    "WINDIR",
    "ProgramFiles",
    "ProgramFiles(x86)",
    "PATHEXT",
    "SYSTEMDRIVE",
];
const OS_LAUNCH_FIELDS: &[&str] = &[
    "HOME",
    "TMPDIR",
    "USER",
    "LOGNAME",
    "__CF_USER_TEXT_ENCODING",
];
const PRIVATE_FIELDS: &[&str] = &["HOME", "USERPROFILE", "TMPDIR", "TMP", "TEMP"];

struct Condition {
    name: &'static str,
    fields: &'static [&'static str],
}

const CONDITIONS: &[Condition] = &[
    Condition {
        name: "cleared",
        fields: &[],
    },
    Condition {
        name: "home",
        fields: &["HOME"],
    },
    Condition {
        name: "tmpdir",
        fields: &["TMPDIR"],
    },
    Condition {
        name: "identity",
        fields: &["USER", "LOGNAME"],
    },
    Condition {
        name: "cf-identity",
        fields: &["__CF_USER_TEXT_ENCODING"],
    },
    Condition {
        name: "home-tmpdir",
        fields: &["HOME", "TMPDIR"],
    },
    Condition {
        name: "home-identity",
        fields: &["HOME", "USER", "LOGNAME", "__CF_USER_TEXT_ENCODING"],
    },
    Condition {
        name: "os-launch",
        fields: OS_LAUNCH_FIELDS,
    },
];

/// A native OS string represented without replacement-character decoding.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct OsBytes {
    pub encoding: &'static str,
    pub hex: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub utf8: Option<String>,
}

impl OsBytes {
    pub fn new(value: &OsStr) -> Self {
        #[cfg(windows)]
        let (encoding, bytes) = {
            use std::os::windows::ffi::OsStrExt;
            (
                "windows-utf16le",
                value
                    .encode_wide()
                    .flat_map(u16::to_le_bytes)
                    .collect::<Vec<_>>(),
            )
        };
        #[cfg(not(windows))]
        let (encoding, bytes) = ("unix-bytes", value.as_encoded_bytes().to_vec());
        Self {
            encoding,
            hex: hex(&bytes),
            utf8: value.to_str().map(str::to_owned),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct FileEvidence {
    pub path: OsBytes,
    pub bytes: u64,
    pub sha256: String,
}

#[derive(Debug)]
pub struct Options {
    pub binary: PathBuf,
    pub out: PathBuf,
    pub cwd: PathBuf,
    pub tool_bin: Option<PathBuf>,
    pub argv: Vec<OsString>,
}

impl Options {
    pub fn parse(argv: Vec<OsString>) -> io::Result<Option<Self>> {
        let mut binary = None;
        let mut out = None;
        let mut cwd = None;
        let mut tool_bin = None;
        let mut args = argv.iter().skip(1);
        while let Some(flag) = args.next() {
            if flag == "--help" || flag == "-h" {
                return Ok(None);
            }
            let slot = if flag == "--binary" {
                &mut binary
            } else if flag == "--out" {
                &mut out
            } else if flag == "--cwd" {
                &mut cwd
            } else if flag == "--tool-bin" {
                &mut tool_bin
            } else {
                return Err(io::Error::other("unrecognized argument; use --help"));
            };
            if slot.is_some() {
                return Err(io::Error::other("duplicate argument; use --help"));
            }
            let value = args
                .next()
                .filter(|value| !value.is_empty())
                .ok_or_else(|| io::Error::other("missing argument value; use --help"))?;
            *slot = Some(PathBuf::from(value));
        }
        Ok(Some(Self {
            binary: binary.ok_or_else(|| io::Error::other("--binary is required"))?,
            out: out.ok_or_else(|| io::Error::other("--out is required"))?,
            cwd: cwd.map_or_else(std::env::current_dir, Ok)?,
            tool_bin,
            argv,
        }))
    }
}

// This snapshot never enumerates the parent environment and is never
// serialized or debug-printed. Only the listed noncredential fields are read.
struct ParentFields {
    values: BTreeMap<&'static str, OsString>,
}

impl ParentFields {
    fn collect(mut lookup: impl FnMut(&str) -> Option<OsString>) -> Self {
        let mut values = BTreeMap::new();
        for &key in PIPELINE_FIELDS
            .iter()
            .chain(OS_LAUNCH_FIELDS)
            .chain(["USERPROFILE"].iter())
        {
            if let Some(value) = lookup(key) {
                values.insert(key, value);
            }
        }
        Self { values }
    }

    fn baseline(
        &self,
        directory: &Path,
        tool_bin: Option<&Path>,
    ) -> io::Result<BTreeMap<&'static str, OsString>> {
        let mut values = BTreeMap::new();
        for &key in PIPELINE_FIELDS {
            if let Some(value) = self.values.get(key) {
                values.insert(key, value.clone());
            }
        }
        if let Some(home) = self
            .values
            .get("HOME")
            .or_else(|| self.values.get("USERPROFILE"))
        {
            for (key, suffix) in [("RUSTUP_HOME", ".rustup"), ("CARGO_HOME", ".cargo")] {
                if !self.values.contains_key(key) {
                    values.insert(key, Path::new(home).join(suffix).into_os_string());
                }
            }
        }
        if let Some(bin) = tool_bin {
            let original_path = self.values.get("PATH").cloned().unwrap_or_default();
            let paths =
                std::iter::once(bin.to_owned()).chain(std::env::split_paths(&original_path));
            let joined = std::env::join_paths(paths).map_err(io::Error::other)?;
            values.insert("PATH", joined);
        }
        for &key in PRIVATE_FIELDS {
            values.insert(key, directory.join("home").into_os_string());
        }
        for (key, value) in [
            ("RUSTUP_TOOLCHAIN", RUST_VERSION),
            ("CARGO_BUILD_JOBS", "4"),
            ("WRANGLER_SEND_METRICS", "false"),
            ("CI", "true"),
            ("LANG", "C.UTF-8"),
            ("LC_ALL", "C.UTF-8"),
            ("GIT_CONFIG_NOSYSTEM", "1"),
            ("GIT_TERMINAL_PROMPT", "0"),
        ] {
            values.insert(key, OsString::from(value));
        }
        values.insert(
            "CARGO_TARGET_DIR",
            directory.join("cargo-target").into_os_string(),
        );
        values.insert(
            "NPM_CONFIG_USERCONFIG",
            directory.join("empty.npmrc").into_os_string(),
        );
        Ok(values)
    }
}

#[derive(Debug, Serialize)]
pub struct ConditionReport {
    pub name: &'static str,
    pub passed: bool,
    pub requested_parent_fields: Vec<&'static str>,
    pub preserved_parent_fields: Vec<&'static str>,
    pub absent_parent_fields: Vec<&'static str>,
    pub environment_field_names: Vec<&'static str>,
    pub argv: Vec<OsBytes>,
    pub cwd: OsBytes,
    pub binary_before: FileEvidence,
    pub binary_after: FileEvidence,
    pub binary_unchanged: bool,
    pub smoke_assertions_passed: Option<bool>,
    pub capture: process::Capture,
}

#[derive(Debug, Serialize)]
pub struct SourceHash {
    pub path: &'static str,
    pub sha256: String,
}

#[derive(Debug, Serialize)]
pub struct Report {
    pub schema: &'static str,
    pub purpose: &'static str,
    pub rustc: &'static str,
    pub platform: &'static str,
    pub architecture: &'static str,
    pub outer_timeout_seconds: u64,
    pub termination_grace_seconds: u64,
    pub internal_smoke_timeout_seconds_unchanged: u64,
    pub initial_pipeline_runner_source_sha256: &'static str,
    pub controller_sources: Vec<SourceHash>,
    pub environment_policy: &'static str,
    pub isolation_policy: &'static str,
    pub selected_os_field_names: &'static [&'static str],
    pub parent_os_field_names_present: Vec<&'static str>,
    pub requested_binary: OsBytes,
    pub requested_out: OsBytes,
    pub controller_argv: Vec<OsBytes>,
    pub tool_bin: Option<OsBytes>,
    pub binary: FileEvidence,
    pub completed: bool,
    pub initial_passed: Option<bool>,
    pub all_conditions_passed: bool,
    pub conditions: Vec<ConditionReport>,
}

fn source_hashes() -> Vec<SourceHash> {
    [
        ("Cargo.toml", include_bytes!("../Cargo.toml").as_slice()),
        ("Cargo.lock", include_bytes!("../Cargo.lock").as_slice()),
        (
            "rust-toolchain.toml",
            include_bytes!("../rust-toolchain.toml").as_slice(),
        ),
        ("build.rs", include_bytes!("../build.rs").as_slice()),
        ("src/lib.rs", include_bytes!("lib.rs").as_slice()),
        ("src/main.rs", include_bytes!("main.rs").as_slice()),
        ("src/process.rs", include_bytes!("process.rs").as_slice()),
    ]
    .into_iter()
    .map(|(path, bytes)| SourceHash {
        path,
        sha256: hex(&Sha256::digest(bytes)),
    })
    .collect()
}

/// Run all fixed launch conditions against the same already-built executable.
/// A nonzero initial result stays failed; subsequent passes are diagnostic
/// evidence only. The executable and existing browser stores are not edited.
pub fn run(options: &Options) -> io::Result<Report> {
    let launch_dir = std::env::current_dir()?;
    let absolute = |path: &Path| {
        if path.is_absolute() {
            path.to_owned()
        } else {
            launch_dir.join(path)
        }
    };
    let binary = absolute(&options.binary);
    let out = absolute(&options.out);
    let cwd = absolute(&options.cwd);
    if !fs::metadata(&binary)?.is_file() {
        return Err(io::Error::other("input binary is not a regular file"));
    }
    if !fs::metadata(&cwd)?.is_dir() {
        return Err(io::Error::other("launch cwd is not a directory"));
    }
    let tool_bin = options
        .tool_bin
        .as_ref()
        .map(|path| -> io::Result<PathBuf> {
            let path = fs::canonicalize(absolute(path))?;
            if !path.is_dir() {
                return Err(io::Error::other("tool-bin is not a directory"));
            }
            Ok(path)
        })
        .transpose()?;
    let input = fingerprint(&binary)?;
    private_directory(&out)?;
    let parent = ParentFields::collect(|key| std::env::var_os(key));
    let mut report = Report {
        schema: "krds/native-desktop-launch-diagnostic@1",
        purpose: "diagnosis only; a controlled pass never replaces a failing initial smoke or hosted qualification",
        rustc: env!("KRDS_DIAGNOSTIC_RUSTC"),
        platform: std::env::consts::OS,
        architecture: std::env::consts::ARCH,
        outer_timeout_seconds: SMOKE_BOUND.as_secs(),
        termination_grace_seconds: 1,
        internal_smoke_timeout_seconds_unchanged: 20,
        initial_pipeline_runner_source_sha256: RUNNER_SOURCE_SHA256,
        controller_sources: source_hashes(),
        environment_policy: "env_clear; exact initial pipeline allowlist and fixed overrides; only requested noncredential OS fields copied unchanged; field names only, no values",
        isolation_policy: "each condition receives a fresh private HOME/TMP/Cargo/npm directory; no existing browser state is cleared or edited by the controller",
        selected_os_field_names: OS_LAUNCH_FIELDS,
        parent_os_field_names_present: OS_LAUNCH_FIELDS
            .iter()
            .copied()
            .filter(|key| parent.values.contains_key(key))
            .collect(),
        requested_binary: OsBytes::new(options.binary.as_os_str()),
        requested_out: OsBytes::new(options.out.as_os_str()),
        controller_argv: options.argv.iter().map(|arg| OsBytes::new(arg)).collect(),
        tool_bin: tool_bin.as_ref().map(|path| OsBytes::new(path.as_os_str())),
        binary: input.clone(),
        completed: false,
        initial_passed: None,
        all_conditions_passed: false,
        conditions: Vec::new(),
    };
    checkpoint(&out, &report)?;
    for (index, condition) in CONDITIONS.iter().enumerate() {
        let directory = out.join(format!("{:02}-{}", index + 1, condition.name));
        private_directory(&directory)?;
        private_directory(&directory.join("home"))?;
        private_file(&directory.join("empty.npmrc"))?;
        let mut values = parent.baseline(&directory, tool_bin.as_deref())?;
        let mut preserved_parent_fields = Vec::new();
        let mut absent_parent_fields = Vec::new();
        for &key in condition.fields {
            if let Some(value) = parent.values.get(key) {
                values.insert(key, value.clone());
                preserved_parent_fields.push(key);
            } else {
                absent_parent_fields.push(key);
            }
        }
        let environment_field_names = values.keys().copied().collect();
        let mut command = Command::new(&binary);
        command
            .arg("--smoke")
            .current_dir(&cwd)
            .env_clear()
            .envs(values);
        let before = fingerprint(&binary)?;
        let capture = process::capture(&mut command, &directory, SMOKE_BOUND)?;
        let after = fingerprint(&binary)?;
        let smoke_assertions_passed = smoke_assertions_passed(&directory.join("stdout.bin"))?;
        let binary_unchanged = before.sha256 == input.sha256
            && after.sha256 == input.sha256
            && before.bytes == input.bytes
            && after.bytes == input.bytes;
        let entry = ConditionReport {
            name: condition.name,
            passed: capture.passed() && binary_unchanged && smoke_assertions_passed == Some(true),
            requested_parent_fields: condition.fields.to_vec(),
            preserved_parent_fields,
            absent_parent_fields,
            environment_field_names,
            argv: vec![
                OsBytes::new(binary.as_os_str()),
                OsBytes::new(OsStr::new("--smoke")),
            ],
            cwd: OsBytes::new(cwd.as_os_str()),
            binary_before: before,
            binary_after: after,
            binary_unchanged,
            smoke_assertions_passed,
            capture,
        };
        write_json_new(&directory.join("condition.json"), &entry)?;
        if index == 0 {
            report.initial_passed = Some(entry.passed);
        }
        eprintln!(
            "Native diagnostic: {}: passed={}, exit={:?}, signal={:?}, timeout={}, preserved fields={:?}",
            entry.name,
            entry.passed,
            entry.capture.exit_code,
            entry.capture.signal,
            entry.capture.timed_out,
            entry.preserved_parent_fields
        );
        report.conditions.push(entry);
        checkpoint(&out, &report)?;
        if !binary_unchanged {
            return Err(io::Error::other(
                "input binary changed; immutable condition evidence retained",
            ));
        }
    }
    report.completed = true;
    report.all_conditions_passed = report.conditions.iter().all(|condition| condition.passed);
    checkpoint(&out, &report)?;
    Ok(report)
}

fn checkpoint(out: &Path, report: &Report) -> io::Result<()> {
    let next = out.join("report.next.json");
    write_json_new(&next, report)?;
    #[cfg(windows)]
    if out.join("report.json").exists() {
        fs::remove_file(out.join("report.json"))?;
    }
    fs::rename(next, out.join("report.json"))
}

fn smoke_assertions_passed(path: &Path) -> io::Result<Option<bool>> {
    let mut passed = None;
    for line in BufReader::new(File::open(path)?).split(b'\n') {
        let line = line?;
        if let Ok(value) = serde_json::from_slice::<serde_json::Value>(&line) {
            // No output normalization or replacement-character decoding.
            // The executable's existing JSON assertion result remains decisive.
            passed = value.get("passed").and_then(serde_json::Value::as_bool);
        }
    }
    Ok(passed)
}

fn write_json_new(path: &Path, value: &impl Serialize) -> io::Result<()> {
    let mut file = private_file(path)?;
    serde_json::to_writer_pretty(&mut file, value)?;
    file.write_all(b"\n")?;
    file.sync_all()
}

pub(crate) fn private_file(path: &Path) -> io::Result<File> {
    let mut options = OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    options.open(path)
}

fn private_directory(path: &Path) -> io::Result<()> {
    let mut builder = fs::DirBuilder::new();
    #[cfg(unix)]
    {
        use std::os::unix::fs::DirBuilderExt;
        builder.mode(0o700);
    }
    builder.create(path)
}

pub(crate) fn fingerprint(path: &Path) -> io::Result<FileEvidence> {
    let mut file = File::open(path)?;
    let mut digest = Sha256::new();
    let mut bytes = 0_u64;
    let mut buffer = [0_u8; 32 * 1024];
    loop {
        let count = file.read(&mut buffer)?;
        if count == 0 {
            break;
        }
        digest.update(&buffer[..count]);
        bytes += count as u64;
    }
    Ok(FileEvidence {
        path: OsBytes::new(path.as_os_str()),
        bytes,
        sha256: hex(&digest.finalize()),
    })
}

fn hex(bytes: &[u8]) -> String {
    const DIGITS: &[u8; 16] = b"0123456789abcdef";
    let mut result = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        result.push(char::from(DIGITS[usize::from(byte >> 4)]));
        result.push(char::from(DIGITS[usize::from(byte & 15)]));
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn baseline_matches_initial_runner_without_collecting_unrelated_fields() {
        let mut queried = Vec::new();
        let parent = ParentFields::collect(|key| {
            queried.push(key.to_owned());
            match key {
                "PATH" => {
                    Some(std::env::join_paths(["/compiler/bin", "/usr/bin", "/bin"]).unwrap())
                }
                "HOME" => Some(OsString::from("/real/home")),
                "SDKROOT" => Some(OsString::from("/compiler/sdk")),
                _ => None,
            }
        });
        assert!(
            queried
                .iter()
                .all(|key| PIPELINE_FIELDS.contains(&key.as_str())
                    || OS_LAUNCH_FIELDS.contains(&key.as_str())
                    || key == "USERPROFILE")
        );
        let directory = Path::new("/private/condition");
        let baseline = parent
            .baseline(directory, Some(Path::new("/tool/bin")))
            .unwrap();
        for &key in PRIVATE_FIELDS {
            assert_eq!(
                baseline[key].as_os_str(),
                directory.join("home").as_os_str()
            );
        }
        assert_eq!(
            baseline["PATH"],
            std::env::join_paths(["/tool/bin", "/compiler/bin", "/usr/bin", "/bin"]).unwrap()
        );
        assert_eq!(baseline["RUSTUP_HOME"], OsStr::new("/real/home/.rustup"));
        assert_eq!(baseline["CARGO_HOME"], OsStr::new("/real/home/.cargo"));
        assert_eq!(baseline["SDKROOT"], OsStr::new("/compiler/sdk"));
        for key in [
            "USER",
            "LOGNAME",
            "__CF_USER_TEXT_ENCODING",
            "GITHUB_TOKEN",
            "OPENAI_API_KEY",
        ] {
            assert!(!baseline.contains_key(key));
        }
        for (key, expected) in [
            ("RUSTUP_TOOLCHAIN", "1.99.1"),
            ("CARGO_BUILD_JOBS", "4"),
            ("CI", "true"),
            ("LANG", "C.UTF-8"),
            ("LC_ALL", "C.UTF-8"),
            ("WRANGLER_SEND_METRICS", "false"),
            ("GIT_CONFIG_NOSYSTEM", "1"),
            ("GIT_TERMINAL_PROMPT", "0"),
        ] {
            assert_eq!(baseline[key], OsStr::new(expected));
        }
        assert_eq!(
            baseline["CARGO_TARGET_DIR"].as_os_str(),
            directory.join("cargo-target").as_os_str()
        );
        assert_eq!(
            baseline["NPM_CONFIG_USERCONFIG"].as_os_str(),
            directory.join("empty.npmrc").as_os_str()
        );
    }

    #[test]
    fn explicit_compiler_homes_are_preserved_and_empty_os_values_remain_present() {
        let parent = ParentFields::collect(|key| match key {
            "HOME" => Some(OsString::from("/parent/home")),
            "RUSTUP_HOME" => Some(OsString::from("/compiler/rustup")),
            "CARGO_HOME" => Some(OsString::from("/compiler/cargo")),
            "USER" => Some(OsString::new()),
            _ => None,
        });
        let baseline = parent
            .baseline(Path::new("/private/condition"), None)
            .unwrap();
        assert_eq!(baseline["RUSTUP_HOME"], OsStr::new("/compiler/rustup"));
        assert_eq!(baseline["CARGO_HOME"], OsStr::new("/compiler/cargo"));
        assert_eq!(parent.values["USER"], OsStr::new(""));
        assert!(!baseline.contains_key("USER"));
    }

    #[test]
    fn parser_preserves_paths_and_rejects_missing_or_duplicate_flags() {
        let parsed = Options::parse(
            ["diagnostic", "--binary", "app path", "--out", "new out"]
                .map(OsString::from)
                .to_vec(),
        )
        .unwrap()
        .unwrap();
        assert_eq!(parsed.binary, Path::new("app path"));
        assert_eq!(parsed.out, Path::new("new out"));
        assert_eq!(parsed.argv[2], OsStr::new("app path"));
        for args in [
            vec!["diagnostic", "--binary"],
            vec!["diagnostic", "--out", "out"],
            vec!["diagnostic", "--binary", "app", "--binary", "other"],
        ] {
            assert!(Options::parse(args.into_iter().map(OsString::from).collect()).is_err());
        }
    }
}
