use std::ffi::OsStr;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};
use std::time::Duration;

fn run() -> io::Result<bool> {
    let mut args = std::env::args_os();
    let executable = args
        .next()
        .ok_or_else(|| io::Error::other("argv[0] missing"))?;
    let flag = args
        .next()
        .ok_or_else(|| io::Error::other("fixture flag missing"))?;
    if flag == "--warmup" {
        return Ok(true);
    }
    if flag == "--descendant" {
        let marker = args
            .next()
            .ok_or_else(|| io::Error::other("marker path missing"))?;
        std::thread::sleep(Duration::from_millis(600));
        std::fs::write(marker, b"uncontained descendant")?;
        std::thread::sleep(Duration::from_secs(60));
        return Ok(true);
    }
    let mode = if flag == "--fixture-mode" {
        args.next()
            .ok_or_else(|| io::Error::other("fixture mode missing"))?
    } else {
        if flag != "--smoke" {
            return Err(io::Error::other("smoke argv changed"));
        }
        Path::new(&executable)
            .file_name()
            .ok_or_else(|| io::Error::other("executable name missing"))?
            .to_owned()
    };
    let marker = args.next();
    if (flag == "--smoke" && marker.is_some()) || args.next().is_some() {
        return Err(io::Error::other("smoke argv changed"));
    }
    let name = mode.as_os_str();
    if name == "hang" {
        io::stdout().write_all(b"fixture started\n")?;
        io::stdout().flush()?;
        std::thread::sleep(Duration::from_secs(60));
        return Ok(true);
    }
    if name == "tree-hang" || name == "tree-exit" {
        let marker = marker.map_or_else(
            || Path::new(&executable).with_file_name("descendant-survived"),
            PathBuf::from,
        );
        let mut child = Command::new(&executable)
            .arg("--descendant")
            .arg(marker)
            .spawn()?;
        writeln!(io::stdout(), "descendant:{}", child.id())?;
        io::stdout().flush()?;
        if name == "tree-hang" {
            let _ = child.wait()?;
        }
        return Ok(true);
    }
    if name == "exit-seven" {
        io::stderr().write_all(b"fixture explicit failure\n")?;
        std::process::exit(7);
    }
    if name == "zero-without-assertions" {
        return Ok(true);
    }
    if name == "raw-user" {
        #[cfg(unix)]
        if std::env::var_os("USER")
            .is_some_and(|value| value.as_encoded_bytes() != b"\xfffixture-native-user")
        {
            return Err(io::Error::other("non-UTF-8 identity bytes changed"));
        }
        io::stdout().write_all(b"{\"passed\":true}\n")?;
        return Ok(true);
    }
    if name == "home-gated" {
        let preserved_home = std::env::var_os("HOME")
            .is_some_and(|value| Path::new(&value).file_name() == Some(OsStr::new("parent-home")));
        writeln!(io::stdout(), "{{\"passed\":{preserved_home}}}")?;
        if !preserved_home {
            io::stderr().write_all(b"fixture initial environment failed\n")?;
        }
        return Ok(preserved_home);
    }
    // Exact, intentionally non-UTF-8 byte capture; no parent values are printed.
    verify_environment()?;
    io::stdout().write_all(&[0, 255, 240, 159, 152, 128, b'\n'])?;
    io::stdout().write_all(b"{\"passed\":true}\nNative desktop smoke: passed\n")?;
    io::stderr().write_all(&[255, 0, b'\n'])?;
    Ok(true)
}

fn verify_environment() -> io::Result<()> {
    if std::env::var_os("KRDS_DIAGNOSTIC_TEST_SENTINEL").is_some() {
        return Err(io::Error::other("unrelated parent field escaped isolation"));
    }
    for (key, expected) in [
        ("RUSTUP_TOOLCHAIN", "1.99.1"),
        ("CARGO_BUILD_JOBS", "4"),
        ("CI", "true"),
        ("LANG", "C.UTF-8"),
        ("LC_ALL", "C.UTF-8"),
        ("WRANGLER_SEND_METRICS", "false"),
        ("GIT_CONFIG_NOSYSTEM", "1"),
        ("GIT_TERMINAL_PROMPT", "0"),
    ] {
        if std::env::var_os(key).as_deref() != Some(OsStr::new(expected)) {
            return Err(io::Error::other("fixed pipeline override changed"));
        }
    }
    let target = PathBuf::from(
        std::env::var_os("CARGO_TARGET_DIR")
            .ok_or_else(|| io::Error::other("dedicated Cargo target missing"))?,
    );
    let directory = target
        .parent()
        .ok_or_else(|| io::Error::other("condition directory missing"))?;
    let condition = directory
        .file_name()
        .and_then(OsStr::to_str)
        .ok_or_else(|| io::Error::other("condition name missing"))?;
    let private_home = directory.join("home");
    let parent = directory
        .parent()
        .and_then(Path::parent)
        .ok_or_else(|| io::Error::other("fixture parent missing"))?;
    let home_selected = [
        "02-home",
        "06-home-tmpdir",
        "07-home-identity",
        "08-os-launch",
    ]
    .contains(&condition);
    let tmpdir_selected = ["03-tmpdir", "06-home-tmpdir", "08-os-launch"].contains(&condition);
    for (key, expected) in [
        (
            "HOME",
            if home_selected {
                parent.join("parent-home")
            } else {
                private_home.clone()
            },
        ),
        (
            "TMPDIR",
            if tmpdir_selected {
                parent.join("parent-tmp")
            } else {
                private_home.clone()
            },
        ),
        ("USERPROFILE", private_home.clone()),
        ("TMP", private_home.clone()),
        ("TEMP", private_home),
    ] {
        if std::env::var_os(key).as_deref() != Some(expected.as_os_str()) {
            return Err(io::Error::other("private/preserved OS field differs"));
        }
    }
    let identity_selected =
        ["04-identity", "07-home-identity", "08-os-launch"].contains(&condition);
    let cf_selected = ["05-cf-identity", "07-home-identity", "08-os-launch"].contains(&condition);
    for (key, selected, expected) in [
        ("USER", identity_selected, OsStr::new("fixture-user")),
        ("LOGNAME", identity_selected, OsStr::new("fixture-logname")),
        (
            "__CF_USER_TEXT_ENCODING",
            cf_selected,
            OsStr::new("fixture-cf"),
        ),
    ] {
        let value = std::env::var_os(key);
        if (selected && value.as_deref() != Some(expected)) || (!selected && value.is_some()) {
            return Err(io::Error::other("identity selection changed"));
        }
    }
    Ok(())
}

fn main() -> ExitCode {
    match run() {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::FAILURE,
        Err(error) => {
            eprintln!("fixture error: {error}");
            ExitCode::from(3)
        }
    }
}
