//! Run the complete original suite against exact Git blobs in a private view.
use crate::{ORIGINAL_BASE, Result, files, runner::Runner};
use serde_json::{Value, json};
use sha1::{Digest, Sha1};
#[cfg(unix)]
use std::fs;
use std::{collections::BTreeMap, io::Read, path::Path};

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
