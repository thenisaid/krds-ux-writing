//! Browser-native string and regexp semantics, with Rust owning every algorithm.
use crate::dom::*;
use js_sys::Array;
use wasm_bindgen::{JsCast, JsValue};

pub const BASE: &str = "/krds-ux-writing";
pub const NAVIGATION: &str = include_str!("../assets/navigation.json");

/// Preserve every UTF16 code unit while applying the original native string operations.
pub fn normalize_nav_value(value: &JsValue) -> Result<JsValue> {
    let slash = JsValue::from("/");
    let mut path = if value.is_null() || value.is_undefined() {
        "/".into()
    } else {
        native_string(value)?
    };
    path = Array::from(&call(&path, "split", &["#".into()])?).get(0);
    path = Array::from(&call(&path, "split", &["?".into()])?).get(0);
    let length = path.unchecked_ref::<js_sys::JsString>().length();
    if call(&path, "indexOf", &[BASE.into()])?.as_f64() == Some(0.0)
        && (length == BASE.len() as u32
            || call(&path, "charAt", &[(BASE.len() as u32).into()])? == slash)
    {
        path = call(&path, "slice", &[(BASE.len() as u32).into()])?;
    }
    if !path.is_truthy() || call(&path, "charAt", &[0.into()])? != slash {
        path = call(&"/".into(), "concat", &[path])?;
    }
    path = replace_value(&path, "/{2,}", "g", "/")?;
    path = replace_value(&path, "/index\\.html$", "i", "/")?;
    path = replace_value(&path, "\\.html$", "i", "")?;
    if path.unchecked_ref::<js_sys::JsString>().length() > 1 {
        path = replace_value(&path, "/+$", "", "")?;
    }
    Ok(if path.is_truthy() { path } else { "/".into() })
}
pub fn path_for_file_js(value: &JsValue) -> Result<JsValue> {
    let file = replace_value(&native_string(value)?, "^\\.?/", "", "")?;
    let index = JsValue::from("index.html");
    if file == index {
        return Ok(format!("{BASE}/").into());
    }
    let file = if call(&file, "endsWith", &["/index.html".into()])?.as_bool() == Some(true) {
        replace_value(&file, "index\\.html$", "", "")?
    } else {
        file
    };
    call(&format!("{BASE}/").into(), "concat", &[file])
}

pub fn normalize_nav_path(value: &JsValue) -> String {
    let mut path = if value.is_null() || value.is_undefined() {
        "/".into()
    } else {
        js_string(value)
    };
    path = path
        .split('#')
        .next()
        .unwrap_or_default()
        .split('?')
        .next()
        .unwrap_or_default()
        .into();
    if path == BASE || path.starts_with(&format!("{BASE}/")) {
        path = path[BASE.len()..].into();
    }
    if !path.starts_with('/') {
        path.insert(0, '/');
    }
    path = replace(&path, "/{2,}", "g", "/");
    path = replace(&path, "/index\\.html$", "i", "/");
    path = replace(&path, "\\.html$", "i", "");
    if path.len() > 1 {
        path = replace(&path, "/+$", "", "");
    }
    if path.is_empty() { "/".into() } else { path }
}

pub fn longest_match(path: &str, items: &JsValue) -> JsValue {
    let mut best = JsValue::NULL;
    let mut length = None;
    for item in Array::from(items).iter() {
        for prefix in Array::from(&get(&item, "match")).iter() {
            let prefix = js_string(&prefix);
            let units = prefix.encode_utf16().count();
            if (path == prefix || path.starts_with(&format!("{prefix}/")))
                && length.is_none_or(|length| units > length)
            {
                best = item.clone();
                length = Some(units);
            }
        }
    }
    best
}
pub fn active_tab(value: &JsValue) -> Result<JsValue> {
    let nav = parse(NAVIGATION)?;
    let tab = longest_match(&normalize_nav_path(value), &get(&nav, "PRIMARY_TABS"));
    Ok(if tab.is_null() {
        JsValue::NULL
    } else {
        get(&tab, "id")
    })
}
pub fn active_sub(value: &JsValue) -> Result<JsValue> {
    let path = normalize_nav_path(value);
    let tab = active_tab(&path.clone().into())?;
    if tab.is_null() {
        return Ok(JsValue::NULL);
    }
    let nav = parse(NAVIGATION)?;
    let sub = longest_match(&path, &get(&get(&nav, "SECONDARY_TABS"), &js_string(&tab)));
    Ok(if sub.is_null() {
        JsValue::NULL
    } else {
        get(&sub, "id")
    })
}
pub fn aria_current(value: &JsValue) -> Result<JsValue> {
    let path = normalize_nav_path(value);
    let tab = active_tab(&path.clone().into())?;
    let result = object();
    put(&result, "tabId", &tab)?;
    put(&result, "tab", &JsValue::NULL)?;
    put(&result, "subId", &JsValue::NULL)?;
    put(&result, "sub", &JsValue::NULL)?;
    if tab.is_null() {
        return Ok(result);
    }
    let sub = active_sub(&path.clone().into())?;
    if !sub.is_null() {
        put(&result, "subId", &sub)?;
        put(&result, "sub", &"page".into())?;
        put(&result, "tab", &"true".into())?;
    } else {
        let nav = parse(NAVIGATION)?;
        let item = Array::from(&get(&nav, "PRIMARY_TABS"))
            .iter()
            .find(|item| get(item, "id") == tab)
            .unwrap_or(JsValue::NULL);
        put(
            &result,
            "tab",
            &if normalize_nav_path(&get(&item, "href")) == path {
                "page"
            } else {
                "true"
            }
            .into(),
        )?;
    }
    Ok(result)
}
pub fn path_for_file_value(value: &JsValue) -> String {
    let file = replace(&js_string(value), "^\\.?/", "", "");
    if file == "index.html" {
        return format!("{BASE}/");
    }
    if file.ends_with("/index.html") {
        return format!("{BASE}/{}", file.trim_end_matches("index.html"));
    }
    format!("{BASE}/{file}")
}
pub fn label_problems_value(value: &JsValue) -> JsValue {
    let label = js_trim(&if value.is_null() || value.is_undefined() {
        String::new()
    } else {
        js_string(value)
    });
    let mut problems = vec![];
    if label.chars().count() < 2 {
        problems.push("2자 미만".into());
    }
    if matches(&label, "[가-힣]", "").is_none() && matches(&label, "[A-Za-z]", "").is_some() {
        problems.push("영문 단독 라벨".into());
    }
    arr(problems)
}

#[derive(Clone, Debug, Default)]
pub struct BasePath {
    pub root: String,
}
impl BasePath {
    fn value_parts(value: &JsValue) -> Result<(JsValue, JsValue)> {
        let raw = native_string(&if value.is_truthy() {
            value.clone()
        } else {
            "".into()
        })?;
        let index = call(&raw, "search", &[js_sys::RegExp::new("[?#]", "").into()])?
            .as_f64()
            .unwrap_or(-1.0);
        if index < 0.0 {
            Ok((raw, "".into()))
        } else {
            Ok((
                call(&raw, "slice", &[0.into(), index.into()])?,
                call(&raw, "slice", &[index.into()])?,
            ))
        }
    }
    fn value_leading(value: JsValue) -> Result<JsValue> {
        let slash = JsValue::from("/");
        if !value.is_truthy() {
            Ok("/".into())
        } else if call(&value, "charAt", &[0.into()])? == slash {
            Ok(value)
        } else {
            call(&"/".into(), "concat", &[value])
        }
    }
    pub fn strip_value(&self, value: &JsValue) -> Result<JsValue> {
        let (path, suffix) = Self::value_parts(value)?;
        let path = Self::value_leading(path)?;
        let prefix = JsValue::from(BASE);
        if path == prefix {
            return call(&"/".into(), "concat", &[suffix]);
        }
        let path = if call(&path, "indexOf", &[format!("{BASE}/").into()])?.as_f64() == Some(0.0) {
            call(&path, "slice", &[(BASE.len() as u32).into()])?
        } else {
            path
        };
        call(&path, "concat", &[suffix])
    }
    pub fn relative_value(&self, value: &JsValue) -> Result<JsValue> {
        let (path, suffix) = Self::value_parts(value)?;
        let path = Self::value_leading(path)?;
        let root = JsValue::from(self.root.as_str());
        if !self.root.is_empty() && path == root {
            return call(&"/".into(), "concat", &[suffix]);
        }
        if !self.root.is_empty()
            && call(&path, "indexOf", &[format!("{}/", self.root).into()])?.as_f64() == Some(0.0)
        {
            return call(
                &call(
                    &path,
                    "slice",
                    &[(self.root.encode_utf16().count() as u32).into()],
                )?,
                "concat",
                &[suffix],
            );
        }
        self.strip_value(&call(&path, "concat", &[suffix])?)
    }
    pub fn build_value(&self, value: &JsValue) -> Result<JsValue> {
        let (path, suffix) = Self::value_parts(value)?;
        call(
            &self.root.clone().into(),
            "concat",
            &[Self::value_leading(path)?, suffix],
        )
    }
    pub fn normalize_value(&self, value: &JsValue) -> Result<JsValue> {
        self.build_value(&self.relative_value(value)?)
    }
    pub fn from_script(src: &str, href: &str) -> Self {
        let path = call(
            &get(&js_sys::global(), "URL"),
            "canParse",
            &[src.into(), href.into()],
        );
        if path.is_ok_and(|v| v.as_bool() == Some(false)) {
            return Self::default();
        }
        let constructor = get(&js_sys::global(), "URL");
        let values = [JsValue::from(src), JsValue::from(href)]
            .into_iter()
            .collect::<Array>();
        let parsed = js_sys::Reflect::construct(&constructor.into(), &values);
        let Ok(url) = parsed else {
            return Self::default();
        };
        let pathname = js_string(&get(&url, "pathname"));
        let root = pathname
            .rfind("/shared/base-path.js")
            .map(|index| pathname[..index].to_owned())
            .unwrap_or_default();
        Self {
            root: if root.len() > 1 {
                root.trim_end_matches('/').into()
            } else {
                root
            },
        }
    }
    fn parts(value: &str) -> (&str, &str) {
        value
            .find(['?', '#'])
            .map_or((value, ""), |i| value.split_at(i))
    }
    fn leading(value: &str) -> String {
        if value.starts_with('/') {
            value.into()
        } else {
            format!("/{value}")
        }
    }
    pub fn strip(&self, value: &str) -> String {
        let (path, suffix) = Self::parts(value);
        let path = Self::leading(path);
        if path == BASE {
            return format!("/{suffix}");
        }
        if path.starts_with(&format!("{BASE}/")) {
            return format!("{}{suffix}", &path[BASE.len()..]);
        }
        format!("{path}{suffix}")
    }
    pub fn relative(&self, value: &str) -> String {
        let (path, suffix) = Self::parts(value);
        let path = Self::leading(path);
        if !self.root.is_empty() && path == self.root {
            return format!("/{suffix}");
        }
        if !self.root.is_empty() && path.starts_with(&format!("{}/", self.root)) {
            return format!("{}{suffix}", &path[self.root.len()..]);
        }
        self.strip(&format!("{path}{suffix}"))
    }
    pub fn build(&self, value: &str) -> String {
        let (path, suffix) = Self::parts(value);
        let path = Self::leading(path);
        format!("{}{path}{suffix}", self.root)
    }
    pub fn normalize(&self, value: &str) -> String {
        self.build(&self.relative(value))
    }
    pub fn comparable(&self, value: &str) -> String {
        normalize_comparable(&self.relative(value))
    }
}
pub fn normalize_comparable(value: &str) -> String {
    let path = if value.is_empty() { "/" } else { value };
    let mut path = if path.starts_with('/') {
        path.to_owned()
    } else {
        format!("/{path}")
    };
    path = replace(&path, "/+$", "", "");
    path = replace(&path, "/index\\.html$", "i", "");
    if path.is_empty() { "/".into() } else { path }
}
pub fn normalize_section(value: &str) -> String {
    js_trim(&replace(&lower(value), "\\s+", "g", " "))
}
pub fn normalize_dictionary_text(value: &str) -> String {
    replace(&lower(value), "\\s+", "g", "")
}
pub fn normalize_dictionary_value(value: &JsValue) -> Result<JsValue> {
    let value = native_string(&if value.is_truthy() {
        value.clone()
    } else {
        "".into()
    })?;
    replace_value(&call(&value, "toLowerCase", &[])?, "\\s+", "g", "")
}
pub fn normalize_section_value(value: &JsValue) -> Result<JsValue> {
    let value = native_string(&if value.is_truthy() {
        value.clone()
    } else {
        "".into()
    })?;
    call(
        &replace_value(&call(&value, "toLowerCase", &[])?, "\\s+", "g", " ")?,
        "trim",
        &[],
    )
}

#[derive(Clone, Debug)]
pub struct Issue {
    pub id: String,
    pub title: String,
    pub severity: String,
    pub principle: String,
    pub cycle: f64,
    pub original: String,
    pub problem: String,
    pub recommendation: String,
    pub ai_configurator: bool,
}
impl Issue {
    pub fn to_js(&self) -> Result<JsValue> {
        let result = object();
        for (name, value) in [
            ("id", &self.id),
            ("title", &self.title),
            ("severity", &self.severity),
            ("principle", &self.principle),
        ] {
            put(&result, name, &value.clone().into())?;
        }
        put(&result, "cycle", &self.cycle.into())?;
        for (name, value) in [
            ("original", &self.original),
            ("problem", &self.problem),
            ("recommendation", &self.recommendation),
        ] {
            put(&result, name, &value.clone().into())?;
        }
        put(&result, "aiConfigurator", &self.ai_configurator.into())?;
        Ok(result)
    }
}
fn clean_snippet(value: &str) -> String {
    replace(
        &replace(value, "^\\s+|\\s+$", "g", ""),
        "\\n{3,}",
        "g",
        "\n\n",
    )
}
fn principle(value: &str) -> String {
    let text = js_trim(value);
    let mut codes = vec![];
    for c in text.chars().filter(|c| ('A'..='C').contains(c)) {
        if !codes.contains(&c) {
            codes.push(c);
        }
    }
    if codes.is_empty() {
        text
    } else {
        codes
            .iter()
            .map(char::to_string)
            .collect::<Vec<_>>()
            .join("/")
    }
}
fn field(block: &str, label: &str) -> String {
    if let Some(m) = matches(block, &format!("\\*\\*{label}\\*\\*:\\s*([^\\n]+)"), "") {
        return clean_snippet(&m[1]);
    }
    matches(block, &format!("\\*\\*{label}\\*\\*\\s*\\n([\\s\\S]*?)(?:\\n\\n(?=\\*\\*|\\|\\s*B \\(현재\\)\\s*\\|)|\\n---|$)"), "").map(|m| clean_snippet(&m[1])).unwrap_or_default()
}
fn regex_escape(value: &str) -> String {
    let mut result = String::new();
    for c in value.chars() {
        if ".*+?^${}()|[]\\".contains(c) {
            result.push('\\');
        }
        result.push(c);
    }
    result
}
fn table_cell(block: &str, label: &str) -> String {
    matches(
        block,
        &format!("\\|\\s*{}\\s*\\|\\s*([^|]+?)\\s*\\|", regex_escape(label)),
        "",
    )
    .map(|m| clean_snippet(&m[1]))
    .unwrap_or_default()
}
fn first_nonempty(values: impl IntoIterator<Item = String>) -> String {
    values
        .into_iter()
        .find(|s| !s.is_empty())
        .unwrap_or_default()
}
fn ai_configurator(values: &[&str]) -> bool {
    let text = values.join(" ");
    [
        "오류|에러|error|실패|실행\\s*실패|인증|접근\\s*거부|불일치|잘못된",
        "완료|성공|접수|제출|처리\\s*완료|발급|등록\\s*완료|확인\\s*완료",
        "할\\s*수\\s*없|불가|제한|허용\\s*되지|만료|초과|금지|차단",
        "원칙\\s*[ABC]|무번역|정보핵심화|심리적\\s*안전망",
    ]
    .iter()
    .any(|pattern| matches(&text, pattern, "i").is_some())
}
pub fn parse_guide(md: &str) -> Vec<Issue> {
    let mut issues = vec![];
    for section in split(md, "^(?=## Cycle \\d+)", "m") {
        let cycle = matches(&section, "^## Cycle (\\d+)", "m")
            .and_then(|m| {
                call(
                    &js_sys::global(),
                    "parseInt",
                    &[m[1].clone().into(), 10.into()],
                )
                .ok()
            })
            .and_then(|v| v.as_f64())
            .unwrap_or_default();
        for block in split(&section, "^(?=(?:###|####)\\s+[EHF]\\d+\\s*[—:])", "m") {
            let Some(head) = matches(
                &block,
                "^(?:###|####)\\s+([EHF]\\d+)\\s*[—:]\\s*([^\\n]+)",
                "",
            ) else {
                continue;
            };
            let meta = matches(&head[2], "^(.*?) (★+) \\[([^\\]]+)\\]\\s*$", "");
            let title = meta.as_ref().map_or(&head[2], |m| &m[1]);
            let mut severity = meta.as_ref().map(|m| m[2].clone()).unwrap_or_default();
            let mut code = meta.as_ref().map(|m| principle(&m[3])).unwrap_or_default();
            if code.is_empty() {
                code = principle(&table_cell(&block, "**원칙**"));
            }
            if severity.is_empty() {
                severity = table_cell(&block, "**심각도**");
            }
            if code.is_empty() {
                code = principle(
                    &matches(&block, "^>\\s*원칙\\s*:\\s*(.*)$", "m")
                        .map(|m| m[1].clone())
                        .unwrap_or_default(),
                );
            }
            if code.is_empty() && severity.is_empty() {
                continue;
            }
            let fenced = matches(
                &block,
                "🚫\\s*현재(?:\\s*\\([^)]*\\))?:\\s*([\\s\\S]*?)✅\\s*개선:\\s*([\\s\\S]*?)(?:```|$)",
                "",
            );
            let original = first_nonempty([
                field(&block, "원문"),
                matches(
                    &block,
                    "\\*\\*현재(?: 텍스트| 마크업)?\\*\\*\\s*```(?:html)?\\s*([\\s\\S]*?)```",
                    "",
                )
                .map(|m| clean_snippet(&m[1]))
                .unwrap_or_default(),
                fenced
                    .as_ref()
                    .map(|m| clean_snippet(&m[1]))
                    .unwrap_or_default(),
            ]);
            let comparison = matches(&block, "\\|\\s*B \\(현재\\)\\s*\\|\\s*A \\(개선\\)\\s*\\|[\\s\\S]*?\\n\\|[-| ]+\\|\\n((?:\\|.*\\|\\n?)*)", "").and_then(|m| m[1].split('\n').map(js_trim).find(|line| line.starts_with('|'))).map(|row| row.split('|').map(clean_snippet).filter(|cell| !cell.is_empty()).collect::<Vec<_>>()).and_then(|cells| cells.get(1).cloned()).unwrap_or_default();
            let recommendation = first_nonempty([
                field(&block, "권장 개선안"),
                field(&block, "수정 제안"),
                field(&block, "개선안"),
                fenced
                    .as_ref()
                    .map(|m| clean_snippet(&m[2]))
                    .unwrap_or_default(),
                comparison,
            ]);
            let title = js_trim(&replace(title, "^\"|\"$", "g", ""));
            let problem = field(&block, "문제");
            let ai_configurator = ai_configurator(&[&title, &original, &problem, &recommendation]);
            issues.push(Issue {
                id: head[1].clone(),
                title,
                severity,
                principle: code,
                cycle,
                original,
                problem,
                recommendation,
                ai_configurator,
            });
        }
    }
    issues
}

pub fn archive_html(issues: &JsValue) -> Result<String> {
    let list = Array::from(issues);
    if list.length() == 0 {
        return Ok("<div class=\"arc-state\">검색 결과가 없습니다.</div>".into());
    }
    let mut html = String::new();
    for issue in list.iter() {
        html.push_str(
            "<div class=\"arc-card\"><div class=\"arc-card-head\"><span class=\"arc-card-id\">",
        );
        html.push_str(&escape(&string_or_empty(&get(&issue, "id")), false));
        html.push_str("</span>");
        let severity = string_or_empty(&get(&issue, "severity"));
        if !severity.is_empty() {
            let class = match severity.as_str() {
                "★" => "sev-1",
                "★★★" => "sev-3",
                _ => "sev-2",
            };
            html.push_str(&format!(
                "<span class=\"arc-card-sev {class}\">{}</span>",
                escape(&severity, false)
            ));
        }
        html.push_str(&format!(
            "<span class=\"arc-card-prin\">[{}]</span>",
            escape(&string_or_empty(&get(&issue, "principle")), false)
        ));
        let cycle = get(&issue, "cycle");
        if cycle.is_truthy() {
            html.push_str(&format!(
                "<span class=\"arc-card-cycle\">Cycle {}</span>",
                js_string(&cycle)
            ));
        }
        html.push_str(&format!(
            "</div><p class=\"arc-card-title\">{}</p>",
            escape(&string_or_empty(&get(&issue, "title")), false)
        ));
        for (field, label, extra) in [
            ("original", "원문", ""),
            ("problem", "문제", ""),
            ("recommendation", "개선안", " arc-card-rec"),
        ] {
            let value = get(&issue, field);
            if value.is_truthy() {
                html.push_str(&format!("<div class=\"arc-card-row{extra}\"><span class=\"arc-card-label\">{label}</span><span class=\"arc-card-val\">{}</span></div>", escape(&js_string(&value), false)));
            }
        }
        html.push_str("</div>");
    }
    Ok(html)
}

pub fn category(value: &str) -> &'static str {
    match value {
        "이중 부정" => "double",
        "전문 용어" | "외래어" => "foreign",
        "과도한 수식" => "ornate",
        "과도한 경어" => "formal",
        _ => "admin",
    }
}
pub fn cat_label(cat: &str) -> &'static str {
    match cat {
        "double" => "이중부정",
        "foreign" => "외래어·전문용어",
        "ornate" => "과도한수식",
        "formal" => "과도한경어",
        _ => "행정관습어",
    }
}
pub fn full_entries(raw: &JsValue) -> Result<JsValue> {
    let entries = get(raw, "entries");
    if !Array::is_array(&entries) {
        return Ok(Array::new().into());
    }
    let mut results = vec![];
    for entry in Array::from(&entries).iter() {
        if entry.is_null() || entry.is_undefined() {
            return Err(
                js_sys::TypeError::new("Cannot read properties of null (reading 'cat')").into(),
            );
        }
        let cat = category(&string_or_empty(&get(&entry, "cat")));
        let result = object();
        for (name, fallback) in [("banned", ""), ("alt", ""), ("context", "공통")] {
            let value = get(&entry, name);
            put(
                &result,
                name,
                &if value.is_truthy() {
                    value
                } else {
                    fallback.into()
                },
            )?;
        }
        put(&result, "cat", &cat.into())?;
        put(&result, "catLabel", &cat_label(cat).into())?;
        put(&result, "catClass", &format!("cat-{cat}").into())?;
        results.push(result);
    }
    Ok(arr(results))
}
pub fn full_rows(entries: &JsValue) -> Result<String> {
    let mut html = String::new();
    for entry in Array::from(entries).iter() {
        let e = |name| escape(&string_or_empty(&get(&entry, name)), true);
        html.push_str(&format!("<tr data-cat=\"{}\"><td class=\"td-bad\">{}</td><td class=\"td-good\">{}</td><td class=\"td-ctx\"><span class=\"cat-tag {}\">{}</span> {}</td></tr>", e("cat"), e("banned"), e("alt"), e("catClass"), e("catLabel"), e("context")));
    }
    Ok(html)
}
pub fn full_rows_value(entries: &JsValue) -> Result<JsValue> {
    let rows = Array::new();
    for entry in Array::from(entries).iter() {
        let row = call(
            &"<tr data-cat=\"".into(),
            "concat",
            &[
                escape_value(&get(&entry, "cat"), true)?,
                "\"><td class=\"td-bad\">".into(),
                escape_value(&get(&entry, "banned"), true)?,
                "</td><td class=\"td-good\">".into(),
                escape_value(&get(&entry, "alt"), true)?,
                "</td><td class=\"td-ctx\"><span class=\"cat-tag ".into(),
                escape_value(&get(&entry, "catClass"), true)?,
                "\">".into(),
                escape_value(&get(&entry, "catLabel"), true)?,
                "</span> ".into(),
                escape_value(&get(&entry, "context"), true)?,
                "</td></tr>".into(),
            ],
        )?;
        rows.push(&row);
    }
    call(rows.as_ref(), "join", &["".into()])
}

/// Ordinary property access, including primitive boxing and getter exceptions.
pub(crate) fn member(value: &JsValue, key: &str) -> Result<JsValue> {
    if value.is_null() || value.is_undefined() {
        return Err(js_sys::TypeError::new(&format!(
            "Cannot read properties of {} (reading '{key}')",
            if value.is_null() { "null" } else { "undefined" }
        ))
        .into());
    }
    let boxed = call(&js_sys::global(), "Object", std::slice::from_ref(value))?;
    js_sys::Reflect::get(&boxed, &key.into())
}

/// String addition uses the default primitive hint, preserving custom valueOf.
pub(crate) fn addition_text(value: &JsValue) -> Result<JsValue> {
    add_values(&"".into(), value)
}

pub(crate) fn add_values(left: &JsValue, right: &JsValue) -> Result<JsValue> {
    // wasm-bindgen's native + binding preserves ToPrimitive, symbols and UTF16.
    // Calling the Rust callback through Function.call captures its native exception.
    let left = left.clone();
    let right = right.clone();
    let callback =
        wasm_bindgen::closure::Closure::<dyn FnMut() -> JsValue>::new(move || &left + &right);
    callback
        .as_ref()
        .unchecked_ref::<js_sys::Function>()
        .call0(&JsValue::UNDEFINED)
}

pub fn vis_node(node: &JsValue) -> Result<JsValue> {
    let output = object();
    put(&output, "id", &member(node, "id")?)?;
    put(&output, "label", &member(node, "label")?)?;
    let colors = object();
    let agency = member(node, "type")? == "agency";
    let raw_color = member(node, "color")?;
    let suffix = if agency || member(node, "type")? == "category" {
        "25"
    } else {
        "60"
    };
    let color = call(&addition_text(&raw_color)?, "concat", &[suffix.into()])?;
    put(&colors, "background", &color)?;
    put(&colors, "border", &member(node, "color")?)?;
    for (name, suffix) in [("highlight", "50"), ("hover", "40")] {
        let state = object();
        let color = addition_text(&member(node, "color")?)?;
        put(
            &state,
            "background",
            &call(&color, "concat", &[suffix.into()])?,
        )?;
        put(&state, "border", &member(node, "color")?)?;
        put(&colors, name, &state)?;
    }
    put(&output, "color", &colors)?;
    put(&output, "size", &member(node, "size")?)?;
    let font = object();
    put(&font, "color", &"#c9d1d9".into())?;
    put(
        &font,
        "size",
        &if member(node, "type")? == "agency" {
            14
        } else if member(node, "type")? == "category" {
            12
        } else {
            10
        }
        .into(),
    )?;
    put(&font, "strokeWidth", &2.into())?;
    put(&font, "strokeColor", &"#0d1117".into())?;
    put(&output, "font", &font)?;
    // The source's ordinary object tables expose inherited keys too.
    let borders = parse(r#"{"category":2.5,"agency":3,"principle":2,"term":1.2,"alt":1.5}"#)?;
    let shapes = parse(
        r#"{"category":"diamond","agency":"square","principle":"hexagon","term":"dot","alt":"star"}"#,
    )?;
    let border = js_sys::Reflect::get(&borders, &member(node, "type")?)?;
    put(
        &output,
        "borderWidth",
        &if border.is_truthy() {
            border
        } else {
            1.2.into()
        },
    )?;
    let shape = js_sys::Reflect::get(&shapes, &member(node, "type")?)?;
    put(
        &output,
        "shape",
        &if shape.is_truthy() {
            shape
        } else {
            "dot".into()
        },
    )?;
    put(&output, "_data", node)?;
    Ok(output)
}
pub fn vis_edge(edge: &JsValue, index: f64) -> Result<JsValue> {
    vis_edge_value(edge, &index.into())
}
pub fn vis_edge_value(edge: &JsValue, index: &JsValue) -> Result<JsValue> {
    let output = object();
    put(
        &output,
        "id",
        &call(&"e".into(), "concat", &[addition_text(index)?])?,
    )?;
    put(&output, "from", &member(edge, "from")?)?;
    put(&output, "to", &member(edge, "to")?)?;
    let color = object();
    let raw = member(edge, "color")?;
    put(
        &color,
        "color",
        &if raw.is_truthy() {
            raw
        } else {
            "#30363d60".into()
        },
    )?;
    put(&color, "opacity", &0.6.into())?;
    put(&output, "color", &color)?;
    let width = member(edge, "width")?;
    put(
        &output,
        "width",
        &if width.is_truthy() { width } else { 1.into() },
    )?;
    put(
        &output,
        "dashes",
        &(member(edge, "type")? == "principle_dist").into(),
    )?;
    let smooth = object();
    put(
        &smooth,
        "type",
        &if member(edge, "type")? == "agency_uses" {
            "curvedCW"
        } else {
            "continuous"
        }
        .into(),
    )?;
    put(&smooth, "roundness", &0.2.into())?;
    put(&output, "smooth", &smooth)?;
    if member(edge, "type")? == "agency_uses" {
        let arrows = object();
        let to = object();
        put(&to, "enabled", &true.into())?;
        put(&to, "scaleFactor", &0.5.into())?;
        put(&arrows, "to", &to)?;
        put(&output, "arrows", &arrows)?;
    } else {
        put(&output, "arrows", &JsValue::UNDEFINED)?;
    }
    Ok(output)
}

pub fn normalize_path(input: String) -> Result<String> {
    Ok(js_string(&normalize_nav_value(&parse(&input)?)?))
}
pub fn path_for_file(input: String) -> Result<String> {
    Ok(js_string(&path_for_file_js(&parse(&input)?)?))
}
pub fn label_problems(input: String) -> Result<String> {
    json(&label_problems_value(&parse(&input)?))
}
pub fn active_tab_for(input: String) -> Result<String> {
    json(&active_tab(&parse(&input)?)?)
}
pub fn active_sub_for(input: String) -> Result<String> {
    json(&active_sub(&parse(&input)?)?)
}
pub fn aria_current_for(input: String) -> Result<String> {
    json(&aria_current(&parse(&input)?)?)
}
pub fn base_paths(context: String, input: String) -> Result<String> {
    let context = parse(&context)?;
    let value = parse(&input)?;
    let src = string_or_empty(&get(&context, "scriptSrc"));
    let href = first_nonempty([
        string_or_empty(&get(&context, "href")),
        "https://example.test/index.html".into(),
    ]);
    let base = if src.is_empty() {
        BasePath::default()
    } else {
        BasePath::from_script(&src, &href)
    };
    let output = object();
    for (name, value) in [
        ("siteRootPath", JsValue::from(base.root.clone())),
        ("build", base.build_value(&value)?),
        ("relative", base.relative_value(&value)?),
        ("strip", base.strip_value(&value)?),
        ("normalize", base.normalize_value(&value)?),
    ] {
        put(&output, name, &value)?;
    }
    json(&output)
}
pub fn parse_derived_guide(input: String) -> Result<String> {
    let values = parse_guide(&input)
        .iter()
        .map(Issue::to_js)
        .collect::<Result<Vec<_>>>()?;
    json(&arr(values))
}
pub fn render_archive(input: String) -> Result<String> {
    archive_html(&parse(&input)?)
}
pub fn build_full_entries(input: String) -> Result<String> {
    json(&full_entries(&parse(&input)?)?)
}
pub fn render_full_rows(input: String) -> Result<String> {
    full_rows(&parse(&input)?)
}
pub fn normalize_dictionary(input: String) -> Result<String> {
    Ok(js_string(&normalize_dictionary_value(&parse(&input)?)?))
}

/// Lossless JSON transport used to verify source APIs containing arbitrary UTF16 units.
pub fn utf16_api(input: String) -> Result<String> {
    let spec = parse(&input)?;
    let value = get(&spec, "value");
    let result = match get(&spec, "fn").as_string().as_deref() {
        Some("normalizePath") => normalize_nav_value(&value)?,
        Some("pathForFile") => path_for_file_js(&value)?,
        Some("normalizeDictionary") => normalize_dictionary_value(&value)?,
        Some("fullRows") => full_rows_value(&full_entries(&value)?)?,
        Some("basePaths") => parse(&base_paths(json(&get(&spec, "context"))?, json(&value)?)?)?,
        _ => JsValue::UNDEFINED,
    };
    json(&result)
}
pub fn build_vis_node(input: String) -> Result<String> {
    json(&vis_node(&parse(&input)?)?)
}
pub fn build_vis_edge(input: String, index: f64) -> Result<String> {
    json(&vis_edge(&parse(&input)?, index)?)
}

/// Numeric fixture adapter for the same force solver used by the graph renderer.
pub fn physics_api(input: String) -> Result<String> {
    use crate::{
        dom::*,
        graph_physics::{Point, stabilize},
    };
    let input = parse(&input)?;
    let values = js_sys::Array::from(&get(&input, "nodes"))
        .iter()
        .collect::<Vec<_>>();
    let index = values
        .iter()
        .enumerate()
        .map(|(i, n)| (js_string(&get(n, "id")), i))
        .collect::<std::collections::HashMap<_, _>>();
    let edges = js_sys::Array::from(&get(&input, "edges"))
        .iter()
        .filter_map(|e| {
            Some((
                *index.get(&js_string(&get(&e, "from")))?,
                *index.get(&js_string(&get(&e, "to")))?,
            ))
        })
        .collect::<Vec<_>>();
    let mut points = values
        .iter()
        .map(|n| Point {
            x: get(n, "x").as_f64().unwrap_or_default(),
            y: get(n, "y").as_f64().unwrap_or_default(),
            vx: 0.0,
            vy: 0.0,
            radius: get(n, "radius").as_f64().unwrap_or_default(),
            mass: get(n, "mass").as_f64().unwrap_or(1.0),
            degree: get(n, "degree").as_f64().unwrap_or(1.0),
        })
        .collect::<Vec<_>>();
    stabilize(
        &mut points,
        &edges,
        get(&input, "iterations").as_f64().unwrap_or_default() as usize,
    );
    let out = js_sys::Array::new();
    for (n, p) in values.iter().zip(points) {
        let row = object();
        for (key, value) in [
            ("id", get(n, "id")),
            ("x", p.x.into()),
            ("y", p.y.into()),
            ("vx", p.vx.into()),
            ("vy", p.vy.into()),
            ("radius", p.radius.into()),
        ] {
            put(&row, key, &value)?;
        }
        out.push(&row);
    }
    json(out.as_ref())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn base_paths_keep_suffixes_and_segment_boundaries() {
        let base = BasePath {
            root: "/preview/한국😀".into(),
        };
        assert_eq!(
            base.normalize("/krds-ux-writing#가😀"),
            "/preview/한국😀/#가😀"
        );
        assert_eq!(base.relative("/preview/한국😀?x=1#내용"), "/?x=1#내용");
        assert_eq!(
            base.strip("/krds-ux-writing-other/"),
            "/krds-ux-writing-other/"
        );
        assert_eq!(base.build("/"), "/preview/한국😀/");
    }
    #[test]
    fn categories_preserve_foreign_merge_and_unknown_fallback() {
        assert_eq!(category("전문 용어"), "foreign");
        assert_eq!(category("외래어"), "foreign");
        assert_eq!(category("새 분류😀"), "admin");
        assert_eq!(cat_label("foreign"), "외래어·전문용어");
    }
}
