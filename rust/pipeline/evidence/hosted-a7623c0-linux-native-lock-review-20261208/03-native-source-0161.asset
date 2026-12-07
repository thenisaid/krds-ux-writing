//! JSON.stringify-compatible UTF-16 output for the native CLI's JSON reports.
use super::values;
use serde_json::Value;

pub fn stringify(value: &Value, pretty: bool) -> Result<String, String> {
    let mut output = String::new();
    write(value, pretty, 0, &mut output)?;
    Ok(output)
}
fn quoted(text: &[u16], out: &mut String) {
    out.push('"');
    let mut index = 0;
    while index < text.len() {
        let unit = text[index];
        index += 1;
        match unit {
            0x22 => out.push_str("\\\""),
            0x5c => out.push_str("\\\\"),
            8 => out.push_str("\\b"),
            12 => out.push_str("\\f"),
            10 => out.push_str("\\n"),
            13 => out.push_str("\\r"),
            9 => out.push_str("\\t"),
            0..=0x1f => out.push_str(&format!("\\u{unit:04x}")),
            0xd800..=0xdbff
                if text
                    .get(index)
                    .is_some_and(|u| (0xdc00..=0xdfff).contains(u)) =>
            {
                let low = text[index];
                index += 1;
                let scalar =
                    0x10000 + (u32::from(unit) - 0xd800) * 0x400 + (u32::from(low) - 0xdc00);
                if let Some(character) = char::from_u32(scalar) {
                    out.push(character);
                }
            }
            0xd800..=0xdfff => out.push_str(&format!("\\u{unit:04x}")),
            _ => {
                if let Some(character) = char::from_u32(u32::from(unit)) {
                    out.push(character);
                }
            }
        }
    }
    out.push('"');
}
fn indent(out: &mut String, depth: usize) {
    out.push_str(&"  ".repeat(depth));
}
fn write(value: &Value, pretty: bool, depth: usize, out: &mut String) -> Result<(), String> {
    if let Some(pairs) = value
        .as_object()
        .filter(|o| o.len() == 1)
        .and_then(|o| o.get("$object16"))
        .and_then(Value::as_array)
    {
        out.push('{');
        for (index, pair) in pairs.iter().enumerate() {
            let pair = pair
                .as_array()
                .filter(|p| p.len() == 2)
                .ok_or("Error: invalid UTF-16 object transport")?;
            let key = crate::js::string_units(&pair[0])
                .ok_or("Error: invalid UTF-16 object key transport")?;
            if index > 0 {
                out.push(',');
            }
            if pretty {
                out.push('\n');
                indent(out, depth + 1);
            }
            quoted(&key, out);
            out.push(':');
            if pretty {
                out.push(' ');
            }
            write(&pair[1], pretty, depth + 1, out)?;
        }
        if pretty && !pairs.is_empty() {
            out.push('\n');
            indent(out, depth);
        }
        out.push('}');
        return Ok(());
    }
    if let Some(text) = crate::js::string_units(value) {
        quoted(&text, out);
        return Ok(());
    }
    if let Some(number) = crate::js::as_number(value) {
        let text = if number.is_finite() {
            crate::js::number_to_string(number)
        } else {
            "null".to_owned()
        };
        out.push_str(&text);
        return Ok(());
    }
    if crate::js::is_undefined(value) {
        out.push_str("null");
        return Ok(());
    }
    match value {
        Value::Null => out.push_str("null"),
        Value::Bool(b) => out.push_str(if *b { "true" } else { "false" }),
        Value::Array(array) => {
            out.push('[');
            for (index, item) in array.iter().enumerate() {
                if index > 0 {
                    out.push(',');
                }
                if pretty {
                    out.push('\n');
                    indent(out, depth + 1);
                }
                write(item, pretty, depth + 1, out)?;
            }
            if pretty && !array.is_empty() {
                out.push('\n');
                indent(out, depth);
            }
            out.push(']');
        }
        Value::Object(object) => {
            out.push('{');
            let mut count = 0;
            for (key, item) in object {
                if crate::js::is_undefined(item) {
                    continue;
                }
                if count > 0 {
                    out.push(',');
                }
                if pretty {
                    out.push('\n');
                    indent(out, depth + 1);
                }
                quoted(&values::units(key), out);
                out.push(':');
                if pretty {
                    out.push(' ');
                }
                write(item, pretty, depth + 1, out)?;
                count += 1;
            }
            if pretty && count > 0 {
                out.push('\n');
                indent(out, depth);
            }
            out.push('}');
        }
        Value::String(_) | Value::Number(_) => {
            return Err("Error: invalid string/number transport".into());
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn json_escapes_a_lone_surrogate_and_keeps_emoji_and_korean_literal() {
        let value = serde_json::json!({"match":crate::js::utf16_string(&[0xd83d]),"text":"😀귀하"});
        assert_eq!(
            stringify(&value, true),
            Ok("{\n  \"match\": \"\\ud83d\",\n  \"text\": \"😀귀하\"\n}".into())
        );
    }
}
