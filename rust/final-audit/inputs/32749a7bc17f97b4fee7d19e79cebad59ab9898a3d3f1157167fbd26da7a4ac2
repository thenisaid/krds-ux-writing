//! V8 JSON diagnostics; values use the shared lossless ECMAScript parser.
//! Sources: Node v22.23.0 deps/v8/src/json/json-parser.cc and message-template.h.
use domain_core::port::values::{parse_json, string_units};
use serde_json::Value;

pub fn parse(input: &Value) -> Result<Value, Vec<u16>> {
    let text = string_units(input).map_err(|error| error.encode_utf16().collect::<Vec<_>>())?;
    if let Some(value) = parse_json(&text) {
        return value
            .into_value()
            .map_err(|error| error.encode_utf16().collect());
    }
    let mut scanner = Scanner {
        text: &text,
        pos: 0,
    };
    let error = match scanner.value() {
        Err(error) => error,
        Ok(()) => {
            scanner.space();
            scanner.error("Unexpected non-whitespace character after JSON")
        }
    };
    Err(error)
}

struct Scanner<'a> {
    text: &'a [u16],
    pos: usize,
}
impl Scanner<'_> {
    fn current(&self) -> Option<u16> {
        self.text.get(self.pos).copied()
    }
    fn space(&mut self) {
        while self
            .current()
            .is_some_and(|u| [0x20, 9, 10, 13].contains(&u))
        {
            self.pos += 1;
        }
    }
    fn error(&self, message: &str) -> Vec<u16> {
        let mut line = 1;
        let mut start = 0;
        let mut index = 0;
        while index < self.pos {
            if self.text[index] == 13 && index + 1 < self.pos && self.text[index + 1] == 10 {
                index += 1;
            }
            if matches!(self.text[index], 10 | 13) {
                line += 1;
                start = index + 1;
            }
            index += 1;
        }
        format!(
            "{message} in JSON at position {} (line {line} column {})",
            self.pos,
            self.pos - start + 1
        )
        .encode_utf16()
        .collect()
    }
    fn unexpected(&self) -> Vec<u16> {
        let Some(token) = self.current() else {
            return "Unexpected end of JSON input".encode_utf16().collect();
        };
        if (48..=57).contains(&token) || token == 45 {
            return self.error("Unexpected number");
        }
        if token == 34 {
            return self.error("Unexpected string");
        }
        let special = ["[object Object]", "undefined", "Infinity", "NaN"]
            .iter()
            .any(|s| self.text.iter().copied().eq(s.encode_utf16()));
        if special {
            return [
                vec![34],
                self.text.to_vec(),
                "\" is not valid JSON".encode_utf16().collect(),
            ]
            .concat();
        }
        let (before, after, start, end) = if self.text.len() < 20 {
            ("", "", 0, self.text.len())
        } else if self.pos < 10 {
            ("", "...", 0, self.pos + 10)
        } else if self.pos < self.text.len() - 10 {
            ("...", "...", self.pos - 10, self.pos + 10)
        } else {
            ("...", "", self.pos - 10, self.text.len())
        };
        [
            "Unexpected token '".encode_utf16().collect(),
            vec![token],
            format!("', {before}\"").encode_utf16().collect(),
            self.text[start..end].to_vec(),
            format!("\"{after} is not valid JSON")
                .encode_utf16()
                .collect(),
        ]
        .concat()
    }
    fn value(&mut self) -> Result<(), Vec<u16>> {
        self.space();
        match self.current() {
            Some(34) => self.string(),
            Some(123) => self.object(),
            Some(91) => self.array(),
            Some(110) => self.literal("null"),
            Some(116) => self.literal("true"),
            Some(102) => self.literal("false"),
            Some(45 | 48..=57) => self.number(),
            _ => Err(self.unexpected()),
        }
    }
    fn literal(&mut self, word: &str) -> Result<(), Vec<u16>> {
        for token in word.encode_utf16() {
            if self.current() != Some(token) {
                return Err(self.unexpected());
            }
            self.pos += 1;
        }
        Ok(())
    }
    fn string(&mut self) -> Result<(), Vec<u16>> {
        self.pos += 1;
        loop {
            match self.current() {
                None => return Err(self.error("Unterminated string")),
                Some(34) => {
                    self.pos += 1;
                    return Ok(());
                }
                Some(0..=31) => return Err(self.error("Bad control character in string literal")),
                Some(92) => {
                    self.pos += 1;
                    match self.current() {
                        Some(34 | 92 | 47 | 98 | 102 | 110 | 114 | 116) => self.pos += 1,
                        Some(117) => {
                            self.pos += 1;
                            for _ in 0..4 {
                                if !self.current().is_some_and(|u| {
                                    (48..=57).contains(&u)
                                        || (65..=70).contains(&u)
                                        || (97..=102).contains(&u)
                                }) {
                                    return Err(self.error("Bad Unicode escape"));
                                }
                                self.pos += 1;
                            }
                        }
                        None => return Err(self.error("Unterminated string")),
                        _ => return Err(self.error("Bad escaped character")),
                    }
                }
                _ => self.pos += 1,
            }
        }
    }
    fn object(&mut self) -> Result<(), Vec<u16>> {
        self.pos += 1;
        self.space();
        if self.current() == Some(125) {
            self.pos += 1;
            return Ok(());
        }
        if self.current() != Some(34) {
            return Err(self.error("Expected property name or '}'"));
        }
        loop {
            self.string()?;
            self.space();
            if self.current() != Some(58) {
                return Err(self.error("Expected ':' after property name"));
            }
            self.pos += 1;
            self.value()?;
            self.space();
            match self.current() {
                Some(125) => {
                    self.pos += 1;
                    return Ok(());
                }
                Some(44) => {
                    self.pos += 1;
                    self.space();
                    if self.current() != Some(34) {
                        return Err(self.error("Expected double-quoted property name"));
                    }
                }
                _ => return Err(self.error("Expected ',' or '}' after property value")),
            }
        }
    }
    fn array(&mut self) -> Result<(), Vec<u16>> {
        self.pos += 1;
        self.space();
        if self.current() == Some(93) {
            self.pos += 1;
            return Ok(());
        }
        loop {
            self.value()?;
            self.space();
            match self.current() {
                Some(93) => {
                    self.pos += 1;
                    return Ok(());
                }
                Some(44) => self.pos += 1,
                _ => return Err(self.error("Expected ',' or ']' after array element")),
            }
        }
    }
    fn number(&mut self) -> Result<(), Vec<u16>> {
        if self.current() == Some(45) {
            self.pos += 1;
        }
        if self.current() == Some(48) {
            self.pos += 1;
            if self.current().is_some_and(|u| (48..=57).contains(&u)) {
                return Err(self.error("Unexpected number"));
            }
        } else {
            let start = self.pos;
            while self.current().is_some_and(|u| (48..=57).contains(&u)) {
                self.pos += 1;
            }
            if self.pos == start {
                return Err(self.error("No number after minus sign"));
            }
        }
        if self.current() == Some(46) {
            self.pos += 1;
            let start = self.pos;
            while self.current().is_some_and(|u| (48..=57).contains(&u)) {
                self.pos += 1;
            }
            if self.pos == start {
                return Err(self.error("Unterminated fractional number"));
            }
        }
        if matches!(self.current(), Some(69 | 101)) {
            self.pos += 1;
            if matches!(self.current(), Some(43 | 45)) {
                self.pos += 1;
            }
            let start = self.pos;
            while self.current().is_some_and(|u| (48..=57).contains(&u)) {
                self.pos += 1;
            }
            if self.pos == start {
                return Err(self.error("Exponent part is missing a number"));
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn diagnostics_count_utf16_and_crlf() {
        let error = parse(&serde_json::json!("{\r\n\"😀\":1,}"));
        assert_eq!(
            String::from_utf16_lossy(&error.err().unwrap_or_default()),
            "Expected double-quoted property name in JSON at position 10 (line 2 column 8)"
        );
        // Both positions are calibrated against the unchanged Node original.
        let error = parse(&serde_json::json!("{\r\n\"😀\":10,}"));
        assert_eq!(
            String::from_utf16_lossy(&error.err().unwrap_or_default()),
            "Expected double-quoted property name in JSON at position 11 (line 2 column 9)"
        );
        assert_eq!(
            parse(&serde_json::json!("1e999")).ok(),
            Some(serde_json::json!({"$num":"Infinity"}))
        );
    }
}
