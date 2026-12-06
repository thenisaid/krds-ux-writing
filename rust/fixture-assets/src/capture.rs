use crate::{
    Entry, Kind, Manifest, Object, Result, SCHEMA,
    manifest::{MAX_BYTES, os_bytes, relative},
    sha256,
    staging::{mode, parent, read_file, root_dir},
};
use base64::{Engine, engine::general_purpose::STANDARD};
use cap_fs_ext::DirExt;
use cap_std::fs::Dir;
use flate2::{Compression, GzBuilder};
use serde::{Deserialize, Serialize};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    io::Write,
    path::{Path, PathBuf},
};

#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Selection {
    pub files: Vec<String>,
    pub trees: Vec<String>,
}

/// Capture only an explicit selection into a newly created bundle directory.
/// Source files and original recordings are never rewritten.
pub fn capture(source: &Path, output: &Path, selection: &Selection) -> Result<Manifest> {
    let root = root_dir(source)?;
    let mut selected = BTreeSet::<PathBuf>::new();
    for name in &selection.files {
        let path = relative(name.as_bytes())?;
        selected.insert(path);
    }
    for name in &selection.trees {
        let path = relative(name.as_bytes())?;
        selected.insert(path.clone());
        select_tree(&root, &path, &mut selected)?;
    }
    for path in selected.clone() {
        let mut ancestor = path.parent();
        while let Some(p) = ancestor.filter(|p| !p.as_os_str().is_empty()) {
            selected.insert(p.to_owned());
            ancestor = p.parent();
        }
    }
    let mut manifest = Manifest {
        schema: SCHEMA.into(),
        origin_platform: std::env::consts::OS.into(),
        entries: Vec::new(),
        closed_trees: selection
            .trees
            .iter()
            .map(|s| STANDARD.encode(s.as_bytes()))
            .collect(),
        objects: BTreeMap::new(),
    };
    let mut objects = BTreeMap::new();
    for path in selected {
        let directory = parent(&root, &path).map_err(|e| e.to_string())?;
        let name = path.file_name().ok_or("capture name missing")?;
        let meta = directory
            .symlink_metadata(name)
            .map_err(|e| e.to_string())?;
        let bytes = os_bytes(path.as_os_str())?;
        let mut entry = Entry {
            path_base64: STANDARD.encode(&bytes),
            path_utf8: String::from_utf8(bytes).ok(),
            kind: Kind::Directory,
            mode: mode(&meta),
            bytes: None,
            sha256: None,
            target_base64: None,
        };
        if meta.is_symlink() {
            let target = os_bytes(
                directory
                    .read_link_contents(name)
                    .map_err(|e| e.to_string())?
                    .as_os_str(),
            )?;
            entry.kind = Kind::Symlink;
            entry.bytes = Some(target.len() as u64);
            entry.sha256 = Some(sha256(&target));
            entry.target_base64 = Some(STANDARD.encode(target));
        } else if meta.is_file() {
            let raw = read_file(&directory, Path::new(name), MAX_BYTES)?;
            let digest = sha256(&raw);
            entry.kind = Kind::File;
            entry.bytes = Some(raw.len() as u64);
            entry.sha256 = Some(digest.clone());
            if let std::collections::btree_map::Entry::Vacant(slot) = objects.entry(digest) {
                let mut encoder = GzBuilder::new()
                    .mtime(0)
                    .operating_system(255)
                    .write(Vec::new(), Compression::new(9));
                encoder.write_all(&raw).map_err(|e| e.to_string())?;
                let compressed = encoder.finish().map_err(|e| e.to_string())?;
                manifest.objects.insert(
                    slot.key().clone(),
                    Object {
                        bytes: raw.len() as u64,
                        gzip_bytes: compressed.len() as u64,
                        gzip_sha256: sha256(&compressed),
                    },
                );
                slot.insert(compressed);
            }
        } else if !meta.is_dir() {
            return Err("special fixture file refused".into());
        }
        manifest.entries.push(entry);
    }
    manifest.validate()?;
    let bytes = serde_json::to_vec_pretty(&manifest).map_err(|e| e.to_string())?;
    let bytes = [bytes, b"\n".to_vec()].concat();
    // A sealed manifest plus content-addressed gzip data is the committed representation.
    fs::create_dir(output).map_err(|e| format!("new archive output: {e}"))?;
    fs::create_dir(output.join("objects")).map_err(|e| e.to_string())?;
    for (digest, compressed) in objects {
        fs::write(
            output.join("objects").join(format!("{digest}.gz")),
            compressed,
        )
        .map_err(|e| e.to_string())?;
    }
    fs::write(
        output.join("manifest.sha256"),
        format!("{}\n", sha256(&bytes)),
    )
    .map_err(|e| e.to_string())?;
    fs::write(output.join("manifest.json"), &bytes).map_err(|e| e.to_string())?;
    Ok(manifest)
}

fn select_tree(root: &Dir, path: &Path, selected: &mut BTreeSet<PathBuf>) -> Result<()> {
    let directory = parent(root, path)
        .map_err(|e| e.to_string())?
        .open_dir_nofollow(path.file_name().ok_or("capture tree name missing")?)
        .map_err(|e| e.to_string())?;
    for item in directory.entries().map_err(|e| e.to_string())? {
        let item = item.map_err(|e| e.to_string())?;
        let child = path.join(item.file_name());
        selected.insert(child.clone());
        if item.file_type().map_err(|e| e.to_string())?.is_dir() {
            select_tree(root, &child, selected)?;
        }
    }
    Ok(())
}
