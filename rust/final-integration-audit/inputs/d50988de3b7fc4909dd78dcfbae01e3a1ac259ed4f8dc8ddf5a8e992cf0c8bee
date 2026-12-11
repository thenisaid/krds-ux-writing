//! Rust behavior of scripts/extract-jargon.js. Browser text is a compatibility
//! output artifact; the Rust web package consumes the JSON dictionary instead.
use domain_core::{js, port::values};
use serde_json::{Value, json};
use std::collections::{HashMap, HashSet};

pub const DEFAULT_VERSION: &str = "1.0.0";
pub const DEFAULT_SOURCE: &str = "principles.md § 2.1";
pub const DEFAULT_NOTE: &str =
    "scripts/extract-jargon.js 로 자동 생성. 직접 편집 대신 principles.md를 수정 후 재실행하세요.";

fn property(value: &Value, key: &str) -> Value {
    if let Some(pairs) = value
        .as_object()
        .filter(|o| o.len() == 1)
        .and_then(|o| o.get("$object16"))
        .and_then(Value::as_array)
    {
        return pairs
            .iter()
            .find_map(|pair| {
                let pair = pair.as_array()?;
                (pair.len() == 2 && js::string_units(&pair[0]) == Some(values::units(key)))
                    .then(|| pair[1].clone())
            })
            .unwrap_or_else(js::undefined);
    }
    // The original's destructured `entries` also sees Array.prototype.entries.
    if value.is_array() && key == "entries" {
        return json!({"$function":"entries"});
    }
    values::property(value, key)
}
fn truthy(value: &Value) -> bool {
    if let Some(n) = value
        .as_object()
        .filter(|o| o.len() == 1)
        .and_then(|o| o.get("$bigint"))
        .and_then(Value::as_str)
    {
        return n != "0";
    }
    values::truthy(value)
}
fn entry_part(entry: &Value, key: &str) -> Value {
    if truthy(entry) {
        property(entry, key)
    } else {
        entry.clone()
    }
}
fn coerce_string(value: &Value) -> Result<Vec<u16>, String> {
    if let Some(n) = value
        .as_object()
        .filter(|o| o.len() == 1)
        .and_then(|o| o.get("$bigint"))
        .and_then(Value::as_str)
    {
        return Ok(values::units(n));
    }
    values::string_units(value)
}
fn trim(text: &[u16]) -> &[u16] {
    let start = text
        .iter()
        .position(|c| !values::is_js_space(*c))
        .unwrap_or(text.len());
    let end = text
        .iter()
        .rposition(|c| !values::is_js_space(*c))
        .map_or(start, |n| n + 1);
    &text[start..end]
}
fn starts(text: &[u16], prefix: &str) -> bool {
    text.starts_with(&values::units(prefix))
}
fn section_start(line: &[u16]) -> bool {
    let prefix = values::units("### 2.1");
    if !line.starts_with(&prefix) {
        return false;
    }
    let rest = &line[prefix.len()..];
    let spaces = rest.iter().take_while(|u| values::is_js_space(**u)).count();
    spaces > 0 && starts(&rest[spaces..], "행정어")
}
fn category(line: &[u16]) -> Vec<u16> {
    let mut index = 4;
    while line.get(index).is_some_and(|u| values::is_js_space(*u)) {
        index += 1;
    }
    let marker = values::units("카테고리");
    let mut stripped = false;
    if line.get(index..index + marker.len()) == Some(marker.as_slice()) {
        index += marker.len();
        while line.get(index).is_some_and(|u| values::is_js_space(*u)) {
            index += 1;
        }
        let first = index;
        while line.get(index).is_some_and(|u| (0x30..=0x39).contains(u)) {
            index += 1;
        }
        if index > first && line.get(index) == Some(&u16::from(b'.')) {
            index += 1;
            while line.get(index).is_some_and(|u| values::is_js_space(*u)) {
                index += 1;
            }
            stripped = true;
        }
    }
    let header = trim(if stripped { &line[index..] } else { line });
    for (key, value) in [
        ("행정 관습어", "행정 관습어"),
        ("이중 부정", "이중 부정"),
        ("외래어", "전문 용어"),
        ("전문 용어", "전문 용어"),
        ("과도한 수식", "과도한 수식"),
        ("명사 체인", "과도한 수식"),
        ("과도한 경어", "과도한 경어"),
    ] {
        if values::find(header, &values::units(key), 0).is_some() {
            return values::units(value);
        }
    }
    header.to_vec()
}
fn cannot_read(value: &Value, key: &str) -> String {
    let kind = if value.is_null() { "null" } else { "undefined" };
    format!("TypeError: Cannot read properties of {kind} (reading '{key}')")
}

pub fn parse(md: Value) -> Result<Value, String> {
    let text = js::string_units(&md).ok_or_else(|| {
        if values::is_nullish(&md) {
            cannot_read(&md, "split")
        } else {
            "TypeError: md.split is not a function".to_owned()
        }
    })?;
    let mut entries = Vec::new();
    let mut in_section = false;
    let mut cat = Vec::new();
    for line in text.split(|u| *u == u16::from(b'\n')) {
        if section_start(line) {
            in_section = true;
            continue;
        }
        if in_section && starts(line, "###") && line.get(3).is_some_and(|u| values::is_js_space(*u))
        {
            break;
        }
        if !in_section {
            continue;
        }
        if starts(line, "####") {
            cat = category(line);
            continue;
        }
        if !starts(line, "|") || cat.is_empty() {
            continue;
        }
        let trimmed = trim(line);
        if trimmed.len() >= 3
            && trimmed.first() == Some(&u16::from(b'|'))
            && trimmed.last() == Some(&u16::from(b'|'))
            && trimmed[1..trimmed.len() - 1]
                .iter()
                .all(|u| (*b"-| :").map(u16::from).contains(u))
        {
            continue;
        }
        let cells: Vec<_> = line.split(|u| *u == u16::from(b'|')).map(trim).collect();
        if cells.len() < 4 {
            continue;
        }
        let cells = &cells[1..cells.len() - 1];
        if cells.iter().any(|c| {
            ["쓰지 마세요", "금지어", "쓰지마세요"]
                .iter()
                .any(|s| *c == values::units(s))
        }) {
            continue;
        }
        let banned = cells[0];
        if banned.is_empty() || banned == values::units("...") || starts(banned, "**") {
            continue;
        }
        let mut entry = json!({"banned":js::utf16_string(banned),"alt":js::utf16_string(cells[1]),"cat":js::utf16_string(&cat)});
        if let Some(context) = cells.get(2).filter(|c| !c.is_empty()) {
            entry["context"] = js::utf16_string(context);
        }
        entries.push(entry);
    }
    Ok(Value::Array(entries))
}

fn normalize(value: &Value, all_tildes: bool) -> Result<Vec<u16>, String> {
    let text = if truthy(value) {
        coerce_string(value)?
    } else {
        Vec::new()
    };
    let text = if all_tildes {
        text.into_iter().filter(|c| *c != 0x7e).collect()
    } else {
        text.into_iter()
            .skip_while(|c| *c == 0x7e)
            .collect::<Vec<_>>()
    };
    let mut collapsed = Vec::new();
    let mut last_space = false;
    for c in text {
        if values::is_js_space(c) {
            if !last_space {
                collapsed.push(0x20);
            }
            last_space = true;
        } else {
            collapsed.push(c);
            last_space = false;
        }
    }
    Ok(trim(&collapsed).to_vec())
}
fn exact_key(entry: &Value) -> Result<Vec<u16>, String> {
    let mut key = Vec::new();
    for (index, field) in ["banned", "alt", "cat", "context"].into_iter().enumerate() {
        if index > 0 {
            key.push(0);
        }
        key.extend(normalize(&entry_part(entry, field), false)?);
    }
    Ok(key)
}
fn more_descriptive(candidate: &Value, current: &Value) -> Result<bool, String> {
    for field in ["alt", "context"] {
        let left = normalize(&entry_part(candidate, field), false)?.len();
        let right = normalize(&entry_part(current, field), false)?.len();
        if left != right {
            return Ok(left > right);
        }
    }
    Ok(false)
}
pub fn merge_entries(entries: Value) -> Result<Value, String> {
    let entries = entries.as_array().ok_or_else(|| {
        if values::is_nullish(&entries) {
            cannot_read(&entries, "forEach")
        } else {
            "TypeError: entries.forEach is not a function".to_owned()
        }
    })?;
    let mut seen = HashSet::new();
    let mut by_banned = HashMap::new();
    let mut merged = Vec::<Value>::new();
    for entry in entries {
        if !seen.insert(exact_key(entry)?) {
            continue;
        }
        let banned = normalize(&entry_part(entry, "banned"), true)?;
        if banned.is_empty() {
            continue;
        }
        if let Some(&index) = by_banned.get(&banned) {
            if more_descriptive(entry, &merged[index])? {
                merged[index] = entry.clone();
            }
        } else {
            by_banned.insert(banned, merged.len());
            merged.push(entry.clone());
        }
    }
    Ok(Value::Array(merged))
}

/// `date_default` belongs to the caller's clock. Proof bridges pass the tool's
/// pinned UTC date; the native entrypoint passes the actual UTC date.
pub fn build_output(options: Value, date_default: &str) -> Result<Value, String> {
    if values::is_nullish(&options) {
        let (description, kind) = if options.is_null() {
            ("object null", "null")
        } else {
            ("undefined", "undefined")
        };
        return Err(format!(
            "TypeError: Cannot destructure property 'entries' of '{description}' as it is {kind}."
        ));
    }
    let entries = merge_entries(property(&options, "entries"))?;
    let existing = property(&options, "existingOutput");
    let old_entries = entry_part(&existing, "entries");
    let same =
        old_entries.is_array() && stringify(&old_entries, false)? == stringify(&entries, false)?;
    let metadata = |field: &str, fallback: &str| {
        let value = entry_part(&existing, field);
        if js::string_units(&value).is_some() {
            property(&existing, field)
        } else {
            Value::String(fallback.to_owned())
        }
    };
    let old_date = entry_part(&existing, "generated");
    let mut date = property(&options, "date");
    if js::is_undefined(&date) {
        date = Value::String(date_default.to_owned());
    }
    Ok(json!({"version":metadata("version",DEFAULT_VERSION),
        "generated":if same && js::string_units(&old_date).is_some(){old_date}else{date},
        "source":metadata("source",DEFAULT_SOURCE),"note":metadata("note",DEFAULT_NOTE),"entries":entries}))
}

fn prepare_json(value: &Value) -> Result<Value, String> {
    if let Some(object) = value.as_object().filter(|o| o.len() == 1) {
        if object.contains_key("$bigint") {
            return Err("TypeError: Do not know how to serialize a BigInt".to_owned());
        }
        if object.contains_key("$function") || object.contains_key("$symbol") {
            return Ok(js::undefined());
        }
        if let Some(date) = object.get("$date") {
            return Ok(if date == "Invalid" {
                Value::Null
            } else {
                date.clone()
            });
        }
        if object.contains_key("$map")
            || object.contains_key("$set")
            || object.contains_key("$regexp")
            || object.contains_key("$error")
        {
            return Ok(json!({}));
        }
    }
    match value {
        Value::Array(items) => Ok(Value::Array(
            items.iter().map(prepare_json).collect::<Result<_, _>>()?,
        )),
        Value::Object(object) if !values::is_wire_primitive(value) => {
            let mut output = serde_json::Map::new();
            for (key, item) in object {
                output.insert(key.clone(), prepare_json(item)?);
            }
            Ok(Value::Object(output))
        }
        _ => Ok(value.clone()),
    }
}
fn stringify(value: &Value, pretty: bool) -> Result<String, String> {
    let value = prepare_json(value)?;
    if js::is_undefined(&value) {
        return Ok("undefined".to_owned());
    }
    domain_core::port::json_stringify(&value, pretty)
}
pub fn build_browser_bundle(output: Value) -> Result<Value, String> {
    Ok(Value::String(format!(
        "/* Auto-generated by scripts/extract-jargon.js. Do not edit manually. */\n(function (root) {{\n  'use strict';\n  root.KRDS_JARGON_DICT = {};\n}})(typeof globalThis !== 'undefined' ? globalThis : this);\n",
        stringify(&output, true)?
    )))
}

#[derive(Debug)]
pub struct SyncPlan {
    pub result: Value,
    pub json: String,
    pub browser: String,
    pub json_changed: bool,
    pub browser_changed: bool,
    pub dry_run: bool,
    pub output_path: Value,
    pub browser_path: Value,
    pub extracted: usize,
    pub total: usize,
}
fn default_property(options: &Value, key: &str, default: Value) -> Value {
    let value = property(options, key);
    if js::is_undefined(&value) {
        default
    } else {
        value
    }
}
pub fn sync_plan(
    options: &Value,
    date: &str,
    output_path: &str,
    browser_path: &str,
    existing_default: Value,
    browser_default: Value,
) -> Result<SyncPlan, String> {
    let entries = parse(property(options, "md"))?;
    let extracted = entries.as_array().map_or(0, Vec::len);
    let existing = default_property(options, "existingOutput", existing_default);
    let output = build_output(
        json!({"entries":entries,"existingOutput":existing,
        "date":default_property(options,"date",Value::String(date.to_owned()))}),
        date,
    )?;
    let json = stringify(&output, true)?;
    let browser = build_browser_bundle(output.clone())?
        .as_str()
        .ok_or("Error: invalid browser compatibility output")?
        .to_owned();
    let existing_json = if truthy(&existing) {
        Some(stringify(&existing, true)?)
    } else {
        None
    };
    let json_changed = existing_json.as_deref() != Some(json.as_str());
    let existing_browser = default_property(options, "existingBrowserBundle", browser_default);
    let browser_changed = js::string_units(&existing_browser) != Some(values::units(&browser));
    let total = output["entries"].as_array().map_or(0, Vec::len);
    Ok(SyncPlan {
        result: json!({"changed":json_changed||browser_changed,"extractedCount":extracted,"totalCount":total,"output":output}),
        json,
        browser,
        json_changed,
        browser_changed,
        dry_run: truthy(&default_property(options, "dryRun", Value::Bool(false))),
        output_path: default_property(options, "outputPath", Value::String(output_path.to_owned())),
        browser_path: default_property(
            options,
            "browserOutputPath",
            Value::String(browser_path.to_owned()),
        ),
        extracted,
        total,
    })
}
impl SyncPlan {
    pub fn logs(&self) -> Result<Vec<String>, String> {
        if self.dry_run {
            return Ok(vec![format!(
                "[dry-run] 원본 {}개 추출, 총 {}개 항목 출력 (파일 저장 안 함)\n",
                self.extracted, self.total
            )]);
        }
        if !self.json_changed && !self.browser_changed {
            return Ok(vec![format!(
                "ℹ️ jargon-dictionary assets already up to date — 원본 {}개, 총 {}개 항목\n",
                self.extracted, self.total
            )]);
        }
        let mut logs = vec![format!(
            "✅ jargon dictionary assets 생성 완료 — 원본 {}개, 총 {}개 항목\n",
            self.extracted, self.total
        )];
        if self.json_changed {
            logs.push(format!(
                "   JSON 저장 위치: {}\n",
                String::from_utf16_lossy(&coerce_string(&self.output_path)?)
            ));
        }
        if self.browser_changed {
            logs.push(format!(
                "   브라우저 번들 저장 위치: {}\n",
                String::from_utf16_lossy(&coerce_string(&self.browser_path)?)
            ));
        }
        Ok(logs)
    }
}

/// The exact ISO prefix used by `new Date(ms).toISOString().slice(0, 10)`.
pub fn utc_date_from_millis(ms: f64) -> Result<String, String> {
    if !ms.is_finite() || ms.abs() > 8.64e15 {
        return Err("RangeError: Invalid time value".to_owned());
    }
    let days = (ms.trunc() / 86_400_000.0).floor() as i64;
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let mut year = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = mp + if mp < 10 { 3 } else { -9 };
    if month <= 2 {
        year += 1;
    }
    let date = if (0..=9999).contains(&year) {
        format!("{year:04}-{month:02}-{day:02}")
    } else {
        format!(
            "{}{year:06}-{month:02}-{day:02}",
            if year < 0 { "-" } else { "+" },
            year = year.abs()
        )
    };
    Ok(date.chars().take(10).collect())
}

#[cfg(not(target_arch = "wasm32"))]
pub mod native;
