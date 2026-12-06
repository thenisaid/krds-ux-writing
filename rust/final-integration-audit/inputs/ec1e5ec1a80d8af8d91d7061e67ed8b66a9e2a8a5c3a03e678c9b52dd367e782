//! Compatibility presentation of Python 3.15 source frames; no Python runtime.
use serde_json::Value;
use std::path::Path;

pub fn owl_trace(error: &Value, input: &Value, root: &Path) -> String {
    let kind = error["type"].as_str().unwrap_or("Exception");
    let message = error["message"].as_str().unwrap_or_default();
    let input_file = if message.contains("agency-issues.json") {
        "issues"
    } else {
        "jargon"
    };
    let site = match kind {
        "KeyError" if message == "'entries'" => "required_entries",
        "KeyError" if message == "'issues'" => "required_issues",
        "AttributeError" => "issue_get",
        "ExpatError" | "UnicodeEncodeError" => "parse_xml",
        "UnicodeDecodeError" if input["inputFile"] == "issues" => "decode_issues",
        "UnicodeDecodeError" => "decode_jargon",
        "JSONDecodeError" => {
            if input["inputFile"] == "jargon"
                || (input["inputFile"].is_null()
                    && input
                        .get("jargonRaw")
                        .and_then(Value::as_str)
                        .is_some_and(|s| super::owl::parse_data(s).is_err()))
            {
                "parse_jargon"
            } else {
                "parse_issues"
            }
        }
        "ValueError" if message.starts_with("Exceeds the limit") => {
            if input["inputFile"] == "issues" {
                "parse_issues_int"
            } else {
                "parse_jargon_int"
            }
        }
        "FileNotFoundError" => {
            if input_file == "issues" {
                "read_issues"
            } else {
                "read_jargon"
            }
        }
        "TypeError" if message.starts_with("object of type") => "len_entries",
        "TypeError" if message.starts_with("cannot serialize") => serializer_site(input, message),
        "TypeError" if message.starts_with("string argument expected") => "serialize_write",
        "TypeError" if message.starts_with("cannot use") => "categories_insert",
        "TypeError" if !input_data(input, "jargon").is_object() => "required_entries",
        "TypeError" if !input_data(input, "issues").is_object() => "required_issues",
        "TypeError"
            if message.starts_with("list indices") || message.starts_with("string indices") =>
        {
            "categories_subscript"
        }
        "TypeError" if message.ends_with("object is not subscriptable") => "alt_slice",
        "TypeError" if message.starts_with("'in <string>'") => "term_contains",
        "TypeError"
            if message.starts_with("unsupported operand")
                || message.starts_with("can only concatenate") =>
        {
            "issue_add"
        }
        "TypeError" => "categories_membership",
        _ => "",
    };
    let variant = if site.starts_with("parse_") && kind == "JSONDecodeError" {
        if message.starts_with("Expecting value:") {
            format!("{site}_value")
        } else if message.starts_with("Extra data:") {
            format!("{site}_extra")
        } else if message.starts_with("Unexpected UTF-8 BOM") {
            format!("{site}_bom")
        } else {
            site.into()
        }
    } else {
        site.into()
    };
    let assets: Value = serde_json::from_str(include_str!("../assets/python-trace-frames.json"))
        .unwrap_or(Value::Null);
    let extra: Value =
        serde_json::from_str(include_str!("../assets/python-json-trace-frames.json"))
            .unwrap_or(Value::Null);
    let value_type = message
        .rsplit("(type ")
        .next()
        .unwrap_or("int")
        .trim_end_matches(')');
    let prefix = assets
        .get(&variant)
        .unwrap_or(&extra[&variant])
        .as_str()
        .unwrap_or_default()
        .replace(
            "{SCRIPT}",
            &root.join("scripts/export-owl.py").to_string_lossy(),
        )
        .replace("{VALUE_TYPE}", value_type);
    let qualified = match kind {
        "ExpatError" => "xml.parsers.expat.ExpatError",
        "JSONDecodeError" => "json.decoder.JSONDecodeError",
        _ => kind,
    };
    format!("{prefix}{qualified}: {message}\n")
}

fn input_data(input: &Value, key: &str) -> super::pydata::Value {
    input[format!("{key}Raw")]
        .as_str()
        .and_then(|raw| {
            super::owl::parse_data_with_limit(
                raw,
                input["intLimit"].as_u64().unwrap_or(4300) as usize,
            )
            .ok()
        })
        .unwrap_or_else(|| super::pydata::Value::from_json(&input[key]))
}

fn serializer_site(input: &Value, message: &str) -> &'static str {
    if message.ends_with("(type list)") || message.ends_with("(type dict)") {
        let data = input_data(input, "jargon");
        for entry in super::pydata::values(&data["entries"]).unwrap_or_default() {
            if let Some(banned) = entry.get("banned") {
                for (special, site) in [
                    ("&", "serialize_replace_amp"),
                    ("<", "serialize_replace_lt"),
                    (">", "serialize_replace_gt"),
                ] {
                    if banned.container_contains(special) {
                        return site;
                    }
                }
            }
        }
    }
    "serialize"
}

pub fn os_trace(error: &std::io::Error, path: &Path, site: &str, root: &Path) -> String {
    let errno = error.raw_os_error().unwrap_or(0);
    let kind = match errno {
        2 => "FileNotFoundError",
        1 | 13 => "PermissionError",
        21 => "IsADirectoryError",
        20 => "NotADirectoryError",
        17 => "FileExistsError",
        _ => "OSError",
    };
    let text = error.to_string();
    let reason = text.split(" (os error").next().unwrap_or_default();
    let message = format!(
        "[Errno {errno}] {reason}: {}",
        crate::pycompat::repr(&Value::String(path.to_string_lossy().into_owned()))
    );
    let assets: Value = serde_json::from_str(include_str!("../assets/python-trace-frames.json"))
        .unwrap_or(Value::Null);
    let prefix = assets[site].as_str().unwrap_or_default().replace(
        "{SCRIPT}",
        &root.join("scripts/export-owl.py").to_string_lossy(),
    );
    format!("{prefix}{kind}: {message}\n")
}
