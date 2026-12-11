//! Managed outputs and immutable portable selection records.
use crate::{Result, hash, read};
use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeMap,
    fs::{self, OpenOptions},
    io::Write,
    path::{Component, Path, PathBuf},
    sync::atomic::{AtomicU64, Ordering},
    time::{SystemTime, UNIX_EPOCH},
};

const OWNER: &str = "krds/default-build-owner@1";
const RECEIPT: &str = "krds/default-build-receipt@1";
static NEXT: AtomicU64 = AtomicU64::new(0);

#[derive(Clone, Debug, Deserialize, PartialEq, Eq, Serialize)]
pub struct Entry {
    pub directory: bool,
    pub bytes: u64,
    pub sha256: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mode: Option<u32>,
}

pub fn mode(path: &Path) -> Result<Option<u32>> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        Ok(Some(
            fs::metadata(path)
                .map_err(|e| e.to_string())?
                .permissions()
                .mode()
                & 0o777,
        ))
    }
    #[cfg(not(unix))]
    {
        let _ = path;
        Ok(None)
    }
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Receipt {
    pub schema: String,
    pub platform: String,
    pub payload: String,
    pub site_manifest_sha256: String,
    pub files: BTreeMap<String, Entry>,
}

pub fn tree(root: &Path) -> Result<BTreeMap<String, Entry>> {
    let mut result = BTreeMap::new();
    let mut pending = vec![root.to_owned()];
    while let Some(directory) = pending.pop() {
        for entry in fs::read_dir(&directory).map_err(|e| e.to_string())? {
            let entry = entry.map_err(|e| e.to_string())?;
            let path = entry.path();
            let name = path
                .strip_prefix(root)
                .map_err(|e| e.to_string())?
                .to_str()
                .ok_or("Non-UTF8 output path")?
                .replace(std::path::MAIN_SEPARATOR, "/");
            let kind = entry.file_type().map_err(|e| e.to_string())?;
            let state = if kind.is_dir() {
                pending.push(path.clone());
                Entry {
                    directory: true,
                    bytes: 0,
                    sha256: String::new(),
                    mode: mode(&path)?,
                }
            } else if kind.is_file() {
                let bytes = read(&path)?;
                Entry {
                    directory: false,
                    bytes: bytes.len() as u64,
                    sha256: hash(&bytes),
                    mode: mode(&path)?,
                }
            } else {
                return Err(format!(
                    "Output is not a regular file/directory: {}",
                    path.display()
                ));
            };
            result.insert(name, state);
        }
    }
    Ok(result)
}

fn regular(path: &Path) -> bool {
    fs::symlink_metadata(path).is_ok_and(|m| m.file_type().is_file())
}

fn relative(value: &str) -> bool {
    !value.is_empty()
        && !value.contains(['\\', ':', '\0'])
        && value
            .split('/')
            .all(|part| !part.is_empty() && part != "." && part != "..")
        && Path::new(value)
            .components()
            .all(|c| matches!(c, Component::Normal(_)))
}

fn create_file(path: &Path, bytes: &[u8]) -> Result<()> {
    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path)
        .map_err(|e| format!("Refusing file collision {}: {e}", path.display()))?;
    file.write_all(bytes).map_err(|e| e.to_string())?;
    file.sync_all().map_err(|e| e.to_string())
}

pub fn parents(root: &Path, path: &Path) -> Result<()> {
    let relative = path
        .strip_prefix(root)
        .map_err(|_| "Output is outside source root")?;
    let mut current = root.to_owned();
    for part in relative.components() {
        if !matches!(part, Component::Normal(_)) {
            return Err("Invalid output parent".into());
        }
        current.push(part);
        match fs::symlink_metadata(&current) {
            Ok(m) if m.file_type().is_dir() => {}
            Ok(_) => {
                return Err(format!(
                    "Output parent is not an ordinary directory: {}",
                    current.display()
                ));
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                fs::create_dir(&current).map_err(|e| e.to_string())?;
            }
            Err(e) => return Err(e.to_string()),
        }
    }
    Ok(())
}

pub struct Store {
    pub base: PathBuf,
    platform: String,
    lock: PathBuf,
}

impl Store {
    pub fn open(root: &Path, platform: &str) -> Result<Self> {
        let base = root.join(format!("rust/build/default-{platform}"));
        parents(root, base.parent().ok_or("Missing store parent")?)?;
        let owner = serde_json::to_vec(&serde_json::json!({"schema":OWNER,"platform":platform}))
            .map_err(|e| e.to_string())?;
        match fs::create_dir(&base) {
            Ok(()) => create_file(&base.join("owner.json"), &owner)?,
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {
                if !fs::symlink_metadata(&base).is_ok_and(|m| m.file_type().is_dir())
                    || !regular(&base.join("owner.json"))
                    || read(&base.join("owner.json"))? != owner
                {
                    return Err(format!(
                        "Refusing unknown output directory: {}",
                        base.display()
                    ));
                }
            }
            Err(e) => return Err(e.to_string()),
        }
        let lock = base.join("build.lock");
        create_file(&lock, format!("{}\n", std::process::id()).as_bytes())?;
        Ok(Self {
            base,
            platform: platform.into(),
            lock,
        })
    }

    pub fn fresh_run(&self) -> Result<PathBuf> {
        self.directory("runs")?;
        let id = format!(
            "{}-{}-{}",
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map_err(|e| e.to_string())?
                .as_nanos(),
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        );
        let run = self.base.join("runs").join(id);
        fs::create_dir(&run).map_err(|e| e.to_string())?;
        Ok(run)
    }

    fn directory(&self, name: &str) -> Result<()> {
        let path = self.base.join(name);
        match fs::create_dir(&path) {
            Ok(()) => Ok(()),
            Err(e)
                if e.kind() == std::io::ErrorKind::AlreadyExists
                    && fs::symlink_metadata(&path).is_ok_and(|m| m.file_type().is_dir()) =>
            {
                Ok(())
            }
            Err(e) => Err(format!("Managed directory {}: {e}", path.display())),
        }
    }

    pub fn latest(&self) -> Result<Option<Receipt>> {
        latest(&self.base, &self.platform)
    }

    pub fn record(&self, receipt: &Receipt) -> Result<()> {
        self.directory("selections")?;
        let mut number = 0u64;
        for entry in fs::read_dir(self.base.join("selections")).map_err(|e| e.to_string())? {
            let entry = entry.map_err(|e| e.to_string())?;
            number = number.max(selection_number(&entry.path())?);
        }
        let next = number.checked_add(1).ok_or("Selection number overflow")?;
        let pending = self
            .base
            .join(format!(".selection-{}.json", std::process::id()));
        let destination = self
            .base
            .join("selections")
            .join(format!("{next:020}.json"));
        create_file(
            &pending,
            &serde_json::to_vec_pretty(receipt).map_err(|e| e.to_string())?,
        )?;
        // Atomic publication without replacement, supported by both Unix and Windows.
        fs::hard_link(&pending, &destination).map_err(|e| format!("Selection publication: {e}"))?;
        fs::remove_file(pending).map_err(|e| e.to_string())
    }

    pub fn publish(
        &self,
        source_root: &Path,
        payload: &Path,
        destination: &Path,
        site_hash: String,
    ) -> Result<Receipt> {
        let inventory = tree(payload)?;
        if fs::symlink_metadata(destination).is_ok() {
            let previous = self
                .latest()?
                .ok_or_else(|| format!("Refusing unknown output: {}", destination.display()))?;
            if previous.payload
                != destination
                    .strip_prefix(source_root)
                    .map_err(|e| e.to_string())?
                    .to_str()
                    .ok_or("Non-UTF8 destination")?
                    .replace(std::path::MAIN_SEPARATOR, "/")
                || !fs::symlink_metadata(destination).is_ok_and(|m| m.file_type().is_dir())
                || tree(destination)? != previous.files
            {
                return Err(format!(
                    "Refusing changed or unknown output: {}",
                    destination.display()
                ));
            }
            self.directory("retired")?;
            let retired = self.base.join("retired").join(
                payload
                    .parent()
                    .and_then(Path::file_name)
                    .ok_or("Missing run name")?,
            );
            fs::create_dir(&retired).map_err(|e| e.to_string())?;
            fs::rename(destination, retired.join("payload")).map_err(|e| e.to_string())?;
        }
        parents(
            source_root,
            destination.parent().ok_or("Missing destination parent")?,
        )?;
        // Reserve exclusively. Never rename over an empty unknown directory.
        fs::create_dir(destination)
            .map_err(|e| format!("Refusing output collision {}: {e}", destination.display()))?;
        for (name, entry) in &inventory {
            let to = destination.join(name);
            if entry.directory {
                fs::create_dir(&to).map_err(|e| e.to_string())?;
                fs::set_permissions(
                    &to,
                    fs::metadata(payload.join(name))
                        .map_err(|e| e.to_string())?
                        .permissions(),
                )
                .map_err(|e| e.to_string())?;
            } else {
                let from = payload.join(name);
                match fs::hard_link(&from, &to) {
                    Ok(()) => {}
                    Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {
                        return Err(e.to_string());
                    }
                    Err(_) => {
                        create_file(&to, &read(&from)?)?;
                        fs::set_permissions(
                            &to,
                            fs::metadata(&from)
                                .map_err(|e| e.to_string())?
                                .permissions(),
                        )
                        .map_err(|e| e.to_string())?;
                    }
                }
            }
        }
        if tree(destination)? != inventory {
            return Err("Published output differs; no selection was promoted".into());
        }
        let receipt = Receipt {
            schema: RECEIPT.into(),
            platform: self.platform.clone(),
            payload: destination
                .strip_prefix(source_root)
                .map_err(|e| e.to_string())?
                .to_str()
                .ok_or("Non-UTF8 destination")?
                .replace(std::path::MAIN_SEPARATOR, "/"),
            site_manifest_sha256: site_hash,
            files: inventory,
        };
        self.record(&receipt)?;
        Ok(receipt)
    }

    pub fn native(&self, root: &Path, product: &Path) -> Result<Receipt> {
        krds_package::verify_site(&product.join("site"))?;
        let receipt = Receipt {
            schema: RECEIPT.into(),
            platform: self.platform.clone(),
            payload: product
                .strip_prefix(root)
                .map_err(|e| e.to_string())?
                .to_str()
                .ok_or("Non-UTF8 product path")?
                .replace(std::path::MAIN_SEPARATOR, "/"),
            site_manifest_sha256: hash(&read(&product.join("site/rust-assets.json"))?),
            files: tree(product)?,
        };
        self.record(&receipt)?;
        Ok(receipt)
    }
}

impl Drop for Store {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.lock);
    }
}

fn selection_number(path: &Path) -> Result<u64> {
    let name = path
        .file_name()
        .and_then(|n| n.to_str())
        .ok_or("Invalid selection name")?;
    let number = name
        .strip_suffix(".json")
        .ok_or("Invalid selection suffix")?;
    if !regular(path) || number.len() != 20 || !number.bytes().all(|b| b.is_ascii_digit()) {
        return Err(format!("Unknown selection entry: {}", path.display()));
    }
    number
        .parse()
        .map_err(|_| format!("Invalid selection number: {name}"))
}

pub fn latest(base: &Path, platform: &str) -> Result<Option<Receipt>> {
    let expected = serde_json::to_vec(&serde_json::json!({"schema":OWNER,"platform":platform}))
        .map_err(|e| e.to_string())?;
    if !fs::symlink_metadata(base).is_ok_and(|m| m.file_type().is_dir())
        || !regular(&base.join("owner.json"))
        || read(&base.join("owner.json"))? != expected
    {
        return Err(format!(
            "No owned Rust build. Run npm run build:rust first: {}",
            base.display()
        ));
    }
    let selections = base.join("selections");
    if !selections.exists() {
        return Ok(None);
    }
    if !fs::symlink_metadata(&selections).is_ok_and(|m| m.file_type().is_dir()) {
        return Err("Selection directory is not an ordinary directory".into());
    }
    let mut selected = None;
    for entry in fs::read_dir(selections).map_err(|e| e.to_string())? {
        let path = entry.map_err(|e| e.to_string())?.path();
        let number = selection_number(&path)?;
        if selected
            .as_ref()
            .is_none_or(|(previous, _)| number > *previous)
        {
            selected = Some((number, path));
        }
    }
    selected
        .map(|(_, path)| {
            let receipt: Receipt =
                serde_json::from_slice(&read(&path)?).map_err(|e| e.to_string())?;
            if receipt.schema != RECEIPT
                || receipt.platform != platform
                || !relative(&receipt.payload)
            {
                return Err("Invalid Rust product selection".into());
            }
            Ok(receipt)
        })
        .transpose()
}

pub fn selected_native(root: &Path) -> Result<PathBuf> {
    let base = root.join("rust/build/default-native");
    let receipt =
        latest(&base, "native")?.ok_or("No completed Rust build. Run npm run build:rust first")?;
    let product = root.join(&receipt.payload);
    if !receipt
        .payload
        .starts_with("rust/build/default-native/runs/")
        || !fs::symlink_metadata(&product).is_ok_and(|m| m.file_type().is_dir())
        || !product
            .canonicalize()
            .map_err(|e| e.to_string())?
            .starts_with(root.join("rust/build/default-native/runs"))
        || tree(&product)? != receipt.files
    {
        return Err("Selected Rust release changed or is outside owned runs".into());
    }
    krds_package::verify_site(&product.join("site"))?;
    if hash(&read(&product.join("site/rust-assets.json"))?) != receipt.site_manifest_sha256 {
        return Err("Selected Rust site manifest changed".into());
    }
    Ok(product)
}
