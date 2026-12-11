//! Bash summary effects retain OS bytes, field splitting and pathname expansion.
use std::{
    collections::HashMap,
    ffi::{OsStr, OsString},
    io::Write,
    path::{Path, PathBuf},
};

pub type Environment = HashMap<OsString, OsString>;
pub type ProcessOutput = (Vec<u8>, Vec<u8>, i32);

pub(crate) fn bytes(value: &OsStr) -> Vec<u8> {
    #[cfg(unix)]
    {
        use std::os::unix::ffi::OsStrExt;
        value.as_bytes().to_vec()
    }
    #[cfg(not(unix))]
    {
        value.to_string_lossy().as_bytes().to_vec()
    }
}
fn os(value: Vec<u8>) -> OsString {
    #[cfg(unix)]
    {
        use std::os::unix::ffi::OsStringExt;
        OsString::from_vec(value)
    }
    #[cfg(not(unix))]
    {
        String::from_utf8_lossy(&value).into_owned().into()
    }
}
pub(crate) fn value(values: &Environment, key: &str) -> Vec<u8> {
    values
        .get(OsStr::new(key))
        .map_or_else(Vec::new, |value| bytes(value))
}
fn echo(value: &[u8]) -> Vec<u8> {
    if value.len() > 1
        && value[0] == b'-'
        && value[1..].iter().all(|b| matches!(b, b'n' | b'e' | b'E'))
    {
        return if value.contains(&b'n') {
            Vec::new()
        } else {
            vec![b'\n']
        };
    }
    [value, b"\n"].concat()
}
fn row(label: &str, field: &[u8], suffix: &str) -> Vec<u8> {
    [
        format!("| {label} | ").as_bytes(),
        field,
        format!("{suffix} |\n").as_bytes(),
    ]
    .concat()
}

pub fn render_summary(values: &Environment, manual: bool) -> Vec<u8> {
    let mut output = "## KRDS UX 라이팅 린팅 결과\n\n| 항목 | 결과 |\n|------|------|\n"
        .as_bytes()
        .to_vec();
    if manual {
        for (label, key, suffix) in [
            ("총 오류", "OUT_lint_total_errors", "건"),
            ("총 경고", "OUT_lint_total_warnings", "건"),
            ("이슈 파일", "OUT_lint_issue_files", "개"),
        ] {
            output.extend(row(label, &value(values, key), suffix));
        }
    } else {
        let mode = value(values, "LINT_MODE");
        output.extend(row(
            "판정 모드",
            if mode.is_empty() {
                "(미실행)".as_bytes()
            } else {
                &mode
            },
            "",
        ));
        for (label, key, suffix) in [
            ("검사 파일 수", "OUT_changed_files_file_count", "개"),
            ("신규 오류 (게이트 기준)", "OUT_lint_new_errors", "건"),
            ("기존 오류 (참고)", "OUT_lint_existing_errors", "건"),
            ("경고", "OUT_lint_total_warnings", "건"),
            ("비교 불가(FAIL) 파일", "OUT_lint_fail_count", "개"),
        ] {
            output.extend(row(label, &value(values, key), suffix));
        }
    }
    output.push(b'\n');
    if !manual {
        let report = value(values, "LINT_REPORT");
        if !report.is_empty() {
            output.extend(echo(&report));
            output.push(b'\n');
        }
    }
    output.extend(
        "📖 [KRDS UX 라이팅 린터](https://thenisaid.github.io/krds-ux-writing/lint.html)\n"
            .as_bytes(),
    );
    output
}

pub(crate) fn diagnostic(
    values: &Environment,
    script_name: &str,
    line: usize,
    target: &[u8],
    message: &str,
) -> ProcessOutput {
    let script = values
        .get(OsStr::new("KRDS_CI_SCRIPT_PATH"))
        .map_or_else(|| script_name.as_bytes().to_vec(), |script| bytes(script));
    let stderr = [
        script.as_slice(),
        format!(": line {line}: ").as_bytes(),
        target,
        format!(": {message}\n").as_bytes(),
    ]
    .concat();
    (Vec::new(), stderr, 1)
}
fn error_message(error: &std::io::Error) -> String {
    let message = error.to_string();
    if let Some(code) = error.raw_os_error() {
        message
            .strip_suffix(&format!(" (os error {code})"))
            .unwrap_or(&message)
            .into()
    } else {
        message
    }
}

pub fn run_summary(root: &Path, values: &Environment) -> Result<ProcessOutput, String> {
    let manual = value(values, "KRDS_CI_SUMMARY_KIND") == b"manual";
    // Source-position metadata: the original extracted redirects are at
    // line19 for the PR summary and line2 for the manual summary.
    redirect(
        root,
        values,
        "GITHUB_STEP_SUMMARY",
        "ci-summary",
        if manual { 2 } else { 19 },
        &render_summary(values, manual),
    )
}

/// Bash's unquoted append redirection, including byte paths and exact errors.
pub(crate) fn redirect(
    root: &Path,
    values: &Environment,
    variable: &str,
    script_name: &str,
    line: usize,
    content: &[u8],
) -> Result<ProcessOutput, String> {
    let raw_path = value(values, variable);
    // Bash resets inherited IFS and the original unquoted redirect applies its
    // default ASCII whitespace splitting before pathname expansion.
    let fields = raw_path
        .split(|b| matches!(b, b' ' | b'\t' | b'\n'))
        .filter(|field| !field.is_empty())
        .collect::<Vec<_>>();
    if fields.len() != 1 {
        return Ok(diagnostic(
            values,
            script_name,
            line,
            format!("${variable}").as_bytes(),
            "ambiguous redirect",
        ));
    }
    let paths = expand(root, fields[0], values)?;
    if paths.len() != 1 {
        return Ok(diagnostic(
            values,
            script_name,
            line,
            format!("${variable}").as_bytes(),
            "ambiguous redirect",
        ));
    }
    let requested = &paths[0];
    let path = PathBuf::from(requested);
    let destination = if path.is_absolute() {
        path
    } else {
        root.join(path)
    };
    let mut file = match std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&destination)
    {
        Ok(file) => file,
        Err(error) => {
            return Ok(diagnostic(
                values,
                script_name,
                line,
                &bytes(requested),
                &error_message(&error),
            ));
        }
    };
    if let Err(error) = file.write_all(content) {
        return Ok(diagnostic(
            values,
            script_name,
            line,
            &bytes(requested),
            &error_message(&error),
        ));
    }
    Ok((Vec::new(), Vec::new(), 0))
}

/// Unquoted command arguments use the same default IFS and pathname expansion.
pub(crate) fn words(
    root: &Path,
    word: &[u8],
    values: &Environment,
) -> Result<Vec<OsString>, String> {
    let mut result = Vec::new();
    for field in word
        .split(|byte| matches!(byte, b' ' | b'\t' | b'\n'))
        .filter(|field| !field.is_empty())
    {
        result.extend(expand(root, field, values)?);
    }
    Ok(result)
}

#[cfg(unix)]
fn expand(root: &Path, word: &[u8], values: &Environment) -> Result<Vec<OsString>, String> {
    if !word.iter().any(|b| matches!(b, b'*' | b'?' | b'[')) {
        return Ok(vec![os(word.to_vec())]);
    }
    let base = if word.starts_with(b"/") {
        Vec::new()
    } else {
        let mut path = bytes(root.as_os_str());
        path.push(b'/');
        path
    };
    let prefix = base.len();
    let mut pattern = Vec::new();
    for byte in base {
        if matches!(byte, b'*' | b'?' | b'[' | b'\\') {
            pattern.push(b'\\');
        }
        pattern.push(byte);
    }
    pattern.extend(word);
    let locale = ["LC_ALL", "LC_COLLATE", "LANG"]
        .into_iter()
        .map(|key| value(values, key))
        .find(|value| !value.is_empty())
        .unwrap_or_else(|| b"C".to_vec());
    let paths = posix::glob(&pattern, &locale)?;
    if paths.is_empty() {
        return Ok(vec![os(word.to_vec())]);
    }
    Ok(paths
        .into_iter()
        .map(|path| os(bytes(&path)[prefix..].to_vec()))
        .collect())
}
#[cfg(not(unix))]
fn expand(_root: &Path, word: &[u8], _values: &Environment) -> Result<Vec<OsString>, String> {
    Ok(vec![os(word.to_vec())])
}

// The safe Rust glob APIs take UTF-8 patterns and omit non-UTF-8 filenames.
// POSIX glob provides Bash's byte-preserving wildcard and locale behavior.
#[cfg(unix)]
#[expect(
    unsafe_code,
    reason = "Isolated POSIX glob/locale FFI preserves raw OS path bytes; all allocations have scoped owners"
)]
mod posix {
    use std::{
        ffi::{CStr, CString, OsString},
        os::unix::ffi::OsStringExt,
    };
    struct Locale {
        current: libc::locale_t,
        previous: libc::locale_t,
    }
    impl Drop for Locale {
        fn drop(&mut self) {
            // SAFETY: this guard owns current and restores the previous locale
            // on the same synchronous thread before freeing current exactly once.
            unsafe {
                libc::uselocale(self.previous);
                libc::freelocale(self.current);
            }
        }
    }
    struct Paths(libc::glob_t);
    impl Drop for Paths {
        fn drop(&mut self) {
            // SAFETY: glob initialized this zeroed result; globfree is called
            // exactly once after all returned C strings have been copied.
            unsafe {
                libc::globfree(&mut self.0);
            }
        }
    }
    pub(super) fn glob(pattern: &[u8], locale: &[u8]) -> Result<Vec<OsString>, String> {
        let pattern = CString::new(pattern).map_err(|error| error.to_string())?;
        let locale = CString::new(locale).map_err(|error| error.to_string())?;
        // SAFETY: null base creates an owned locale; the valid NUL-terminated
        // locale name is borrowed for this call only. Failure leaves the
        // calling thread's locale untouched.
        let current =
            unsafe { libc::newlocale(libc::LC_ALL_MASK, locale.as_ptr(), std::ptr::null_mut()) };
        let _locale = if current.is_null() {
            None
        } else {
            // SAFETY: current is a live locale owned by this thread-local guard;
            // no await or cross-thread transfer occurs before its restoration.
            let previous = unsafe { libc::uselocale(current) };
            if previous.is_null() {
                let error = std::io::Error::last_os_error();
                // SAFETY: failed uselocale did not install current. It is still
                // the owned newlocale allocation and is released exactly once.
                unsafe {
                    libc::freelocale(current);
                }
                return Err(error.to_string());
            }
            Some(Locale { current, previous })
        };
        // SAFETY: POSIX glob accepts a zero-initialized result with no APPEND or
        // DOOFFS flags. The guard releases any allocations on every return path.
        let mut paths = Paths(unsafe { std::mem::zeroed() });
        // SAFETY: pattern is a valid C string, the output is live and writable,
        // and no error callback or pointer is retained by glob after the call.
        let code = unsafe { libc::glob(pattern.as_ptr(), 0, None, &mut paths.0) };
        if code == libc::GLOB_NOMATCH {
            return Ok(Vec::new());
        }
        if code != 0 {
            return Err(format!("glob failed ({code})"));
        }
        let mut result = Vec::with_capacity(paths.0.gl_pathc);
        for index in 0..paths.0.gl_pathc {
            // SAFETY: successful glob owns gl_pathc NUL-terminated strings in
            // gl_pathv until the Paths guard is dropped; each is copied here.
            let path = unsafe { CStr::from_ptr(*paths.0.gl_pathv.add(index)) };
            result.push(OsString::from_vec(path.to_bytes().to_vec()));
        }
        Ok(result)
    }
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;
    use std::os::unix::ffi::OsStringExt;

    #[test]
    fn raw_summary_bytes_and_os_destination_are_preserved() {
        let root = tempfile::tempdir().expect("owned fixture");
        let raw_name = OsString::from_vec(b"summary-\xff".to_vec());
        let target = root.path().join(&raw_name);
        let mut values = Environment::from([
            ("GITHUB_STEP_SUMMARY".into(), target.as_os_str().to_owned()),
            ("LC_ALL".into(), "C".into()),
            ("KRDS_AUDIT_UNUSED".into(), OsString::from_vec(vec![0xff])),
            ("OUT_lint_new_errors".into(), OsString::from_vec(vec![0xff])),
            (
                "LINT_REPORT".into(),
                OsString::from_vec(b"line-\xff\nnext".to_vec()),
            ),
        ]);
        let result = run_summary(root.path(), &values).expect("computed source effect");
        #[cfg(target_os = "macos")]
        {
            assert_eq!(result.2, 1);
            assert!(result.1.ends_with(b": Illegal byte sequence\n"));
            assert!(result.1.windows(9).any(|part| part == b"summary-\xff"));
            assert!(!target.exists());
            assert!(!root.path().join("summary-\u{fffd}").exists());
        }
        #[cfg(target_os = "linux")]
        {
            assert_eq!(result.2, 0);
            assert_eq!(
                std::fs::read(&target).expect("raw destination"),
                render_summary(&values, false)
            );
            assert!(!root.path().join("summary-\u{fffd}").exists());
        }
        values.insert(
            "GITHUB_STEP_SUMMARY".into(),
            root.path().join("normal").into_os_string(),
        );
        assert_eq!(
            run_summary(root.path(), &values)
                .expect("normal destination")
                .2,
            0
        );
        let contents = std::fs::read(root.path().join("normal")).expect("summary");
        assert!(contents.windows(5).any(|part| part == b"line-"));
        assert!(contents.contains(&0xff));
    }

    #[test]
    fn unquoted_redirect_globs_and_empty_paths_keep_source_errors() {
        let root = tempfile::tempdir().expect("owned fixture");
        let mut values = Environment::from([
            ("GITHUB_STEP_SUMMARY".into(), "summary-*".into()),
            ("LC_ALL".into(), "C".into()),
        ]);
        std::fs::write(root.path().join("summary-one"), b"before\n").expect("seed");
        assert_eq!(run_summary(root.path(), &values).expect("one glob").2, 0);
        assert!(!root.path().join("summary-*").exists());
        std::fs::write(root.path().join("summary-two"), b"unchanged").expect("seed");
        let before = std::fs::read(root.path().join("summary-one")).expect("before");
        assert_eq!(
            run_summary(root.path(), &values).expect("ambiguous glob").2,
            1
        );
        assert_eq!(
            std::fs::read(root.path().join("summary-one")).expect("after"),
            before
        );
        values.insert("GITHUB_STEP_SUMMARY".into(), OsString::new());
        assert!(
            run_summary(root.path(), &values)
                .expect("empty redirect")
                .1
                .ends_with(b"$GITHUB_STEP_SUMMARY: ambiguous redirect\n")
        );
    }
}
