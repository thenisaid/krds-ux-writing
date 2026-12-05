//! Preserve the original workflow's shell-facing process and filesystem bytes.
use crate::shell_bytes::{self, Environment, ProcessOutput, value};
use std::{path::Path, process::Command};

fn summary(values: &Environment) -> Vec<u8> {
    let mut output = "## 🚀 Vercel 배포 결과\n\n| 항목 | 값 |\n|------|---|\n| 브랜치 | `"
        .as_bytes()
        .to_vec();
    output.extend(value(values, "KRDS_REF_NAME"));
    output.extend("` |\n| 커밋 | `".as_bytes());
    output.extend(value(values, "KRDS_SHA"));
    output.extend("` |\n| 배포 URL | ".as_bytes());
    output.extend(value(values, "KRDS_DEPLOY_URL"));
    output.extend(" |\n\n📌 AI 생성 기능은 Vercel URL에서만 작동합니다 (GitHub Pages는 정적 파일 제공 유지).\n".as_bytes());
    output
}

fn exit_status(status: std::process::ExitStatus) -> i32 {
    if let Some(code) = status.code() {
        return code;
    }
    #[cfg(unix)]
    {
        use std::os::unix::process::ExitStatusExt;
        128 + status.signal().unwrap_or(1)
    }
    #[cfg(not(unix))]
    {
        1
    }
}

pub(crate) fn run(name: &str, root: &Path, values: &Environment) -> Result<ProcessOutput, String> {
    if name == "ci-deploy-summary" {
        // Source-position metadata: the extracted original block redirects at11.
        return shell_bytes::redirect(
            root,
            values,
            "GITHUB_STEP_SUMMARY",
            name,
            11,
            &summary(values),
        );
    }
    let mut token_word = b"--token=".to_vec();
    token_word.extend(value(values, "VERCEL_TOKEN"));
    let args = shell_bytes::words(root, &token_word, values)?;
    let result = match Command::new("vercel")
        .args(["deploy", "--prebuilt", "--prod"])
        .args(args)
        .current_dir(root)
        .env_clear()
        .envs(values)
        .output()
    {
        Ok(result) => result,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            let (stdout, stderr, _) =
                shell_bytes::diagnostic(values, name, 1, b"vercel", "command not found");
            return Ok((stdout, stderr, 127));
        }
        Err(error) if error.kind() == std::io::ErrorKind::PermissionDenied => {
            let denied = values
                .get(std::ffi::OsStr::new("PATH"))
                .into_iter()
                .flat_map(std::env::split_paths)
                .map(|directory| root.join(directory).join("vercel"))
                .find(|path| path.is_file());
            let target = denied.map_or_else(
                || b"vercel".to_vec(),
                |path| shell_bytes::bytes(path.as_os_str()),
            );
            let (stdout, stderr, _) =
                shell_bytes::diagnostic(values, name, 1, &target, "Permission denied");
            return Ok((stdout, stderr, 126));
        }
        Err(error) => return Err(error.to_string()),
    };
    let code = exit_status(result.status);
    if code != 0 {
        return Ok((Vec::new(), result.stderr, code));
    }
    // Bash command substitution removes trailing LF only. A trailing CR and
    // all non-UTF-8 output bytes remain part of the deploy URL.
    let mut url = result.stdout;
    while url.last() == Some(&b'\n') {
        url.pop();
    }
    let content = [b"deploy_url=".as_slice(), &url, b"\n"].concat();
    let (_, mut stderr, redirect_code) =
        shell_bytes::redirect(root, values, "GITHUB_OUTPUT", name, 2, &content)?;
    let mut upstream_stderr = result.stderr;
    upstream_stderr.append(&mut stderr);
    if redirect_code != 0 {
        return Ok((Vec::new(), upstream_stderr, redirect_code));
    }
    Ok((
        ["배포 완료: ".as_bytes(), &url, b"\n"].concat(),
        upstream_stderr,
        0,
    ))
}
