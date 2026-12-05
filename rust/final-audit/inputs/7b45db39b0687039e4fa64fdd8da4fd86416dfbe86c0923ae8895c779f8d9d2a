//! Evaluate the unchanged error-no-action pattern once per sentence boundary.
//! Its negative lookahead depends only on the suffix after the punctuation;
//! retrying every preceding error keyword cannot change that result.
use super::{compile, values::units};
use regress::Regex;
use std::ops::Range;

#[derive(Clone)]
pub struct ErrorPattern {
    keywords: Regex,
    exemption: Regex,
}
impl ErrorPattern {
    pub fn new(source: &str) -> Result<Self, String> {
        let keyword_end = source
            .find(")[^.")
            .ok_or("Error: unexpected error pattern prefix")?
            + 1;
        let marker = "[.。](?!";
        let suffix = source
            .find(marker)
            .ok_or("Error: unexpected error pattern suffix")?
            + marker.len();
        let exemption = &source[suffix..source.len() - 1];
        Ok(Self {
            keywords: compile(&source[..keyword_end], "")?,
            exemption: compile(&format!("^(?:{exemption})"), "")?,
        })
    }
    pub fn matches(&self, line: &[u16]) -> Vec<Range<usize>> {
        let terminals = [units("습니다"), units("됩니다"), units("입니다")];
        let mut start = 0;
        let mut matches = Vec::new();
        for (end, unit) in line.iter().enumerate() {
            if ![0x2e, 0x3002].contains(unit) {
                continue;
            }
            let segment = &line[start..end];
            if terminals.iter().any(|terminal| segment.ends_with(terminal))
                && self
                    .exemption
                    .find_from_ucs2(&line[end + 1..], 0)
                    .next()
                    .is_none()
                && let Some(keyword) = self
                    .keywords
                    .find_from_ucs2(&segment[..segment.len() - 3], 0)
                    .next()
            {
                matches.push(start + keyword.range.start..end + 1);
            }
            start = end + 1;
        }
        matches
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sentence_scan_equals_original_regex_at_action_window_boundaries() {
        let assets = super::super::pattern_rules();
        assert!(assets.is_ok());
        if let Ok(assets) = assets {
            let source = assets
                .as_array()
                .and_then(|a| a.iter().find(|r| r["id"] == "error-no-action"))
                .and_then(|r| r["pattern"].as_str());
            assert!(source.is_some());
            if let Some(source) = source {
                let pattern = ErrorPattern::new(source);
                let regex = compile(source, "");
                assert!(pattern.is_ok() && regex.is_ok());
                if let (Ok(pattern), Ok(regex)) = (pattern, regex) {
                    for distance in [0, 119, 120, 121, 159, 160, 161] {
                        for boundary in ["", "|", "<td>", "<TD>", "。"] {
                            let line = units(&format!(
                                "오류입니다.{}{}해 주세요. 실패했습니다. {}[다시 시도하기]",
                                "가".repeat(distance),
                                boundary,
                                "원인입니다."
                            ));
                            assert_eq!(
                                pattern.matches(&line),
                                regex
                                    .find_from_ucs2(&line, 0)
                                    .map(|m| m.range)
                                    .collect::<Vec<_>>()
                            );
                        }
                    }
                }
            }
        }
    }
}
