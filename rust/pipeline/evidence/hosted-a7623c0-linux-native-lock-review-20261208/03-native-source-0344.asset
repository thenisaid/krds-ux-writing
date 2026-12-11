use crate::Result;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::fs;
use std::io::Write;
use std::path::{Component, Path, PathBuf};

pub fn hash(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

pub fn read(path: &Path) -> Result<Vec<u8>> {
    fs::read(path).map_err(|e| format!("{}: {e}", path.display()))
}

pub fn text(path: &Path) -> Result<String> {
    String::from_utf8(read(path)?).map_err(|e| format!("{}: {e}", path.display()))
}

pub fn p(path: &Path) -> Result<String> {
    path.to_str()
        .map(str::to_owned)
        .ok_or_else(|| format!("non-UTF-8 tool argument path: {}", path.display()))
}

// Git and PowerShell accept ordinary drive/UNC spelling for native paths.
// Keep every suffix unit; this is namespace syntax conversion, not decoding.
pub(crate) fn external_path_argument(path: &Path) -> std::ffi::OsString {
    #[cfg(windows)]
    {
        use std::os::windows::ffi::{OsStrExt, OsStringExt};
        let units = path.as_os_str().encode_wide().collect::<Vec<_>>();
        std::ffi::OsString::from_wide(&windows_tool_path_units(&units))
    }
    #[cfg(not(windows))]
    {
        path.as_os_str().to_owned()
    }
}

#[cfg(any(windows, test))]
pub(crate) fn windows_tool_path_units(path: &[u16]) -> Vec<u16> {
    let Some(rest) = path.strip_prefix(&[0x005c, 0x005c, 0x003f, 0x005c]) else {
        return path.to_vec();
    };
    if rest.len() >= 3
        && matches!(rest[0], 0x0041..=0x005a | 0x0061..=0x007a)
        && rest[1] == u16::from(b':')
        && rest[2] == u16::from(b'\\')
    {
        return rest.to_vec();
    }
    if rest.len() >= 4
        && rest[3] == u16::from(b'\\')
        && rest[..3].iter().zip(b"unc").all(|(actual, expected)| {
            *actual == u16::from(*expected) || *actual == u16::from(expected.to_ascii_uppercase())
        })
    {
        let mut argument = vec![u16::from(b'\\'); 2];
        argument.extend_from_slice(&rest[4..]);
        return argument;
    }
    path.to_vec()
}

pub fn create(path: &Path, bytes: &[u8]) -> Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let mut file = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path)
        .map_err(|e| format!("refusing output collision at {}: {e}", path.display()))?;
    file.write_all(bytes).map_err(|e| e.to_string())
}

pub fn json(path: &Path, value: &Value) -> Result<()> {
    let mut bytes = serde_json::to_vec_pretty(value).map_err(|e| e.to_string())?;
    bytes.push(b'\n');
    create(path, &bytes)
}

pub fn reserve(path: &Path) -> Result<PathBuf> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    fs::create_dir(path)
        .map_err(|e| format!("refusing output collision at {}: {e}", path.display()))?;
    fs::canonicalize(path).map_err(|e| e.to_string())
}

pub fn safe_relative(path: &Path) -> bool {
    !path.as_os_str().is_empty() && path.components().all(|c| matches!(c, Component::Normal(_)))
}

pub fn mode(path: &Path) -> Result<u32> {
    let metadata = fs::metadata(path).map_err(|e| e.to_string())?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        Ok(metadata.permissions().mode() & 0o777)
    }
    #[cfg(not(unix))]
    {
        Ok(if metadata.permissions().readonly() {
            0o444
        } else {
            0o644
        })
    }
}

pub fn copy(source: &Path, destination: &Path) -> Result<()> {
    let metadata = fs::symlink_metadata(source).map_err(|e| e.to_string())?;
    if !metadata.is_file() || metadata.file_type().is_symlink() {
        return Err(format!(
            "only ordinary input files are accepted: {}",
            source.display()
        ));
    }
    create(destination, &read(source)?)?;
    fs::set_permissions(destination, metadata.permissions()).map_err(|e| e.to_string())
}

pub fn tree(root: &Path) -> Result<BTreeMap<String, Value>> {
    let mut rows = BTreeMap::new();
    visit(root, root, &mut rows)?;
    Ok(rows)
}

fn visit(root: &Path, directory: &Path, rows: &mut BTreeMap<String, Value>) -> Result<()> {
    let mut entries = fs::read_dir(directory)
        .map_err(|e| e.to_string())?
        .collect::<std::result::Result<Vec<_>, _>>()
        .map_err(|e| e.to_string())?;
    entries.sort_by_key(|e| e.file_name());
    for entry in entries {
        let path = entry.path();
        let relative = path.strip_prefix(root).map_err(|e| e.to_string())?;
        if !safe_relative(relative) {
            return Err(format!("unsafe relative input: {}", relative.display()));
        }
        let metadata = fs::symlink_metadata(&path).map_err(|e| e.to_string())?;
        if metadata.file_type().is_symlink() {
            return Err(format!("symlink input refused: {}", path.display()));
        }
        if metadata.is_dir() {
            visit(root, &path, rows)?;
        } else if metadata.is_file() {
            let bytes = read(&path)?;
            rows.insert(
                p(relative)?.replace('\\', "/"),
                json!({
                    "bytes":bytes.len(), "sha256":hash(&bytes), "mode":mode(&path)?
                }),
            );
        } else {
            return Err(format!("special input file refused: {}", path.display()));
        }
    }
    Ok(())
}

pub fn copy_tree(source: &Path, destination: &Path) -> Result<()> {
    fs::create_dir(destination).map_err(|e| e.to_string())?;
    for relative in tree(source)?.keys() {
        copy(&source.join(relative), &destination.join(relative))?;
    }
    Ok(())
}

pub fn anchor(path: &Path) -> Result<String> {
    let value = text(path)?;
    let digest = value.strip_suffix('\n').unwrap_or(&value);
    if digest.len() != 64
        || !digest
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
    {
        return Err(format!("invalid SHA-256 anchor: {}", path.display()));
    }
    Ok(digest.to_owned())
}

pub fn archive(source: &Path, output: &Path) -> Result<Value> {
    let source = fs::canonicalize(source).map_err(|e| e.to_string())?;
    let parent = output.parent().ok_or("archive output has no parent")?;
    if future_path(parent)?.starts_with(&source) {
        return Err("archive output must be outside its source tree".into());
    }
    fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    let base = source.file_name().ok_or("archive source has no basename")?;
    let rows = tree(&source)?;
    let file = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(output)
        .map_err(|e| e.to_string())?;
    let gzip = flate2::write::GzEncoder::new(file, flate2::Compression::default());
    let mut tar = tar::Builder::new(gzip);
    for (relative, row) in &rows {
        let bytes = read(&source.join(relative))?;
        let mut header = tar::Header::new_gnu();
        header.set_size(bytes.len() as u64);
        header.set_mode(row["mode"].as_u64().ok_or("missing file mode")? as u32);
        header.set_mtime(0);
        header.set_uid(0);
        header.set_gid(0);
        header.set_entry_type(tar::EntryType::Regular);
        header.set_cksum();
        tar.append_data(
            &mut header,
            Path::new(base).join(relative),
            bytes.as_slice(),
        )
        .map_err(|e| e.to_string())?;
    }
    tar.into_inner()
        .map_err(|e| e.to_string())?
        .finish()
        .map_err(|e| e.to_string())?;
    let bytes = read(output)?;
    let report = json!({
        "source":source, "archive":output, "bytes":bytes.len(),
        "sha256":hash(&bytes), "files":rows,
        "format":"tar.gz; sorted entries, mtime 0, original Unix executable modes"
    });
    json(&output.with_extension("gz.json"), &report)?;
    Ok(report)
}

pub fn future_path(path: &Path) -> Result<PathBuf> {
    let absolute = if path.is_absolute() {
        path.to_owned()
    } else {
        std::env::current_dir()
            .map_err(|e| e.to_string())?
            .join(path)
    };
    let mut normalized = PathBuf::new();
    for component in absolute.components() {
        match component {
            Component::CurDir => {}
            Component::ParentDir => {
                if !normalized.pop() {
                    return Err("output path escapes filesystem root".into());
                }
            }
            _ => normalized.push(component.as_os_str()),
        }
    }
    let mut existing = normalized.as_path();
    while !existing.exists() {
        existing = existing
            .parent()
            .ok_or("output path has no existing ancestor")?;
    }
    Ok(fs::canonicalize(existing).map_err(|e| e.to_string())?.join(
        normalized
            .strip_prefix(existing)
            .map_err(|e| e.to_string())?,
    ))
}
