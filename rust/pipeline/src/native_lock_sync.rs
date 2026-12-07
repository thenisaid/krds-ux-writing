//! Record the actual native producer's complete lock scope without accepting candidates.
mod qualification;
pub use qualification::{before_lift, qualify_after_lift};

use crate::{Result, files, lift_fixture_custody::ExecutedFixtureCustody, runner::Runner, stage};
use serde_json::{Value, json};
use std::{collections::BTreeMap, fs, path::Path};

type Inputs = BTreeMap<String, Value>;

const LOCKS: &[(&str, &str, u64, &str)] = &[
    (
        "app",
        "krds-server",
        47095,
        "9212cd0bf6022da622b0660057f26a519a6ed593359f9ab3c62f93eccd3595a1",
    ),
    (
        "server-rs",
        "server-rs",
        38982,
        "3d2256d528eb256be61559191dcdd53a44537e888be9eb5605ded71c365cb7eb",
    ),
    (
        "domain-core",
        "domain-core",
        5669,
        "675e15bee074d77a56209489f8e646dace25502c6e094242b0d3d2d699c6fb73",
    ),
    (
        "generation-core",
        "krds-generation-core",
        35734,
        "4a94e4e15042896f3b44781c005cf6e1cb8746e16e8b6e45c5b4dd9de5b82821",
    ),
    (
        "http-host",
        "krds-http-host",
        46995,
        "0693d27f802a82fb33e7cd5d83466acf08124cd598bb5f7be97ba27f994b238b",
    ),
    (
        "package",
        "krds-package",
        13832,
        "5fdadf82db9c20fb08f09f359d10879b74e9abbe0fc0e3095c14e3414002f83a",
    ),
];

fn ordinary_lock(source: &Path, crate_name: &str) -> Result<Value> {
    let mut path = source.to_path_buf();
    for part in ["rust", crate_name, "Cargo.lock"] {
        path.push(part);
        let metadata = fs::symlink_metadata(&path)
            .map_err(|error| format!("native lock input {}: {error}", path.display()))?;
        if metadata.file_type().is_symlink()
            || (part == "Cargo.lock" && !metadata.is_file())
            || (part != "Cargo.lock" && !metadata.is_dir())
        {
            return Err(format!(
                "native lock input must be ordinary: {}",
                path.display()
            ));
        }
    }
    let bytes = files::read(&path)?;
    Ok(json!({"bytes":bytes.len(),"sha256":files::hash(&bytes),"mode":files::mode(&path)?}))
}

fn lock_inputs(source: &Path) -> Result<Inputs> {
    LOCKS
        .iter()
        .map(|(directory, _, _, _)| {
            Ok((
                format!("rust/{directory}/Cargo.lock"),
                ordinary_lock(source, directory)?,
            ))
        })
        .collect()
}

/// The six original identities are frozen before the actual producer runs.
pub struct OriginalNativeLocks {
    source: std::path::PathBuf,
    rows: Inputs,
}

pub fn original(source: &Path) -> Result<OriginalNativeLocks> {
    let rows = lock_inputs(source)?;
    for (directory, _, bytes, hash) in LOCKS {
        let path = format!("rust/{directory}/Cargo.lock");
        if rows.get(&path) != Some(&json!({"bytes":bytes,"sha256":hash,"mode":0o644})) {
            return Err(format!("original native lock identity changed: {path}"));
        }
    }
    Ok(OriginalNativeLocks {
        source: source.to_path_buf(),
        rows,
    })
}

impl OriginalNativeLocks {
    pub fn protect(&self, original: &Inputs) -> Result<Inputs> {
        if lock_inputs(&self.source)? != self.rows {
            return Err("original native locks changed before protection".into());
        }
        let mut protected = original.clone();
        for (path, row) in &self.rows {
            if protected.get(path).is_some_and(|existing| existing != row) {
                return Err(format!(
                    "native lock protection collides with a prior guard row: {path}"
                ));
            }
            protected.insert(path.clone(), row.clone());
        }
        Ok(protected)
    }
}

fn native_inputs(source: &Path) -> Result<Inputs> {
    let mut inputs = stage::inputs(source)?;
    inputs.extend(stage::app_inputs(source)?);
    Ok(inputs
        .into_iter()
        .filter(|(path, _)| {
            LOCKS.iter().any(|(directory, _, _, _)| {
                path == &format!("rust/{directory}")
                    || path.starts_with(&format!("rust/{directory}/"))
            })
        })
        .collect())
}

fn validate_metadata(source: &Path, directory: &str, name: &str, raw: &[u8]) -> Result<Value> {
    let metadata: Value = serde_json::from_slice(raw).map_err(|error| error.to_string())?;
    let manifest = files::p(&source.join("rust").join(directory).join("Cargo.toml"))?;
    let packages = metadata["packages"]
        .as_array()
        .ok_or("resolved metadata omitted packages")?;
    let matching: Vec<_> = packages
        .iter()
        .filter(|package| package["manifest_path"] == manifest)
        .collect();
    if matching.len() != 1 || matching[0]["name"] != name {
        return Err(format!(
            "resolved metadata did not consume the exact native manifest: {manifest}"
        ));
    }
    let root = &matching[0]["id"];
    if root.as_str().is_none()
        || metadata["resolve"]["root"] != *root
        || !metadata["resolve"]["nodes"]
            .as_array()
            .is_some_and(|nodes| nodes.iter().any(|node| node["id"] == *root))
        || !metadata["workspace_members"]
            .as_array()
            .is_some_and(|members| members.contains(root))
        || metadata["workspace_root"] != files::p(&source.join("rust").join(directory))?
    {
        return Err(format!(
            "complete resolved locked metadata is absent or belongs to another native root: {manifest}"
        ));
    }
    Ok(
        json!({"manifest":manifest,"package":name,"root":root,"packages":packages.len(),
        "resolve_nodes":metadata["resolve"]["nodes"].as_array().map(Vec::len),
        "full_resolution":true,"stdout_sha256":files::hash(raw)}),
    )
}

/// This diagnostic never projects or accepts any additional native lock row.
pub fn observe_after_lift(
    source: &Path,
    before: &OriginalNativeLocks,
    fixture: &ExecutedFixtureCustody,
    runner: &mut Runner,
) -> Result<Value> {
    let mut observations = Vec::new();
    let observed_locks = lock_inputs(source);
    let phase_inputs = native_inputs(source);
    let result = (|| -> Result<()> {
        if source != before.source
            || fixture.report()["phase"] != "after-lift"
            || fixture.report()["passed"] != true
            || fixture.report()["completed"] != true
            || fixture.report()["native_lock_cleanup_qualified"] != true
        {
            return Err(
                "native lock observation requires the actual same-run opaque after-lift proof"
                    .into(),
            );
        }
        observed_locks.as_ref().map_err(Clone::clone)?;
        let frozen = phase_inputs.as_ref().map_err(Clone::clone)?;
        for (directory, name, _, _) in LOCKS
            .iter()
            .filter(|(directory, _, _, _)| !matches!(*directory, "generation-core" | "http-host"))
        {
            let before_command = native_inputs(source);
            let event_index = runner.events.len();
            let mut target = None;
            let command_result = (|| {
                if before_command.as_ref().map_err(Clone::clone)? != frozen {
                    return Err("native source changed before a resolved metadata command".into());
                }
                target = Some(files::reserve(
                    &runner
                        .out
                        .join(format!("native-lock-resolved-target-{directory}")),
                )?);
                let mut command = runner.command(
                    "cargo",
                    &[
                        format!("+{}", crate::RUST_VERSION),
                        "metadata".into(),
                        "--locked".into(),
                        "--format-version".into(),
                        "1".into(),
                        "--manifest-path".into(),
                        files::p(&source.join("rust").join(directory).join("Cargo.toml"))?,
                    ],
                    source,
                )?;
                command.env(
                    "CARGO_TARGET_DIR",
                    target
                        .as_ref()
                        .ok_or("missing fresh native lock metadata target")?,
                );
                let output = runner.observe(
                    &format!("unaccepted native lock full resolved metadata: {directory}"),
                    &mut command,
                )?;
                if output.exit_code != Some(0) || output.timed_out || output.signal.is_some() {
                    return Err(format!(
                        "native lock full resolved metadata failed: {directory}"
                    ));
                }
                validate_metadata(source, directory, name, &output.stdout.decode()?)
            })();
            let after_command = native_inputs(source);
            let unchanged = before_command.as_ref().ok() == after_command.as_ref().ok()
                && before_command.as_ref().ok() == Some(frozen);
            observations.push(json!({"package":directory,"before":before_command.as_ref().ok(),
                "before_error":before_command.as_ref().err(),"after":after_command.as_ref().ok(),
                "after_error":after_command.as_ref().err(),"all_six_native_packages_unchanged":unchanged,
                "resolved":command_result.as_ref().ok(),"error":command_result.as_ref().err(),
                "event_index":event_index,"event":runner.events.get(event_index),"cargo_target_dir":target,
                "candidate_is_accepted":false}));
            command_result?;
            if !unchanged {
                return Err(format!(
                    "resolved metadata changed a complete native source map: {directory}"
                ));
            }
        }
        Ok(())
    })();
    let final_locks = lock_inputs(source);
    let result = result.and_then(|()| {
        if final_locks.as_ref().map_err(Clone::clone)?
            != observed_locks.as_ref().map_err(Clone::clone)?
        {
            return Err("native lock observation changed the original observed after rows".into());
        }
        Ok(())
    });
    let report = json!({"schema":"krds/observed-unaccepted-native-lock-sync@1",
        "source":source,"before":before.rows,"after":observed_locks.as_ref().ok(),
        "after_error":observed_locks.as_ref().err(),"final_locks":final_locks.as_ref().ok(),
        "final_lock_error":final_locks.as_ref().err(),"phase_inputs":phase_inputs.as_ref().ok(),
        "phase_inputs_error":phase_inputs.as_ref().err(),"checks":observations,
        "required_resolved_metadata_packages":["app","server-rs","domain-core","package"],
        "required_resolved_metadata_checks":4,
        "full_resolution_observed":result.is_ok(),"error":result.as_ref().err(),
        "fixture_after_lift_proof":fixture.report(),"qualification":false,
        "additional_native_transitions_accepted":false,
        "policy":"actual after modes and bytes are evidence only; extra app/server/domain changes still refuse the original protected map"});
    files::json(
        &runner.out.join("lift-native-lock-observations.json"),
        &report,
    )?;
    result?;
    Ok(report)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn model() -> tempfile::TempDir {
        let directory = tempfile::tempdir().unwrap();
        for (name, _, _, _) in LOCKS {
            files::create(
                &directory.path().join("rust").join(name).join("Cargo.lock"),
                b"private lock control\n",
            )
            .unwrap();
            files::create(
                &directory.path().join("rust").join(name).join("Cargo.toml"),
                b"private manifest control\n",
            )
            .unwrap();
        }
        for name in ["MAP.md", "RULES.md", "DECISIONS.md"] {
            files::create(
                &directory.path().join("rust").join(name),
                b"private source control\n",
            )
            .unwrap();
        }
        directory
    }

    fn metadata(source: &Path) -> Value {
        let root = "path+file:///private/native/app#krds-server@0.1.0";
        json!({"packages":[{"name":"krds-server","id":root,
            "manifest_path":source.join("rust").join("app").join("Cargo.toml")}],
            "workspace_root":source.join("rust").join("app"),"workspace_members":[root],
            "resolve":{"root":root,"nodes":[{"id":root,"dependencies":[]}]}})
    }

    #[test]
    fn all_original_rows_are_added_without_replacing_recordings_or_prior_guards() {
        let model = model();
        let proof = OriginalNativeLocks {
            source: model.path().to_path_buf(),
            rows: lock_inputs(model.path()).unwrap(),
        };
        let record = json!({"bytes":7,"sha256":"private recording control","mode":0o644});
        let original = BTreeMap::from([("rust/private/cases.jsonl".into(), record.clone())]);
        let guarded = proof.protect(&original).unwrap();
        assert_eq!(guarded.len(), original.len() + 6);
        assert_eq!(guarded["rust/private/cases.jsonl"], record);
        for (path, row) in &proof.rows {
            assert_eq!(guarded[path], *row);
        }
        let mut collision = original.clone();
        collision.insert(
            "rust/app/Cargo.lock".into(),
            json!({"bytes":1,"sha256":"unqualified","mode":0o644}),
        );
        assert!(proof.protect(&collision).is_err());
        fs::write(
            model.path().join("rust/server-rs/Cargo.lock"),
            b"changed private lock",
        )
        .unwrap();
        assert!(proof.protect(&original).is_err());
    }

    #[test]
    fn missing_or_unqualified_original_lock_bytes_refuse() {
        let model = model();
        assert!(original(model.path()).is_err());
        fs::remove_file(model.path().join("rust/domain-core/Cargo.lock")).unwrap();
        assert!(lock_inputs(model.path()).is_err());
    }

    #[cfg(unix)]
    #[test]
    fn lock_aliases_and_nonordinary_parents_refuse() {
        let model = model();
        let lock = model.path().join("rust/app/Cargo.lock");
        fs::remove_file(&lock).unwrap();
        std::os::unix::fs::symlink("../server-rs/Cargo.lock", &lock).unwrap();
        assert!(lock_inputs(model.path()).is_err());
        fs::remove_file(&lock).unwrap();
        fs::create_dir(&lock).unwrap();
        assert!(lock_inputs(model.path()).is_err());
    }

    #[test]
    fn resolved_metadata_requires_the_exact_manifest_and_complete_root_graph() {
        let model = model();
        let value = metadata(model.path());
        assert!(
            validate_metadata(
                model.path(),
                "app",
                "krds-server",
                &serde_json::to_vec(&value).unwrap()
            )
            .is_ok()
        );
        for changed in [
            {
                let mut v = value.clone();
                v["resolve"] = json!(null);
                v
            },
            {
                let mut v = value.clone();
                v["resolve"]["nodes"] = json!([]);
                v
            },
            {
                let mut v = value.clone();
                v["workspace_members"] = json!([]);
                v
            },
            {
                let mut v = value.clone();
                v["packages"][0]["manifest_path"] =
                    json!(model.path().join("rust/server-rs/Cargo.toml"));
                v
            },
            {
                let mut v = value.clone();
                v["packages"][0]["name"] = json!("another-native-root");
                v
            },
        ] {
            assert!(
                validate_metadata(
                    model.path(),
                    "app",
                    "krds-server",
                    &serde_json::to_vec(&changed).unwrap()
                )
                .is_err()
            );
        }
    }

    #[test]
    fn complete_native_snapshot_retains_extra_locks_manifests_and_fixture_changes() {
        for path in [
            "rust/app/Cargo.lock",
            "rust/server-rs/Cargo.toml",
            "rust/domain-core/tests/private.json",
        ] {
            let model = model();
            let before = native_inputs(model.path()).unwrap();
            let file = model.path().join(path);
            if file.exists() {
                fs::write(&file, b"changed private source").unwrap();
            } else {
                files::create(&file, b"new private fixture").unwrap();
            }
            assert_ne!(native_inputs(model.path()).unwrap(), before);
        }
    }
}
