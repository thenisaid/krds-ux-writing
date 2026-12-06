use crate::{
    Kind, Manifest, Result,
    manifest::{decode, from_bytes, os_bytes, relative},
    sha256,
};
use cap_fs_ext::{DirExt, FollowSymlinks, OpenOptionsFollowExt};
#[cfg(unix)]
use cap_std::fs::PermissionsExt;
use cap_std::{
    ambient_authority,
    fs::{Dir, Metadata, OpenOptions, Permissions},
};
use flate2::bufread::GzDecoder;
use serde::{Deserialize, Serialize};
use std::{
    collections::{BTreeMap, BTreeSet},
    io::{self, Read, Write},
    path::{Path, PathBuf},
};

#[derive(Clone)]
pub struct Archive<'a> {
    manifest: Manifest,
    digest: String,
    objects: BTreeMap<&'a str, &'a [u8]>,
}

#[derive(Debug, Serialize)]
pub struct Verification {
    pub schema: &'static str,
    pub manifest_sha256: String,
    pub entries: usize,
    pub files: usize,
    pub directories: usize,
    pub symlinks: usize,
    pub raw_bytes: u64,
    pub exact_bytes_and_paths: bool,
    pub exact_file_directory_modes: bool,
    pub exact_symlink_modes: bool,
    pub symlink_mode_limitations: Vec<ModeLimitation>,
}

#[derive(Debug, Serialize)]
pub struct ModeLimitation {
    pub path_base64: String,
    pub source_mode: u32,
    pub actual_mode: u32,
    pub reason: &'static str,
}

pub(crate) fn root_dir(root: &Path) -> Result<Dir> {
    let metadata = std::fs::symlink_metadata(root).map_err(|e| format!("output root: {e}"))?;
    if !metadata.is_dir() || metadata.is_symlink() {
        return Err("root must be an existing real directory".into());
    }
    let canonical = std::fs::canonicalize(root).map_err(|e| e.to_string())?;
    if let (Some(p), Some(name)) = (canonical.parent(), canonical.file_name()) {
        Dir::open_ambient_dir(p, ambient_authority())
            .map_err(|e| e.to_string())?
            .open_dir_nofollow(name)
            .map_err(|e| e.to_string())
    } else {
        Dir::open_ambient_dir(canonical, ambient_authority()).map_err(|e| e.to_string())
    }
}

pub(crate) fn parent(root: &Dir, path: &Path) -> io::Result<Dir> {
    let mut directory = root.try_clone()?;
    if let Some(p) = path.parent() {
        for component in p.components() {
            directory = directory.open_dir_nofollow(component.as_os_str())?;
        }
    }
    Ok(directory)
}

pub(crate) fn read_file(directory: &Dir, path: &Path, maximum: u64) -> Result<Vec<u8>> {
    let mut options = OpenOptions::new();
    options.read(true).follow(FollowSymlinks::No);
    let file = directory
        .open_with(path, &options)
        .map_err(|e| e.to_string())?;
    if !file.metadata().map_err(|e| e.to_string())?.is_file() {
        return Err("fixture is not a regular file".into());
    }
    let mut bytes = Vec::new();
    file.take(maximum.saturating_add(1))
        .read_to_end(&mut bytes)
        .map_err(|e| e.to_string())?;
    if bytes.len() as u64 > maximum {
        return Err("fixture file exceeds recorded length".into());
    }
    Ok(bytes)
}

pub(crate) fn mode(metadata: &Metadata) -> u32 {
    #[cfg(unix)]
    {
        metadata.permissions().mode() & 0o7777
    }
    #[cfg(not(unix))]
    {
        if metadata.permissions().readonly() {
            0o444
        } else {
            0o644
        }
    }
}

pub(crate) fn permissions(bits: u32) -> Result<Permissions> {
    #[cfg(unix)]
    {
        Ok(Permissions::from_mode(bits))
    }
    #[cfg(not(unix))]
    {
        let _ = bits;
        Err("exact Unix permissions require a Unix validation host".into())
    }
}

fn known_absent(error: &io::Error) -> bool {
    error.kind() == io::ErrorKind::NotFound
}

impl<'a> Archive<'a> {
    pub fn manifest(&self) -> &Manifest {
        &self.manifest
    }
    pub fn new(
        bytes: &[u8],
        expected_sha256: &str,
        objects: &[(&'a str, &'a [u8])],
    ) -> Result<Self> {
        let digest = sha256(bytes);
        if digest != expected_sha256 {
            return Err("fixture manifest digest differs".into());
        }
        let manifest: Manifest = serde_json::from_slice(bytes).map_err(|e| e.to_string())?;
        manifest.validate()?;
        let object_map: BTreeMap<_, _> = objects.iter().copied().collect();
        if object_map.len() != objects.len() || object_map.len() != manifest.objects.len() {
            return Err("compressed object set differs".into());
        }
        let archive = Self {
            manifest,
            digest,
            objects: object_map,
        };
        archive.decoded()?;
        Ok(archive)
    }

    /// Validate a complete directory overlay before any component is written.
    /// Non-directory path collisions between sealed archives remain errors.
    pub fn combine(&self, other: &Self) -> Result<Self> {
        if other.manifest.entries.is_empty() {
            return Ok(self.clone());
        }
        let mut entries = BTreeMap::new();
        for entry in self.manifest.entries.iter().chain(&other.manifest.entries) {
            let key = decode(&entry.path_base64)?;
            if let Some(previous) = entries.get(&key) {
                if entry.kind != Kind::Directory || entry != previous {
                    return Err(format!("archive path collision: {}", entry.label()));
                }
            } else {
                entries.insert(key, entry.clone());
            }
        }
        for (owner, peer) in [(self, other), (other, self)] {
            let owned_paths = owner
                .manifest
                .entries
                .iter()
                .map(|entry| decode(&entry.path_base64))
                .collect::<Result<BTreeSet<_>>>()?;
            for tree in &owner.manifest.closed_trees {
                let tree = decode(tree)?;
                let mut prefix = tree.clone();
                prefix.push(b'/');
                for entry in &peer.manifest.entries {
                    let path = decode(&entry.path_base64)?;
                    if (path == tree || path.starts_with(&prefix)) && !owned_paths.contains(&path) {
                        return Err(format!(
                            "archive adds a path to another closed fixture tree: {}",
                            entry.label()
                        ));
                    }
                }
            }
        }
        let mut descriptors = self.manifest.objects.clone();
        for (key, value) in &other.manifest.objects {
            descriptors
                .entry(key.clone())
                .or_insert_with(|| value.clone());
        }
        let mut objects = self.objects.clone();
        for (key, value) in &other.objects {
            objects.entry(*key).or_insert(*value);
        }
        let mut closed_trees = self.manifest.closed_trees.clone();
        closed_trees.extend(other.manifest.closed_trees.iter().cloned());
        closed_trees.sort();
        closed_trees.dedup();
        let merged = Manifest {
            schema: self.manifest.schema.clone(),
            origin_platform: self.manifest.origin_platform.clone(),
            entries: entries.into_values().collect(),
            closed_trees,
            objects: descriptors,
        };
        let bytes = [
            serde_json::to_vec_pretty(&merged).map_err(|e| e.to_string())?,
            b"\n".to_vec(),
        ]
        .concat();
        let borrowed: Vec<_> = objects.iter().map(|(k, v)| (*k, *v)).collect();
        Self::new(&bytes, &sha256(&bytes), &borrowed)
    }

    fn decoded(&self) -> Result<BTreeMap<&str, Vec<u8>>> {
        let mut decoded = BTreeMap::new();
        for (digest, descriptor) in &self.manifest.objects {
            let compressed = self
                .objects
                .get(digest.as_str())
                .ok_or("compressed fixture object missing")?;
            if compressed.len() as u64 != descriptor.gzip_bytes
                || sha256(compressed) != descriptor.gzip_sha256
            {
                return Err("compressed fixture digest differs".into());
            }
            let mut decoder = GzDecoder::new(*compressed);
            let mut bytes = Vec::new();
            decoder
                .by_ref()
                .take(descriptor.bytes + 1)
                .read_to_end(&mut bytes)
                .map_err(|e| e.to_string())?;
            if bytes.len() as u64 != descriptor.bytes || sha256(&bytes) != *digest {
                return Err("decoded fixture digest differs".into());
            }
            // Reading once more checks the gzip trailer and rejects extra decoded data.
            let mut extra = [0];
            if decoder.read(&mut extra).map_err(|e| e.to_string())? != 0
                || !decoder.get_ref().is_empty()
            {
                return Err("oversized or trailing gzip fixture refused".into());
            }
            decoded.insert(digest.as_str(), bytes);
        }
        Ok(decoded)
    }

    fn preflight(&self, root: &Dir) -> Result<()> {
        for entry in &self.manifest.entries {
            let path = entry.path()?;
            let directory = match parent(root, &path) {
                Ok(dir) => dir,
                Err(e) if known_absent(&e) => continue,
                Err(e) => return Err(format!("fixture parent refused: {}: {e}", entry.label())),
            };
            match directory.symlink_metadata(path.file_name().ok_or("fixture name missing")?) {
                Ok(meta)
                    if entry.kind == Kind::Directory
                        && meta.is_dir()
                        && !meta.is_symlink()
                        && mode(&meta) == entry.mode => {}
                Ok(_) => return Err(format!("fixture output collision: {}", entry.label())),
                Err(e) if known_absent(&e) => {}
                Err(e) => return Err(format!("fixture collision check: {}: {e}", entry.label())),
            }
        }
        Ok(())
    }

    pub fn materialize(&self, root: &Path) -> Result<Verification> {
        if !cfg!(unix) {
            return Err(
                "exact raw paths and Unix permissions require a Unix validation host".into(),
            );
        }
        let root = root_dir(root)?;
        let decoded = self.decoded()?;
        self.preflight(&root)?;
        let mut created_directories = Vec::new();
        for entry in &self.manifest.entries {
            let path = entry.path()?;
            let directory = parent(&root, &path)
                .map_err(|e| format!("fixture parent: {}: {e}", entry.label()))?;
            let name = path.file_name().ok_or("fixture name missing")?;
            match entry.kind {
                Kind::Directory => match directory.symlink_metadata(name) {
                    Ok(meta)
                        if meta.is_dir() && !meta.is_symlink() && mode(&meta) == entry.mode => {}
                    Ok(_) => return Err(format!("fixture directory collision: {}", entry.label())),
                    Err(e) if known_absent(&e) => {
                        directory.create_dir(name).map_err(|e| e.to_string())?;
                        created_directories.push(entry);
                    }
                    Err(e) => return Err(e.to_string()),
                },
                Kind::File => {
                    let mut options = OpenOptions::new();
                    options
                        .write(true)
                        .create_new(true)
                        .follow(FollowSymlinks::No);
                    let mut file = directory
                        .open_with(name, &options)
                        .map_err(|e| format!("fixture create: {}: {e}", entry.label()))?;
                    let bytes = decoded
                        .get(entry.sha256.as_deref().ok_or("file digest missing")?)
                        .ok_or("decoded fixture missing")?;
                    file.write_all(bytes).map_err(|e| e.to_string())?;
                    file.set_permissions(permissions(entry.mode)?)
                        .map_err(|e| e.to_string())?;
                }
                Kind::Symlink => {
                    let target = from_bytes(decode(
                        entry
                            .target_base64
                            .as_deref()
                            .ok_or("link target missing")?,
                    )?)?;
                    directory
                        .symlink(&target, name)
                        .map_err(|e| format!("fixture link: {}: {e}", entry.label()))?;
                    let actual = mode(
                        &directory
                            .symlink_metadata(name)
                            .map_err(|e| e.to_string())?,
                    );
                    if actual != entry.mode {
                        let result =
                            directory.set_symlink_permissions(name, permissions(entry.mode)?);
                        #[cfg(not(target_os = "linux"))]
                        result.map_err(|e| format!("fixture symlink permissions: {e}"))?;
                        #[cfg(target_os = "linux")]
                        if let Err(e) = result {
                            if e.kind() != io::ErrorKind::Unsupported
                                && e.raw_os_error() != Some(95)
                            {
                                return Err(format!("fixture symlink permissions: {e}"));
                            }
                        }
                    }
                }
            }
        }
        for entry in created_directories.into_iter().rev() {
            let path = entry.path()?;
            let directory = parent(&root, &path)
                .map_err(|e| e.to_string())?
                .open_dir_nofollow(path.file_name().ok_or("directory name missing")?)
                .map_err(|e| e.to_string())?;
            directory
                .set_permissions(".", permissions(entry.mode)?)
                .map_err(|e| e.to_string())?;
        }
        self.verify_dir(&root)
    }

    pub fn verify(&self, root: &Path) -> Result<Verification> {
        self.verify_dir(&root_dir(root)?)
    }

    fn verify_dir(&self, root: &Dir) -> Result<Verification> {
        let mut report = Verification {
            schema: "krds/fixture-verification@1",
            manifest_sha256: self.digest.clone(),
            entries: self.manifest.entries.len(),
            files: 0,
            directories: 0,
            symlinks: 0,
            raw_bytes: 0,
            exact_bytes_and_paths: true,
            exact_file_directory_modes: true,
            exact_symlink_modes: true,
            symlink_mode_limitations: Vec::new(),
        };
        for entry in &self.manifest.entries {
            let path = entry.path()?;
            let directory = parent(root, &path)
                .map_err(|e| format!("fixture parent verification: {}: {e}", entry.label()))?;
            let name = path.file_name().ok_or("fixture name missing")?;
            let meta = directory
                .symlink_metadata(name)
                .map_err(|e| format!("fixture missing: {}: {e}", entry.label()))?;
            match entry.kind {
                Kind::Directory if meta.is_dir() && !meta.is_symlink() => {
                    report.directories += 1;
                }
                Kind::File if meta.is_file() && !meta.is_symlink() => {
                    let bytes = read_file(
                        &directory,
                        Path::new(name),
                        entry.bytes.ok_or("fixture length missing")?,
                    )?;
                    if Some(bytes.len() as u64) != entry.bytes
                        || Some(sha256(&bytes)).as_ref() != entry.sha256.as_ref()
                    {
                        return Err(format!("fixture bytes differ: {}", entry.label()));
                    }
                    report.files += 1;
                    report.raw_bytes += bytes.len() as u64;
                }
                Kind::Symlink if meta.is_symlink() => {
                    let target = os_bytes(
                        directory
                            .read_link_contents(name)
                            .map_err(|e| e.to_string())?
                            .as_os_str(),
                    )?;
                    if target
                        != decode(
                            entry
                                .target_base64
                                .as_deref()
                                .ok_or("link target missing")?,
                        )?
                    {
                        return Err(format!("fixture link target differs: {}", entry.label()));
                    }
                    report.symlinks += 1;
                    report.raw_bytes += target.len() as u64;
                }
                _ => return Err(format!("fixture type differs: {}", entry.label())),
            }
            let actual_mode = mode(&meta);
            if actual_mode != entry.mode {
                if entry.kind == Kind::Symlink && cfg!(target_os = "linux") && actual_mode == 0o777
                {
                    report.exact_symlink_modes = false;
                    report.symlink_mode_limitations.push(ModeLimitation { path_base64: entry.path_base64.clone(), source_mode: entry.mode, actual_mode, reason: "Linux fixes physical symlink permissions at 0777; original mode remains immutable in the manifest" });
                } else {
                    return Err(format!(
                        "fixture permissions differ: {}: {:o} != {:o}",
                        entry.label(),
                        actual_mode,
                        entry.mode
                    ));
                }
            }
        }
        for tree in &self.manifest.closed_trees {
            let path = relative(&decode(tree)?)?;
            let expected: BTreeSet<_> = self
                .manifest
                .entries
                .iter()
                .map(|e| e.path())
                .collect::<Result<Vec<_>>>()?
                .into_iter()
                .filter(|p| p.starts_with(&path))
                .collect();
            let mut actual = BTreeSet::from([path.clone()]);
            tree_names(root, &path, &mut actual)?;
            if expected != actual {
                return Err(format!(
                    "fixture tree entry set differs: {}",
                    path.display()
                ));
            }
        }
        Ok(report)
    }
}

fn tree_names(root: &Dir, path: &Path, names: &mut BTreeSet<PathBuf>) -> Result<()> {
    let directory = parent(root, path)
        .map_err(|e| e.to_string())?
        .open_dir_nofollow(path.file_name().ok_or("tree name missing")?)
        .map_err(|e| e.to_string())?;
    for item in directory.entries().map_err(|e| e.to_string())? {
        let item = item.map_err(|e| e.to_string())?;
        let child = path.join(item.file_name());
        names.insert(child.clone());
        if item.file_type().map_err(|e| e.to_string())?.is_dir() {
            tree_names(root, &child, names)?;
        }
    }
    Ok(())
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ImmutableRecord {
    path: String,
    bytes: u64,
    sha256: String,
}

pub fn verify_immutable(root: &Path, records: &[u8]) -> Result<usize> {
    let root = root_dir(root)?;
    let rows: Vec<ImmutableRecord> = serde_json::from_slice(records).map_err(|e| e.to_string())?;
    let mut names = BTreeSet::new();
    for row in &rows {
        let path = relative(row.path.as_bytes())?;
        if !names.insert(path.clone()) {
            return Err("duplicate immutable record".into());
        }
        let directory =
            parent(&root, &path).map_err(|e| format!("immutable record {}: {e}", row.path))?;
        let bytes = read_file(
            &directory,
            Path::new(path.file_name().ok_or("record name missing")?),
            row.bytes,
        )?;
        if bytes.len() as u64 != row.bytes || sha256(&bytes) != row.sha256 {
            return Err(format!("immutable record differs: {}", row.path));
        }
    }
    Ok(rows.len())
}
