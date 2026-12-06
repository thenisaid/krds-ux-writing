//! JavaScript value and JSON semantics used by the port; all string work uses UTF-16.
use serde_json::{Map, Value};

pub fn units(text: &str) -> Vec<u16> {
    text.encode_utf16().collect()
}
pub fn value_string(text: &[u16]) -> Value {
    crate::js::utf16_string(text)
}
pub fn find(text: &[u16], needle: &[u16], start: usize) -> Option<usize> {
    if start > text.len() {
        return None;
    }
    if needle.is_empty() {
        return Some(start);
    }
    text[start..]
        .windows(needle.len())
        .position(|w| w == needle)
        .map(|i| i + start)
}
pub fn is_nullish(value: &Value) -> bool {
    value.is_null() || crate::js::is_undefined(value)
}
pub fn is_wire_primitive(value: &Value) -> bool {
    crate::js::is_undefined(value)
        || crate::js::string_units(value).is_some()
        || crate::js::as_number(value).is_some()
}
pub fn truthy(value: &Value) -> bool {
    if is_nullish(value) {
        return false;
    }
    if let Some(s) = crate::js::string_units(value) {
        return !s.is_empty();
    }
    if let Some(n) = crate::js::as_number(value) {
        return n != 0.0 && !n.is_nan();
    }
    match value {
        Value::Bool(b) => *b,
        _ => true,
    }
}
pub fn plain_string(value: &Value) -> Option<String> {
    crate::js::string_units(value).and_then(|s| String::from_utf16(&s).ok())
}
pub fn property(value: &Value, key: &str) -> Value {
    value
        .as_object()
        .filter(|_| !is_wire_primitive(value))
        .and_then(|o| o.get(key))
        .cloned()
        .unwrap_or_else(crate::js::undefined)
}
pub fn string_units(value: &Value) -> Result<Vec<u16>, String> {
    if let Some(text) = crate::js::string_units(value) {
        return Ok(text);
    }
    if let Some(number) = crate::js::as_number(value) {
        return Ok(units(&crate::js::number_to_string(number)));
    }
    if crate::js::is_undefined(value) {
        return Ok(units("undefined"));
    }
    match value {
        Value::Null => Ok(units("null")),
        Value::Bool(v) => Ok(units(if *v { "true" } else { "false" })),
        Value::Array(items) => {
            let mut result = Vec::new();
            for (index, item) in items.iter().enumerate() {
                if index > 0 {
                    result.push(u16::from(b','));
                }
                if !is_nullish(item) {
                    result.extend(string_units(item)?);
                }
            }
            Ok(result)
        }
        Value::Object(o) => {
            // recorded-literal: ECMAScript ToPrimitive reads the inherited/own
            // Object.prototype.toString method; a non-callable own value blocks it.
            if o.contains_key("toString") {
                return Err("TypeError: Cannot convert object to primitive value".to_owned());
            }
            Ok(units("[object Object]"))
        }
        Value::String(_) | Value::Number(_) => {
            Err("TypeError: unsupported string or number transport".to_owned())
        }
    }
}
pub fn prototype_key(name: &[u16]) -> bool {
    [
        "constructor",
        "toString",
        "toLocaleString",
        "valueOf",
        "hasOwnProperty",
        "isPrototypeOf",
        "propertyIsEnumerable",
        "__defineGetter__",
        "__defineSetter__",
        "__lookupGetter__",
        "__lookupSetter__",
        "__proto__",
    ]
    .iter()
    .any(|key| units(key) == name)
}
pub fn is_js_space(unit: u16) -> bool {
    matches!(unit,0x0009..=0x000d | 0x0020 | 0x00a0 | 0x1680 | 0x2000..=0x200a | 0x2028 | 0x2029 | 0x202f | 0x205f | 0x3000 | 0xfeff)
}

#[derive(Debug)]
pub enum JsonNode {
    Null,
    Bool(bool),
    Number(f64),
    String(Vec<u16>),
    Array(Vec<Self>),
    Object(Vec<(Vec<u16>, Self)>),
}
impl Drop for JsonNode {
    fn drop(&mut self) {
        // JSON.parse accepts arbitrarily deep input. Releasing a nested Vec
        // through its default recursive drop glue would overflow a worker or
        // WASM stack, including for fields that the product never reads.
        let mut pending = Vec::new();
        self.take_children(&mut pending);
        while let Some(mut node) = pending.pop() {
            node.take_children(&mut pending);
        }
    }
}
impl JsonNode {
    fn take_children(&mut self, pending: &mut Vec<Self>) {
        match self {
            Self::Array(values) => pending.append(values),
            Self::Object(fields) => {
                pending.extend(std::mem::take(fields).into_iter().map(|(_, node)| node))
            }
            _ => {}
        }
    }
    pub fn get(&self, key: &str) -> Option<&Self> {
        match self {
            Self::Object(fields) => fields
                .iter()
                .find(|(k, _)| *k == units(key))
                .map(|(_, v)| v),
            _ => None,
        }
    }
    pub fn into_value(self) -> Result<Value, String> {
        enum Task {
            Visit(JsonNode),
            Array(usize),
            Object(Vec<Vec<u16>>, bool),
        }
        let mut tasks = vec![Task::Visit(self)];
        let mut values = Vec::new();
        while let Some(task) = tasks.pop() {
            match task {
                Task::Visit(mut node) => match &mut node {
                    Self::Null => values.push(Value::Null),
                    Self::Bool(value) => values.push(Value::Bool(*value)),
                    Self::Number(value) => values.push(crate::js::number(*value)),
                    Self::String(value) => values.push(value_string(value)),
                    Self::Array(children) => {
                        tasks.push(Task::Array(children.len()));
                        tasks.extend(std::mem::take(children).into_iter().rev().map(Task::Visit));
                    }
                    Self::Object(fields) => {
                        // JSON.parse enumerates integer keys first and preserves
                        // insertion order for other keys, including replacements.
                        fields.sort_by_key(|(key, _)| integer_key(key).map_or((1, 0), |i| (0, i)));
                        let reserved = fields.len() == 1
                            && ["$utf16", "$num", "$undefined", "$object16"]
                                .iter()
                                .any(|key| fields[0].0 == units(key));
                        let lossless = reserved
                            || fields
                                .iter()
                                .any(|(key, _)| String::from_utf16(key).is_err());
                        let (keys, children): (Vec<_>, Vec<_>) =
                            std::mem::take(fields).into_iter().unzip();
                        tasks.push(Task::Object(keys, lossless));
                        tasks.extend(children.into_iter().rev().map(Task::Visit));
                    }
                },
                Task::Array(length) => {
                    // Each Visit emits exactly one value before its parent task.
                    let first = values
                        .len()
                        .checked_sub(length)
                        .ok_or("invalid JSON conversion state")?;
                    let children = values.split_off(first);
                    values.push(Value::Array(children));
                }
                Task::Object(keys, lossless) => {
                    let first = values
                        .len()
                        .checked_sub(keys.len())
                        .ok_or("invalid JSON conversion state")?;
                    let children = values.split_off(first);
                    if lossless {
                        let pairs = keys
                            .into_iter()
                            .zip(children)
                            .map(|(key, child)| Value::Array(vec![value_string(&key), child]))
                            .collect::<Vec<_>>();
                        values.push(serde_json::json!({"$object16": pairs}));
                    } else {
                        let mut object = Map::new();
                        for (key, child) in keys.into_iter().zip(children) {
                            let key = String::from_utf16(&key).map_err(|_| "TypeError: serde_json object keys cannot hold a lone UTF-16 surrogate")?;
                            object.insert(key, child);
                        }
                        values.push(Value::Object(object));
                    }
                }
            }
        }
        values
            .pop()
            .ok_or_else(|| "invalid JSON conversion state".into())
    }
}
fn integer_key(key: &[u16]) -> Option<u32> {
    if key.is_empty() || (key.len() > 1 && key[0] == 0x30) || key.len() > 10 {
        return None;
    }
    let mut number = 0_u64;
    for unit in key {
        if !(0x30..=0x39).contains(unit) {
            return None;
        }
        number = number * 10 + u64::from(*unit - 0x30);
    }
    u32::try_from(number).ok().filter(|n| *n != u32::MAX)
}

pub fn parse_json(text: &[u16]) -> Option<JsonNode> {
    let mut parser = JsonParser { text, index: 0 };
    let value = parser.value()?;
    parser.space();
    (parser.index == text.len()).then_some(value)
}
struct JsonParser<'a> {
    text: &'a [u16],
    index: usize,
}
impl JsonParser<'_> {
    fn space(&mut self) {
        while self
            .text
            .get(self.index)
            .is_some_and(|u| [0x20, 0x09, 0x0a, 0x0d].contains(u))
        {
            self.index += 1;
        }
    }
    fn take(&mut self, unit: u16) -> bool {
        if self.text.get(self.index) == Some(&unit) {
            self.index += 1;
            true
        } else {
            false
        }
    }
    fn value(&mut self) -> Option<JsonNode> {
        enum Frame {
            Array(Vec<JsonNode>),
            Object(Vec<(Vec<u16>, JsonNode)>, Vec<u16>),
        }
        let mut frames = Vec::new();
        let mut current = None;
        loop {
            if current.is_none() {
                self.space();
                current = match self.text.get(self.index).copied()? {
                    0x22 => self.string().map(JsonNode::String),
                    0x7b => {
                        self.index += 1;
                        self.space();
                        if self.take(0x7d) {
                            Some(JsonNode::Object(Vec::new()))
                        } else {
                            let key = self.string()?;
                            self.space();
                            if !self.take(0x3a) {
                                return None;
                            }
                            frames.push(Frame::Object(Vec::new(), key));
                            continue;
                        }
                    }
                    0x5b => {
                        self.index += 1;
                        self.space();
                        if self.take(0x5d) {
                            Some(JsonNode::Array(Vec::new()))
                        } else {
                            frames.push(Frame::Array(Vec::new()));
                            continue;
                        }
                    }
                    0x6e => self.literal("null", JsonNode::Null),
                    0x74 => self.literal("true", JsonNode::Bool(true)),
                    0x66 => self.literal("false", JsonNode::Bool(false)),
                    0x2d | 0x30..=0x39 => self.number(),
                    _ => None,
                };
            }
            let value = current.take()?;
            let Some(frame) = frames.last_mut() else {
                return Some(value);
            };
            let complete = match frame {
                Frame::Array(values) => {
                    values.push(value);
                    self.space();
                    if self.take(0x5d) {
                        true
                    } else if self.take(0x2c) {
                        false
                    } else {
                        return None;
                    }
                }
                Frame::Object(fields, key) => {
                    if let Some((_, old)) =
                        fields.iter_mut().find(|(existing, _)| *existing == *key)
                    {
                        *old = value;
                    } else {
                        fields.push((std::mem::take(key), value));
                    }
                    self.space();
                    if self.take(0x7d) {
                        true
                    } else {
                        if !self.take(0x2c) {
                            return None;
                        }
                        self.space();
                        *key = self.string()?;
                        self.space();
                        if !self.take(0x3a) {
                            return None;
                        }
                        false
                    }
                }
            };
            if complete {
                current = Some(match frames.pop()? {
                    Frame::Array(values) => JsonNode::Array(values),
                    Frame::Object(fields, _) => JsonNode::Object(fields),
                });
            }
        }
    }
    fn literal(&mut self, word: &str, value: JsonNode) -> Option<JsonNode> {
        let word = units(word);
        if self.text.get(self.index..self.index + word.len())? != word {
            return None;
        }
        self.index += word.len();
        Some(value)
    }
    fn string(&mut self) -> Option<Vec<u16>> {
        if !self.take(0x22) {
            return None;
        }
        let mut output = Vec::new();
        loop {
            let unit = *self.text.get(self.index)?;
            self.index += 1;
            match unit {
                0x22 => return Some(output),
                0..=0x1f => return None,
                0x5c => {
                    let escaped = *self.text.get(self.index)?;
                    self.index += 1;
                    let result = match escaped {
                        0x22 | 0x5c | 0x2f => escaped,
                        0x62 => 8,
                        0x66 => 12,
                        0x6e => 10,
                        0x72 => 13,
                        0x74 => 9,
                        0x75 => {
                            let mut code = 0_u16;
                            for _ in 0..4 {
                                let unit = *self.text.get(self.index)?;
                                self.index += 1;
                                let digit = match unit {
                                    0x30..=0x39 => unit - 0x30,
                                    0x61..=0x66 => unit - 0x61 + 10,
                                    0x41..=0x46 => unit - 0x41 + 10,
                                    _ => return None,
                                };
                                code = code * 16 + digit;
                            }
                            code
                        }
                        _ => return None,
                    };
                    output.push(result);
                }
                _ => output.push(unit),
            }
        }
    }
    fn number(&mut self) -> Option<JsonNode> {
        let start = self.index;
        self.take(0x2d);
        if !self.take(0x30) {
            if !self
                .text
                .get(self.index)
                .is_some_and(|u| (0x31..=0x39).contains(u))
            {
                return None;
            }
            while self
                .text
                .get(self.index)
                .is_some_and(|u| (0x30..=0x39).contains(u))
            {
                self.index += 1;
            }
        }
        if self.take(0x2e) {
            let first = self.index;
            while self
                .text
                .get(self.index)
                .is_some_and(|u| (0x30..=0x39).contains(u))
            {
                self.index += 1;
            }
            if first == self.index {
                return None;
            }
        }
        if self.take(0x65) || self.take(0x45) {
            if !self.take(0x2b) {
                self.take(0x2d);
            }
            let first = self.index;
            while self
                .text
                .get(self.index)
                .is_some_and(|u| (0x30..=0x39).contains(u))
            {
                self.index += 1;
            }
            if first == self.index {
                return None;
            }
        }
        let text = String::from_utf16(&self.text[start..self.index]).ok()?;
        text.parse().ok().map(JsonNode::Number)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn json_keeps_surrogates_and_integer_object_key_order() {
        let result = parse_json(&units(r#"{"b":1,"2":2,"1":3,"a":"\ud800"}"#));
        assert!(result.is_some());
        if let Some(result) = result {
            let value = result.into_value();
            assert!(value.is_ok());
            if let Ok(value) = value {
                assert_eq!(
                    value
                        .as_object()
                        .map(|o| o.keys().cloned().collect::<Vec<_>>()),
                    Some(vec!["1".into(), "2".into(), "b".into(), "a".into()])
                );
                assert_eq!(crate::js::string_units(&value["a"]), Some(vec![0xd800]));
            }
        }
    }
    #[test]
    fn json_rejects_non_json_whitespace_and_trailing_commas() {
        assert!(parse_json(&units("\u{feff}{}")).is_none());
        assert!(parse_json(&units("[1,]")).is_none());
        assert!(parse_json(&units("01")).is_none());
        assert!(parse_json(&units("1e+")).is_none());
    }
}
