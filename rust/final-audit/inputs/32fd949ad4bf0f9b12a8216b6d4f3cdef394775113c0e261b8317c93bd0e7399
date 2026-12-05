use crate::{get, output, read, text};
use krds_tools_core::lint_delta;
use serde_json::{Map, Value, json};
use std::path::{Path, PathBuf};

pub trait Source {
    fn file(&self, file: &str) -> bool;
    fn base_valid(&self, reference: &str) -> bool;
    fn old_path(&self, file: &str, reference: &str) -> String;
    fn base_file(&self, file: &str, reference: &str) -> bool;
    fn lint(&self, file: &str, base: Option<&str>) -> Result<(String, String, i32), String>;
}
#[derive(Default)]
struct Totals {
    new: u64,
    existing: u64,
    warnings: u64,
    fails: u64,
    linted: u64,
    rows: usize,
    rows_omitted: usize,
    details: usize,
    details_omitted: usize,
    table: String,
    detail: String,
}
impl Totals {
    fn outputs(&self, mode: &str, random: (u16, u16)) -> String {
        let delimiter = format!("KRDS_REPORT_EOF_{}{}", random.0, random.1);
        let mut output = format!(
            "mode={mode}\nlinted_count={}\nnew_errors={}\nexisting_errors={}\ntotal_warnings={}\nfail_count={}\nreport<<{delimiter}\n",
            self.linted, self.new, self.existing, self.warnings, self.fails
        );
        if !self.table.is_empty() {
            output.push_str("| 파일 | 기존 오류 | 신규 오류 | 경고 |\n|------|-----------|-----------|------|\n");
            output.push_str(&self.table);
            if self.rows_omitted > 0 {
                output.push_str(&format!("\n... 외 {}개 파일 생략\n", self.rows_omitted));
            }
            output.push('\n');
        }
        output.push_str(&self.detail);
        if self.details_omitted > 0 {
            output.push_str(&format!("... 신규 오류가 있는 파일 {}개의 상세는 생략했습니다. 워크플로 로그를 확인하세요.\n",self.details_omitted));
        }
        output.push_str(&format!("{delimiter}\n"));
        output
    }
}
pub fn execute(
    source: &impl Source,
    list: Option<&str>,
    reference: &str,
    random: (u16, u16),
) -> Result<(String, String, i32, String), String> {
    let mode = if reference.is_empty() {
        "absolute"
    } else {
        "delta"
    };
    let mut total = Totals::default();
    let mut stdout = String::new();
    let mut stderr = String::new();
    let Some(list) = list.filter(|s| !s.is_empty()) else {
        return Ok((
            "검사할 파일이 없습니다. 건너뜁니다.\n".into(),
            stderr,
            0,
            total.outputs(mode, random),
        ));
    };
    if !reference.is_empty() && !source.base_valid(reference) {
        total.new = 1;
        total.fails = 1;
        stdout.push_str(&format!("::error::비교 기준 ref '{reference}' 를 찾을 수 없어 신규 오류를 판정할 수 없습니다 (fail-closed).\n"));
        return Ok((stdout, stderr, 1, total.outputs(mode, random)));
    }
    if reference.is_empty() {
        stdout.push_str("전체 검사 모드: base 비교 없이 오류 전부를 새 오류로 집계합니다.\n");
    }
    // Bash read does not execute its body for an unterminated final line.
    for file in list
        .split_inclusive('\n')
        .filter_map(|line| line.strip_suffix('\n'))
    {
        if file.is_empty() || !source.file(file) {
            continue;
        }
        total.linted += 1;
        let (pr, err, pr_exit) = source.lint(file, None)?;
        stderr.push_str(&err);
        let mut input = json!({"prText":pr,"prExit":pr_exit,"isNewFile":true});
        if !reference.is_empty() {
            let old = source.old_path(file, reference);
            if source.base_file(&old, reference) {
                let (base, err, exit) = source.lint(&old, Some(reference))?;
                stderr.push_str(&err);
                input["isNewFile"] = json!(false);
                input["baseText"] = json!(base);
                input["baseExit"] = json!(exit);
            }
        }
        let mut result = lint_delta::evaluate(&input)?;
        let markdown = text(&lint_delta::format_detail(&json!(file), &result)?);
        let numeric = ["newErrors", "existingErrors", "warnings"]
            .iter()
            .all(|key| {
                let value = text(&get(&result, key));
                !value.is_empty() && value.bytes().all(|c| c.is_ascii_digit())
            });
        if !numeric {
            result = lint_delta::fail(json!("lint-delta 출력 형식 오류"));
        }
        let new = get(&result, "newErrors").as_u64().unwrap_or(1);
        let old = get(&result, "existingErrors").as_u64().unwrap_or(0);
        let warnings = get(&result, "warnings").as_u64().unwrap_or(0);
        let failed = get(&result, "status") == "FAIL";
        if failed {
            total.fails += 1;
            stdout.push_str(&format!(
                "::error file={file}::{}\n",
                text(&get(&result, "reason"))
            ));
        } else if new > 0 {
            stdout.push_str(&format!(
                "::error file={file}::신규 오류 {new}건 (기존 {old}건)\n"
            ));
        }
        total.new += new;
        total.existing += old;
        total.warnings += warnings;
        if new > 0 || old > 0 || warnings > 0 || failed {
            if total.rows < 100 {
                let file = file.replace(['|', '\u{0060}'], "_");
                let mark = if new > 0 { " ❌" } else { "" };
                total.table.push_str(&format!(
                    "| \u{0060}{file}\u{0060} | {old} | {new}{mark} | {warnings} |\n"
                ));
                total.rows += 1;
            } else {
                total.rows_omitted += 1;
            }
        }
        if !markdown.is_empty() {
            if total.details < 30 {
                total.detail.push_str(&markdown);
                total.details += 1;
            } else {
                total.details_omitted += 1;
            }
        }
    }
    let outputs = total.outputs(mode, random);
    stdout.push_str(&format!("\n════════════════════════════════════════\nKRDS UX 라이팅 린팅 완료 ({mode})\n신규 오류: {}건 / 기존 오류(참고): {}건 / 경고: {}건\n════════════════════════════════════════\n",total.new,total.existing,total.warnings));
    if total.new > 0 {
        stdout.push('\n');
        if reference.is_empty() {
            stdout.push_str(&format!("❌ 오류 {}건 발견 — 차단합니다.\n", total.new));
        } else {
            stdout.push_str(&format!(
                "❌ 이 PR 이 새로 만든 오류 {}건 발견 — PR 머지를 차단합니다.\n",
                total.new
            ));
        }
    }
    Ok((stdout, stderr, i32::from(total.new > 0), outputs))
}
struct Fixture<'a> {
    input: &'a Value,
    root: tempfile::TempDir,
}
impl Fixture<'_> {
    fn run(&self, file: &str, contents: Option<&Value>) -> Result<(String, String, i32), String> {
        let path = if let Some(contents) = contents {
            let extension = file.rsplit('.').next().unwrap_or(file);
            let path = self.root.path().join(format!("base.{extension}"));
            std::fs::write(&path, read(contents)?).map_err(|e| e.to_string())?;
            path
        } else {
            PathBuf::from(file)
        };
        let output = krds_cli::port::run(
            &["--json".into(), path.to_string_lossy().into_owned()],
            b"",
            false,
            self.root.path(),
        );
        Ok((output.stdout, output.stderr, output.exit_code))
    }
}
impl Source for Fixture<'_> {
    fn file(&self, file: &str) -> bool {
        self.root.path().join(file).is_file()
    }
    fn base_valid(&self, _: &str) -> bool {
        get(self.input, "baseValid") != false
    }
    fn old_path(&self, file: &str, _: &str) -> String {
        get(&get(self.input, "renames"), file)
            .as_str()
            .unwrap_or(file)
            .into()
    }
    fn base_file(&self, file: &str, _: &str) -> bool {
        get(self.input, "baseFiles")
            .as_object()
            .is_some_and(|files| files.contains_key(file))
    }
    fn lint(&self, file: &str, base: Option<&str>) -> Result<(String, String, i32), String> {
        if base.is_some() && get(self.input, "gitShowError") == true {
            return Ok((String::new(), String::new(), 128));
        }
        let scripted = if base.is_some() {
            get(self.input, "baseMock")
        } else {
            get(&get(self.input, "prMocks"), file)
        };
        if domain_core::port::values::truthy(&scripted) {
            return Ok((
                text(&crate::or(get(&scripted, "stdout"), json!(""))),
                text(&crate::or(get(&scripted, "stderr"), json!(""))),
                get(&scripted, "code").as_i64().unwrap_or(0) as i32,
            ));
        }
        let contents = base.map(|_| get(&get(self.input, "baseFiles"), file));
        self.run(file, contents.as_ref())
    }
}
pub fn scenario(input: &Value) -> Result<Value, String> {
    let root = tempfile::tempdir().map_err(|e| e.to_string())?;
    let files = get(input, "files");
    if let Some(files) = files
        .as_object()
        .filter(|_| !domain_core::port::values::is_wire_primitive(&files))
    {
        for (file, contents) in files {
            let path = root.path().join(file);
            if Path::new(file).is_absolute()
                || Path::new(file)
                    .components()
                    .any(|c| c == std::path::Component::ParentDir)
            {
                return Err("TypeError: CI fixture path escapes its root".into());
            }
            if let Some(parent) = path.parent() {
                std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
            }
            std::fs::write(path, read(contents)?).map_err(|e| e.to_string())?;
        }
    }
    let list = get(input, "list");
    let list = if list.is_null() {
        None
    } else {
        Some(text(&crate::or(list, json!(""))))
    };
    let reference = text(&crate::or(get(input, "baseRef"), json!("")));
    let random = get(input, "random").as_u64().unwrap_or(0) as u16;
    let (stdout, stderr, code, outputs) = execute(
        &Fixture { input, root },
        list.as_deref(),
        &reference,
        (random, random),
    )?;
    let mut writes = Map::new();
    writes.insert("GITHUB_OUTPUT".into(), json!(outputs));
    Ok(output(
        stdout,
        stderr,
        code,
        Value::Object(writes),
        json!([]),
    ))
}
