//! Restore the exact upstream Git archive before freezing validation inputs.
use crate::{Result, files};
use serde_json::{Value, json};
use sha1::{Digest, Sha1};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    io::Read,
    path::Path,
};

pub const VERSION: &str = "rust/upstream-reference/fd64901";
pub const SOURCE: &str = "rust/upstream-reference/fd64901/source";
pub const ARCHIVE: &str = "rust/upstream-reference/fd64901/source.tar.asset";
pub const MANIFEST: &str = "rust/upstream-reference/fd64901/source-manifest.json";
const COMMIT: &str = "fd6490132f27a103f29da14e9f5c610231de6669";
const ARCHIVE_SHA256: &str = "22f92ee81b37ba30f4ff3260fc43f850a001c69bb91f6ea8845bf9d82cefafb7";
const MANIFEST_SHA256: &str = "90c6c328b42ce2723922dd90d920aa21786a25f4c38c570ed7134e7b54f6a696";

fn ordinary_directory(path: &Path) -> Result<()> {
    let metadata = fs::symlink_metadata(path).map_err(|error| error.to_string())?;
    if !metadata.is_dir() || metadata.file_type().is_symlink() {
        return Err(format!(
            "upstream directory is not ordinary: {}",
            path.display()
        ));
    }
    Ok(())
}

fn regular(path: &Path) -> Result<Vec<u8>> {
    let metadata = fs::symlink_metadata(path).map_err(|error| error.to_string())?;
    if !metadata.is_file() || metadata.file_type().is_symlink() {
        return Err(format!("upstream file is not ordinary: {}", path.display()));
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        if metadata.nlink() != 1 {
            return Err(format!("upstream hard link refused: {}", path.display()));
        }
    }
    files::read(path)
}

fn pinned(path: &Path, length: usize, hash: &str) -> Result<Vec<u8>> {
    let raw = regular(path)?;
    if raw.len() != length || files::hash(&raw) != hash || files::mode(path)? != 0o644 {
        return Err(format!(
            "immutable upstream input changed: {}",
            path.display()
        ));
    }
    Ok(raw)
}

fn blob(raw: &[u8]) -> String {
    let mut digest = Sha1::new();
    digest.update(format!("blob {}\0", raw.len()).as_bytes());
    digest.update(raw);
    format!("{:x}", digest.finalize())
}

fn file_row(raw: &[u8], mode: u32) -> Value {
    json!({"bytes":raw.len(),"sha256":files::hash(raw),"mode":mode,
        "git_blob":blob(raw),"git_mode":0o100000 | mode})
}

fn directories(rows: &BTreeMap<String, Value>) -> Result<BTreeSet<String>> {
    let mut directories = BTreeSet::new();
    for relative in rows.keys() {
        if !files::safe_relative(Path::new(relative))
            || relative.contains('\\')
            || relative
                .split('/')
                .any(|part| matches!(part, "" | "." | ".."))
        {
            return Err(format!("unsafe upstream archive path: {relative}"));
        }
        let mut parent = Path::new(relative).parent();
        while let Some(path) = parent.filter(|path| !path.as_os_str().is_empty()) {
            directories.insert(files::p(path)?.replace('\\', "/"));
            parent = path.parent();
        }
    }
    Ok(directories)
}

fn archive_files(raw: &[u8], rows: &BTreeMap<String, Value>) -> Result<BTreeMap<String, Vec<u8>>> {
    let expected_directories = directories(rows)?;
    let mut actual_directories = BTreeSet::new();
    let mut originals = BTreeMap::new();
    let mut archive = tar::Archive::new(raw);
    for entry in archive.entries().map_err(|error| error.to_string())? {
        let mut entry = entry.map_err(|error| error.to_string())?;
        let kind = entry.header().entry_type();
        if kind == tar::EntryType::XGlobalHeader {
            let mut comment = String::new();
            entry
                .read_to_string(&mut comment)
                .map_err(|error| error.to_string())?;
            if comment != format!("52 comment={COMMIT}\n") {
                return Err("upstream Git archive commit comment changed".into());
            }
            continue;
        }
        let path = String::from_utf8(entry.path_bytes().into_owned())
            .map_err(|error| error.to_string())?;
        if kind.is_dir() {
            let directory = path.strip_suffix('/').unwrap_or(&path);
            if !expected_directories.contains(directory)
                || !actual_directories.insert(directory.to_owned())
            {
                return Err(format!(
                    "unexpected or duplicate upstream archive directory: {path}"
                ));
            }
            continue;
        }
        if !kind.is_file() || !rows.contains_key(&path) || originals.contains_key(&path) {
            return Err(format!(
                "unexpected, duplicate or nonregular upstream archive entry: {path}"
            ));
        }
        let mode = entry.header().mode().map_err(|error| error.to_string())?;
        let mut bytes = Vec::new();
        entry
            .read_to_end(&mut bytes)
            .map_err(|error| error.to_string())?;
        if file_row(&bytes, mode) != rows[&path] {
            return Err(format!("upstream archive blob or mode changed: {path}"));
        }
        originals.insert(path, bytes);
    }
    if originals.len() != 232 || actual_directories != expected_directories {
        return Err("complete 232-blob upstream archive and directory inventory required".into());
    }
    Ok(originals)
}

fn verify_tree(root: &Path, rows: &BTreeMap<String, Value>) -> Result<()> {
    fn visit(
        root: &Path,
        directory: &Path,
        allowed: &BTreeSet<String>,
        found: &mut BTreeSet<String>,
    ) -> Result<()> {
        ordinary_directory(directory)?;
        for entry in fs::read_dir(directory).map_err(|error| error.to_string())? {
            let path = entry.map_err(|error| error.to_string())?.path();
            let metadata = fs::symlink_metadata(&path).map_err(|error| error.to_string())?;
            if metadata.is_dir() && !metadata.file_type().is_symlink() {
                let relative =
                    files::p(path.strip_prefix(root).map_err(|error| error.to_string())?)?
                        .replace('\\', "/");
                if !allowed.contains(&relative) || !found.insert(relative.clone()) {
                    return Err(format!("unexpected upstream source directory: {relative}"));
                }
                visit(root, &path, allowed, found)?;
            } else {
                regular(&path)?;
            }
        }
        Ok(())
    }
    let allowed = directories(rows)?;
    let mut found = BTreeSet::new();
    visit(root, root, &allowed, &mut found)?;
    let actual = files::tree(root)?;
    if actual.keys().ne(rows.keys()) || found != allowed {
        return Err("existing upstream source inventory differs; no files were replaced".into());
    }
    for (relative, expected) in rows {
        let raw = regular(&root.join(relative))?;
        let mode = if cfg!(unix) {
            files::mode(&root.join(relative))?
        } else {
            expected["mode"]
                .as_u64()
                .ok_or("missing original Git mode")? as u32
        };
        if file_row(&raw, mode) != *expected {
            return Err(format!(
                "existing upstream source blob or mode differs: {relative}; preserved"
            ));
        }
    }
    Ok(())
}

fn restore(source: &Path) -> Result<Value> {
    let version = source.join(VERSION);
    if fs::symlink_metadata(&version)
        .is_err_and(|error| error.kind() == std::io::ErrorKind::NotFound)
    {
        return Ok(json!({"present":false,"materialized":false}));
    }
    ordinary_directory(source)?;
    for relative in ["rust", "rust/upstream-reference", VERSION] {
        ordinary_directory(&source.join(relative))?;
    }
    // Both fixed seals and the complete archive are checked before creating the source.
    let manifest = pinned(&source.join(MANIFEST), 59_752, MANIFEST_SHA256)?;
    let archive = pinned(&source.join(ARCHIVE), 9_103_360, ARCHIVE_SHA256)?;
    let manifest: Value = serde_json::from_slice(&manifest).map_err(|error| error.to_string())?;
    let rows: BTreeMap<String, Value> =
        serde_json::from_value(manifest["all_upstream_tracked_files"].clone())
            .map_err(|error| error.to_string())?;
    if manifest["upstream"] != COMMIT || manifest["files"] != 232 || rows.len() != 232 {
        return Err("upstream archive requires its unchanged original manifest".into());
    }
    let originals = archive_files(&archive, &rows)?;
    let root = source.join(SOURCE);
    let materialized = match fs::symlink_metadata(&root) {
        Ok(_) => false,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            fs::create_dir(&root).map_err(|error| error.to_string())?;
            for relative in directories(&rows)? {
                fs::create_dir(root.join(relative)).map_err(|error| error.to_string())?;
            }
            for (relative, raw) in &originals {
                let destination = root.join(relative);
                files::create(&destination, raw)?;
                #[cfg(unix)]
                {
                    use std::os::unix::fs::PermissionsExt;
                    let mode = rows[relative]["mode"]
                        .as_u64()
                        .ok_or("missing original mode")? as u32;
                    fs::set_permissions(destination, fs::Permissions::from_mode(mode))
                        .map_err(|error| error.to_string())?;
                }
            }
            true
        }
        Err(error) => return Err(error.to_string()),
    };
    verify_tree(&root, &rows)?;
    // Recheck the immutable package after any materialization, before the caller's freeze.
    pinned(&source.join(MANIFEST), 59_752, MANIFEST_SHA256)?;
    pinned(&source.join(ARCHIVE), 9_103_360, ARCHIVE_SHA256)?;
    Ok(
        json!({"present":true,"materialized":materialized,"files":rows,
        "archive":{"path":ARCHIVE,"bytes":9_103_360,"sha256":ARCHIVE_SHA256,"mode":0o644},
        "manifest":{"path":MANIFEST,"bytes":59_752,"sha256":MANIFEST_SHA256,"mode":0o644},
        "native_unix_modes_verified":cfg!(unix),"all_original_git_modes_verified":true,
        "upstream":COMMIT,"source_root":SOURCE,"existing_source_never_replaced":true}),
    )
}

pub fn materialize(source: &Path, receipt_out: &Path) -> Result<Value> {
    let result = restore(source);
    files::json(
        &receipt_out.join("upstream-source-materialization.json"),
        &json!({"schema":"krds/immutable-upstream-materialization@1","source":source,
            "passed":result.is_ok(),"result":result.as_ref().ok(),"error":result.as_ref().err()}),
    )?;
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fixture() -> tempfile::TempDir {
        let root = tempfile::tempdir().unwrap();
        let version = root.path().join(VERSION);
        fs::create_dir_all(&version).unwrap();
        let actual = Path::new(env!("CARGO_MANIFEST_DIR")).join("../upstream-reference/fd64901");
        files::copy(&actual.join("source.tar.asset"), &root.path().join(ARCHIVE)).unwrap();
        files::copy(
            &actual.join("source-manifest.json"),
            &root.path().join(MANIFEST),
        )
        .unwrap();
        root
    }

    #[test]
    fn archive_only_source_is_exact_and_existing_source_is_read_only() {
        let root = fixture();
        let result = restore(root.path()).unwrap();
        assert_eq!(result["materialized"], true);
        let before = files::tree(&root.path().join(SOURCE)).unwrap();
        assert_eq!(before.len(), 232);
        assert_eq!(restore(root.path()).unwrap()["materialized"], false);
        assert_eq!(files::tree(&root.path().join(SOURCE)).unwrap(), before);
        assert!(before.contains_key("tests/vercel-deployment-config.test.js"));
        assert!(before.contains_key("vercel.json"));
    }

    #[test]
    fn tampered_archive_and_manifest_refuse_before_creating_original_source() {
        for relative in [ARCHIVE, MANIFEST] {
            let root = fixture();
            let path = root.path().join(relative);
            let mut raw = files::read(&path).unwrap();
            raw[100] ^= 1;
            fs::write(&path, &raw).unwrap();
            assert!(restore(root.path()).is_err());
            assert!(!root.path().join(SOURCE).exists());
            assert_eq!(files::read(&path).unwrap(), raw);
        }
    }

    #[test]
    fn existing_partial_changed_and_extra_inputs_are_preserved_and_refused() {
        let root = fixture();
        fs::create_dir(root.path().join(SOURCE)).unwrap();
        assert!(restore(root.path()).is_err());
        assert_eq!(fs::read_dir(root.path().join(SOURCE)).unwrap().count(), 0);
        let root = fixture();
        restore(root.path()).unwrap();
        let changed = root.path().join(SOURCE).join("package.json");
        fs::write(&changed, b"altered original").unwrap();
        assert!(restore(root.path()).is_err());
        assert_eq!(files::read(&changed).unwrap(), b"altered original");
        let root = fixture();
        restore(root.path()).unwrap();
        fs::create_dir(root.path().join(SOURCE).join("extra-empty-directory")).unwrap();
        assert!(restore(root.path()).is_err());
        assert!(
            root.path()
                .join(SOURCE)
                .join("extra-empty-directory")
                .is_dir()
        );
    }

    #[cfg(unix)]
    #[test]
    fn mode_and_alias_drift_refuse_without_changing_inputs() {
        use std::os::unix::fs::{PermissionsExt, symlink};
        let root = fixture();
        let archive = root.path().join(ARCHIVE);
        fs::set_permissions(&archive, fs::Permissions::from_mode(0o755)).unwrap();
        assert!(restore(root.path()).is_err());
        assert!(!root.path().join(SOURCE).exists());
        assert_eq!(files::mode(&archive).unwrap(), 0o755);
        let root = fixture();
        restore(root.path()).unwrap();
        let original = root.path().join(SOURCE).join("package.json");
        fs::set_permissions(&original, fs::Permissions::from_mode(0o755)).unwrap();
        assert!(restore(root.path()).is_err());
        assert_eq!(files::mode(&original).unwrap(), 0o755);
        let root = fixture();
        let outside = root.path().join("unowned");
        fs::create_dir(&outside).unwrap();
        symlink(&outside, root.path().join(SOURCE)).unwrap();
        assert!(restore(root.path()).is_err());
        assert_eq!(fs::read_dir(outside).unwrap().count(), 0);
    }
}
