//! Run the complete original suite against exact Git blobs in a private view.
use crate::{ORIGINAL_BASE, Result, files, runner::Runner};
use serde_json::{Value, json};
use sha1::{Digest, Sha1};
#[cfg(unix)]
use std::fs;
use std::{collections::BTreeMap, io::Read, path::Path};

const RECORDED_UNIT_BLOBS: &[(&str, &str)] = &[
    (
        "api/generate.js",
        "3c8f3e563731f065aa1dee96195d31e652b86497",
    ),
    (
        "api/shared/anthropic-edge.js",
        "d15503c18efa28972b934799b3ff769a20530a7e",
    ),
    (
        "api/shared/generate-shared.js",
        "3b410761abac578e4f0c03f26dc4c40ccd304fba",
    ),
    (
        "functions/api/generate.js",
        "64c831b0d2da095fd84f59926edfd90a037593ec",
    ),
    ("server.js", "f2ecb0eaeaa1d873555d74cd4274cb3567737560"),
];

fn recorded_unit_entries() -> BTreeMap<String, (u32, String)> {
    RECORDED_UNIT_BLOBS
        .iter()
        .map(|(name, blob)| ((*name).into(), (0o644, (*blob).into())))
        .collect()
}

fn project_units(original: &Path, workspace: &Path) -> Result<Value> {
    if original.canonicalize().map_err(|error| error.to_string())?
        == workspace
            .canonicalize()
            .map_err(|error| error.to_string())?
    {
        return Err("original unit profile must have a separate execution view".into());
    }
    let entries = recorded_unit_entries();
    let mut selected = BTreeMap::new();
    // Verify every real original blob before replacing any copied reference.
    for (name, (mode, blob)) in &entries {
        let path = original.join(name);
        let metadata = std::fs::symlink_metadata(&path).map_err(|error| error.to_string())?;
        let bytes = files::read(&path)?;
        if !metadata.is_file()
            || metadata.file_type().is_symlink()
            || git_blob(&bytes) != *blob
            || files::mode(&path)? != *mode
        {
            return Err(format!("recorded original unit input changed: {name}"));
        }
        selected.insert(name.clone(), bytes);
    }
    let mut before = BTreeMap::new();
    for name in entries.keys() {
        let path = workspace.join(name);
        match std::fs::symlink_metadata(&path) {
            Ok(metadata) if metadata.is_file() && !metadata.file_type().is_symlink() => {
                let bytes = files::read(&path)?;
                before.insert(
                    name.clone(),
                    json!({"git_blob":git_blob(&bytes),
                    "sha256":files::hash(&bytes),"bytes":bytes.len(),"mode":files::mode(&path)?}),
                );
            }
            Err(error) if error.kind() == std::io::ErrorKind::NotFound && name == "server.js" => {
                before.insert(name.clone(), json!(null));
            }
            _ => {
                return Err(format!(
                    "copied unit reference is not an ordinary file: {name}"
                ));
            }
        }
    }
    let mut after = BTreeMap::new();
    for (name, bytes) in selected {
        let path = workspace.join(&name);
        std::fs::copy(original.join(&name), &path).map_err(|error| error.to_string())?;
        if files::read(&path)? != bytes || files::mode(&path)? != entries[&name].0 {
            return Err(format!("recorded original unit projection differs: {name}"));
        }
        after.insert(
            name,
            json!({"git_blob":git_blob(&bytes),"sha256":files::hash(&bytes),
            "bytes":bytes.len(),"mode":files::mode(&path)?}),
        );
    }
    Ok(
        json!({"schema":"krds/immutable-original-unit-proof-profile@1", "base":ORIGINAL_BASE,
        "original_source":original,"execution_view":workspace,"copied_native_sources_before":before,
        "selected_original_sources_after":after,"original_blobs_verified_before_projection":true,
        "selected_proofs":["rust/api-rs","rust/functions-rs","rust/server-rs"],
        "scope":"recorded original proof and app-lift reference inputs only; current source and newer upstream profile untouched"}),
    )
}

pub fn original_unit_profile(
    source: &Path,
    workspace: &Path,
    runner: &mut Runner,
) -> Result<Value> {
    if source.canonicalize().map_err(|error| error.to_string())?
        == workspace
            .canonicalize()
            .map_err(|error| error.to_string())?
    {
        return Err("refusing to project original references over the current source".into());
    }
    let tree = runner.run(
        "exact recorded original unit Git tree",
        "git",
        &[
            "ls-tree".into(),
            "-r".into(),
            "-z".into(),
            "--full-tree".into(),
            ORIGINAL_BASE.into(),
            "--".into(),
            "api".into(),
            "functions/api".into(),
            "server.js".into(),
        ],
        source,
    )?;
    let entries = tracked(&tree.stdout.decode()?)?;
    if entries != recorded_unit_entries() {
        return Err("recorded original unit tree differs from the five immutable blobs".into());
    }
    let archive = runner.run(
        "exact recorded original unit Git archive",
        "git",
        &[
            "archive".into(),
            "--format=tar".into(),
            ORIGINAL_BASE.into(),
            "--".into(),
            "api".into(),
            "functions/api".into(),
            "server.js".into(),
        ],
        source,
    )?;
    let original = runner.out.join("recorded-original-unit-source");
    let inputs = unpack(&archive.stdout.decode()?, &entries, &original)?;
    let report = project_units(&original, workspace)?;
    files::json(
        &runner.out.join("recorded-original-unit-profile.json"),
        &json!({"passed":true,"archive_inputs":inputs,"profile":report}),
    )?;
    Ok(report)
}

pub fn git_blob(bytes: &[u8]) -> String {
    let mut hash = Sha1::new();
    hash.update(format!("blob {}\0", bytes.len()).as_bytes());
    hash.update(bytes);
    format!("{:x}", hash.finalize())
}

pub fn tracked(bytes: &[u8]) -> Result<BTreeMap<String, (u32, String)>> {
    let mut entries = BTreeMap::new();
    for entry in bytes.split(|b| *b == 0).filter(|e| !e.is_empty()) {
        let line = std::str::from_utf8(entry).map_err(|e| e.to_string())?;
        let (metadata, name) = line.split_once('\t').ok_or("invalid Git tree record")?;
        if !files::safe_relative(Path::new(name))
            || name
                .split('/')
                .any(|p| p == ".git" || p == ".env" || p.starts_with(".env."))
        {
            return Err(format!("unsafe or secret reference path: {name}"));
        }
        let fields: Vec<_> = metadata.split(' ').collect();
        if fields.len() != 3 || fields[1] != "blob" || !["100644", "100755"].contains(&fields[0]) {
            return Err(format!("unsupported Git reference entry: {metadata}"));
        }
        if fields[2].len() != 40 || !fields[2].bytes().all(|b| b.is_ascii_hexdigit()) {
            return Err("invalid Git blob ID".into());
        }
        if entries
            .insert(
                name.to_owned(),
                (
                    if fields[0] == "100755" { 0o755 } else { 0o644 },
                    fields[2].into(),
                ),
            )
            .is_some()
        {
            return Err("duplicate reference path".into());
        }
    }
    Ok(entries)
}

pub fn unpack(
    archive: &[u8],
    expected: &BTreeMap<String, (u32, String)>,
    out: &Path,
) -> Result<Value> {
    files::reserve(out)?;
    let mut seen = BTreeMap::new();
    let mut tar = tar::Archive::new(archive);
    for entry in tar.entries().map_err(|e| e.to_string())? {
        let mut entry = entry.map_err(|e| e.to_string())?;
        if entry.header().entry_type().is_pax_global_extensions() {
            let mut bytes = Vec::new();
            entry.read_to_end(&mut bytes).map_err(|e| e.to_string())?;
            if bytes != format!("52 comment={ORIGINAL_BASE}\n").as_bytes() {
                return Err("unexpected Git archive global metadata".into());
            }
            continue;
        }
        let path = entry.path().map_err(|e| e.to_string())?.into_owned();
        if !files::safe_relative(&path) {
            return Err("unsafe Git archive path".into());
        }
        if entry.header().entry_type().is_dir() {
            continue;
        }
        if !entry.header().entry_type().is_file() {
            return Err("non-file Git archive entry".into());
        }
        let name = files::p(&path)?;
        let (mode, id) = expected
            .get(&name)
            .ok_or_else(|| format!("unlisted Git archive input: {name}"))?;
        let mut bytes = Vec::new();
        entry.read_to_end(&mut bytes).map_err(|e| e.to_string())?;
        if &git_blob(&bytes) != id {
            return Err(format!("reference blob bytes differ: {name}"));
        }
        files::create(&out.join(&path), &bytes)?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            fs::set_permissions(out.join(&path), fs::Permissions::from_mode(*mode))
                .map_err(|e| e.to_string())?;
        }
        seen.insert(
            name,
            json!({"git_blob":id,"sha256":files::hash(&bytes),"bytes":bytes.len(),"git_mode":mode}),
        );
    }
    if seen.len() != expected.len() {
        return Err("Git archive omitted tracked files".into());
    }
    Ok(json!(seen))
}

pub fn run(source: &Path, runner: &mut Runner) -> Result<Value> {
    let tree = runner.run(
        "immutable original Git tree",
        "git",
        &[
            "ls-tree".into(),
            "-r".into(),
            "-z".into(),
            "--full-tree".into(),
            ORIGINAL_BASE.into(),
        ],
        source,
    )?;
    let entries = tracked(&tree.stdout.decode()?)?;
    if entries.len() != 231 {
        return Err(format!(
            "original tree must contain exactly 231 tracked files, found {}",
            entries.len()
        ));
    }
    let archive = runner.run(
        "immutable original Git archive",
        "git",
        &[
            "archive".into(),
            "--format=tar".into(),
            ORIGINAL_BASE.into(),
        ],
        source,
    )?;
    let root = runner.out.join("reference-source");
    let inputs = unpack(&archive.stdout.decode()?, &entries, &root)?;
    runner.run(
        "private reference Git index",
        "git",
        &["init".into(), "--quiet".into()],
        &root,
    )?;
    let names: Vec<u8> = entries
        .keys()
        .flat_map(|name| name.as_bytes().iter().copied().chain(std::iter::once(0)))
        .collect();
    let pathspec = runner.out.join("reference-pathspec.nul");
    files::create(&pathspec, &names)?;
    runner.run(
        "index exactly original tracked paths",
        "git",
        &[
            "add".into(),
            "--force".into(),
            format!("--pathspec-from-file={}", files::p(&pathspec)?),
            "--pathspec-file-nul".into(),
        ],
        &root,
    )?;
    let indexed = runner.run(
        "verify private tracked file view",
        "git",
        &["ls-files".into(), "-z".into()],
        &root,
    )?;
    if indexed.stdout.decode()? != names {
        return Err(
            "private reference index does not contain exactly the original 231 paths".into(),
        );
    }
    let lock = files::hash(&files::read(&root.join("package-lock.json"))?);
    runner.run(
        "pinned original Vitest dependency tree",
        "npm",
        &["ci".into(), "--no-audit".into(), "--no-fund".into()],
        &root,
    )?;
    let dependency: Value = serde_json::from_slice(&files::read(
        &root.join("node_modules/vitest/package.json"),
    )?)
    .map_err(|e| e.to_string())?;
    let expected_lock: Value =
        serde_json::from_slice(&files::read(&root.join("package-lock.json"))?)
            .map_err(|e| e.to_string())?;
    if dependency["version"] != expected_lock["packages"]["node_modules/vitest"]["version"] {
        return Err("installed Vitest version differs from original pinned lockfile".into());
    }
    let report_path = runner.out.join("reference-vitest.json");
    let result = runner.run(
        "every unchanged original reference test",
        "npm",
        &[
            "test".into(),
            "--".into(),
            "--reporter=json".into(),
            format!("--outputFile={}", files::p(&report_path)?),
        ],
        &root,
    );
    // Retain byte-comparison evidence even when an unchanged assertion fails.
    let mut changes = Vec::new();
    for (name, (_, id)) in &entries {
        if git_blob(&files::read(&root.join(name))?) != *id {
            changes.push(name.clone());
        }
    }
    let indexed_after = runner.run(
        "verify unchanged private reference index",
        "git",
        &["ls-files".into(), "-z".into()],
        &root,
    )?;
    if indexed_after.stdout.decode()? != names {
        changes.push("private Git index".into());
    }
    let tests: Value =
        serde_json::from_slice(&files::read(&report_path)?).map_err(|e| e.to_string())?;
    let passed = result.is_ok()
        && changes.is_empty()
        && tests["success"] == true
        && tests["numFailedTests"] == 0
        && tests["numTotalTests"].as_u64().is_some_and(|n| n > 0)
        && tests["numPassedTests"] == tests["numTotalTests"];
    let report = json!({"schema":"krds/pipeline-reference-tests@1","passed":passed,
        "base":ORIGINAL_BASE,"tracked_files":entries.len(),"inputs":inputs,
        "package_lock_sha256":lock,"vitest_version":dependency["version"],
        "tests":{ "total":tests["numTotalTests"],"passed":tests["numPassedTests"],"failed":tests["numFailedTests"],"describe_suites":tests["numTotalTestSuites"],"files":tests["testResults"].as_array().map(Vec::len) },
        "changed_tracked_files":changes,"vitest_report":report_path,
        "reference_only":"exact original source view; no Rust dist, downloaded docs, production env or shared Git index"});
    files::json(&runner.out.join("reference-tests.json"), &report)?;
    result?;
    if !passed {
        return Err("original reference suite failed or changed a tracked original blob".into());
    }
    Ok(report)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{
        path::PathBuf,
        process::Command,
        sync::atomic::{AtomicUsize, Ordering},
    };

    static NEXT: AtomicUsize = AtomicUsize::new(0);

    struct Fixture {
        root: PathBuf,
        original: PathBuf,
        workspace: PathBuf,
        current: PathBuf,
    }

    impl Fixture {
        fn new() -> Self {
            let root = std::env::temp_dir().join(format!(
                "krds-original-unit-profile-{}-{}",
                std::process::id(),
                NEXT.fetch_add(1, Ordering::Relaxed)
            ));
            std::fs::create_dir(&root).unwrap();
            let original = root.join("original");
            let workspace = root.join("workspace");
            std::fs::create_dir(&original).unwrap();
            std::fs::create_dir(&workspace).unwrap();
            let current = Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("../..")
                .canonicalize()
                .unwrap();
            for (name, blob) in RECORDED_UNIT_BLOBS {
                let output = Command::new("git")
                    .args(["show", &format!("{ORIGINAL_BASE}:{name}")])
                    .env("GIT_OPTIONAL_LOCKS", "0")
                    .current_dir(&current)
                    .output()
                    .unwrap();
                assert!(output.status.success());
                assert_eq!(git_blob(&output.stdout), *blob);
                let path = original.join(name);
                std::fs::create_dir_all(path.parent().unwrap()).unwrap();
                std::fs::write(path, output.stdout).unwrap();
                let path = workspace.join(name);
                std::fs::create_dir_all(path.parent().unwrap()).unwrap();
                if current.join(name).exists() {
                    std::fs::copy(current.join(name), path).unwrap();
                }
            }
            Self {
                root,
                original,
                workspace,
                current,
            }
        }

        fn sources(root: &Path) -> BTreeMap<String, Option<Vec<u8>>> {
            RECORDED_UNIT_BLOBS
                .iter()
                .map(|(name, _)| ((*name).into(), std::fs::read(root.join(name)).ok()))
                .collect()
        }
    }

    impl Drop for Fixture {
        fn drop(&mut self) {
            std::fs::remove_dir_all(&self.root).unwrap();
        }
    }

    #[test]
    fn original_unit_profile_uses_real_frozen_blobs_and_preserves_current_sources() {
        let fixture = Fixture::new();
        let before = Fixture::sources(&fixture.current);
        let mut runner = Runner::new(&fixture.root.join("commands"), None).unwrap();
        let report =
            original_unit_profile(&fixture.current, &fixture.workspace, &mut runner).unwrap();
        assert_eq!(report["base"], ORIGINAL_BASE);
        for (name, blob) in RECORDED_UNIT_BLOBS {
            assert_eq!(
                git_blob(&files::read(&fixture.workspace.join(name)).unwrap()),
                *blob
            );
        }
        assert_eq!(Fixture::sources(&fixture.current), before);
        assert_eq!(
            Fixture::sources(&fixture.original),
            Fixture::sources(&fixture.workspace)
        );
    }

    #[test]
    fn one_changed_original_blob_refuses_before_any_execution_input_is_replaced() {
        let fixture = Fixture::new();
        let before = Fixture::sources(&fixture.workspace);
        std::fs::write(fixture.original.join("server.js"), "changed original").unwrap();
        assert!(
            project_units(&fixture.original, &fixture.workspace)
                .unwrap_err()
                .contains("recorded original unit input changed: server.js")
        );
        assert_eq!(Fixture::sources(&fixture.workspace), before);
    }
}
