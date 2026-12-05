use krds_web_product::core as common;
use krds_web_product::text;
use serde_json::{Value, json};

pub fn routes() -> Value {
    serde_json::from_str(include_str!("../assets/routes.json")).unwrap_or(Value::Null)
}
pub fn search_data() -> Value {
    serde_json::from_str(include_str!("../assets/search.json")).unwrap_or(Value::Null)
}
pub fn guide_url(section: &str) -> String {
    format!(
        "https://thenisaid.github.io/krds-ux-writing/{}",
        common::text(&routes(), section)
    )
}
pub fn search(query: &str) -> Value {
    let q = common::trim(query).to_lowercase();
    let data = search_data();
    Value::Array(
        data.as_array()
            .map_or(&[][..], Vec::as_slice)
            .iter()
            .filter(|d| {
                common::text(d, "tag").to_lowercase().contains(&q)
                    || common::text(d, "preview").to_lowercase().contains(&q)
                    || d["keywords"].as_array().is_some_and(|keys| {
                        keys.iter()
                            .any(|k| k.as_str().unwrap_or("").to_lowercase().contains(&q))
                    })
            })
            .cloned()
            .collect(),
    )
}
fn canonical(unit: u16) -> u16 {
    let Some(c) = char::from_u32(unit.into()) else {
        return unit;
    };
    let mut upper = c.to_uppercase();
    let Some(first) = upper.next() else {
        return unit;
    };
    if upper.next().is_some() || first as u32 > u16::MAX as u32 || (unit >= 128 && first.is_ascii())
    {
        unit
    } else {
        first as u16
    }
}
pub fn highlight(source: &str, query: &str) -> String {
    if query.is_empty() {
        return common::escape(source);
    }
    let s: Vec<_> = source.encode_utf16().map(canonical).collect();
    let q: Vec<_> = query.encode_utf16().map(canonical).collect();
    let mut output = String::new();
    let mut last = 0usize;
    let mut idx = 0usize;
    while idx + q.len() <= s.len() {
        if s[idx..idx + q.len()] == q {
            output.push_str(&common::escape(&common::slice(
                source,
                last as isize,
                Some(idx as isize),
            )));
            output.push_str("<mark>");
            output.push_str(&common::escape(&common::slice(
                source,
                idx as isize,
                Some((idx + q.len()) as isize),
            )));
            output.push_str("</mark>");
            idx += q.len();
            last = idx;
        } else {
            idx += 1;
        }
    }
    output.push_str(&common::escape(&common::slice(source, last as isize, None)));
    output
}
pub fn line_offsets(source: &str) -> Vec<usize> {
    let mut acc = 0;
    source
        .split('\n')
        .map(|line| {
            let start = acc;
            acc += common::len(line) + 1;
            start
        })
        .collect()
}
#[derive(Clone, Debug)]
pub struct Mark {
    pub start: isize,
    pub end: isize,
    pub issue: Value,
}
pub fn marks(source: &str, issues: &[Value]) -> Vec<Mark> {
    marks_units(&text::units(source), issues)
}
pub fn marks_units(source: &[u16], issues: &[Value]) -> Vec<Mark> {
    let mut offset = 0;
    let offsets: Vec<_> = source
        .split(|unit| *unit == 10)
        .map(|line| {
            let start = offset;
            offset += line.len() + 1;
            start
        })
        .collect();
    let mut candidates: Vec<_> = issues
        .iter()
        .filter(|i| matches!(common::text(i, "severity"), "error" | "warning"))
        .map(|issue| {
            let line = common::number(issue.get("line")) as isize - 1;
            let base = if line >= 0 {
                offsets.get(line as usize).copied().unwrap_or(0)
            } else {
                0
            };
            let start = base as isize + common::number(issue.get("col")) as isize - 1;
            Mark {
                start,
                end: start + text::field(issue, "match").len() as isize,
                issue: issue.clone(),
            }
        })
        .filter(|m| m.end > m.start)
        .collect();
    candidates.sort_by_key(|m| m.start);
    let mut per_line = std::collections::BTreeMap::<isize, usize>::new();
    let mut selected: Vec<Mark> = Vec::new();
    for m in candidates {
        let line = common::number(m.issue.get("line")) as isize - 1;
        let count = per_line.entry(line).or_default();
        if *count >= 2 || selected.last().is_some_and(|old| m.start < old.end) {
            continue;
        }
        *count += 1;
        selected.push(m);
    }
    selected
}
fn slice_units(source: &[u16], start: isize, end: Option<isize>) -> &[u16] {
    let length = source.len() as isize;
    let position = |n: isize| if n < 0 { (length + n).max(0) } else { n.min(length) } as usize;
    let start = position(start);
    let end = position(end.unwrap_or(length)).max(start);
    &source[start..end]
}
fn escaped_units(output: &mut Vec<u16>, units: &[u16]) {
    for unit in units {
        match unit {
            38 => output.extend("&amp;".encode_utf16()),
            60 => output.extend("&lt;".encode_utf16()),
            62 => output.extend("&gt;".encode_utf16()),
            _ => output.push(*unit),
        }
    }
}
/// JavaScript slice can divide a surrogate pair. Keep the resulting HTML in
/// UTF-16 until the browser receives it, without replacing either code unit.
pub fn mark_html(source: &str, marks: &[Mark]) -> Vec<u16> {
    mark_html_units(&text::units(source), marks)
}
pub fn mark_html_units(source: &[u16], marks: &[Mark]) -> Vec<u16> {
    let mut html = Vec::new();
    let mut cursor = 0;
    for (idx, m) in marks.iter().enumerate() {
        escaped_units(&mut html, slice_units(source, cursor, Some(m.start)));
        let cat = if !common::text(&m.issue, "category").is_empty() {
            common::text(&m.issue, "category")
        } else if !common::text(&m.issue, "type").is_empty() {
            common::text(&m.issue, "type")
        } else {
            "KRDS 원칙 위반"
        };
        html.extend(format!("<mark class=\"krds-inline-lint-mark krds-sev-{}\" data-idx=\"{}\" tabindex=\"0\" role=\"button\" aria-label=\"{}\">",common::text(&m.issue,"severity"),idx,common::escape(cat)).encode_utf16());
        escaped_units(&mut html, slice_units(source, m.start, Some(m.end)));
        html.extend("</mark>".encode_utf16());
        cursor = m.end;
    }
    escaped_units(&mut html, slice_units(source, cursor, None));
    html.push(10);
    html
}
pub fn json_utf16(units: &[u16]) -> String {
    let mut output = String::from("\"");
    for decoded in char::decode_utf16(units.iter().copied()) {
        match decoded {
            Err(error) => output.push_str(&format!("\\u{:04x}", error.unpaired_surrogate())),
            Ok('"') => output.push_str("\\\""),
            Ok('\\') => output.push_str("\\\\"),
            Ok('\n') => output.push_str("\\n"),
            Ok('\r') => output.push_str("\\r"),
            Ok('\t') => output.push_str("\\t"),
            Ok('\u{8}') => output.push_str("\\b"),
            Ok('\u{c}') => output.push_str("\\f"),
            Ok(c) if c < ' ' => output.push_str(&format!("\\u{:04x}", c as u32)),
            Ok(c) => output.push(c),
        }
    }
    output.push('"');
    output
}
#[cfg(target_arch = "wasm32")]
pub fn html_string(units: &[u16]) -> js_sys::JsString {
    let parts = js_sys::Array::new();
    for chunk in units.chunks(16384) {
        parts.push(&js_sys::JsString::from_char_code(chunk));
    }
    parts.join("")
}
pub fn characterize_popup(input: &str) -> Result<String, String> {
    let v: Value = serde_json::from_str(input).map_err(|e| format!("SyntaxError: {e}"))?;
    let a = &v["args"];
    let value = match common::text(&v, "fn") {
        "highlight" => json!(highlight(
            a[0].as_str().unwrap_or(""),
            a[1].as_str().unwrap_or("")
        )),
        "escapeHtml" => json!(common::escape(a[0].as_str().unwrap_or(""))),
        "search" => search(a[0].as_str().unwrap_or("")),
        "routes" => routes(),
        _ => return Err("TypeError: unknown reference function".into()),
    };
    serde_json::to_string(&value).map_err(|e| e.to_string())
}
pub fn characterize_content(input: &str) -> Result<String, String> {
    let value: Value = serde_json::from_str(input).map_err(|e| format!("SyntaxError: {e}"))?;
    let args = &value["args"];
    let output = if common::text(&value, "fn") == "offsets" {
        let mut acc = 0;
        let offsets: Vec<_> = args[0]
            .as_array()
            .map_or(&[][..], Vec::as_slice)
            .iter()
            .map(|line| {
                let offset = acc;
                acc += common::len(line.as_str().unwrap_or("")) + 1;
                offset
            })
            .collect();
        json!(offsets)
    } else {
        let source = args[0].as_str().unwrap_or("");
        let selected = marks(source, args[1].as_array().map_or(&[][..], Vec::as_slice));
        let entries = selected
            .iter()
            .map(|mark| json!({"start":mark.start,"end":mark.end,"issue":mark.issue}))
            .collect::<Vec<_>>();
        return Ok(format!(
            "{{\"marks\":{},\"html\":{}}}",
            serde_json::to_string(&entries).map_err(|e| e.to_string())?,
            json_utf16(&mark_html(source, &selected))
        ));
    };
    serde_json::to_string(&output).map_err(|e| e.to_string())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn js_non_unicode_case_folding_and_safe_escaping() {
        assert_eq!(highlight("ſs Kk İi", "s"), "ſ<mark>s</mark> Kk İi");
        assert_eq!(
            highlight("Éé <&>", "é"),
            "<mark>É</mark><mark>é</mark> &lt;&amp;&gt;"
        );
    }
    #[test]
    fn offsets_overlap_and_density_preserve_source_order() {
        assert_eq!(line_offsets("😀가\n한글"), vec![0, 4]);
        let all = vec![
            json!({"line":1,"col":3,"match":"가","severity":"error"}),
            json!({"line":1,"col":3,"match":"가","severity":"warning"}),
            json!({"line":2,"col":1,"match":"한글","severity":"warning"}),
        ];
        let selected = marks("😀가\n한글", &all);
        assert_eq!(selected.len(), 2);
        assert_eq!(selected[1].start, 4);
    }
    #[test]
    fn html_retains_both_halves_when_an_offset_splits_an_emoji() {
        let issue = json!({"line":1,"col":2,"match":"귀하","severity":"error"});
        let selected = marks("😀귀하", &[issue]);
        let html = mark_html("😀귀하", &selected);
        assert!(String::from_utf16(&html).is_err());
        let json = json_utf16(&html);
        assert!(json.starts_with("\"\\ud83d<mark"));
        assert!(json.contains(">\\ude00귀</mark>하\\n\""));
        assert_eq!(
            json_utf16(&"😀\n<&>".encode_utf16().collect::<Vec<_>>()),
            "\"😀\\n<&>\""
        );
    }
    #[test]
    fn unknown_routes_do_not_escape_allowlist() {
        assert_eq!(
            guide_url("../../evil"),
            "https://thenisaid.github.io/krds-ux-writing/"
        );
    }
}
