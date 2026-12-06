use domain::port as domain;
use icu_collator::{Collator, CollatorBorrowed};
use icu_locale::locale;
use serde_json::{Value, json};
use std::collections::HashSet;
use std::fs::{self, File};
use std::io::Read;
use std::path::{Component, Path, PathBuf};

#[derive(Debug, PartialEq, Eq)]
pub struct Output {
    pub stdout: String,
    pub stderr: String,
    pub exit_code: i32,
}
fn failure(message: &str) -> Output {
    Output {
        stdout: String::new(),
        stderr: format!("{message}\n"),
        exit_code: 1,
    }
}
pub const HELP: &str = "krds-lint — KRDS UX Writing 린터\n\n사용법:\n  echo \"텍스트\" | krds-lint\n  krds-lint <파일경로>\n  krds-lint <디렉터리경로>\n  krds-lint <파일/디렉터리 ...>\n  krds-lint --json <파일/디렉터리>\n\n옵션:\n  --json   결과를 JSON 형식으로 출력\n  --help   이 도움말 표시\n";

pub fn run(args: &[String], stdin: &[u8], is_tty: bool, cwd: &Path) -> Output {
    if args.iter().any(|a| a == "--help" || a == "-h") {
        return Output {
            stdout: HELP.into(),
            stderr: String::new(),
            exit_code: 0,
        };
    }
    let json_mode = args.iter().any(|a| a == "--json");
    let inputs: Vec<&str> = args
        .iter()
        .filter(|a| !a.starts_with("--"))
        .map(String::as_str)
        .collect();
    if !inputs.is_empty() {
        return match files(&inputs, json_mode, cwd) {
            Ok(output) => output,
            Err(error) => failure(&format!("내부 오류: {error}")),
        };
    }
    if is_tty {
        return failure("오류: 검사할 파일, 디렉터리 또는 stdin 텍스트를 제공해 주세요.");
    }
    let text = String::from_utf8_lossy(stdin);
    if text.chars().all(js_space) {
        return failure("오류: 검사할 텍스트가 없습니다.");
    }
    match domain::try_lint_text(&text, None)
        .and_then(|result| report(&result, json_mode).map(|out| (out, result)))
    {
        Ok((stdout, result)) => Output {
            stdout: stdout + "\n",
            stderr: String::new(),
            exit_code: i32::from(result["summary"]["errors"].as_u64().unwrap_or(0) > 0),
        },
        Err(error) => failure(&format!(
            "내부 오류: {}",
            error.strip_prefix("Error: ").unwrap_or(&error)
        )),
    }
}
fn js_space(c: char) -> bool {
    matches!(c,'\u{0009}'..='\u{000d}'|'\u{0020}'|'\u{00a0}'|'\u{1680}'|'\u{2000}'..='\u{200a}'|'\u{2028}'|'\u{2029}'|'\u{202f}'|'\u{205f}'|'\u{3000}'|'\u{feff}')
}
fn report(result: &Value, json_mode: bool) -> Result<String, String> {
    if json_mode {
        domain::json_stringify(result, true)
    } else {
        domain::try_format_cli(result)
    }
}

fn resolve(input: &Path, cwd: &Path) -> PathBuf {
    let path = if input.is_absolute() {
        input.to_owned()
    } else {
        cwd.join(input)
    };
    let mut output = PathBuf::new();
    for component in path.components() {
        match component {
            Component::ParentDir => {
                output.pop();
            }
            Component::CurDir => {}
            _ => output.push(component.as_os_str()),
        }
    }
    output
}
fn display(file: &Path, cwd: &Path) -> String {
    let from: Vec<_> = cwd.components().collect();
    let to: Vec<_> = file.components().collect();
    let common = from.iter().zip(&to).take_while(|(a, b)| a == b).count();
    let mut relative = PathBuf::new();
    for _ in common..from.len() {
        relative.push("..");
    }
    for component in &to[common..] {
        relative.push(component.as_os_str());
    }
    if relative.as_os_str().is_empty() {
        file.file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default()
    } else {
        relative.to_string_lossy().into_owned()
    }
}
fn fs_error(error: std::io::Error, operation: &str, file: &Path) -> String {
    let (code, description) = match error.kind() {
        std::io::ErrorKind::NotFound => ("ENOENT", "no such file or directory"),
        std::io::ErrorKind::PermissionDenied => ("EACCES", "permission denied"),
        std::io::ErrorKind::IsADirectory => ("EISDIR", "illegal operation on a directory"),
        std::io::ErrorKind::NotADirectory => ("ENOTDIR", "not a directory"),
        _ => ("EIO", "i/o error"),
    };
    format!(
        "{code}: {description}, {operation} '{}'",
        file.to_string_lossy()
    )
}
fn binary(file: &Path) -> Result<bool, String> {
    let mut opened = File::open(file).map_err(|e| fs_error(e, "open", file))?;
    let mut sample = [0_u8; 1024];
    let read = opened
        .read(&mut sample)
        .map_err(|e| fs_error(e, "read", file))?;
    Ok(sample[..read].contains(&0))
}
fn collect(
    file: &Path,
    collected: &mut Vec<PathBuf>,
    collator: &CollatorBorrowed<'_>,
) -> Result<(), String> {
    if !file.try_exists().unwrap_or(false) {
        return Err(format!(
            "파일 또는 디렉터리를 찾을 수 없습니다 — {}",
            file.to_string_lossy()
        ));
    }
    let stat = fs::metadata(file).map_err(|e| fs_error(e, "stat", file))?;
    if stat.is_dir() {
        let mut entries = fs::read_dir(file)
            .map_err(|e| fs_error(e, "scandir", file))?
            .map(|entry| entry.map_err(|e| fs_error(e, "scandir", file)))
            .collect::<Result<Vec<_>, _>>()?;
        // libuv's scandir sorts raw names first; localeCompare's stable ties retain that order.
        entries.sort_by_key(|e| e.file_name());
        entries.sort_by(|a, b| {
            collator.compare(
                &a.file_name().to_string_lossy(),
                &b.file_name().to_string_lossy(),
            )
        });
        for entry in entries {
            let name = entry.file_name().to_string_lossy().into_owned();
            let kind = entry
                .file_type()
                .map_err(|e| fs_error(e, "lstat", &entry.path()))?;
            if kind.is_dir() && [".git", "node_modules"].contains(&name.as_str()) {
                continue;
            }
            collect(&file.join(name), collected, collator)?;
        }
    } else if stat.is_file() && !binary(file)? {
        collected.push(file.to_owned());
    }
    Ok(())
}

struct FileResult {
    path: PathBuf,
    result: Value,
}
fn aggregate(files: &[FileResult]) -> Value {
    let mut total = 0_u64;
    let mut errors = 0_u64;
    let mut warnings = 0_u64;
    let mut infos = 0_u64;
    let mut with_issues = 0_u64;
    for file in files {
        let summary = &file.result["summary"];
        let count = summary["total"].as_u64().unwrap_or(0);
        total += count;
        errors += summary["errors"].as_u64().unwrap_or(0);
        warnings += summary["warnings"].as_u64().unwrap_or(0);
        infos += summary["infos"].as_u64().unwrap_or(0);
        with_issues += u64::from(count > 0);
    }
    json!({"totalFiles":files.len(),"filesWithIssues":with_issues,"totalIssues":total,"errors":errors,"warnings":warnings,"infos":infos})
}
fn files(inputs: &[&str], json_mode: bool, cwd: &Path) -> Result<Output, String> {
    let collator = Collator::try_new(locale!("ko").into(), Default::default())
        .map_err(|e| format!("Korean collation initialization failed: {e}"))?;
    let mut targets = Vec::new();
    let mut directory = false;
    for input in inputs {
        let file = resolve(Path::new(input), cwd);
        if file.try_exists().unwrap_or(false)
            && fs::metadata(&file)
                .map_err(|e| fs_error(e, "stat", &file))?
                .is_dir()
        {
            directory = true;
        }
        collect(&file, &mut targets, &collator)?;
    }
    if targets.is_empty() {
        return Ok(failure("오류: 검사할 텍스트 파일이 없습니다."));
    }
    let mut seen = HashSet::new();
    targets.retain(|file| seen.insert(file.clone()));
    targets.sort_by(|a, b| collator.compare(&a.to_string_lossy(), &b.to_string_lossy()));
    let file_results = targets
        .into_iter()
        .map(|file| {
            let contents = fs::read(&file).map_err(|e| fs_error(e, "open", &file))?;
            let result = domain::try_lint_text(&String::from_utf8_lossy(&contents), None)?;
            Ok(FileResult { path: file, result })
        })
        .collect::<Result<Vec<_>, String>>()?;
    let single = !directory && inputs.len() == 1 && file_results.len() == 1;
    let summary = aggregate(&file_results);
    let stdout = if single {
        report(&file_results[0].result, json_mode)?
    } else if json_mode {
        let files:Vec<_>=file_results.iter().map(|entry|json!({"path":display(&entry.path,cwd),"issues":entry.result["issues"],"summary":entry.result["summary"],"score":entry.result["score"]})).collect();
        domain::json_stringify(&json!({"files":files,"summary":summary}), true)?
    } else {
        let mut sections = file_results
            .iter()
            .map(|entry| {
                domain::try_format_cli(&entry.result)
                    .map(|report| format!("파일: {}\n{report}", display(&entry.path, cwd)))
            })
            .collect::<Result<Vec<_>, _>>()?;
        sections.push(format!(
            "{}\n검사 파일: {}개\n이슈 있는 파일: {}개\n총 이슈: {} (오류 {} / 경고 {} / 안내 {})",
            "─".repeat(50),
            summary["totalFiles"],
            summary["filesWithIssues"],
            summary["totalIssues"],
            summary["errors"],
            summary["warnings"],
            summary["infos"]
        ));
        sections.join("\n\n")
    };
    Ok(Output {
        stdout: stdout + "\n",
        stderr: String::new(),
        exit_code: i32::from(summary["errors"].as_u64().unwrap_or(0) > 0),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn tty_and_unknown_long_flags_follow_original_contract() {
        assert_eq!(
            run(&[], b"", true, Path::new("/")),
            failure("오류: 검사할 파일, 디렉터리 또는 stdin 텍스트를 제공해 주세요.")
        );
        assert_eq!(
            run(
                &["--version".into()],
                "신청이 접수되었습니다.".as_bytes(),
                false,
                Path::new("/")
            )
            .exit_code,
            0
        );
        assert_eq!(
            run(
                &["--help".into(), "/missing".into()],
                b"",
                true,
                Path::new("/")
            )
            .stdout,
            HELP
        );
    }
}
