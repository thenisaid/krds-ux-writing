use crate::{Result, manifest, process};
use base64::{Engine, engine::general_purpose::STANDARD};
use serde::Serialize;
use serde_json::{Value, json};
use std::{collections::BTreeMap, fs, path::Path, time::Duration};

#[derive(Debug, Serialize)]
pub struct Case {
    pub name: String,
    pub args: Vec<String>,
    pub recorded_cwd: String,
    pub actual_cwd: String,
    pub stdin: process::Bytes,
    pub expected_exit_code: i32,
    pub expected_stdout: process::Bytes,
    pub expected_stderr: process::Bytes,
    pub observed: Option<process::Output>,
    pub passed: bool,
    pub limitation: Option<String>,
    pub differences: Vec<String>,
}
#[derive(Debug, Serialize)]
pub struct Report {
    pub source: String,
    pub source_sha256: String,
    pub seed_sha256: String,
    pub cases: Vec<Case>,
    pub files_before: Value,
    pub files_after: Value,
    pub expected_files_before: Value,
    pub expected_files_after: Value,
    pub file_differences: Vec<String>,
    pub readonly_fixture_cwd: String,
    pub readonly_files_before: Option<Value>,
    pub readonly_files_after: Option<Value>,
}

pub fn restore(seed: &Value, root: &Path) -> Result<()> {
    for row in seed.as_array().ok_or("CLI seed must be an array")? {
        let name = row[0].as_str().ok_or("CLI seed filename missing")?;
        if !manifest::safe_path(name) {
            return Err(format!("unsafe fixture seed name {name:?}"));
        }
        let path = root.join(name);
        fs::create_dir_all(path.parent().ok_or("fixture parent missing")?)
            .map_err(|e| e.to_string())?;
        match row[1].as_str() {
            Some("directory") => fs::create_dir_all(path).map_err(|e| e.to_string())?,
            Some("file") => fs::write(
                path,
                STANDARD
                    .decode(row[2].as_str().ok_or("CLI seed bytes missing")?)
                    .map_err(|e| e.to_string())?,
            )
            .map_err(|e| e.to_string())?,
            Some("symlink") => {
                let target = row[2].as_str().ok_or("CLI seed symlink target missing")?;
                // Fixture symlinks are intentional. Never follow them while
                // restoring or auditing, and require a relative local target.
                if Path::new(target).is_absolute() {
                    return Err("absolute fixture symlink".into());
                }
                #[cfg(unix)]
                std::os::unix::fs::symlink(target, path).map_err(|e| e.to_string())?;
                #[cfg(not(unix))]
                {
                    return Err("CLI fixture symlinks require a Unix verification host".into());
                }
            }
            _ => return Err("unknown CLI seed type".into()),
        }
    }
    Ok(())
}

/// Unlike a release tree, this owned input tree intentionally contains .git,
/// node_modules and symlinks to test the original CLI traversal semantics.
pub fn snapshot(root: &Path) -> Result<Value> {
    let mut rows = BTreeMap::new();
    snapshot_at(root, root, &mut rows)?;
    Ok(Value::Array(rows.into_values().collect()))
}
fn snapshot_at(root: &Path, current: &Path, rows: &mut BTreeMap<String, Value>) -> Result<()> {
    for entry in fs::read_dir(current).map_err(|e| e.to_string())? {
        let entry = entry.map_err(|e| e.to_string())?;
        let path = entry.path();
        let relative = path
            .strip_prefix(root)
            .map_err(|e| e.to_string())?
            .to_str()
            .ok_or("non-UTF8 fixture path")?
            .replace('\\', "/");
        let metadata = fs::symlink_metadata(&path).map_err(|e| e.to_string())?;
        let row = if metadata.is_symlink() {
            json!([
                relative,
                "symlink",
                fs::read_link(&path)
                    .map_err(|e| e.to_string())?
                    .to_string_lossy()
            ])
        } else if metadata.is_dir() {
            snapshot_at(root, &path, rows)?;
            json!([relative, "directory"])
        } else if metadata.is_file() {
            json!([relative, "file", manifest::hash(manifest::read(&path)?)])
        } else {
            return Err("special fixture file".into());
        };
        rows.insert(relative, row);
    }
    Ok(())
}
fn snapshot_map(value: &Value) -> Result<BTreeMap<String, Value>> {
    let mut result = BTreeMap::new();
    for row in value.as_array().ok_or("snapshot rows missing")? {
        let name = row[0].as_str().ok_or("snapshot path missing")?;
        if result.insert(name.into(), row.clone()).is_some() {
            return Err("duplicate snapshot name".into());
        }
    }
    Ok(result)
}

fn known_snapshot(root: &Path, expected: &Value) -> Result<Option<Value>> {
    if !root.is_dir() {
        return Ok(None);
    }
    let expected = snapshot_map(expected)?;
    // Inventory names and types first. Do not read an unexpected file (in
    // particular any environment secret) from a reference fixture directory.
    fn names(
        root: &Path,
        current: &Path,
        out: &mut std::collections::BTreeSet<String>,
    ) -> Result<()> {
        for entry in fs::read_dir(current).map_err(|e| e.to_string())? {
            let entry = entry.map_err(|e| e.to_string())?;
            let relative = entry
                .path()
                .strip_prefix(root)
                .map_err(|e| e.to_string())?
                .to_str()
                .ok_or("non-UTF8 fixture name")?
                .replace('\\', "/");
            out.insert(relative);
            if entry.file_type().map_err(|e| e.to_string())?.is_dir() {
                names(root, &entry.path(), out)?;
            }
        }
        Ok(())
    }
    let mut actual = std::collections::BTreeSet::new();
    names(root, root, &mut actual)?;
    if actual != expected.keys().cloned().collect() {
        return Ok(None);
    }
    let snapshot = snapshot(root)?;
    Ok((snapshot_map(&snapshot)? == expected).then_some(snapshot))
}

pub fn run(release: &Path, fixture: &Path, scratch: &Path) -> Result<Report> {
    let recording_path = fixture.join("cli/fixtures/cli-cases.json");
    let source = manifest::read(&recording_path)?;
    let recording: Value = serde_json::from_slice(&source).map_err(|e| e.to_string())?;
    let seed_data = manifest::read(&fixture.join("cli/fixtures/seed.json"))?;
    let seed: Value = serde_json::from_slice(&seed_data).map_err(|e| e.to_string())?;
    let cwd = scratch.join("cli-inputs");
    fs::create_dir(&cwd).map_err(|e| e.to_string())?;
    restore(&seed, &cwd)?;
    let before = snapshot(&cwd)?;
    let expected_before = snapshot_map(&recording["filesBefore"])?;
    let mut files = Vec::new();
    if snapshot_map(&before)? != expected_before {
        files.push("restored fixture tree differs from original filesBefore".into());
    }
    let env = process::sanitized(scratch);
    let mut results = Vec::new();
    let cases = recording["cases"]
        .as_array()
        .ok_or("CLI process cases missing")?;
    if cases.len() != 42 {
        return Err(format!(
            "require the original 42 CLI cases, found {}",
            cases.len()
        ));
    }
    let recorded_cwd = cases[0]["cwd"].as_str().ok_or("recorded CLI cwd missing")?;
    let readonly_root = Path::new(recorded_cwd);
    let readonly_before = known_snapshot(readonly_root, &recording["filesBefore"])?;
    // The program's ENOENT messages include process.cwd(). On this host the
    // immutable public fixture exists at its recorded path; use it read-only.
    // Else use the owned seed for portable cases and report path-bound gaps.
    let run_cwd = if readonly_before.is_some() {
        readonly_root
    } else {
        &cwd
    };
    for case in cases {
        let args = case["args"]
            .as_array()
            .ok_or("recorded argv missing")?
            .iter()
            .map(|v| v.as_str().map(str::to_owned).ok_or("argv must be strings"))
            .collect::<std::result::Result<Vec<_>, _>>()?;
        let input = STANDARD
            .decode(
                case["stdinBase64"]
                    .as_str()
                    .ok_or("recorded stdin missing")?,
            )
            .map_err(|e| e.to_string())?;
        let mut result = Case {
            name: case["name"].as_str().ok_or("CLI case name missing")?.into(),
            args: args.clone(),
            recorded_cwd: case["cwd"]
                .as_str()
                .ok_or("recorded CLI cwd missing")?
                .into(),
            actual_cwd: run_cwd.to_string_lossy().into_owned(),
            stdin: process::Bytes::new(&input),
            expected_exit_code: case["exitCode"]
                .as_i64()
                .ok_or("recorded CLI status missing")? as i32,
            expected_stdout: process::Bytes::new(
                case["stdout"]
                    .as_str()
                    .ok_or("recorded stdout missing")?
                    .as_bytes(),
            ),
            expected_stderr: process::Bytes::new(
                case["stderr"]
                    .as_str()
                    .ok_or("recorded stderr missing")?
                    .as_bytes(),
            ),
            observed: None,
            passed: false,
            limitation: None,
            differences: Vec::new(),
        };
        if readonly_before.is_none()
            && case["stderr"]
                .as_str()
                .is_some_and(|s| s.contains(recorded_cwd))
        {
            result.limitation = Some(format!(
                "Original authored ENOENT diagnostics contain the absolute cwd {recorded_cwd}; the complete public fixture tree is unavailable at that exact path. Mount it there to compare these stderr bytes without rewriting expectations."
            ));
        } else if let Some(arg) = args
            .iter()
            .find(|arg| Path::new(arg).is_absolute() && !Path::new(arg).is_file())
        {
            result.limitation = Some(format!(
                "Original fixture argv contains unavailable absolute path {arg}; its authored output label is not rewritten. Mount the public fixture at that exact path for complete comparison."
            ));
        } else {
            match process::native(
                &release.join("krds-lint"),
                &args,
                run_cwd,
                &env,
                &input,
                Duration::from_secs(15),
            ) {
                Ok(output) => {
                    if output.exit_code != Some(result.expected_exit_code) || output.timed_out {
                        result.differences.push("exit/timeout differs".into());
                    }
                    if output.stdout.base64 != result.expected_stdout.base64 {
                        result.differences.push("stdout bytes differ".into());
                    }
                    if output.stderr.base64 != result.expected_stderr.base64 {
                        result.differences.push("stderr bytes differ".into());
                    }
                    result.passed = result.differences.is_empty();
                    result.observed = Some(output);
                }
                Err(error) => result.differences.push(error),
            }
        }
        results.push(result);
    }
    let after = snapshot(&cwd)?;
    if snapshot_map(&after)? != snapshot_map(&recording["filesAfter"])? {
        files.push("native CLI filesystem differs from original filesAfter".into());
    }
    let readonly_after = if readonly_before.is_some() {
        known_snapshot(readonly_root, &recording["filesAfter"])?
    } else {
        None
    };
    if readonly_before.is_some() && readonly_after.is_none() {
        files.push("read-only original fixture tree changed after native processes".into());
    }
    Ok(Report {
        source: recording_path.to_string_lossy().into_owned(),
        source_sha256: manifest::hash(source),
        seed_sha256: manifest::hash(seed_data),
        cases: results,
        files_before: before,
        files_after: after,
        expected_files_before: recording["filesBefore"].clone(),
        expected_files_after: recording["filesAfter"].clone(),
        file_differences: files,
        readonly_fixture_cwd: recorded_cwd.into(),
        readonly_files_before: readonly_before,
        readonly_files_after: readonly_after,
    })
}
