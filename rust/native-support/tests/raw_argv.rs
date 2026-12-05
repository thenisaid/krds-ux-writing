//! The original shell touches .env before rejecting any non-ASCII mode.
#![cfg(unix)]
use std::{ffi::OsString, os::unix::ffi::OsStringExt, process::Command};

#[test]
fn raw_byte_modes_reach_the_original_rejection_and_file_effect() {
    for raw in [
        b"\xff".as_slice(),
        b"\xc0\xaf",
        b"\xe2\x82",
        b"\xed\xa0\x80",
        b"\xf0\x80\x80\x80",
    ] {
        let root = tempfile::tempdir().unwrap();
        let result = Command::new(env!("CARGO_BIN_EXE_krds-native-support"))
            .arg("--root")
            .arg(root.path())
            .arg("switch-ai-mode")
            .arg(OsString::from_vec(raw.to_vec()))
            .output()
            .unwrap();
        assert_eq!(result.status.code(), Some(1), "raw {raw:?}");
        assert_eq!(
            result.stdout,
            format!(
                "Usage: {} [local|cloud]\n",
                root.path().join("scripts/switch-ai-mode.sh").display()
            )
            .as_bytes()
        );
        assert!(result.stderr.is_empty());
        assert_eq!(std::fs::read(root.path().join(".env")).unwrap(), b"");
    }
}
