//! Exact host evidence survives artifact services that discard Unix modes.
use crate::{Result, app, files};
use base64::{Engine, engine::general_purpose::STANDARD};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{
    collections::BTreeMap,
    fs,
    io::Read,
    path::{Component, Path, PathBuf},
};

const ARCHIVE: &str = "upstream-evidence.tar.gz.asset";
const INVENTORY: &str = "upstream-evidence-inventory.json";
const REPORT: &str = "upstream-evidence-archive.json";
const REFUSAL: &str = "upstream-evidence-archive-refusal.json";

fn generated(path: &Path) -> bool {
    [ARCHIVE, INVENTORY, REPORT, REFUSAL]
        .iter()
        .any(|name| path == Path::new(name))
}

fn cached(path: &Path) -> bool {
    matches!(path.components().next(), Some(Component::Normal(name)) if name == "cargo-target" || name == "home")
}

fn row_path(row: &Value) -> Result<PathBuf> {
    #[cfg(unix)]
    {
        use std::{ffi::OsString, os::unix::ffi::OsStringExt};
        let bytes = STANDARD
            .decode(
                row["path_base64"]
                    .as_str()
                    .ok_or("missing native archive path")?,
            )
            .map_err(|error| error.to_string())?;
        Ok(PathBuf::from(OsString::from_vec(bytes)))
    }
    #[cfg(not(unix))]
    {
        Ok(PathBuf::from(
            row["path_utf8"]
                .as_str()
                .ok_or("non-Unix archive path is not Unicode")?,
        ))
    }
}

fn inventory(root: &Path) -> Result<Value> {
    let mut value = app::inventory(root)?;
    let rows = value["files"]
        .as_array_mut()
        .ok_or("incomplete evidence inventory")?;
    let mut retained = Vec::new();
    for row in rows.drain(..) {
        if !generated(&row_path(&row)?) {
            retained.push(row);
        }
    }
    *rows = retained;
    Ok(value)
}

fn hash_reader(reader: &mut impl Read) -> Result<(u64, String)> {
    let mut digest = Sha256::new();
    let mut bytes = 0;
    let mut buffer = [0; 65536];
    loop {
        let count = reader
            .read(&mut buffer)
            .map_err(|error| error.to_string())?;
        if count == 0 {
            break;
        }
        bytes += count as u64;
        digest.update(&buffer[..count]);
    }
    Ok((bytes, format!("{:x}", digest.finalize())))
}

fn verify(archive: &Path, expected: &BTreeMap<String, Value>) -> Result<()> {
    let reader =
        flate2::read::GzDecoder::new(fs::File::open(archive).map_err(|error| error.to_string())?);
    let mut bundle = tar::Archive::new(reader);
    let mut seen = BTreeMap::new();
    for entry in bundle.entries().map_err(|error| error.to_string())? {
        let mut entry = entry.map_err(|error| error.to_string())?;
        let path = entry
            .path()
            .map_err(|error| error.to_string())?
            .into_owned();
        if !files::safe_relative(&path) {
            return Err("unsafe evidence archive member".into());
        }
        let key = STANDARD.encode(path.as_os_str().as_encoded_bytes());
        let row = expected
            .get(&key)
            .ok_or("unexpected evidence archive member")?;
        if seen.insert(key, ()).is_some() {
            return Err("duplicate evidence archive member".into());
        }
        if entry.header().mode().map_err(|error| error.to_string())? as u64
            != row["mode"].as_u64().ok_or("missing exact member mode")?
        {
            return Err("evidence archive member mode differs".into());
        }
        let kind = entry.header().entry_type();
        if kind.is_file() && row["kind"] == "file" {
            let (bytes, hash) = hash_reader(&mut entry)?;
            if row["bytes"] != bytes || row["sha256"] != hash {
                return Err("evidence archive file bytes differ".into());
            }
        } else if kind.is_dir() && row["kind"] == "directory" {
            if entry.size() != 0 {
                return Err("nonempty evidence directory entry".into());
            }
        } else if kind.is_symlink() && row["kind"] == "symlink" {
            let target = entry
                .link_name_bytes()
                .ok_or("missing evidence symlink target")?;
            if row["target_base64"] != STANDARD.encode(&target[..])
                || row["sha256"] != files::hash(&target)
                || row["bytes"] != target.len()
            {
                return Err("evidence archive link differs".into());
            }
        } else {
            return Err("evidence archive member kind differs".into());
        }
    }
    if seen.len() != expected.len() {
        return Err("evidence archive lost a source or command stream".into());
    }
    Ok(())
}

pub(crate) fn archive(root: &Path) -> Result<Value> {
    let before = inventory(root)?;
    let rows = before["files"]
        .as_array()
        .ok_or("missing complete evidence rows")?;
    let mut selected = BTreeMap::new();
    let mut excluded = Vec::new();
    for row in rows {
        let path = row_path(row)?;
        if !files::safe_relative(&path) {
            return Err("unsafe source evidence path".into());
        }
        if cached(&path) {
            excluded.push(row.clone());
            continue;
        }
        if row["kind"] == "symlink" {
            let target = fs::read_link(root.join(&path)).map_err(|error| error.to_string())?;
            let mut depth = path
                .parent()
                .map_or(0, |parent| parent.components().count());
            for part in target.components() {
                match part {
                    Component::Normal(_) => depth += 1,
                    Component::CurDir => {}
                    Component::ParentDir if depth > 0 => depth -= 1,
                    _ => return Err("escaping evidence symlink refused".into()),
                }
            }
        }
        selected.insert(
            row["path_base64"]
                .as_str()
                .ok_or("missing source path bytes")?
                .to_owned(),
            row.clone(),
        );
    }
    let inventory_path = root.join(INVENTORY);
    files::json(
        &inventory_path,
        &json!({"schema":"krds/complete-upstream-host-evidence-inventory@1",
        "root":root,"full_inventory":before,"excluded_cache_payloads":excluded,
        "cache_policy":"only the gate's top-level cargo-target and private home; all hashes and modes remain in the full inventory",
        "originals_or_cache_payloads_removed":false}),
    )?;
    let inventory_bytes = files::read(&inventory_path)?;
    let inventory_row = json!({"path_base64":STANDARD.encode(INVENTORY),"path_utf8":INVENTORY,"kind":"file",
        "bytes":inventory_bytes.len(),"sha256":files::hash(&inventory_bytes),"mode":files::mode(&inventory_path)?});
    selected.insert(STANDARD.encode(INVENTORY), inventory_row.clone());
    let output = root.join(ARCHIVE);
    let file = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&output)
        .map_err(|error| error.to_string())?;
    let gzip = flate2::write::GzEncoder::new(file, flate2::Compression::default());
    let mut bundle = tar::Builder::new(gzip);
    bundle.follow_symlinks(false);
    for row in selected.values() {
        let relative = row_path(row)?;
        let input = root.join(&relative);
        let mut header = tar::Header::new_gnu();
        header.set_mode(
            u32::try_from(row["mode"].as_u64().ok_or("missing Unix evidence mode")?)
                .map_err(|error| error.to_string())?,
        );
        header.set_uid(0);
        header.set_gid(0);
        header.set_mtime(0);
        if row["kind"] == "symlink" {
            header.set_entry_type(tar::EntryType::Symlink);
            header.set_size(0);
            bundle
                .append_link(
                    &mut header,
                    &relative,
                    fs::read_link(&input).map_err(|error| error.to_string())?,
                )
                .map_err(|error| error.to_string())?;
        } else if row["kind"] == "directory" {
            header.set_entry_type(tar::EntryType::Directory);
            header.set_size(0);
            bundle
                .append_data(&mut header, &relative, std::io::empty())
                .map_err(|error| error.to_string())?;
        } else if row["kind"] == "file" {
            header.set_entry_type(tar::EntryType::Regular);
            header.set_size(row["bytes"].as_u64().ok_or("missing evidence file size")?);
            bundle
                .append_data(
                    &mut header,
                    &relative,
                    fs::File::open(&input).map_err(|error| error.to_string())?,
                )
                .map_err(|error| error.to_string())?;
        } else {
            return Err("unsupported evidence member kind".into());
        }
    }
    bundle
        .into_inner()
        .map_err(|error| error.to_string())?
        .finish()
        .map_err(|error| error.to_string())?;
    verify(&output, &selected)?;
    if inventory(root)? != before {
        return Err("source or cache evidence changed during archiving".into());
    }
    let (bytes, hash) =
        hash_reader(&mut fs::File::open(&output).map_err(|error| error.to_string())?)?;
    let report = json!({"schema":"krds/exact-upstream-host-evidence-archive@1","passed":true,
        "archive":{"path":output,"bytes":bytes,"sha256":hash,"mode":files::mode(&output)?},
        "inventory":{"path":inventory_path,"bytes":inventory_row["bytes"],"sha256":inventory_row["sha256"],"mode":inventory_row["mode"]},
        "archived_members":selected.len(),"all_selected_bytes_modes_and_links_verified":true,
        "complete_actual_host_reference_and_all_gate_command_streams_included":true,"full_before_after_inventory_equal":true,
        "artifact_service_permission_conversion_accepted":false,"runtime_qualification_is_separate":true});
    files::json(&root.join(REPORT), &report)?;
    Ok(report)
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;
    use std::os::unix::fs::{PermissionsExt, symlink};

    fn fixture() -> tempfile::TempDir {
        let root = tempfile::tempdir().unwrap();
        for (name, bytes) in [
            (
                "actual-host-callback-reference/actual-node-executable.asset",
                &b"actual node bytes"[..],
            ),
            (
                "actual-host-callback-reference/fresh-reference/source/home/input.js",
                &b"original source"[..],
            ),
            (
                "host-reference-drift-controls/refusal.json",
                &b"retained refusal"[..],
            ),
            (
                "native-command.stdout.asset",
                &b"complete native stream"[..],
            ),
            ("cargo-target/cache.asset", &b"cache bytes"[..]),
        ] {
            files::create(&root.path().join(name), bytes).unwrap();
        }
        fs::set_permissions(
            root.path()
                .join("actual-host-callback-reference/actual-node-executable.asset"),
            fs::Permissions::from_mode(0o555),
        )
        .unwrap();
        root
    }

    #[test]
    fn actual_node_mode_nested_sources_and_refusal_streams_survive_round_trip() {
        let root = fixture();
        let report = archive(root.path()).unwrap();
        assert_eq!(report["passed"], true);
        let mut bundle = tar::Archive::new(flate2::read::GzDecoder::new(
            fs::File::open(root.path().join(ARCHIVE)).unwrap(),
        ));
        let mut members = BTreeMap::new();
        for entry in bundle.entries().unwrap() {
            let mut entry = entry.unwrap();
            let name = entry.path().unwrap().into_owned();
            let mode = entry.header().mode().unwrap();
            let mut bytes = Vec::new();
            entry.read_to_end(&mut bytes).unwrap();
            members.insert(name, (mode, bytes));
        }
        assert_eq!(
            members[Path::new("actual-host-callback-reference/actual-node-executable.asset")],
            (0o555, b"actual node bytes".to_vec())
        );
        assert_eq!(
            members
                [Path::new("actual-host-callback-reference/fresh-reference/source/home/input.js")]
            .1,
            b"original source"
        );
        assert_eq!(
            members[Path::new("host-reference-drift-controls/refusal.json")].1,
            b"retained refusal"
        );
        assert!(!members.contains_key(Path::new("cargo-target/cache.asset")));
        let inventory: Value =
            serde_json::from_slice(&fs::read(root.path().join(INVENTORY)).unwrap()).unwrap();
        assert!(
            inventory["full_inventory"]["files"]
                .as_array()
                .unwrap()
                .iter()
                .any(|row| row["path_utf8"] == "cargo-target/cache.asset"
                    && row["sha256"] == files::hash(b"cache bytes"))
        );
        assert!(archive(root.path()).is_err());
    }

    #[test]
    fn a_relative_link_is_retained_and_an_escaping_link_refuses() {
        let root = fixture();
        symlink(
            "actual-host-callback-reference/actual-node-executable.asset",
            root.path().join("node-link"),
        )
        .unwrap();
        assert_eq!(archive(root.path()).unwrap()["passed"], true);
        let refused = fixture();
        symlink("../outside", refused.path().join("node-link")).unwrap();
        assert!(
            archive(refused.path())
                .unwrap_err()
                .contains("escaping evidence symlink")
        );
        assert!(!refused.path().join(ARCHIVE).exists());
    }

    #[test]
    fn a_permission_loss_in_the_archive_is_a_refusal() {
        let root = fixture();
        let mut expected = BTreeMap::new();
        expected.insert(
            STANDARD.encode("node.asset"),
            json!({"kind":"file","mode":0o555,"bytes":4,"sha256":files::hash(b"node")}),
        );
        let mut bundle = tar::Builder::new(flate2::write::GzEncoder::new(
            fs::File::create(root.path().join("wrong.tar.gz")).unwrap(),
            flate2::Compression::default(),
        ));
        let mut header = tar::Header::new_gnu();
        header.set_mode(0o644);
        header.set_size(4);
        header.set_cksum();
        bundle
            .append_data(&mut header, "node.asset", &b"node"[..])
            .unwrap();
        bundle.into_inner().unwrap().finish().unwrap();
        assert!(
            verify(&root.path().join("wrong.tar.gz"), &expected)
                .unwrap_err()
                .contains("mode differs")
        );
    }
}
