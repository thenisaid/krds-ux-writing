use crate::Result;
use krds_pipeline::{files, runner::Runner, stage, upstream_source};
use serde_json::{Value, json};
use std::{
    fs::{self, OpenOptions},
    io::Write,
    path::Path,
    time::{SystemTime, UNIX_EPOCH},
};

pub const BIN: &str = "rust/build/npm-cli/krds-lint.exe";
pub const INTEGRITY: &str = "rust/build/npm-cli/package-integrity.json";

fn ordinary_directory(root: &Path, relative: &Path) -> Result<()> {
    let mut path = root.to_path_buf();
    for component in relative.components() {
        if !matches!(component, std::path::Component::Normal(_)) {
            return Err("npm preparation directory escaped its source".into());
        }
        path.push(component);
        match fs::symlink_metadata(&path) {
            Ok(info) if info.is_dir() && !info.file_type().is_symlink() => {}
            Ok(_) => {
                return Err(format!(
                    "npm preparation directory is not ordinary: {}",
                    path.display()
                ));
            }
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                fs::create_dir(&path).map_err(|error| error.to_string())?;
            }
            Err(error) => return Err(error.to_string()),
        }
    }
    Ok(())
}

fn regular(path: &Path) -> Result<Vec<u8>> {
    let info = fs::symlink_metadata(path).map_err(|error| error.to_string())?;
    if !info.is_file() || info.file_type().is_symlink() {
        return Err(format!(
            "npm preparation input is not an ordinary file: {}",
            path.display()
        ));
    }
    files::read(path)
}

struct Lock {
    path: std::path::PathBuf,
    token: Vec<u8>,
}

impl Drop for Lock {
    fn drop(&mut self) {
        if fs::read(&self.path).ok().as_deref() == Some(self.token.as_slice()) {
            let _ = fs::remove_file(&self.path);
        }
    }
}

fn verify_previous(source: &Path, directory: &Path) -> Result<()> {
    for entry in fs::read_dir(directory).map_err(|error| error.to_string())? {
        let entry = entry.map_err(|error| error.to_string())?;
        if ![
            "owner.json",
            "runs",
            ".prepare.lock",
            "krds-lint.exe",
            "package-integrity.json",
        ]
        .iter()
        .any(|name| entry.file_name() == *name)
        {
            return Err(format!(
                "unowned npm preparation entry: {}",
                entry.path().display()
            ));
        }
    }
    let binary = source.join(BIN);
    let integrity = source.join(INTEGRITY);
    match (binary.exists(), integrity.exists()) {
        (false, false) => Ok(()),
        (true, true) => {
            let record: Value =
                serde_json::from_slice(&regular(&integrity)?).map_err(|error| error.to_string())?;
            let bytes = regular(&binary)?;
            if record["schema"] != "krds/native-npm-cli-integrity@1"
                || record["binary"]["path"] != BIN
                || record["binary"]["bytes"] != bytes.len()
                || record["binary"]["sha256"] != files::hash(&bytes)
                || record["binary"]["mode"] != files::mode(&binary)?
            {
                return Err("the previously prepared npm CLI bytes or modes changed".into());
            }
            Ok(())
        }
        _ => Err("incomplete prior npm CLI preparation remains preserved".into()),
    }
}

pub fn prepare(source: &Path) -> Result<Value> {
    let source = fs::canonicalize(source).map_err(|error| error.to_string())?;
    let package_raw = regular(&source.join("package.json"))?;
    let package: Value = serde_json::from_slice(&package_raw).map_err(|error| error.to_string())?;
    if package["name"] != "krds-lint" || package["bin"]["krds-lint"] != BIN {
        return Err("npm CLI preparation requires its explicit native bin interface".into());
    }
    ordinary_directory(&source, Path::new("rust/build"))?;
    let directory = source.join("rust/build/npm-cli");
    let owner = json!({"schema":"krds/native-npm-cli-owner@1","source":source});
    if directory.exists() {
        let info = fs::symlink_metadata(&directory).map_err(|error| error.to_string())?;
        if !info.is_dir() || info.file_type().is_symlink() {
            return Err("npm CLI preparation refuses an aliased output directory".into());
        }
        let actual: Value = serde_json::from_slice(&regular(&directory.join("owner.json"))?)
            .map_err(|error| error.to_string())?;
        if actual != owner {
            return Err("npm CLI preparation refuses an existing unowned directory".into());
        }
    } else {
        fs::create_dir(&directory).map_err(|error| error.to_string())?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            fs::set_permissions(&directory, fs::Permissions::from_mode(0o700))
                .map_err(|error| error.to_string())?;
        }
        files::json(&directory.join("owner.json"), &owner)?;
    }
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|error| error.to_string())?
        .as_nanos();
    let token = format!("{stamp}-{}\n", std::process::id()).into_bytes();
    let path = directory.join(".prepare.lock");
    OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&path)
        .and_then(|mut file| file.write_all(&token))
        .map_err(|error| error.to_string())?;
    let _lock = Lock { path, token };
    verify_previous(&source, &directory)?;
    ordinary_directory(&source, Path::new("rust/build/npm-cli/runs"))?;
    ordinary_directory(&source, Path::new("rust/build/npm-cli-build-target"))?;
    let run = directory
        .join("runs")
        .join(format!("{stamp}-{}", std::process::id()));
    let mut runner = Runner::new(&run, None)?;
    upstream_source::materialize(&source, &runner.out)?;
    let before = stage::inputs(&source)?;
    files::json(&run.join("source-before.json"), &json!(before))?;
    let manifest = source.join("rust/cli/Cargo.toml");
    let target = source.join("rust/build/npm-cli-build-target");
    for (name, args) in [
        (
            "complete locked CLI dependency metadata",
            vec![
                "+1.99.1",
                "metadata",
                "--locked",
                "--format-version",
                "1",
                "--manifest-path",
            ],
        ),
        (
            "locked native CLI for npm installation",
            vec![
                "+1.99.1",
                "build",
                "--locked",
                "--release",
                "--bin",
                "krds-lint",
                "--manifest-path",
            ],
        ),
    ] {
        let mut args = args.into_iter().map(str::to_owned).collect::<Vec<_>>();
        args.push(files::p(&manifest)?);
        let mut command = runner.command("cargo", &args, &source)?;
        command.env("CARGO_TARGET_DIR", &target);
        runner.run_command(name, command)?;
    }
    let produced = target.join("release").join(if cfg!(windows) {
        "krds-lint.exe"
    } else {
        "krds-lint"
    });
    let bytes = regular(&produced)?;
    let native = match std::env::consts::OS {
        "linux" => bytes.starts_with(b"\x7fELF"),
        "macos" => bytes.starts_with(&[0xcf, 0xfa, 0xed, 0xfe]),
        "windows" => bytes.starts_with(b"MZ"),
        _ => false,
    };
    if !native {
        return Err("the prepared CLI is not an executable for this actual native host".into());
    }
    let after = stage::inputs(&source)?;
    files::json(&run.join("source-after.json"), &json!(after))?;
    if before != after || regular(&source.join("package.json"))? != package_raw {
        return Err("npm preparation changed its actual source inputs".into());
    }
    let retained = run.join("krds-lint.exe");
    files::copy(&produced, &retained)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&retained, fs::Permissions::from_mode(0o755))
            .map_err(|error| error.to_string())?;
    }
    let platform = match std::env::consts::OS {
        "macos" => "darwin",
        "windows" => "win32",
        os => os,
    };
    let architecture = match std::env::consts::ARCH {
        "aarch64" => "arm64",
        "x86_64" => "x64",
        architecture => architecture,
    };
    let integrity = json!({"schema":"krds/native-npm-cli-integrity@1","platform":platform,"architecture":architecture,
        "binary":{"path":BIN,"bytes":bytes.len(),"sha256":files::hash(&bytes),"mode":files::mode(&retained)?},
        "source_package":{"bytes":package_raw.len(),"sha256":files::hash(&package_raw)},
        "source_inputs_before_sha256":files::hash(&serde_json::to_vec(&before).map_err(|error| error.to_string())?),
        "source_inputs_after_sha256":files::hash(&serde_json::to_vec(&after).map_err(|error| error.to_string())?),
        "source_inputs_unchanged":true,"rust":"1.99.1","commands":run.join("commands.json")});
    files::json(&run.join("package-integrity.json"), &integrity)?;
    fs::copy(&retained, source.join(BIN)).map_err(|error| error.to_string())?;
    fs::write(
        source.join(INTEGRITY),
        serde_json::to_vec_pretty(&integrity).map_err(|error| error.to_string())?,
    )
    .map_err(|error| error.to_string())?;
    verify_previous(&source, &directory)?;
    Ok(
        json!({"passed":true,"native_cli":source.join(BIN),"integrity":source.join(INTEGRITY),"immutable_run":run}),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};

    #[test]
    fn an_existing_foreign_npm_output_is_preserved_before_any_compiler_runs() {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let root = std::env::temp_dir().join(format!(
            "krds-npm-ownership-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&root).unwrap();
        fs::create_dir_all(root.join("rust/build/npm-cli")).unwrap();
        let package = json!({"name":"krds-lint","bin":{"krds-lint":BIN}});
        let package = serde_json::to_vec(&package).unwrap();
        fs::write(root.join("package.json"), &package).unwrap();
        fs::write(
            root.join("rust/build/npm-cli/owner.json"),
            b"{\"schema\":\"foreign\"}",
        )
        .unwrap();
        fs::write(
            root.join("rust/build/npm-cli/user.txt"),
            b"unchanged user bytes",
        )
        .unwrap();
        assert!(prepare(&root).unwrap_err().contains("unowned directory"));
        assert_eq!(fs::read(root.join("package.json")).unwrap(), package);
        assert_eq!(
            fs::read(root.join("rust/build/npm-cli/user.txt")).unwrap(),
            b"unchanged user bytes"
        );
        assert!(!root.join("rust/build/npm-cli/runs").exists());
        assert!(!root.join("rust/build/npm-cli-build-target").exists());
        fs::remove_dir_all(root).unwrap();
    }
}
