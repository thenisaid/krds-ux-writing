//! Original masking order, parser boundaries and malformed-markup behavior.
use super::{compile, values};
use regress::Regex;
use std::collections::HashMap;
use values::{find, units};

pub struct Masker {
    script: Regex,
    doctype: Regex,
    inline: Regex,
    comment: Regex,
    style: Regex,
    style_close: Regex,
    container: Regex,
    fence: Regex,
}
impl Masker {
    pub fn new() -> Result<Self, String> {
        Ok(Self {
            script: compile(r"<script\b[^>]*>[\s\S]*?</script\s*>", "i")?,
            doctype: compile(r"<!DOCTYPE[^>]*>", "i")?,
            inline: compile(r"(`+)[\s\S]*?(?<!`)\1(?!`)", "")?,
            comment: compile(r"<!--", "")?,
            style: compile(r"<style\b", "i")?,
            style_close: compile(r"</style\s*>", "i")?,
            container: compile(
                r"^(?:[ \t]{0,3}>[ \t]?)+|^[ \t]{0,3}(?:[-*+]|\d{1,9}[.)])[ \t]+",
                "",
            )?,
            fence: compile(r"^([ \t]{0,3})(`{3,}|~{3,})", "")?,
        })
    }
    pub fn mask(&self, mut text: Vec<u16>) -> Vec<u16> {
        mask_matches(&mut text, &self.script);
        mask_matches(&mut text, &self.doctype);
        text = self.fences(text);
        mask_matches(&mut text, &self.inline);
        self.pairs(&mut text, false);
        self.pairs(&mut text, true);
        ignored_elements(text)
    }
    fn strip<'a>(&self, line: &'a [u16]) -> &'a [u16] {
        self.container
            .find_from_ucs2(line, 0)
            .next()
            .map_or(line, |m| &line[m.range.end..])
    }
    fn fences(&self, text: Vec<u16>) -> Vec<u16> {
        let mut lines: Vec<Vec<u16>> = text.split(|u| *u == 10).map(<[u16]>::to_vec).collect();
        let mut i = 0;
        while i < lines.len() {
            let line = self.strip(&lines[i]);
            let Some(open) = self.fence.find_from_ucs2(line, 0).next() else {
                i += 1;
                continue;
            };
            let Some(Some(fence)) = open.captures.get(1) else {
                i += 1;
                continue;
            };
            let (character, length) = (line[fence.start], fence.len());
            let mut j = i + 1;
            while j < lines.len() && !closes(self.strip(&lines[j]), character, length) {
                j += 1;
            }
            let end = j.min(lines.len() - 1);
            for line in &mut lines[i..=end] {
                mask_units(line);
            }
            i = end + 1;
        }
        let mut output = Vec::new();
        for (index, line) in lines.into_iter().enumerate() {
            if index > 0 {
                output.push(10);
            }
            output.extend(line);
        }
        output
    }
    fn pairs(&self, text: &mut [u16], style: bool) {
        let open = if style { &self.style } else { &self.comment };
        let mut ranges = Vec::new();
        let mut scan = 0;
        while let Some(m) = open.find_from_ucs2(text, scan).next() {
            let end = if style {
                find(text, &[62], m.range.end).and_then(|gt| {
                    self.style_close
                        .find_from_ucs2(text, gt + 1)
                        .next()
                        .map(|m| m.range.end)
                })
            } else {
                find(text, &units("-->"), m.range.end - 2).map(|i| i + 3)
            };
            let Some(end) = end else { break };
            ranges.push(m.range.start..end);
            scan = end;
        }
        for range in ranges {
            mask_units(&mut text[range]);
        }
    }
}
fn mask_units(text: &mut [u16]) {
    for unit in text {
        if *unit != 10 {
            *unit = 0;
        }
    }
}
fn mask_matches(text: &mut [u16], regex: &Regex) {
    let ranges: Vec<_> = regex.find_from_ucs2(text, 0).map(|m| m.range).collect();
    for range in ranges {
        mask_units(&mut text[range]);
    }
}
fn closes(line: &[u16], character: u16, length: usize) -> bool {
    let mut i = 0;
    while i < line.len() && i < 3 && [32, 9].contains(&line[i]) {
        i += 1;
    }
    let first = i;
    while i < line.len() && line[i] == character {
        i += 1;
    }
    if i - first < length {
        return false;
    }
    while i < line.len() && [32, 9].contains(&line[i]) {
        i += 1;
    }
    if line.get(i) == Some(&13) {
        i += 1;
    }
    i == line.len()
}
fn letter(unit: u16) -> bool {
    (65..=90).contains(&unit) || (97..=122).contains(&unit)
}
fn name_char(unit: u16) -> bool {
    letter(unit) || (48..=57).contains(&unit) || unit == 45
}
fn html_space(unit: u16) -> bool {
    [32, 9, 10, 12, 13].contains(&unit)
}
fn ascii_lower(text: &[u16]) -> Vec<u16> {
    text.iter()
        .map(|u| if (65..=90).contains(u) { *u + 32 } else { *u })
        .collect()
}
struct Tail {
    end: usize,
    self_closing: bool,
    ignore: bool,
}
fn open_tail(text: &[u16], mut i: usize) -> Option<Tail> {
    let mut ignore = false;
    while i < text.len() {
        let unit = text[i];
        if html_space(unit) {
            i += 1;
            continue;
        }
        if unit == 62 {
            return Some(Tail {
                end: i + 1,
                self_closing: false,
                ignore,
            });
        }
        if unit == 47 {
            if text.get(i + 1) == Some(&62) {
                return Some(Tail {
                    end: i + 2,
                    self_closing: true,
                    ignore,
                });
            }
            i += 1;
            continue;
        }
        let ns = i;
        while i < text.len() && !html_space(text[i]) && ![47, 62, 61].contains(&text[i]) {
            i += 1;
        }
        if i == ns {
            i += 1;
            continue;
        }
        if ascii_lower(&text[ns..i]) == units("data-lint-ignore") {
            ignore = true;
        }
        while i < text.len() && html_space(text[i]) {
            i += 1;
        }
        if text.get(i) != Some(&61) {
            continue;
        }
        i += 1;
        while i < text.len() && html_space(text[i]) {
            i += 1;
        }
        let unit = *text.get(i)?;
        if [34, 39].contains(&unit) {
            i = find(text, &[unit], i + 1)? + 1;
        } else {
            while i < text.len() && !html_space(text[i]) && text[i] != 62 {
                i += 1;
            }
        }
    }
    None
}
fn ignored_elements(text: Vec<u16>) -> Vec<u16> {
    if find(&ascii_lower(&text), &units("data-lint-ignore"), 0).is_none() {
        return text;
    }
    let mut stacks: HashMap<Vec<u16>, Vec<(usize, bool)>> = HashMap::new();
    let mut ranges = Vec::new();
    let mut scan = 0;
    while let Some(i) = find(&text, &[60], scan) {
        let mut next = i + 1;
        let closing = text.get(next) == Some(&47);
        let ns = if closing { next + 1 } else { next };
        if text.get(ns).is_some_and(|u| letter(*u)) {
            let mut ne = ns + 1;
            while text.get(ne).is_some_and(|u| name_char(*u)) {
                ne += 1;
            }
            if text
                .get(ne)
                .is_some_and(|u| html_space(*u) || [47, 62].contains(u))
            {
                let name = ascii_lower(&text[ns..ne]);
                if closing {
                    let Some(gt) = find(&text, &[62], ne) else {
                        break;
                    };
                    if let Some(stack) = stacks.get_mut(&name)
                        && let Some((start, true)) = stack.pop()
                    {
                        ranges.push((start, gt + 1));
                    }
                    next = gt + 1;
                } else {
                    let Some(tail) = open_tail(&text, ne) else {
                        break;
                    };
                    let void = [
                        "area",
                        "base",
                        "br",
                        "col",
                        "embed",
                        "hr",
                        "img",
                        "input",
                        "link",
                        "meta",
                        "param",
                        "source",
                        "track",
                        "wbr",
                        "constructor",
                    ]
                    .iter()
                    .any(|n| units(n) == name);
                    if !tail.self_closing && !void {
                        stacks.entry(name).or_default().push((i, tail.ignore));
                    }
                    next = tail.end;
                }
            }
        }
        scan = next;
    }
    if ranges.is_empty() {
        return text;
    }
    ranges.sort_by(|a, b| a.0.cmp(&b.0).then_with(|| b.1.cmp(&a.1)));
    let mut output = Vec::new();
    let mut last = 0;
    for (start, end) in ranges {
        if end <= last {
            continue;
        }
        if last < start {
            output.extend_from_slice(&text[last..start]);
        }
        // Crossed malformed tags duplicate an overlap in the original slice/join algorithm.
        // Keep that behavior instead of silently replacing it with a union of the ranges.
        output.extend(
            text[start..end]
                .iter()
                .map(|u| if *u == 10 { 10 } else { 0 }),
        );
        last = end;
    }
    output.extend_from_slice(&text[last..]);
    output
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn comments_and_fences_keep_positions() {
        let mask = Masker::new();
        assert!(mask.is_ok());
        if let Ok(mask) = mask {
            assert_eq!(
                mask.mask(units("<!-->귀하")),
                [vec![0; 5], units("귀하")].concat()
            );
            let text = units("> ```\r\n> 귀하\r\n> ````\r\n귀하");
            let result = mask.mask(text.clone());
            assert_eq!(result.len(), text.len());
            assert_eq!(&result[result.len() - 2..], units("귀하"));
        }
    }
}
