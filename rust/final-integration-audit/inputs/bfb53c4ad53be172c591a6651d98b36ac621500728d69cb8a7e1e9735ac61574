//! The installed BSD mktemp selects Darwin's user temp directory, ignoring TMPDIR.
use std::path::PathBuf;

#[cfg(target_os = "macos")]
#[expect(
    unsafe_code,
    reason = "Darwin confstr has no safe standard-library API; std::env::temp_dir uses a different TMPDIR precedence"
)]
pub(super) fn mktemp_directory() -> Result<PathBuf, String> {
    use std::{ffi::OsString, os::unix::ffi::OsStringExt, sync::OnceLock};
    static DIRECTORY: OnceLock<Result<PathBuf, String>> = OnceLock::new();
    DIRECTORY
        .get_or_init(|| {
            // SAFETY: confstr explicitly permits a null buffer when len is zero.
            // This only queries a system path constant and does not modify the environment.
            let length =
                unsafe { libc::confstr(libc::_CS_DARWIN_USER_TEMP_DIR, std::ptr::null_mut(), 0) };
            if length == 0 {
                return Err(std::io::Error::last_os_error().to_string());
            }
            let mut bytes = vec![0u8; length];
            // SAFETY: bytes is writable for exactly length bytes, remains alive for
            // the synchronous call, and the returned required length is checked.
            let required = unsafe {
                libc::confstr(
                    libc::_CS_DARWIN_USER_TEMP_DIR,
                    bytes.as_mut_ptr().cast(),
                    length,
                )
            };
            if required == 0 || required > bytes.len() {
                return Err("Darwin temporary directory lookup failed".into());
            }
            bytes.truncate(required - 1); // confstr includes its terminating NUL.
            Ok(PathBuf::from(OsString::from_vec(bytes)))
        })
        .clone()
}

#[cfg(not(target_os = "macos"))]
pub(super) fn mktemp_directory() -> Result<PathBuf, String> {
    Ok(std::env::temp_dir())
}
