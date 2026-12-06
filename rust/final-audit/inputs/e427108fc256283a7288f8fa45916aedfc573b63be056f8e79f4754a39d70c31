//! Shared native/WASM port of the unchanged KRDS linter and rulepack APIs.
#![forbid(unsafe_code)]

mod error_pattern;
mod masking;
mod rulepack;
mod stringify;
/// Shared ECMAScript coercion, whitespace and lossless JSON semantics for domain tools.
pub mod values;

use regress::{Flags, Regex};
use serde_json::{Value, json};
use std::collections::HashSet;
use std::sync::OnceLock;
use values::{find, is_nullish, property, string_units, truthy, units, value_string};

pub const VERSION: &str = "1.0.0";
pub use rulepack::{MAX_ENTRIES, MAX_FILE_SIZE_BYTES, is_valid_date};

fn asset(text: &str) -> Result<Value, String> {
    serde_json::from_str(text).map_err(|e| format!("Error: invalid embedded KRDS asset: {e}"))
}

pub fn get_jargon_dictionary() -> Result<Value, String> {
    asset(include_str!("../assets/jargon-dictionary.json"))
}
pub fn get_browser_dictionary() -> Result<Value, String> {
    asset(include_str!("../assets/browser-dictionary.json"))
}
pub fn rulepack_schema() -> Result<Value, String> {
    asset(include_str!("../assets/rulepack-schema.json"))
}
pub fn compound_term_exceptions() -> Result<Value, String> {
    asset(include_str!("../assets/compound-terms.json"))
}
pub fn pattern_rules() -> Result<Value, String> {
    asset(include_str!("../assets/pattern-rules.json"))
}
pub fn json_stringify(value: &Value, pretty: bool) -> Result<String, String> {
    stringify::stringify(value, pretty)
}

fn compile(pattern: &str, flags: &str) -> Result<Regex, String> {
    Regex::with_flags(pattern, flags).map_err(|e| format!("SyntaxError: {e}"))
}

#[derive(Clone)]
struct JargonEntry {
    banned: Vec<u16>,
    alt: Vec<u16>,
    cat: Vec<u16>,
    pattern: Option<Regex>,
}

fn trim(input: Vec<u16>) -> Vec<u16> {
    let start = input.iter().position(|u| !values::is_js_space(*u));
    let end = input.iter().rposition(|u| !values::is_js_space(*u));
    match (start, end) {
        (Some(start), Some(end)) => input[start..=end].to_vec(),
        _ => Vec::new(),
    }
}

fn normalize(value: &Value, remove_tildes: bool) -> Result<Vec<u16>, String> {
    let mut result = if truthy(value) {
        string_units(value)?
    } else {
        Vec::new()
    };
    if remove_tildes {
        result.retain(|u| *u != u16::from(b'~'));
    }
    Ok(trim(result))
}

fn placeholder_pattern(label: &[u16]) -> &'static str {
    let has = |words: &[&str]| words.iter().any(|w| find(label, &units(w), 0).is_some());
    if has(&["금액", "요금", "세액", "가격", "금전"]) {
        r"(?:\d{1,3}(?:,\d{3})*|\d+)(?:\.\d+)?\s*(?:원|만원|천원|억원|조원)"
    } else if has(&["기간", "기한", "일정", "시점", "날짜"]) {
        r"(?:\d{4}\.\d{2}~\d{4}\.\d{2}|\d{4}\.\d{2}(?:\.\d{2})?|\d+~\d+\s*(?:일|개월|년)|\d+\s*(?:일|개월|년)(?:\s*(?:이내|후|남음))?)"
    } else if has(&["이름", "명칭", "기관", "대상"]) {
        r"[\uAC00-\uD7A3A-Za-z0-9·\s]+?"
    } else {
        r"[^\n/]+?"
    }
}

fn escape_regex(input: &[u16], target: &mut Vec<u16>) {
    for unit in input {
        if b".*+?^${}()|[]\\".iter().any(|u| u16::from(*u) == *unit) {
            target.push(u16::from(b'\\'));
        }
        target.push(*unit);
    }
}

fn banned_regex(banned: &[u16]) -> Result<Option<Regex>, String> {
    let (mut source, mut last, mut scan, mut matched) = (Vec::new(), 0, 0, false);
    while let Some(start) = find(banned, &[u16::from(b'[')], scan) {
        let Some(end) = find(banned, &[u16::from(b']')], start + 1) else {
            break;
        };
        scan = start + 1;
        if end == start + 1 {
            continue;
        }
        escape_regex(&banned[last..start], &mut source);
        source.extend(units(placeholder_pattern(&trim(
            banned[start + 1..end].to_vec(),
        ))));
        last = end + 1;
        scan = last;
        matched = true;
    }
    if !matched {
        return Ok(None);
    }
    escape_regex(&banned[last..], &mut source);
    Regex::from_unicode(source.into_iter().map(u32::from), Flags::default())
        .map(Some)
        .map_err(|e| format!("SyntaxError: {e}"))
}

fn build_jargon(dict: &Value) -> Result<Vec<JargonEntry>, String> {
    // Arrays inherit an `entries` function, which the UMD factory attempts to spread.
    if dict.is_array() {
        return Err("TypeError: jargonDict.entries is not iterable".to_owned());
    }
    let fallback = asset(include_str!("../assets/inline-jargon.json"))?;
    let fallback = fallback
        .as_array()
        .ok_or("Error: inline jargon asset is not an array")?;
    let raw_entries = property(dict, "entries");
    let source = if truthy(&raw_entries) {
        let mut entries = raw_entries
            .as_array()
            .ok_or_else(|| {
                if crate::js::string_units(&raw_entries).is_some() {
                    "TypeError: jargonDict.entries.some is not a function".to_owned()
                } else {
                    "TypeError: jargonDict.entries is not iterable".to_owned()
                }
            })?
            .clone();
        // Raw banned equality precedes normalization in the original merge.
        for inline in &fallback[fallback.len().saturating_sub(7)..] {
            let banned = property(inline, "banned");
            if !entries
                .iter()
                .any(|d| truthy(d) && property(d, "banned") == banned)
            {
                entries.push(inline.clone());
            }
        }
        entries
    } else {
        fallback.clone()
    };
    let (mut seen, mut entries) = (HashSet::new(), Vec::new());
    for entry in source {
        if is_nullish(&entry) || (!entry.is_object() && !entry.is_array()) {
            continue;
        }
        let banned = normalize(&property(&entry, "banned"), true)?;
        let alt = normalize(&property(&entry, "alt"), true)?;
        let cat = normalize(&property(&entry, "cat"), false)?;
        if banned.is_empty() || alt.is_empty() || cat.is_empty() || !seen.insert(banned.clone()) {
            continue;
        }
        let pattern = banned_regex(&banned)?;
        entries.push(JargonEntry {
            banned,
            alt,
            cat,
            pattern,
        });
    }
    Ok(entries)
}

#[derive(Clone)]
struct PatternRule {
    id: String,
    name: String,
    severity: String,
    regex: Regex,
    error_pattern: Option<error_pattern::ErrorPattern>,
    message: Vec<u16>,
    alt: String,
}

impl PatternRule {
    fn from_value(v: &Value) -> Result<Self, String> {
        let read = |key: &str| {
            v.get(key)
                .and_then(Value::as_str)
                .map(str::to_owned)
                .ok_or_else(|| format!("Error: pattern asset missing {key}"))
        };
        let id = read("id")?;
        let source = read("pattern")?;
        let error_pattern = if id == "error-no-action" {
            Some(error_pattern::ErrorPattern::new(&source)?)
        } else {
            None
        };
        Ok(Self {
            id,
            name: read("name")?,
            severity: read("severity")?,
            regex: compile(&source, &read("flags")?)?,
            error_pattern,
            message: units(&read("message")?),
            alt: read("alt")?,
        })
    }
    fn message(&self, text: &[u16]) -> Value {
        if self.id == "long-sentence" {
            return Value::String(format!(
                "긴 문장 ({}자) — 국어원 권고 60~70자 이내로 분리하세요.",
                text.len()
            ));
        }
        let text = match self.id.as_str() {
            "double-negative" => &text[..text.len().min(30)],
            "noun-chain" => &text[..text.len().min(20)],
            _ => text,
        };
        let marker = units("__MATCH__");
        if let Some(start) = find(&self.message, &marker, 0) {
            let mut message = self.message[..start].to_vec();
            message.extend_from_slice(text);
            message.extend_from_slice(&self.message[start + marker.len()..]);
            value_string(&message)
        } else {
            value_string(&self.message)
        }
    }
}

struct Engine {
    entries: Vec<JargonEntry>,
    literals: aho_corasick::AhoCorasick,
    literal_entries: Vec<usize>,
    patterns: Vec<PatternRule>,
    agencies: Vec<(String, Vec<PatternRule>)>,
    mask: masking::Masker,
}

impl Engine {
    fn new(dict: &Value) -> Result<Self, String> {
        let mut entries = build_jargon(dict)?;
        entries.sort_by_key(|entry| std::cmp::Reverse(entry.banned.len()));
        let literal_entries: Vec<usize> = entries
            .iter()
            .enumerate()
            .filter(|(_, entry)| entry.pattern.is_none())
            .map(|(index, _)| index)
            .collect();
        let literal_bytes: Vec<Vec<u8>> = literal_entries
            .iter()
            .map(|index| utf16_bytes(&entries[*index].banned))
            .collect();
        let literals = aho_corasick::AhoCorasick::new(literal_bytes)
            .map_err(|e| format!("Error: dictionary search construction failed: {e}"))?;
        let patterns = pattern_rules()?
            .as_array()
            .ok_or("Error: patterns are not an array")?
            .iter()
            .map(PatternRule::from_value)
            .collect::<Result<_, _>>()?;
        let agency_assets = asset(include_str!("../assets/agency-rules.json"))?;
        let mut agencies = Vec::new();
        for (name, rules) in agency_assets
            .as_object()
            .ok_or("Error: agency asset is not an object")?
        {
            let rules = rules
                .as_array()
                .ok_or("Error: agency rules are not an array")?
                .iter()
                .map(PatternRule::from_value)
                .collect::<Result<_, _>>()?;
            agencies.push((name.clone(), rules));
        }
        Ok(Self {
            entries,
            literals,
            literal_entries,
            patterns,
            agencies,
            mask: masking::Masker::new()?,
        })
    }
    fn literal_ranges(&self, line: &[u16]) -> Vec<Vec<(usize, usize)>> {
        let mut ranges = vec![Vec::new(); self.entries.len()];
        let bytes = utf16_bytes(line);
        for matched in self.literals.find_overlapping_iter(&bytes) {
            if matched.start().is_multiple_of(2) && matched.end().is_multiple_of(2) {
                ranges[self.literal_entries[matched.pattern().as_usize()]]
                    .push((matched.start() / 2, matched.end() / 2));
            }
        }
        ranges
    }
}
fn utf16_bytes(text: &[u16]) -> Vec<u8> {
    text.iter().flat_map(|u| u.to_le_bytes()).collect()
}

static DEFAULT_ENGINE: OnceLock<Result<Engine, String>> = OnceLock::new();
fn default_engine() -> Result<&'static Engine, String> {
    DEFAULT_ENGINE
        .get_or_init(|| Engine::new(&get_jargon_dictionary()?))
        .as_ref()
        .map_err(Clone::clone)
}

pub fn is_simple_replacement(alt: Value) -> Result<Value, String> {
    Ok(Value::Bool(simple_replacement(&alt)))
}
pub fn simple_replacement(alt: &Value) -> bool {
    crate::js::string_units(alt).is_some_and(|s| simple_units(&s))
}
fn simple_units(alt: &[u16]) -> bool {
    !alt.is_empty()
        && alt.len() <= 20
        && !alt
            .iter()
            .any(|u| [0x2f, 0x2b, 0x2014, 0x28, 0x29, 0x2c, 0x0a].contains(u))
}

fn paren_gloss(line: &[u16], start: usize, end: usize) -> bool {
    if start < 2 || line.get(start - 1) != Some(&u16::from(b'(')) {
        return false;
    }
    let mut before = start - 2;
    while [u16::from(b' '), u16::from(b'\t')].contains(&line[before]) {
        if before == 0 {
            return false;
        }
        before -= 1;
    }
    if !(0xac00..=0xd7a3).contains(&line[before]) {
        return false;
    }
    for (i, unit) in line[end..line.len().min(end + 21)].iter().enumerate() {
        if *unit == u16::from(b')') {
            return true;
        }
        if i == 20
            || !(values::is_js_space(*unit)
                || (0x30..=0x39).contains(unit)
                || [0x2d, 0xb7].contains(unit))
        {
            return false;
        }
    }
    false
}

fn suppressed(line: &[u16], entry: &JargonEntry, start: usize, end: usize) -> bool {
    for (term, banned) in [("육아휴직 급여", "급여"), ("이슈 아카이브", "아카이브")]
    {
        if entry.banned != units(banned) {
            continue;
        }
        let term = units(term);
        let offset = find(&term, &entry.banned, 0).unwrap_or(0);
        let mut scan = 0;
        while let Some(pos) = find(line, &term, scan) {
            if start >= pos + offset && end <= pos + offset + entry.banned.len() {
                return true;
            }
            scan = pos + term.len();
        }
    }
    (entry.cat == units("행정 관습어") || entry.cat == units("전문 용어"))
        && paren_gloss(line, start, end)
}

fn add_jargon(
    issues: &mut Vec<Value>,
    line: &[u16],
    line_idx: usize,
    entry: &JargonEntry,
    start: usize,
    end: usize,
    occupied: &mut Vec<(usize, usize)>,
) {
    if occupied.iter().any(|(s, e)| start < *e && end > *s) {
        return;
    }
    if !suppressed(line, entry, start, end) {
        let text = &line[start..end];
        let mut message = units("행정어/금지어: \"");
        message.extend_from_slice(text);
        message.extend(units("\""));
        let mut suggestion = units("→ ");
        suggestion.extend_from_slice(&entry.alt);
        issues.push(json!({"type":"admin-jargon","severity":"error","category":value_string(&entry.cat),
            "line":line_idx + 1,"col":start + 1,"match":value_string(text),"message":value_string(&message),
            "suggestion":value_string(&suggestion),"applyable":simple_units(&entry.alt),"applyText":value_string(&entry.alt)}));
    }
    occupied.push((start, end));
}

fn add_patterns(issues: &mut Vec<Value>, lines: &[&[u16]], rules: &[PatternRule], agency: bool) {
    for rule in rules {
        for (line_idx, line) in lines.iter().enumerate() {
            let ranges = if let Some(pattern) = &rule.error_pattern {
                pattern.matches(line)
            } else {
                rule.regex
                    .find_from_ucs2(line, 0)
                    .map(|m| m.range)
                    .collect()
            };
            for range in ranges {
                let text = &line[range.clone()];
                let mut issue = json!({"type":rule.id,"severity":rule.severity,"category":rule.name,
                    "line":line_idx + 1,"col":range.start + 1,"match":value_string(text),
                    "message":rule.message(text),"suggestion":format!("→ {}",rule.alt)});
                if !agency {
                    issue["applyable"] = Value::Bool(false);
                }
                issues.push(issue);
            }
        }
    }
}

fn option(options: &Value, key: &str, default: Value) -> Value {
    options
        .as_object()
        .filter(|_| !is_nullish(options))
        .and_then(|o| o.get(key))
        .cloned()
        .unwrap_or(default)
}
fn severity_order(severity: &Value) -> usize {
    match values::plain_string(severity).as_deref() {
        Some("error") => 0,
        Some("warning") => 1,
        _ => 2,
    }
}

fn lint_engine(engine: &Engine, text: &Value, options: &Value) -> Result<Value, String> {
    let text = if is_nullish(text) {
        Vec::new()
    } else {
        string_units(text)?
    };
    let masked = engine.mask.mask(text);
    let lines: Vec<&[u16]> = masked.split(|u| *u == u16::from(b'\n')).collect();
    let mut issues = Vec::new();
    if truthy(&option(options, "checkAdminJargon", Value::Bool(true))) {
        for (line_idx, line) in lines.iter().enumerate() {
            let mut occupied = Vec::new();
            let literals = engine.literal_ranges(line);
            for (entry_index, entry) in engine.entries.iter().enumerate() {
                if let Some(regex) = &entry.pattern {
                    for matched in regex.find_from_ucs2(line, 0) {
                        add_jargon(
                            &mut issues,
                            line,
                            line_idx,
                            entry,
                            matched.range.start,
                            matched.range.end,
                            &mut occupied,
                        );
                    }
                } else {
                    for (start, end) in &literals[entry_index] {
                        add_jargon(
                            &mut issues,
                            line,
                            line_idx,
                            entry,
                            *start,
                            *end,
                            &mut occupied,
                        );
                    }
                }
            }
        }
    }
    if truthy(&option(options, "checkPatterns", Value::Bool(true))) {
        add_patterns(&mut issues, &lines, &engine.patterns, false);
        let agency = option(options, "agency", Value::Null);
        if truthy(&agency) {
            let name = string_units(&agency)?;
            if let Some((_, rules)) = engine.agencies.iter().find(|(key, _)| units(key) == name) {
                add_patterns(&mut issues, &lines, rules, true);
            } else if values::prototype_key(&name) {
                return Err("TypeError: agencyRules.forEach is not a function".to_owned());
            }
        }
    }
    let mut seen = HashSet::new();
    let min_value = option(options, "minSeverity", Value::String("info".into()));
    let min_key = string_units(&min_value)?;
    let min_order = if min_key == units("error") {
        0
    } else if min_key == units("warning") {
        1
    } else {
        2
    };
    issues.retain(|i| {
        let key = (
            i["type"].to_string(),
            i["line"].as_u64(),
            i["col"].as_u64(),
            i["match"].to_string(),
        );
        seen.insert(key) && severity_order(&i["severity"]) <= min_order
    });
    issues.sort_by_key(|i| (i["line"].as_u64(), i["col"].as_u64()));
    let count = |s: &str| issues.iter().filter(|i| i["severity"] == s).count();
    let (errors, warnings, infos) = (count("error"), count("warning"), count("info"));
    let korean = masked
        .iter()
        .filter(|u| (0xac00..=0xd7a3).contains(*u))
        .count();
    let base = if korean > 0 {
        korean
    } else {
        masked
            .iter()
            .filter(|u| **u != 0 && !values::is_js_space(**u))
            .count()
    }
    .max(1);
    let penalty = errors * 15 + warnings * 8 + infos * 3;
    let score = crate::js::math_round(100.0 - (penalty as f64 / base as f64) * 100.0)
        .clamp(0.0, 100.0) as u32;
    Ok(
        json!({"issues":issues,"summary":{"total":errors + warnings + infos,"errors":errors,"warnings":warnings,"infos":infos},"score":score}),
    )
}

pub fn lint(text: Value, options: Value) -> Result<Value, String> {
    lint_engine(default_engine()?, &text, &options)
}
pub fn lint_with_dictionary(
    text: Value,
    options: Value,
    jargon_dict: Value,
) -> Result<Value, String> {
    lint_engine(&Engine::new(&jargon_dict)?, &text, &options)
}
pub fn lint_text(text: &str, options: Option<&Value>) -> Result<Value, String> {
    lint_engine(
        default_engine()?,
        &Value::String(text.to_owned()),
        options.unwrap_or(&Value::Null),
    )
}
pub fn is_plain_object(value: Value) -> Result<Value, String> {
    Ok(Value::Bool(
        value.is_object() && !values::is_wire_primitive(&value),
    ))
}
pub fn validate_rule_pack(json_string: Value) -> Result<Value, String> {
    rulepack::validate(json_string)
}

fn cannot_read(v: &Value, key: &str) -> String {
    format!(
        "TypeError: Cannot read properties of {} (reading '{key}')",
        if v.is_null() { "null" } else { "undefined" }
    )
}
fn access(v: &Value, key: &str) -> Result<Value, String> {
    if is_nullish(v) {
        Err(cannot_read(v, key))
    } else {
        Ok(property(v, key))
    }
}
fn append(out: &mut Vec<u16>, value: &Value) -> Result<(), String> {
    out.extend(string_units(value)?);
    Ok(())
}

pub fn format_cli(result: Value) -> Result<Value, String> {
    let issue_value = access(&result, "issues")?;
    if is_nullish(&issue_value) {
        return Err(cannot_read(&issue_value, "forEach"));
    }
    let issues = issue_value
        .as_array()
        .ok_or("TypeError: result.issues.forEach is not a function")?;
    let mut output = Vec::new();
    for issue in issues {
        let severity = access(issue, "severity")?;
        let severity_key = string_units(&severity)?;
        let key = String::from_utf16(&severity_key).unwrap_or_default();
        let icon = match key.as_str() {
            "error" => "❌".to_owned(),
            "warning" => "⚠️".to_owned(),
            "info" => "ℹ️".to_owned(),
            "__proto__" => "[object Object]".to_owned(),
            // recorded-literal: Object.prototype.constructor is supplied by ECMAScript,
            // and interpolating that inherited icon prints the native Object constructor.
            "constructor" => "function Object() { [native code] }".to_owned(),
            _ if values::prototype_key(&severity_key) => {
                format!("function {key}() {{ [native code] }}")
            }
            _ => "•".to_owned(),
        };
        output.extend(units(&icon));
        output.extend(units(" ["));
        append(&mut output, &access(issue, "line")?)?;
        output.extend(units(":"));
        append(&mut output, &access(issue, "col")?)?;
        output.extend(units("] ["));
        append(&mut output, &access(issue, "category")?)?;
        output.extend(units("] "));
        append(&mut output, &access(issue, "message")?)?;
        output.extend(units("\n   "));
        append(&mut output, &access(issue, "suggestion")?)?;
        output.extend(units("\n"));
    }
    output.extend(units("\n"));
    output.extend(units(&"─".repeat(50)));
    output.extend(units("\n총 이슈: "));
    let summary = access(&result, "summary")?;
    append(&mut output, &access(&summary, "total")?)?;
    output.extend(units(" (오류 "));
    append(&mut output, &access(&summary, "errors")?)?;
    output.extend(units(" / 경고 "));
    append(&mut output, &access(&summary, "warnings")?)?;
    output.extend(units(" / 안내 "));
    append(&mut output, &access(&summary, "infos")?)?;
    output.extend(units(")\n품질 점수: "));
    append(&mut output, &access(&result, "score")?)?;
    output.extend(units("/100"));
    Ok(value_string(&output))
}
pub fn format_result(result: &Value) -> Result<String, String> {
    let formatted = format_cli(result.clone())?;
    let text =
        crate::js::string_units(&formatted).ok_or("Error: formatted result is not a string")?;
    String::from_utf16(&text)
        .map_err(|_| "TypeError: native String cannot hold a lone UTF-16 surrogate".to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn emoji_offsets_and_crlf() {
        let r = lint(json!("😀귀하\r\n🙂명일까지 제출"), Value::Null);
        assert!(r.is_ok());
        if let Ok(r) = r {
            assert_eq!(r["issues"][0]["col"], 3);
            assert_eq!(r["issues"][1]["line"], 2);
            assert_eq!(r["issues"][1]["col"], 3);
        }
    }
    #[test]
    fn approved_dates_preserve_date_utc_quirk() {
        assert!(!is_valid_date(&units("0099-01-01")));
        assert!(is_valid_date(&units("0100-01-01")));
        assert!(!is_valid_date(&units("1900-02-29")));
        assert!(is_valid_date(&units("2000-02-29")));
    }
    #[test]
    fn placeholder_laziness_preserves_a_surrogate_half() {
        let dict = json!({"entries":[{"banned":"코드: [코드]","alt":"확인","cat":"예시"}]});
        let r = lint_with_dictionary(json!("코드: 😀"), json!({"checkPatterns":false}), dict);
        assert!(r.is_ok());
        if let Ok(r) = r {
            assert_eq!(
                crate::js::string_units(&r["issues"][0]["match"]),
                Some(vec![0xcf54, 0xb4dc, 0x3a, 0x20, 0xd83d])
            );
        }
    }
}
