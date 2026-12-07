//! Reconstruct verification-only filesystem data without following its links.
use crate::{Result, files};
use base64::{Engine, engine::general_purpose::STANDARD};
use serde_json::{Value, json};
use std::{collections::BTreeMap, fs, path::Path};

pub fn restore(seed: &Value, root: &Path) -> Result<()> {
    let rows = seed.as_array().ok_or("fixture seed is not an array")?;
    let mut paths = BTreeMap::new();
    for row in rows {
        let path = Path::new(row[0].as_str().ok_or("fixture seed omitted path")?);
        if !files::safe_relative(path) {
            return Err("unsafe fixture seed path".into());
        }
        let kind = row[1]
            .as_str()
            .filter(|kind| ["directory", "file", "symlink"].contains(kind))
            .ok_or("unknown fixture seed entry type")?;
        if paths.insert(path, kind).is_some() {
            return Err("duplicate fixture seed path".into());
        }
    }
    for path in paths.keys() {
        let mut parent = path.parent();
        while let Some(at) = parent {
            if paths.get(at).is_some_and(|kind| *kind != "directory") {
                return Err(
                    "fixture seed parent is not a directory; refusing link traversal".into(),
                );
            }
            parent = at.parent();
        }
    }
    files::reserve(root)?;
    for row in rows {
        let name = row[0].as_str().ok_or("fixture seed omitted path")?;
        if !files::safe_relative(Path::new(name)) {
            return Err("unsafe fixture seed path".into());
        }
        let path = root.join(name);
        let mut parent = path.parent();
        while let Some(at) = parent.filter(|at| at.starts_with(root)) {
            match fs::symlink_metadata(at) {
                Ok(meta) if meta.file_type().is_symlink() || !meta.is_dir() => {
                    return Err("fixture write refuses an existing non-directory parent".into());
                }
                Ok(_) => {}
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
                Err(error) => return Err(error.to_string()),
            }
            parent = at.parent();
        }
        match row[1].as_str() {
            Some("directory") => {
                fs::create_dir_all(&path).map_err(|e| e.to_string())?;
            }
            Some("file") => files::create(
                &path,
                &STANDARD
                    .decode(row[2].as_str().ok_or("fixture seed omitted bytes")?)
                    .map_err(|e| e.to_string())?,
            )?,
            Some("symlink") => {
                let target = row[2].as_str().ok_or("fixture seed omitted link target")?;
                if Path::new(target).is_absolute() {
                    return Err("absolute fixture link refused".into());
                }
                fs::create_dir_all(path.parent().ok_or("fixture link parent missing")?)
                    .map_err(|e| e.to_string())?;
                #[cfg(unix)]
                std::os::unix::fs::symlink(target, &path).map_err(|e| e.to_string())?;
                #[cfg(not(unix))]
                return Err("recorded Unix symlinks require a Unix verification host".into());
            }
            _ => return Err("unknown fixture seed entry type".into()),
        }
    }
    Ok(())
}

pub fn snapshot(root: &Path) -> Result<Value> {
    fn walk(root: &Path, at: &Path, result: &mut Vec<Value>) -> Result<()> {
        let mut entries = fs::read_dir(at)
            .map_err(|e| e.to_string())?
            .collect::<std::result::Result<Vec<_>, _>>()
            .map_err(|e| e.to_string())?;
        entries.sort_by_key(|e| e.file_name());
        for entry in entries {
            let path = entry.path();
            let name =
                files::p(path.strip_prefix(root).map_err(|e| e.to_string())?)?.replace('\\', "/");
            let metadata = fs::symlink_metadata(&path).map_err(|e| e.to_string())?;
            if metadata.file_type().is_symlink() {
                result.push(json!([
                    name,
                    "symlink",
                    files::p(&fs::read_link(&path).map_err(|e| e.to_string())?)?
                ]));
            } else if metadata.is_dir() {
                result.push(json!([name, "directory"]));
                walk(root, &path, result)?;
            } else if metadata.is_file() {
                result.push(json!([name, "file", files::hash(&files::read(&path)?)]));
            } else {
                return Err("special fixture entry refused".into());
            }
        }
        Ok(())
    }
    let mut rows = Vec::new();
    walk(root, root, &mut rows)?;
    Ok(json!(rows))
}

/// Measure all membership/types/bytes and emit only the fixture inventory in
/// the immutable recording's saved order. Process output is never reordered.
pub fn ordered_snapshot(root: &Path, expected: &Value) -> Result<Value> {
    let actual = snapshot(root)?;
    let mut inventory = std::collections::BTreeMap::new();
    for row in actual
        .as_array()
        .ok_or("computed fixture inventory is missing")?
    {
        let name = row[0].as_str().ok_or("computed fixture path is missing")?;
        if inventory.insert(name.to_owned(), row.clone()).is_some() {
            return Err("duplicate computed fixture path".into());
        }
    }
    let mut rows = Vec::new();
    for row in expected
        .as_array()
        .ok_or("recorded fixture inventory is missing")?
    {
        let name = row[0].as_str().ok_or("recorded fixture path is missing")?;
        rows.push(
            inventory
                .remove(name)
                .ok_or_else(|| format!("recorded fixture path is missing: {name}"))?,
        );
    }
    if !inventory.is_empty() {
        return Err("unlisted fixture paths".into());
    }
    Ok(json!(rows))
}
