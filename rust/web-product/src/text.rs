//! Lossless browser strings. Rust UTF-8 strings remain suitable for fixed labels;
//! user text, substrings and DOMString values retain every UTF-16 code unit here.
use crate::core as c;
use serde_json::{Value, json};
use std::collections::BTreeMap;

pub fn units(source: &str) -> Vec<u16> {
    source.encode_utf16().collect()
}
pub fn value(source: &[u16]) -> Value {
    String::from_utf16(source).map_or_else(|_| json!({"$utf16": source}), Value::String)
}
pub fn from_value(source: &Value) -> Option<Vec<u16>> {
    if let Some(text) = source.as_str() {
        return Some(units(text));
    }
    let object = source.as_object()?;
    if object.len() != 1 {
        return None;
    }
    object
        .get("$utf16")?
        .as_array()?
        .iter()
        .map(|unit| unit.as_u64().and_then(|unit| u16::try_from(unit).ok()))
        .collect()
}
pub fn string(source: &Value) -> Vec<u16> {
    if source.as_object().is_some_and(|object| {
        object.len() == 1 && object.get("$undefined") == Some(&Value::Bool(true))
    }) {
        return units("undefined");
    }
    if let Some(number) = source
        .as_object()
        .filter(|object| object.len() == 1)
        .and_then(|object| object.get("$num"))
        .and_then(Value::as_str)
    {
        return units(number);
    }
    if let Some(array) = source.as_array() {
        let mut output = Vec::new();
        for (index, value) in array.iter().enumerate() {
            if index > 0 {
                output.push(44);
            }
            if !value.is_null() && value.get("$undefined") != Some(&Value::Bool(true)) {
                output.extend(string(value));
            }
        }
        return output;
    }
    from_value(source).unwrap_or_else(|| units(&c::string(source)))
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct StringCoercionError;

impl StringCoercionError {
    pub const fn name(self) -> &'static str {
        "TypeError"
    }
}

impl std::fmt::Display for StringCoercionError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str("Cannot convert object to primitive value")
    }
}

impl std::error::Error for StringCoercionError {}

/// ECMAScript coercion of the lossless JSON transport used by browser callers.
/// JSON objects cannot supply callable methods or Symbol.toPrimitive. Their
/// default-hint valueOf returns the object; a present, noncallable toString
/// shadows Object.prototype.toString, so OrdinaryToPrimitive throws. Array
/// toString uses join, whose element ToString failures propagate to the caller.
pub fn try_string(source: &Value) -> Result<Vec<u16>, StringCoercionError> {
    if let Some(array) = source.as_array() {
        let mut output = Vec::new();
        for (index, value) in array.iter().enumerate() {
            if index > 0 {
                output.push(44);
            }
            let undefined = value.as_object().is_some_and(|object| {
                object.len() == 1 && object.get("$undefined") == Some(&Value::Bool(true))
            });
            if !value.is_null() && !undefined {
                output.extend(try_string(value)?);
            }
        }
        return Ok(output);
    }
    if source
        .as_object()
        .is_some_and(|object| object.contains_key("toString"))
    {
        return Err(StringCoercionError);
    }
    Ok(string(source))
}

pub fn field(source: &Value, key: &str) -> Vec<u16> {
    source.get(key).and_then(from_value).unwrap_or_default()
}
pub fn trim(source: &[u16]) -> &[u16] {
    let space = |unit: &u16| char::from_u32((*unit).into()).is_some_and(c::js_space);
    let first = source
        .iter()
        .position(|unit| !space(unit))
        .unwrap_or(source.len());
    let last = source
        .iter()
        .rposition(|unit| !space(unit))
        .map_or(first, |last| last + 1);
    &source[first..last]
}
pub fn slice(source: &[u16], start: isize, end: Option<isize>) -> &[u16] {
    let n = source.len() as isize;
    let index = |value: isize| if value < 0 { (n + value).max(0) } else { value.min(n) } as usize;
    let first = index(start);
    &source[first..index(end.unwrap_or(n)).max(first)]
}
pub fn format(template: &str, values: &[Vec<u16>]) -> Vec<u16> {
    let mut output = Vec::new();
    for (index, part) in template.split("{}").enumerate() {
        if index > 0
            && let Some(value) = values.get(index - 1)
        {
            output.extend(value);
        }
        output.extend(part.encode_utf16());
    }
    output
}
pub fn escape(source: &[u16], quotes: bool, apostrophe: bool, attr: bool) -> Vec<u16> {
    let mut output = Vec::new();
    for &unit in source {
        let entity = match unit {
            38 => Some("&amp;"),
            60 if !attr => Some("&lt;"),
            62 if !attr => Some("&gt;"),
            34 if quotes => Some("&quot;"),
            39 if apostrophe => Some("&#39;"),
            _ => None,
        };
        if let Some(entity) = entity {
            output.extend(entity.encode_utf16());
        } else {
            output.push(unit);
        }
    }
    output
}
pub fn remove_first(source: &[u16], matched: &[u16]) -> Vec<u16> {
    let Some(start) = (!matched.is_empty())
        .then(|| {
            source
                .windows(matched.len())
                .position(|part| part == matched)
        })
        .flatten()
    else {
        return source.to_vec();
    };
    [&source[..start], &source[start + matched.len()..]].concat()
}
pub fn highlighted(source: &[u16], all: &[Value]) -> Vec<u16> {
    let mut output = Vec::new();
    for (index, line) in source.split(|unit| *unit == 10).enumerate() {
        if index > 0 {
            output.push(10);
        }
        let mut selected: Vec<_> = all
            .iter()
            .filter(|issue| c::number(issue.get("line")) == (index + 1) as f64)
            .collect();
        selected.sort_by(|a, b| {
            c::number(a.get("col"))
                .partial_cmp(&c::number(b.get("col")))
                .unwrap_or(std::cmp::Ordering::Equal)
        });
        let mut position = 0;
        for issue in selected {
            let start = c::number(issue.get("col")) as isize - 1;
            let end = start + field(issue, "match").len() as isize;
            if start < position {
                continue;
            }
            output.extend(escape(
                slice(line, position, Some(start)),
                true,
                false,
                false,
            ));
            output.extend(format(
                "<mark class=\"hl-{}\" title=\"{}\">{}</mark>",
                &[
                    field(issue, "severity"),
                    escape(&field(issue, "message"), true, true, true),
                    escape(slice(line, start, Some(end)), true, false, false),
                ],
            ));
            position = end;
        }
        output.extend(escape(slice(line, position, None), true, false, false));
    }
    output
}
pub fn improve(source: &[u16], all: &[Value]) -> (Vec<u16>, bool) {
    let jargon: Vec<_> = all
        .iter()
        .filter(|issue| {
            c::text(issue, "type") == "admin-jargon"
                && !field(issue, "match").is_empty()
                && !field(issue, "suggestion").is_empty()
        })
        .collect();
    if jargon.is_empty() {
        return (Vec::new(), false);
    }
    let mut lines: Vec<_> = source
        .split(|unit| *unit == 10)
        .map(<[u16]>::to_vec)
        .collect();
    let mut changes = BTreeMap::<usize, Vec<(usize, Vec<u16>, String)>>::new();
    for issue in jargon {
        let line = c::number(issue.get("line"));
        let col = c::number(issue.get("col"));
        let matched = field(issue, "match");
        let replacement = c::pick_primary(c::text(issue, "suggestion"));
        if !line.is_finite()
            || !col.is_finite()
            || line < 1.0
            || col < 1.0
            || line.fract() != 0.0
            || matched.is_empty()
            || replacement.is_empty()
        {
            continue;
        }
        changes.entry(line as usize - 1).or_default().push((
            col as usize - 1,
            matched,
            replacement,
        ));
    }
    for (index, mut changes) in changes {
        let Some(line) = lines.get_mut(index) else {
            continue;
        };
        changes.sort_by_key(|change| std::cmp::Reverse(change.0));
        for (start, matched, replacement) in changes {
            if start > line.len()
                || slice(line, start as isize, Some((start + matched.len()) as isize)) != matched
            {
                continue;
            }
            let trailing = slice(line, (start + matched.len()) as isize, None);
            let particle = ["으로", "가", "를", "는", "로", "와", "이", "을", "은", "과"]
                .into_iter()
                .find(|particle| trailing.starts_with(&units(particle)))
                .unwrap_or("");
            let end = start + matched.len() + units(particle).len();
            *line = [
                &line[..start],
                &units(&replacement),
                &units(&c::particle(&replacement, particle)),
                slice(line, end as isize, None),
            ]
            .concat();
        }
    }
    let mut output = Vec::new();
    for (index, line) in lines.iter().enumerate() {
        if index > 0 {
            output.push(10);
        }
        output.extend(line);
    }
    (output, true)
}
pub fn csv(all: &[Value]) -> Vec<u16> {
    let mut output = vec![0xFEFF];
    let headings = ["줄", "열", "심각도", "카테고리", "메시지", "검출어", "제안"];
    let mut rows = vec![headings.map(units).to_vec()];
    for issue in all {
        rows.push(
            [
                "line",
                "col",
                "severity",
                "category",
                "message",
                "match",
                "suggestion",
            ]
            .map(|key| issue.get(key).map_or_else(|| units("undefined"), string))
            .to_vec(),
        );
    }
    for (index, row) in rows.iter().enumerate() {
        if index > 0 {
            output.push(10);
        }
        for (column, cell) in row.iter().enumerate() {
            if column > 0 {
                output.push(44);
            }
            output.push(34);
            for &unit in cell {
                output.push(unit);
                if unit == 34 {
                    output.push(unit);
                }
            }
            output.push(34);
        }
    }
    output
}
pub fn long_sentences(source: &[u16]) -> usize {
    source
        .split(|unit| matches!(*unit, 10 | 46 | 33 | 63))
        .filter(|sentence| {
            let mut length = 0;
            let mut previous_space = false;
            for &unit in trim(sentence) {
                let space = char::from_u32(unit.into()).is_some_and(c::js_space);
                if !space || !previous_space {
                    length += 1;
                }
                previous_space = space;
            }
            length > 72
        })
        .count()
}

/// Reversible transport through a UTF-8-only Markdown parser. Tokens contain
/// no Markdown punctuation or whitespace and cannot occur in the input.
/// They are decoded before the DOM, linter, clipboard or network sees text.
pub struct Masked {
    replacements: Vec<(String, u16)>,
}
impl Masked {
    pub fn new(sources: &[&[u16]]) -> Self {
        let existing = sources
            .iter()
            .flat_map(|source| char::decode_utf16(source.iter().copied()).filter_map(Result::ok))
            .collect::<String>();
        let mut replacements = Vec::<(String, u16)>::new();
        let mut candidate = 0xE000;
        for unit in sources
            .iter()
            .flat_map(|source| char::decode_utf16(source.iter().copied()).filter_map(Result::err))
            .map(|error| error.unpaired_surrogate())
        {
            if replacements.iter().any(|(_, known)| *known == unit) {
                continue;
            }
            while candidate <= 0xF8FF
                && existing.contains(char::from_u32(candidate).unwrap_or('\u{e000}'))
            {
                candidate += 1;
            }
            let token = if candidate <= 0xF8FF {
                let token = char::from_u32(candidate).unwrap_or('\u{e000}').to_string();
                candidate += 1;
                token
            } else {
                let mut token = format!("\u{e000}KRDSUTF16{unit}X\u{e000}");
                while existing.contains(&token) {
                    token.push('\u{e000}');
                }
                token
            };
            replacements.push((token, unit));
        }
        Self { replacements }
    }
    pub fn encode(&self, source: &[u16]) -> String {
        char::decode_utf16(source.iter().copied())
            .map(|character| match character {
                Ok(character) => character.to_string(),
                Err(error) => self
                    .replacements
                    .iter()
                    .find(|(_, unit)| *unit == error.unpaired_surrogate())
                    .map(|(token, _)| token.clone())
                    .unwrap_or_default(),
            })
            .collect()
    }
    pub fn decode(&self, source: &str) -> Vec<u16> {
        let mut output = Vec::new();
        let mut rest = source;
        while let Some((index, token, unit)) = self
            .replacements
            .iter()
            .filter_map(|(token, unit)| rest.find(token).map(|index| (index, token, *unit)))
            .min_by_key(|(index, _, _)| *index)
        {
            output.extend(rest[..index].encode_utf16());
            output.push(unit);
            rest = &rest[index + token.len()..];
        }
        output.extend(rest.encode_utf16());
        output
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn markup_and_replacements_keep_lone_units_and_utf16_offsets() {
        let source = [vec![0xD800], units("😀귀하의 신청"), vec![0xDC00]].concat();
        let issue = json!({"type":"admin-jargon","line":1,"col":4,"match":"귀하","severity":"error","message":"행정어: \"귀하\"","suggestion":"→ 신청인"});
        let html = highlighted(&source, std::slice::from_ref(&issue));
        assert_eq!(html[0], 0xD800);
        assert_eq!(html.last(), Some(&0xDC00));
        let improved = improve(&source, &[issue]);
        assert!(improved.1);
        assert_eq!(
            improved.0,
            [vec![0xD800], units("😀신청인의 신청"), vec![0xDC00]].concat()
        );
    }
    #[test]
    fn reversible_markdown_transport_never_changes_original_private_use_text() {
        let source = [
            units("# \u{e000}😀"),
            vec![0xD800, 0xDC00, 0xDFFF],
            units("귀하 **문구**"),
        ]
        .concat();
        let masked = Masked::new(&[&source]);
        assert_eq!(masked.decode(&masked.encode(&source)), source);
        let html = masked.decode(&c::markdown(&masked.encode(&source)));
        assert!(html.contains(&0xDFFF));
        assert!(html.contains(&0xE000));
    }
}
