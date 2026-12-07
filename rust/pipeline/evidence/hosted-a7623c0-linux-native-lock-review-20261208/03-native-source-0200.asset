use crate::{Result, sha256};
use base64::{Engine, engine::general_purpose::STANDARD};
use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeMap,
    ffi::OsString,
    path::{Path, PathBuf},
};

pub const SCHEMA: &str = "krds/fixture-assets@1";
pub(crate) const MAX_BYTES: u64 = 512 * 1024 * 1024;

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Manifest {
    pub schema: String,
    pub origin_platform: String,
    pub entries: Vec<Entry>,
    pub closed_trees: Vec<String>,
    pub objects: BTreeMap<String, Object>,
}

#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    Directory,
    File,
    Symlink,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Entry {
    pub path_base64: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub path_utf8: Option<String>,
    pub kind: Kind,
    pub mode: u32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bytes: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sha256: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub target_base64: Option<String>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Object {
    pub bytes: u64,
    pub gzip_bytes: u64,
    pub gzip_sha256: String,
}

pub(crate) fn decode(value: &str) -> Result<Vec<u8>> {
    let bytes = STANDARD
        .decode(value)
        .map_err(|e| format!("invalid base64: {e}"))?;
    if STANDARD.encode(&bytes) != value {
        return Err("noncanonical base64 refused".into());
    }
    Ok(bytes)
}

pub(crate) fn os_bytes(value: &std::ffi::OsStr) -> Result<Vec<u8>> {
    #[cfg(unix)]
    {
        use std::os::unix::ffi::OsStrExt;
        Ok(value.as_bytes().to_vec())
    }
    #[cfg(not(unix))]
    {
        value
            .to_str()
            .map(|s| s.as_bytes().to_vec())
            .ok_or("unrepresentable OS path".into())
    }
}

pub(crate) fn from_bytes(bytes: Vec<u8>) -> Result<PathBuf> {
    #[cfg(unix)]
    {
        use std::os::unix::ffi::OsStringExt;
        Ok(PathBuf::from(OsString::from_vec(bytes)))
    }
    #[cfg(not(unix))]
    {
        String::from_utf8(bytes)
            .map(|s| PathBuf::from(OsString::from(s)))
            .map_err(|_| "raw-byte paths require Unix".into())
    }
}

pub(crate) fn relative(bytes: &[u8]) -> Result<PathBuf> {
    if bytes.is_empty()
        || bytes.contains(&0)
        || bytes
            .split(|b| *b == b'/')
            .any(|p| p.is_empty() || p == b"." || p == b"..")
    {
        return Err("empty, absolute, NUL or traversing archive path refused".into());
    }
    let path = from_bytes(bytes.to_vec())?;
    if path
        .components()
        .any(|p| !matches!(p, std::path::Component::Normal(_)))
    {
        return Err("nonrelative archive path refused".into());
    }
    Ok(path)
}

pub(crate) fn safe_target(path: &[u8], target: &[u8]) -> Result<()> {
    if target.is_empty()
        || target[0] == b'/'
        || target.contains(&0)
        || from_bytes(target.to_vec())?.is_absolute()
    {
        return Err("absolute, empty or NUL symlink target refused".into());
    }
    let mut depth = path.split(|b| *b == b'/').count() - 1;
    for component in target.split(|b| *b == b'/') {
        match component {
            b"" | b"." => {}
            b".." if depth == 0 => return Err("symlink target escapes output root".into()),
            b".." => depth -= 1,
            _ => depth += 1,
        }
    }
    Ok(())
}

pub(crate) fn valid_digest(value: &str) -> bool {
    value.len() == 64
        && value
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

impl Entry {
    pub fn path(&self) -> Result<PathBuf> {
        relative(&decode(&self.path_base64)?)
    }
    pub fn label(&self) -> String {
        self.path_utf8
            .clone()
            .unwrap_or_else(|| format!("base64:{}", self.path_base64))
    }
}

impl Manifest {
    pub fn validate(&self) -> Result<()> {
        if self.schema != SCHEMA || self.entries.len() > 100_000 {
            return Err("unsupported or oversized fixture manifest".into());
        }
        let mut names = BTreeMap::<Vec<u8>, Kind>::new();
        let mut total = 0u64;
        for entry in &self.entries {
            let bytes = decode(&entry.path_base64)?;
            relative(&bytes)?;
            if entry
                .path_utf8
                .as_ref()
                .is_some_and(|s| s.as_bytes() != bytes)
                || entry.mode & !0o7777 != 0
            {
                return Err(format!("path or mode differs: {}", entry.label()));
            }
            if names.insert(bytes.clone(), entry.kind).is_some() {
                return Err("duplicate archive path refused".into());
            }
            let mut parent = Path::new(&entry.path()?).parent().map(Path::to_path_buf);
            while let Some(p) = parent.filter(|p| !p.as_os_str().is_empty()) {
                let key = os_bytes(p.as_os_str())?;
                if names.get(&key) != Some(&Kind::Directory) {
                    return Err("archive ancestor is absent, unordered or not a directory".into());
                }
                parent = p.parent().map(Path::to_path_buf);
            }
            match entry.kind {
                Kind::Directory
                    if entry.bytes.is_none()
                        && entry.sha256.is_none()
                        && entry.target_base64.is_none() => {}
                Kind::File | Kind::Symlink => {
                    let length = entry.bytes.ok_or("fixture length missing")?;
                    let digest = entry
                        .sha256
                        .as_deref()
                        .filter(|s| valid_digest(s))
                        .ok_or("fixture digest missing or malformed")?;
                    total = total
                        .checked_add(length)
                        .filter(|n| *n <= MAX_BYTES)
                        .ok_or("fixture byte limit exceeded")?;
                    if entry.kind == Kind::File {
                        if entry.target_base64.is_some()
                            || self.objects.get(digest).is_none_or(|o| o.bytes != length)
                        {
                            return Err("fixture object missing or inconsistent".into());
                        }
                    } else {
                        let target = decode(
                            entry
                                .target_base64
                                .as_deref()
                                .ok_or("symlink target missing")?,
                        )?;
                        if target.len() as u64 != length || sha256(&target) != digest {
                            return Err("symlink target digest differs".into());
                        }
                        safe_target(&bytes, &target)?;
                    }
                }
                _ => return Err("directory contains file data".into()),
            }
        }
        for (digest, object) in &self.objects {
            if !valid_digest(digest)
                || !valid_digest(&object.gzip_sha256)
                || object.bytes > MAX_BYTES
                || object.gzip_bytes > MAX_BYTES
                || !self
                    .entries
                    .iter()
                    .any(|e| e.kind == Kind::File && e.sha256.as_deref() == Some(digest))
            {
                return Err("unreferenced or invalid compressed object".into());
            }
        }
        for tree in &self.closed_trees {
            let bytes = decode(tree)?;
            relative(&bytes)?;
            if names.get(&bytes) != Some(&Kind::Directory) {
                return Err("closed fixture tree is not an archived directory".into());
            }
        }
        Ok(())
    }
}
