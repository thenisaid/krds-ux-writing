//! Native implementation of the shell tool's byte-oriented env edits.
use base64::{Engine, engine::general_purpose::STANDARD};
use serde_json::{Map, Value, json};
use std::{fs, io::Write, path::Path};

const LOCAL: &str = "http://localhost:8200/krds";
const CLOUD: &str = "https://api.anthropic.com/v1";

fn lines(bytes: &[u8]) -> impl Iterator<Item = &[u8]> {
    bytes
        .split(|c| *c == b'\n')
        .enumerate()
        .filter_map(move |(i, line)| {
            if line.is_empty()
                && (bytes.is_empty()
                    || (bytes.ends_with(b"\n")
                        && i == bytes.iter().filter(|c| **c == b'\n').count()))
            {
                None
            } else {
                Some(line)
            }
        })
}

fn upsert(bytes: &[u8], key: &str, value: &str) -> Vec<u8> {
    let prefix = format!("{key}=");
    let replacement = format!("{key}={value}\n");
    let mut out = Vec::new();
    let mut replaced = false;
    for line in lines(bytes) {
        // BSD awk prints a C string; the Linux original uses GNU awk, which
        // preserves embedded NUL bytes and the rest of the input record.
        let line = if cfg!(target_os = "linux") {
            line
        } else {
            line.split(|byte| *byte == 0).next().unwrap_or_default()
        };
        if line.starts_with(prefix.as_bytes()) {
            out.extend_from_slice(replacement.as_bytes());
            replaced = true;
        } else {
            out.extend_from_slice(line);
            out.push(b'\n');
        }
    }
    if !replaced {
        out.extend_from_slice(replacement.as_bytes());
    }
    out
}

fn remove(bytes: &[u8], key: &str) -> Vec<u8> {
    let prefix = format!("{key}=");
    let mut out = Vec::new();
    for line in lines(bytes) {
        if !line.starts_with(prefix.as_bytes()) {
            out.extend_from_slice(line);
            out.push(b'\n');
        }
    }
    out
}

fn matches_line(bytes: &[u8], line: &str) -> bool {
    lines(bytes).any(|l| l == line.as_bytes())
}

fn create_temp() -> Result<tempfile::NamedTempFile, String> {
    tempfile::Builder::new()
        .prefix("tmp.")
        .rand_bytes(10)
        .tempfile_in(super::platform::mktemp_directory()?)
        .map_err(|e| format!("mktemp: {e}"))
}

fn replace_file(path: &Path, bytes: &[u8]) -> Result<(), String> {
    let mut file = create_temp()?;
    file.write_all(bytes).map_err(|e| format!("write: {e}"))?;
    let destination = if path.is_dir() {
        path.join(file.path().file_name().unwrap_or_default())
    } else {
        path.to_path_buf()
    };
    // mv replaces destination symlinks and moves into directory destinations.
    file.persist(&destination)
        .map_err(|e| format!("mv: {}: {}", destination.display(), os_message(&e.error)))?;
    Ok(())
}

#[cfg(unix)]
fn mode(path: &Path, follow: bool) -> u32 {
    use std::os::unix::fs::PermissionsExt;
    let metadata = if follow {
        fs::metadata(path)
    } else {
        fs::symlink_metadata(path)
    };
    metadata
        .map(|m| m.permissions().mode() & 0o777)
        .unwrap_or(0)
}
#[cfg(not(unix))]
fn mode(_path: &Path, _follow: bool) -> u32 {
    0o644
}

fn copy_cp(source: &Path, destination: &Path) -> Result<(), String> {
    let destination = if destination.is_dir() {
        destination.join(source.file_name().unwrap_or_default())
    } else {
        destination.to_path_buf()
    };
    let existing_metadata = fs::metadata(&destination).ok();
    #[cfg(unix)]
    if let (Ok(source_metadata), Some(destination_metadata)) =
        (fs::metadata(source), &existing_metadata)
    {
        use std::os::unix::fs::MetadataExt;
        if source_metadata.dev() == destination_metadata.dev()
            && source_metadata.ino() == destination_metadata.ino()
        {
            if cfg!(target_os = "linux") {
                return Err(format!(
                    "cp: '{}' and '{}' are the same file",
                    source.display(),
                    destination.display()
                ));
            }
            return Err(format!(
                "cp: {} and {} are identical (not copied).",
                destination.display(),
                source.display()
            ));
        }
    }
    let existing = existing_metadata.map(|m| m.permissions());
    // cp diagnoses a failed source open using the source path, before writing.
    let _source = fs::File::open(source)
        .map_err(|e| format!("cp: {}: {}", source.display(), os_message(&e)))?;
    // GNU cp refuses a dangling destination symlink unless POSIXLY_CORRECT
    // requests its documented legacy behavior. Checking before the write also
    // preserves a missing target whose parent directory already exists.
    if cfg!(target_os = "linux")
        && std::env::var_os("POSIXLY_CORRECT").is_none()
        && fs::symlink_metadata(&destination).is_ok_and(|meta| meta.is_symlink())
        && fs::metadata(&destination)
            .is_err_and(|error| error.kind() == std::io::ErrorKind::NotFound)
    {
        return Err(format!(
            "cp: not writing through dangling symlink '{}'",
            destination.display()
        ));
    }
    fs::copy(source, &destination)
        .map_err(|e| format!("cp: {}: {}", destination.display(), os_message(&e)))?;
    if let Some(permissions) = existing {
        fs::set_permissions(destination, permissions).map_err(|e| e.to_string())?;
    } else {
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let probe = tempfile::tempdir_in(destination.parent().unwrap_or(Path::new(".")))
                .map_err(|e| e.to_string())?;
            let directory = probe.path().join("mode");
            fs::create_dir(&directory).map_err(|e| e.to_string())?;
            let permitted = mode(&directory, true);
            fs::set_permissions(
                &destination,
                fs::Permissions::from_mode(mode(source, true) & permitted),
            )
            .map_err(|e| e.to_string())?;
        }
    }
    Ok(())
}

pub fn run_switch_at(
    args: &[String],
    root: &Path,
    invocation: &str,
) -> Result<(String, String, i32), String> {
    let env_path = root.join(".env");
    let backup = root.join(".env.cloud-backup");
    let mode_arg = args
        .first()
        .filter(|s| !s.is_empty())
        .map(String::as_str)
        .unwrap_or("local");
    let touch = if env_path.exists() {
        let now = std::time::SystemTime::now();
        fs::set_times(
            &env_path,
            fs::FileTimes::new().set_accessed(now).set_modified(now),
        )
    } else {
        fs::OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(false)
            .open(&env_path)
            .map(|_| ())
    };
    if let Err(error) = touch {
        let stderr = if cfg!(target_os = "linux") {
            format!(
                "touch: cannot touch '{}': {}\n",
                env_path.display(),
                os_message(&error)
            )
        } else {
            format!("touch: {}: {}\n", env_path.display(), os_message(&error))
        };
        return Ok((String::new(), stderr, 1));
    }
    if !matches!(mode_arg, "local" | "cloud") {
        return Ok((
            format!("Usage: {invocation} [local|cloud]\n"),
            String::new(),
            1,
        ));
    }
    if env_path.is_dir() {
        if mode_arg == "local" {
            let copy_error = if cfg!(target_os = "linux") {
                format!(
                    "cp: -r not specified; omitting directory '{}'\n",
                    env_path.display()
                )
            } else {
                format!("cp: {} is a directory (not copied).\n", env_path.display())
            };
            return Ok((
                String::new(),
                format!("grep: {}: Is a directory\n{copy_error}", env_path.display()),
                1,
            ));
        }
        let stdout;
        let mut stderr = format!("grep: {}: Is a directory\n", env_path.display());
        if backup.is_file() {
            if let Err(error) = copy_cp(&backup, &env_path) {
                return Ok((String::new(), format!("{error}\n"), 1));
            }
            stdout = format!("Restored KRDS cloud settings from {}\n", backup.display());
        } else {
            // BSD awk accepts empty directory input. GNU awk also skips it,
            // but emits a warning before the two ignored grep failures.
            if cfg!(target_os = "linux") {
                stderr.insert_str(
                    0,
                    &format!(
                        "awk: cmd. line:2: warning: command line argument `{}' is a directory: skipped\n",
                        env_path.display()
                    ),
                );
            }
            if let Err(error) = replace_file(&env_path, &upsert(&[], "ANTHROPIC_BASE_URL", CLOUD)) {
                return Ok((String::new(), format!("{error}\n"), 1));
            }
            stdout = format!(
                "No {} found.\nRestored the default Anthropic base URL only.\nSet ANTHROPIC_API_KEY manually if you want cloud inference.\n",
                backup.display()
            );
            stderr.push_str(&format!("grep: {}: Is a directory\n", env_path.display()));
        }
        return Ok((format!("{stdout}\nCurrent KRDS AI settings:\n"), stderr, 0));
    }
    let mut bytes = match if mode_arg == "cloud" && backup.is_file() {
        Ok(Vec::new())
    } else {
        fs::read(&env_path)
    } {
        Ok(bytes) => bytes,
        Err(error) if mode_arg == "local" => {
            let message = os_message(&error);
            return Ok((
                String::new(),
                format!(
                    "grep: {}: {message}\ncp: {}: {message}\n",
                    env_path.display(),
                    env_path.display()
                ),
                1,
            ));
        }
        Err(_) => {
            // The shell creates its temporary output before awk opens input.
            // A failed awk leaves this empty file behind, as the source does.
            let temp = match create_temp() {
                Ok(temp) => temp,
                Err(error) => return Ok((String::new(), format!("{error}\n"), 1)),
            };
            temp.keep().map_err(|e| e.to_string())?;
            return Ok((
                String::new(),
                format!(
                    "awk: can't open file {}\n source line number 2\n",
                    env_path.display()
                ),
                2,
            ));
        }
    };
    let mut stdout = String::new();
    match mode_arg {
        "local" => {
            if !matches_line(&bytes, &format!("ANTHROPIC_BASE_URL={LOCAL}"))
                && let Err(error) = copy_cp(&env_path, &backup)
            {
                return Ok((stdout, format!("{error}\n"), 1));
            }
            bytes = upsert(&bytes, "ANTHROPIC_BASE_URL", LOCAL);
            if let Err(error) = replace_file(&env_path, &bytes) {
                return Ok((stdout, format!("{error}\n"), 1));
            }
            bytes = upsert(&bytes, "ANTHROPIC_API_KEY", "local-llm");
            if let Err(error) = replace_file(&env_path, &bytes) {
                return Ok((stdout, format!("{error}\n"), 1));
            }
            stdout.push_str("Switched KRDS to LOCAL LLM\nStart LLangs from ~/Desktop/LLangs with:\n  ollama serve\n  ./start.sh\nIndex once with:\n  curl -X POST http://localhost:8200/v1/index/krds\n");
        }
        "cloud" => {
            if backup.is_file() {
                if let Err(error) = copy_cp(&backup, &env_path) {
                    return Ok((stdout, format!("{error}\n"), 1));
                }
                stdout.push_str(&format!(
                    "Restored KRDS cloud settings from {}\n",
                    backup.display()
                ));
                bytes = match fs::read(&env_path) {
                    Ok(bytes) => bytes,
                    Err(error) => {
                        return Ok((
                            format!("{stdout}\nCurrent KRDS AI settings:\n"),
                            format!("grep: {}: {}\n", env_path.display(), os_message(&error)),
                            0,
                        ));
                    }
                };
            } else {
                bytes = upsert(&bytes, "ANTHROPIC_BASE_URL", CLOUD);
                if let Err(error) = replace_file(&env_path, &bytes) {
                    return Ok((stdout, format!("{error}\n"), 1));
                }
                if matches_line(&bytes, "ANTHROPIC_API_KEY=local-llm") {
                    bytes = remove(&bytes, "ANTHROPIC_API_KEY");
                    if let Err(error) = replace_file(&env_path, &bytes) {
                        return Ok((stdout, format!("{error}\n"), 1));
                    }
                }
                stdout.push_str(&format!("No {} found.\nRestored the default Anthropic base URL only.\nSet ANTHROPIC_API_KEY manually if you want cloud inference.\n",backup.display()));
            }
        }
        _ => {}
    }
    stdout.push_str("\nCurrent KRDS AI settings:\n");
    if bytes.contains(&0)
        && lines(&bytes).any(|line| {
            line.starts_with(b"ANTHROPIC_BASE_URL=") || line.starts_with(b"ANTHROPIC_API_KEY=")
        })
    {
        if cfg!(target_os = "linux") {
            return Ok((
                stdout,
                format!("grep: {}: binary file matches\n", env_path.display()),
                0,
            ));
        }
        stdout.push_str(&format!("Binary file {} matches\n", env_path.display()));
        return Ok((stdout, String::new(), 0));
    }
    for line in lines(&bytes) {
        if line.starts_with(b"ANTHROPIC_BASE_URL=") || line.starts_with(b"ANTHROPIC_API_KEY=") {
            stdout.push_str(&String::from_utf8_lossy(line));
            stdout.push('\n');
        }
    }
    Ok((stdout, String::new(), 0))
}

fn os_message(error: &std::io::Error) -> String {
    match error.kind() {
        std::io::ErrorKind::PermissionDenied => "Permission denied".into(),
        std::io::ErrorKind::NotFound => "No such file or directory".into(),
        _ => error
            .to_string()
            .split(" (os error")
            .next()
            .unwrap_or_default()
            .into(),
    }
}

fn install_files(root: &Path, files: &Value) -> Result<(), String> {
    for (name, file) in files.as_object().into_iter().flatten() {
        let target = root.join(name);
        if let Some(parent) = target.parent() {
            fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        match file["type"].as_str() {
            Some("directory") => fs::create_dir_all(target).map_err(|e| e.to_string())?,
            Some("symlink") => {
                #[cfg(unix)]
                {
                    std::os::unix::fs::symlink(file["target"].as_str().unwrap_or_default(), target)
                        .map_err(|e| e.to_string())?;
                }
                #[cfg(not(unix))]
                {
                    return Err("symlink fixtures require Unix".into());
                }
            }
            _ => {
                let bytes = STANDARD
                    .decode(file["base64"].as_str().unwrap_or_default())
                    .map_err(|e| e.to_string())?;
                fs::write(&target, bytes).map_err(|e| e.to_string())?;
                #[cfg(unix)]
                {
                    use std::os::unix::fs::PermissionsExt;
                    if let Some(mode) = file["mode"].as_u64() {
                        fs::set_permissions(target, fs::Permissions::from_mode(mode as u32))
                            .map_err(|e| e.to_string())?;
                    }
                }
            }
        }
    }
    Ok(())
}

pub fn env_snapshot(root: &Path) -> Value {
    let mut out = Map::new();
    for name in [".env", ".env.cloud-backup", "env-target", "backup-target"] {
        let target = root.join(name);
        let Ok(stat) = fs::symlink_metadata(&target) else {
            continue;
        };
        let kind = if stat.is_symlink() {
            "symlink"
        } else if stat.is_dir() {
            "directory"
        } else {
            "file"
        };
        let mut file = json!({"type":kind,"mode":mode(&target,false)});
        if stat.is_symlink() {
            file["target"] = Value::String(
                fs::read_link(&target)
                    .map(|p| p.to_string_lossy().into_owned())
                    .unwrap_or_default(),
            );
        } else if stat.is_file() {
            file["base64"] = Value::String(STANDARD.encode(fs::read(&target).unwrap_or_default()));
        }
        out.insert(name.into(), file);
    }
    Value::Object(out)
}

/// Test facade: exclusively reconstructs supplied dummy files in owned fixtures.
pub fn prepare_fixture(input: &Value) -> Result<std::path::PathBuf, String> {
    let id = input["id"].as_str().ok_or("Invalid fixture id")?;
    if id.is_empty()
        || !id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
    {
        return Err("Invalid fixture id".into());
    }
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("reference/runs")
        .join(id);
    if root.exists() {
        fs::remove_dir_all(&root).map_err(|e| e.to_string())?;
    }
    fs::create_dir_all(root.join("scripts")).map_err(|e| e.to_string())?;
    install_files(&root, &input["files"])?;
    Ok(root)
}

pub fn switch_ai(input: &Value) -> Result<Value, String> {
    let root = prepare_fixture(input)?;
    let invocation = root
        .join("scripts/switch-ai-mode.sh")
        .to_string_lossy()
        .into_owned();
    let mut steps = Vec::new();
    let default = vec![json!([])];
    let args = input["steps"].as_array().unwrap_or(&default);
    for args in args {
        let args = args
            .as_array()
            .ok_or("args must be an array")?
            .iter()
            .map(|v| {
                v.as_str()
                    .map(str::to_string)
                    .ok_or("argument must be a string")
            })
            .collect::<Result<Vec<_>, _>>()?;
        let (stdout, stderr, status) = run_switch_at(&args, &root, &invocation)?;
        steps.push(
            json!({"stdout":stdout,"stderr":stderr,"status":status,"files":env_snapshot(&root)}),
        );
    }
    Ok(Value::Array(steps))
}

#[cfg(all(test, target_os = "linux"))]
mod linux_tests {
    use super::*;

    #[test]
    fn gnu_awk_preserves_the_complete_record_around_nul() {
        let bytes = b"before\0after\nANTHROPIC_API_KEY=old\n";
        assert_eq!(
            upsert(bytes, "ANTHROPIC_API_KEY", "new"),
            b"before\0after\nANTHROPIC_API_KEY=new\n"
        );
    }

    #[test]
    fn gnu_cp_does_not_create_a_dangling_symlink_target() {
        assert!(std::env::var_os("POSIXLY_CORRECT").is_none());
        let root = tempfile::tempdir().unwrap();
        let source = root.path().join("source");
        let destination = root.path().join("destination");
        fs::write(&source, b"unchanged source\n").unwrap();
        std::os::unix::fs::symlink("missing-target", &destination).unwrap();
        assert!(copy_cp(&source, &destination).is_err());
        assert!(!root.path().join("missing-target").exists());
        assert!(fs::symlink_metadata(&destination).unwrap().is_symlink());
        assert_eq!(fs::read(source).unwrap(), b"unchanged source\n");
    }
}
