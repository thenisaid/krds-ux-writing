//! Source mapping: scripts/sync-site-nav.js and the shared navigation definition.
use crate::js::{self, SPACE};
use serde_json::{Map, Value, json};
use std::{path::Path, sync::OnceLock};

pub const MARKER_START: &str = "<!-- gnb:start -->";
pub const MARKER_END: &str = "<!-- gnb:end -->";
pub const DRAWER_MARKER_START: &str = "<!-- drawer-nav:start -->";
pub const DRAWER_MARKER_END: &str = "<!-- drawer-nav:end -->";
const NON_SEMANTIC: &[&str] = &[
    "markers",
    "sync",
    "gnb-marker-missing",
    "drawer-marker-missing",
];
pub const USAGE: &str = "사용법: node scripts/sync-site-nav.js [--dry-run | --check | --write | --print <file> | --print-drawer <file>] [--root <dir>] [--json]\n  (모드 없음) = --dry-run: 아무 파일도 쓰지 않는다\n  --write 는 마커 구간(gnb, drawer-nav)이 이미 있는 파일만 갱신한다 (마커를 삽입하지 않음)\n  --print-drawer 는 모바일 드로어 조각(<!-- drawer-nav:start --> … end)을 출력한다";

fn definition() -> &'static Value {
    static DATA: OnceLock<Value> = OnceLock::new();
    // INFALLIBLE: the checked-in JSON is the exact static original definition.
    DATA.get_or_init(|| {
        serde_json::from_str(include_str!("../../../assets/navigation.json"))
            .expect("navigation definition JSON")
    })
}
fn s(value: &Value) -> &str {
    value.as_str().unwrap_or("")
}
fn list(value: &Value) -> &[Value] {
    value.as_array().map(Vec::as_slice).unwrap_or(&[])
}
fn escape_attr(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('"', "&quot;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}
fn escape_text(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}
fn trim_file(file: &str) -> &str {
    file.strip_prefix("./")
        .or_else(|| file.strip_prefix('/'))
        .unwrap_or(file)
}
pub fn normalize_path(input: &str) -> String {
    let mut p = input
        .split('#')
        .next()
        .unwrap_or("")
        .split('?')
        .next()
        .unwrap_or("")
        .to_owned();
    let base = s(&definition()["BASE"]);
    if p == base || p.starts_with(&format!("{base}/")) {
        p = p[base.len()..].into();
    }
    if !p.starts_with('/') {
        p.insert(0, '/');
    }
    p = js::re("/{2,}").replace_all(&p, "/").into_owned();
    p = js::re("(?i-u:/index\\.html$)")
        .replace(&p, "/")
        .into_owned();
    p = js::re("(?i-u:\\.html$)").replace(&p, "").into_owned();
    if p.len() > 1 {
        p = p.trim_end_matches('/').into();
    }
    if p.is_empty() { "/".into() } else { p }
}
fn path_for_file(file: &str) -> String {
    let f = trim_file(file);
    let base = s(&definition()["BASE"]);
    if f == "index.html" {
        format!("{base}/")
    } else if f.ends_with("/index.html") {
        format!("{base}/{}", &f[..f.len() - "index.html".len()])
    } else {
        format!("{base}/{f}")
    }
}
fn longest<'a>(path: &str, items: &'a [Value]) -> Option<&'a Value> {
    let mut best = None;
    let mut length = 0;
    for item in items {
        for prefix in list(&item["match"]) {
            let prefix = s(prefix);
            if (path == prefix || path.starts_with(&format!("{prefix}/")))
                && (best.is_none() || prefix.len() > length)
            {
                best = Some(item);
                length = prefix.len();
            }
        }
    }
    best
}
fn current(file: &str) -> Value {
    let path = normalize_path(&path_for_file(file));
    let data = definition();
    let mut result = json!({"tabId":null,"tab":null,"subId":null,"sub":null});
    let Some(tab) = longest(&path, list(&data["PRIMARY_TABS"])) else {
        return result;
    };
    result["tabId"] = tab["id"].clone();
    if let Some(sub) = longest(&path, list(&data["SECONDARY_TABS"][s(&tab["id"])])) {
        result["subId"] = sub["id"].clone();
        result["sub"] = "page".into();
        result["tab"] = "true".into();
    } else {
        result["tab"] = if normalize_path(s(&tab["href"])) == path {
            "page"
        } else {
            "true"
        }
        .into();
    }
    result
}
fn page_known(file: &str) -> bool {
    definition()["PAGE_MAP"].get(file).is_some()
        || [
            "constructor",
            "__proto__",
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
        ]
        .contains(&file)
}
fn link(item: &Value, base: &str, current: &Value) -> String {
    let aria = if current.is_null() {
        String::new()
    } else {
        format!(" aria-current=\"{}\"", s(current))
    };
    format!(
        "<a href=\"{}\" class=\"{base}{}\"{aria}>{}</a>",
        escape_attr(s(&item["href"])),
        if current.is_null() { "" } else { " active" },
        escape_text(s(&item["label"]))
    )
}
pub fn render_fragment(file: &str) -> Option<Vec<String>> {
    if !page_known(file) {
        return None;
    }
    let data = definition();
    let current = current(file);
    let mut lines = vec![format!(
        "<nav class=\"gnb-nav\" aria-label=\"{}\">",
        escape_attr(s(&data["NAV_ARIA_LABEL"]))
    )];
    for tab in list(&data["PRIMARY_TABS"]) {
        lines.push(format!(
            "  {}",
            link(
                tab,
                "gnb-nav-link",
                if tab["id"] == current["tabId"] {
                    &current["tab"]
                } else {
                    &Value::Null
                }
            )
        ));
    }
    lines.push("</nav>".into());
    let subs = list(&data["SECONDARY_TABS"][s(&current["tabId"])]);
    if !subs.is_empty() {
        lines.push(format!(
            "<nav class=\"gnb-subnav\" aria-label=\"{}\">",
            escape_attr(s(&data["SUBNAV_ARIA_LABEL"]))
        ));
        for sub in subs {
            lines.push(format!(
                "  {}",
                link(
                    sub,
                    "gnb-subnav-link",
                    if sub["id"] == current["subId"] {
                        &current["sub"]
                    } else {
                        &Value::Null
                    }
                )
            ));
        }
        lines.push("</nav>".into());
    }
    Some(lines)
}
pub fn render_drawer_fragment(file: &str) -> Option<Vec<String>> {
    if !page_known(file) {
        return None;
    }
    let data = definition();
    let current = current(file);
    let mut lines = vec![
        "<nav class=\"drawer-nav\" aria-label=\"사이트 메뉴\">".into(),
        "  <ul class=\"drawer-list\">".into(),
    ];
    for tab in list(&data["PRIMARY_TABS"]) {
        let is_current = tab["id"] == current["tabId"];
        let aria = if is_current && !current["tab"].is_null() {
            format!(" aria-current=\"{}\"", s(&current["tab"]))
        } else {
            String::new()
        };
        let link = format!(
            "<a href=\"{}\" class=\"drawer-link mobile-menu-link\"{aria}>{}</a>",
            escape_attr(s(&tab["href"])),
            escape_text(s(&tab["label"]))
        );
        let subs = if is_current {
            list(&data["SECONDARY_TABS"][s(&tab["id"])])
        } else {
            &[]
        };
        if subs.is_empty() {
            lines.push(format!("    <li>{link}</li>"));
            continue;
        }
        lines.push(format!("    <li>{link}"));
        lines.push("      <ul class=\"drawer-sublist\">".into());
        for sub in subs {
            let aria = if sub["id"] == current["subId"] && !current["sub"].is_null() {
                format!(" aria-current=\"{}\"", s(&current["sub"]))
            } else {
                String::new()
            };
            lines.push(format!(
                "        <li><a href=\"{}\" class=\"drawer-sublink\"{aria}>{}</a></li>",
                escape_attr(s(&sub["href"])),
                escape_text(s(&sub["label"]))
            ));
        }
        lines.push("      </ul>".into());
        lines.push("    </li>".into());
    }
    lines.push("  </ul>".into());
    lines.push("</nav>".into());
    Some(lines)
}
fn marker(kind: &str) -> Option<(&'static str, &'static str)> {
    match kind {
        "gnb" => Some((MARKER_START, MARKER_END)),
        "drawer" => Some((DRAWER_MARKER_START, DRAWER_MARKER_END)),
        _ => None,
    }
}
pub fn read_marker_region(html: &str, kind: &str) -> Result<Value, String> {
    let Some((start, end)) = marker(kind) else {
        if [
            "toString",
            "constructor",
            "__proto__",
            "valueOf",
            "hasOwnProperty",
        ]
        .contains(&kind)
        {
            return Ok(json!({"state":"none"}));
        }
        return Err("TypeError: Cannot read properties of undefined (reading 'start')".into());
    };
    let starts = html.matches(start).count();
    let ends = html.matches(end).count();
    if starts == 0 && ends == 0 {
        return Ok(json!({"state":"none"}));
    }
    if starts != 1 || ends != 1 || html.find(start) > html.find(end) {
        return Ok(json!({"state":"malformed"}));
    }
    let re = marker_regex(start, end);
    let Some(m) = re.captures(html) else {
        return Ok(json!({"state":"malformed"}));
    };
    // INFALLIBLE: the regular expression always has its whole match and indent group.
    let whole = m.get(1).expect("whole marker match");
    Ok(
        json!({"state":"ok","indent":m.get(2).map(|m|m.as_str()).unwrap_or(""),"current":whole.as_str(),"index":html[..whole.start()].encode_utf16().count()}),
    )
}
fn marker_regex(start: &str, end: &str) -> regex::Regex {
    // JavaScript multiline anchors recognize all four ECMAScript line terminators.
    js::re(&format!(
        "(?:^|[\\n\\r\\u{{2028}}\\u{{2029}}])(([ \\t]*){}(?s:.*?){})",
        regex::escape(start),
        regex::escape(end)
    ))
}
pub fn read_all_markers(html: &str) -> Result<Value, String> {
    let gnb = read_marker_region(html, "gnb")?;
    let drawer = read_marker_region(html, "drawer")?;
    let mut state = if s(&gnb["state"]) == "malformed" || s(&drawer["state"]) == "malformed" {
        "malformed"
    } else if s(&gnb["state"]) == "none" && s(&drawer["state"]) == "none" {
        "none"
    } else {
        "ok"
    };
    if state == "ok" && s(&gnb["state"]) == "ok" && s(&drawer["state"]) == "ok" {
        let g = gnb["index"].as_u64().unwrap_or_default();
        let d = drawer["index"].as_u64().unwrap_or_default();
        if g < d + s(&drawer["current"]).encode_utf16().count() as u64
            && d < g + s(&gnb["current"]).encode_utf16().count() as u64
        {
            state = "malformed";
        }
    }
    Ok(json!({"state":state,"gnb":gnb,"drawer":drawer}))
}
fn apply_region(html: &str, file: &str, kind: &str) -> Result<Option<String>, String> {
    let region = read_marker_region(html, kind)?;
    if s(&region["state"]) != "ok" {
        return Ok(None);
    }
    let lines = if kind == "drawer" {
        render_drawer_fragment(file)
    } else {
        render_fragment(file)
    };
    let Some(lines) = lines else {
        return Ok(None);
    };
    let indent = s(&region["indent"]);
    // INFALLIBLE: callers only use the two original marker kinds.
    let (start, end) = marker(kind).expect("known marker kind");
    let replacement = format!(
        "{indent}{start}\n{}\n{indent}{end}",
        lines
            .iter()
            .map(|line| format!("{indent}{line}"))
            .collect::<Vec<_>>()
            .join("\n")
    );
    let re = marker_regex(start, end);
    let Some(captures) = re.captures(html) else {
        return Ok(None);
    };
    // INFALLIBLE: the marker pattern always captures the region excluding its line terminator.
    let region = captures.get(1).expect("captured marker region");
    Ok(Some(format!(
        "{}{replacement}{}",
        &html[..region.start()],
        &html[region.end()..]
    )))
}
pub fn apply_fragment(html: &str, file: &str) -> Result<Option<String>, String> {
    apply_region(html, file, "gnb")
}
pub fn apply_drawer_fragment(html: &str, file: &str) -> Result<Option<String>, String> {
    apply_region(html, file, "drawer")
}
pub fn apply_all(html: &str, file: &str) -> Result<Option<String>, String> {
    let markers = read_all_markers(html)?;
    if s(&markers["state"]) != "ok" {
        return Ok(None);
    }
    let mut next = html.to_owned();
    if s(&markers["gnb"]["state"]) == "ok" {
        let Some(value) = apply_fragment(&next, file)? else {
            return Ok(None);
        };
        next = value;
    }
    if s(&markers["drawer"]["state"]) == "ok" {
        let Some(value) = apply_drawer_fragment(&next, file)? else {
            return Ok(None);
        };
        next = value;
    }
    Ok(Some(next))
}
fn parse_attrs(tag: &str) -> Map<String, Value> {
    let inner = js::re(&format!("^<{}*[A-Za-z0-9]+", SPACE)).replace(tag, "");
    let inner = js::re("/?>$").replace(&inner, "");
    let re = js::re(&format!(
        r#"([a-zA-Z_:][-a-zA-Z0-9_:.]*)(?:{SPACE}*={SPACE}*(?:"([^"]*)"|'([^']*)'))?"#
    ));
    let mut attrs = Map::new();
    for m in re.captures_iter(&inner) {
        let name = m[1].to_ascii_lowercase();
        if name == "__proto__" {
            continue;
        }
        attrs.insert(
            name,
            m.get(2)
                .or_else(|| m.get(3))
                .map(|m| m.as_str())
                .unwrap_or("")
                .into(),
        );
    }
    attrs
}
fn class_has(attrs: &Map<String, Value>, name: &str) -> bool {
    attrs
        .get("class")
        .map(|v| js::words(s(v)).contains(&name))
        .unwrap_or(false)
}
fn attr<'a>(attrs: &'a Map<String, Value>, name: &str) -> &'a str {
    attrs.get(name).map(s).unwrap_or("")
}
fn text_of(inner: &str) -> String {
    let value = js::re("<[^>]*>")
        .replace_all(inner, " ")
        .replace("&amp;", "&");
    let value = js::re(&format!("{SPACE}+")).replace_all(&value, " ");
    js::trim(&value).into()
}
struct Anchor {
    attrs: Map<String, Value>,
    label: String,
}
fn anchors(chunk: &str) -> Vec<Anchor> {
    js::re("(?i-u:<a\\b)([^>]*)>(?s:(.*?))(?i-u:</a>)")
        .captures_iter(chunk)
        .map(|m| Anchor {
            attrs: parse_attrs(&format!("<a {}>", &m[1])),
            label: text_of(&m[2]),
        })
        .collect()
}
struct NavTag {
    attrs: Map<String, Value>,
    open_end: usize,
}
fn nav_tags(html: &str) -> Vec<NavTag> {
    js::re("(?i-u:<nav\\b)[^>]*>")
        .find_iter(html)
        .map(|m| NavTag {
            attrs: parse_attrs(m.as_str()),
            open_end: m.end(),
        })
        .collect()
}
fn chunk_after(html: &str, end: usize) -> &str {
    let close = html[end..]
        .find("</nav>")
        .map(|n| end + n)
        .unwrap_or(html.len());
    &html[end..close]
}
pub fn resolve_href(file: &str, href: &str) -> Option<String> {
    if js::re("(?i-u:^[a-z][a-z0-9+.-]*:)").is_match(href) || href.starts_with("//") {
        return None;
    }
    let hash = href.find('#');
    let has_fragment = hash.is_some_and(|n| n < href.len() - 1);
    let part = hash.map(|n| &href[..n]).unwrap_or(href);
    let resolved = if part.starts_with('/') {
        part.to_owned()
    } else if part.is_empty() {
        format!("/{file}")
    } else {
        let dirname = file
            .rsplit_once('/')
            .map(|(head, _)| if head.is_empty() { "/" } else { head })
            .unwrap_or(".");
        format!("/{}", js::normalize_posix(&format!("{dirname}/{part}")))
    };
    let normalized = normalize_path(&resolved);
    Some(if has_fragment {
        format!("{normalized}#{}", &href[hash.unwrap_or_default() + 1..])
    } else {
        normalized
    })
}
pub fn extract_primary_links(html: &str, file: &str) -> Value {
    let navs = nav_tags(html);
    let Some(primary) = navs.iter().find(|n| class_has(&n.attrs, "gnb-nav")) else {
        return json!([]);
    };
    Value::Array(anchors(chunk_after(html,primary.open_end)).iter().map(|link|json!({"label":link.label,"href":attr(&link.attrs,"href"),"target":resolve_href(file,attr(&link.attrs,"href")),"current":if attr(&link.attrs,"aria-current").is_empty(){Value::Null}else{attr(&link.attrs,"aria-current").into()},"active":class_has(&link.attrs,"active")})).collect())
}
fn hiding_kinds(body: &str) -> Vec<String> {
    let mut kinds = Vec::new();
    // Build the whitespace alternation outside the ASCII-insensitive scoped groups.
    let leading = format!("(^|;|{SPACE})");
    for (kind, word) in [("display", "display"), ("visibility", "visibility")] {
        let value = if kind == "display" {
            "none"
        } else {
            "(hidden|collapse)"
        };
        if js::re(&format!(
            "{leading}(?i-u:{word}){SPACE}*:{SPACE}*(?i-u:{value}\\b)"
        ))
        .is_match(body)
        {
            kinds.push(kind.into());
        }
    }
    if js::re(&format!(
        "{leading}(?i-u:(max-)?width){SPACE}*:{SPACE}*0(?i-u:px)?{SPACE}*(;|!|$)"
    ))
    .is_match(body)
        && js::re(&format!(
            "{leading}(?i-u:overflow(-x)?){SPACE}*:{SPACE}*(?i-u:hidden\\b)"
        ))
        .is_match(body)
    {
        kinds.push("width".into());
    }
    if kinds.is_empty() {
        let suspects = [
            format!("{leading}(?i-u:opacity){SPACE}*:{SPACE}*0(\\.0+)?{SPACE}*(;|!|$)"),
            format!("{leading}(?i-u:(max-)?height){SPACE}*:{SPACE}*0(?i-u:px)?{SPACE}*(;|!|$)"),
            format!("{leading}(?i-u:font-size){SPACE}*:{SPACE}*0(?i-u:px)?{SPACE}*(;|!|$)"),
            format!("{leading}(?i-u:clip(-path)?){SPACE}*:"),
            format!("{leading}(?i-u:content-visibility){SPACE}*:{SPACE}*(?i-u:hidden\\b)"),
            format!(
                "{leading}(?i-u:left|right|top|inset-inline-start){SPACE}*:{SPACE}*-[0-9]{{3,}}"
            ),
            format!("{leading}(?i-u:text-indent){SPACE}*:{SPACE}*-[0-9]{{3,}}"),
        ];
        if suspects
            .iter()
            .any(|pattern| js::re(pattern).is_match(body))
        {
            kinds.push("suspect".into());
        }
    }
    kinds
}
fn selector_targets(selector: &str) -> bool {
    selector.split(',').any(|sel| {
        js::re(&format!("{SPACE}*[>+~]{SPACE}*|{SPACE}+"))
            .split(js::trim(sel))
            .last()
            == Some(".gnb-nav")
    })
}
pub fn gnb_nav_hiding_on_mobile(css: &str) -> Vec<String> {
    let clean = js::re(r"/\*(?s:.*?)\*/").replace_all(css, "");
    let media = js::re(&format!(
        "@media{SPACE}*\\({SPACE}*max-width:{SPACE}*[0-9]+px{SPACE}*\\){SPACE}*\\{{"
    ));
    let rules = js::re("([^{}]+)\\{([^{}]*)\\}");
    let mut found = Vec::new();
    for m in media.find_iter(&clean) {
        let mut depth = 1;
        let mut end = m.end();
        for (offset, ch) in clean[m.end()..].char_indices() {
            if ch == '{' {
                depth += 1;
            } else if ch == '}' {
                depth -= 1;
            }
            end = m.end() + offset + ch.len_utf8();
            if depth == 0 {
                break;
            }
        }
        let finish = clean[..end]
            .char_indices()
            .next_back()
            .map(|(i, _)| i)
            .unwrap_or(m.end());
        let block = if finish >= m.end() {
            &clean[m.end()..finish]
        } else {
            ""
        };
        for r in rules.captures_iter(block) {
            if selector_targets(&r[1]) {
                for kind in hiding_kinds(&r[2]) {
                    if !found.contains(&kind) {
                        found.push(kind);
                    }
                }
            }
        }
    }
    found
}
pub fn css_hides_gnb_nav_on_mobile(css: &str) -> bool {
    !gnb_nav_hiding_on_mobile(css).is_empty()
}
pub fn links_shared_drawer_css(html: &str) -> bool {
    html.contains("shared/style.css") || html.contains("shared/drawer.css")
}
pub fn has_gnb_markup(html: &str) -> bool {
    js::re(&format!("(?-u:\\b)class{SPACE}*={SPACE}*\"([^\"]*)\""))
        .captures_iter(html)
        .any(|m| {
            js::words(&m[1])
                .iter()
                .any(|t| *t == "gnb" || t.starts_with("gnb-"))
        })
}
pub fn inspect_page(html: &str, file: &str, root: &Path) -> Value {
    let mut reasons = Vec::<String>::new();
    let mut details = Map::new();
    let data = definition();
    let current = current(file);
    let navs = nav_tags(html);
    let primary = navs
        .iter()
        .filter(|n| class_has(&n.attrs, "gnb-nav"))
        .collect::<Vec<_>>();
    details.insert("primaryNavCount".into(), primary.len().into());
    if primary.len() != 1 {
        reasons.push("nav-landmark".into());
    } else if navs.iter().any(|n| class_has(&n.attrs, "gnb")) {
        reasons.push("nav-landmark".into());
        details.insert("nestedNav".into(), true.into());
    }
    if let Some(primary) = primary.first() {
        if attr(&primary.attrs, "aria-label") != s(&data["NAV_ARIA_LABEL"]) {
            reasons.push("aria-label".into());
            details.insert(
                "ariaLabel".into(),
                if attr(&primary.attrs, "aria-label").is_empty() {
                    Value::Null
                } else {
                    attr(&primary.attrs, "aria-label").into()
                },
            );
        }
        let links = anchors(chunk_after(html, primary.open_end));
        let labels = links.iter().map(|l| l.label.clone()).collect::<Vec<_>>();
        let expected_labels = list(&data["PRIMARY_TABS"])
            .iter()
            .map(|t| s(&t["label"]).to_owned())
            .collect::<Vec<_>>();
        details.insert("labels".into(), json!(labels));
        if labels != expected_labels {
            reasons.push("labels".into());
        }
        let hrefs = links
            .iter()
            .map(|l| resolve_href(file, attr(&l.attrs, "href")))
            .collect::<Vec<_>>();
        let expected_hrefs = list(&data["PRIMARY_TABS"])
            .iter()
            .map(|t| Some(normalize_path(s(&t["href"]))))
            .collect::<Vec<_>>();
        details.insert("hrefs".into(), json!(hrefs));
        if hrefs != expected_hrefs {
            reasons.push("hrefs".into());
        }
        let actual = links
            .iter()
            .map(|l| {
                if attr(&l.attrs, "aria-current").is_empty() {
                    Value::Null
                } else {
                    attr(&l.attrs, "aria-current").into()
                }
            })
            .collect::<Vec<_>>();
        let expected = list(&data["PRIMARY_TABS"])
            .iter()
            .map(|t| {
                if t["id"] == current["tabId"] {
                    current["tab"].clone()
                } else {
                    Value::Null
                }
            })
            .collect::<Vec<_>>();
        details.insert("ariaCurrent".into(), json!(actual));
        if actual != expected {
            reasons.push("aria-current".into());
        }
        let flags = links
            .iter()
            .map(|l| class_has(&l.attrs, "active"))
            .collect::<Vec<_>>();
        details.insert("activeFlags".into(), json!(flags));
        if flags
            .iter()
            .zip(&actual)
            .any(|(flag, current)| *flag == current.is_null())
        {
            reasons.push("active-class".into());
        }
    } else {
        details.insert("labels".into(), json!([]));
    }
    let all = anchors(html);
    let logos = all
        .iter()
        .filter(|a| class_has(&a.attrs, "gnb-logo"))
        .collect::<Vec<_>>();
    details.insert("logoCount".into(), logos.len().into());
    details.insert("logo".into(),json!(logos.iter().map(|l|json!({"ariaLabel":!attr(&l.attrs,"aria-label").is_empty(),"target":resolve_href(file,attr(&l.attrs,"href"))})).collect::<Vec<_>>()));
    let logo_ok = logos.len() == 1
        && attr(&logos[0].attrs, "aria-label") == s(&data["LOGO"]["ariaLabel"])
        && resolve_href(file, attr(&logos[0].attrs, "href")).as_deref() == Some("/");
    if !logo_ok {
        reasons.push("logo".into());
    }
    if !list(&data["SECONDARY_TABS"][s(&current["tabId"])]).is_empty()
        && !navs.iter().any(|n| class_has(&n.attrs, "gnb-subnav"))
    {
        reasons.push("subnav".into());
    }
    let mobile = all
        .iter()
        .filter(|a| class_has(&a.attrs, "mobile-menu-link") && attr(&a.attrs, "target").is_empty())
        .map(|a| a.label.clone())
        .collect::<Vec<_>>();
    details.insert("mobileLabels".into(), json!(mobile));
    let mut all_labels = list(&data["PRIMARY_TABS"])
        .iter()
        .map(|t| s(&t["label"]))
        .collect::<Vec<_>>();
    if let Some(subs) = data["SECONDARY_TABS"].as_object() {
        for subs in subs.values() {
            all_labels.extend(list(subs).iter().map(|t| s(&t["label"])));
        }
    }
    let aliases = mobile
        .iter()
        .filter(|l| !all_labels.contains(&l.as_str()))
        .cloned()
        .collect::<Vec<_>>();
    let inline = js::re("(?i-u:<style\\b)[^>]*>(?s:.*?)(?i-u:</style>)")
        .find_iter(html)
        .map(|m| m.as_str())
        .collect::<Vec<_>>()
        .join("\n");
    let mut shared = String::new();
    for name in ["style.css", "drawer.css"] {
        if html.contains(&format!("shared/{name}"))
            && let Ok(css) = js::read(&root.join("shared").join(name))
        {
            shared.push('\n');
            shared.push_str(&css);
        }
    }
    let hides = css_hides_gnb_nav_on_mobile(&inline) || css_hides_gnb_nav_on_mobile(&shared);
    let missing = if hides {
        list(&data["PRIMARY_TABS"])
            .iter()
            .map(|t| s(&t["label"]).to_owned())
            .filter(|l| !mobile.contains(l))
            .collect::<Vec<_>>()
    } else {
        vec![]
    };
    details.insert("mobileAliases".into(), json!(aliases));
    details.insert("mobileMissing".into(), json!(missing));
    if !aliases.is_empty() || !missing.is_empty() {
        reasons.push("mobile-menu".into());
    }
    json!({"reasons":reasons,"details":details})
}
pub fn check_all(root: &Path) -> Result<Value, String> {
    let mut pages = Vec::new();
    // INFALLIBLE: PAGE_MAP and NAV_EXEMPT are objects in the static definition.
    for file in definition()["PAGE_MAP"]
        .as_object()
        .expect("page map")
        .keys()
    {
        let abs = root.join(file);
        if !abs.exists() {
            pages.push(json!({"file":file,"status":"missing","reasons":["missing-file"],"semanticOk":false,"details":{}}));
            continue;
        }
        let html = js::read(&abs)?;
        let region = read_all_markers(&html)?;
        let inspected = inspect_page(&html, file, root);
        let mut reasons = list(&inspected["reasons"]).to_vec();
        let status;
        if s(&region["state"]) == "none" {
            status = "unmarked";
            reasons.push("markers".into());
        } else if s(&region["state"]) == "malformed" {
            status = "malformed";
            reasons.push("markers".into());
        } else {
            let mut missing = Vec::new();
            if s(&region["gnb"]["state"]) != "ok" {
                missing.push("gnb-marker-missing");
            }
            if links_shared_drawer_css(&html) && s(&region["drawer"]["state"]) != "ok" {
                missing.push("drawer-marker-missing");
            }
            if !missing.is_empty() {
                status = "partial";
                reasons.push("markers".into());
                reasons.extend(missing.into_iter().map(Value::from));
            } else {
                status = if apply_all(&html, file)?.as_deref() == Some(&html) {
                    "in-sync"
                } else {
                    "drift"
                };
                if status == "drift" {
                    reasons.push("sync".into());
                }
            }
        }
        let semantic_ok = reasons.iter().all(|r| NON_SEMANTIC.contains(&s(r)));
        pages.push(json!({"file":file,"status":status,"reasons":reasons,"semanticOk":semantic_ok,"details":inspected["details"]}));
    }
    let mut exempt = Vec::new();
    for file in definition()["NAV_EXEMPT"]
        .as_object()
        .expect("exempt map")
        .keys()
    {
        let abs = root.join(file);
        if abs.exists() && has_gnb_markup(&js::read(&abs)?) {
            exempt.push(file.clone());
        }
    }
    Ok(json!({"pages":pages,"exemptWithGnb":exempt}))
}
pub fn summarize(result: &Value) -> Value {
    let pages = list(&result["pages"]);
    let not_in_sync = pages
        .iter()
        .filter(|p| s(&p["status"]) != "in-sync")
        .cloned()
        .collect::<Vec<_>>();
    let semantic_bad = pages
        .iter()
        .filter(|p| !js::truthy(&p["semanticOk"]))
        .cloned()
        .collect::<Vec<_>>();
    let mut counts = Map::new();
    for p in pages {
        for r in list(&p["reasons"]) {
            let key = js::string(r);
            let count = counts.get(&key).and_then(Value::as_u64).unwrap_or_default() + 1;
            counts.insert(key, count.into());
        }
    }
    json!({"total":pages.len(),"inSync":pages.len()-not_in_sync.len(),"notInSync":not_in_sync,"semanticBad":semantic_bad,"reasonCounts":counts})
}
fn reason_label(reason: &str) -> &str {
    match reason {
        "nav-landmark" => "1차 nav 랜드마크(개수·중첩)",
        "aria-label" => "GNB aria-label",
        "labels" => "탭 라벨·순서",
        "hrefs" => "탭 href",
        "aria-current" => "aria-current",
        "active-class" => ".active ⇔ aria-current",
        "logo" => "로고 링크",
        "subnav" => "2차 탭 없음",
        "mobile-menu" => "모바일 메뉴 라벨",
        "markers" => "마커 구간 없음",
        "gnb-marker-missing" => "gnb 마커 없음",
        "drawer-marker-missing" => "드로어 마커 없음",
        "sync" => "마커 구간이 생성 결과와 다름",
        "missing-file" => "파일 없음",
        _ => reason,
    }
}
pub fn format_check_report(result: &Value) -> String {
    let sum = summarize(result);
    let total = sum["total"].as_u64().unwrap_or_default();
    let semantic = list(&sum["semanticBad"]);
    let not_sync = list(&sum["notInSync"]);
    let extra = list(&result["exemptWithGnb"]);
    let mut lines = vec![
        format!(
            "GNB 정의 대조 (--check) — 정의: shared/nav-definition.js v{}",
            s(&definition()["version"])
        ),
        format!(
            "대상 {total}개 페이지 (PAGE_MAP). 면제 {}개는 대상 아님.",
            definition()["NAV_EXEMPT"]
                .as_object()
                .map(Map::len)
                .unwrap_or_default()
        ),
        String::new(),
    ];
    for page in list(&result["pages"]) {
        let mark = if s(&page["status"]) == "in-sync" {
            "OK  "
        } else if js::truthy(&page["semanticOk"]) {
            "마커"
        } else {
            "어긋남"
        };
        let why = list(&page["reasons"])
            .iter()
            .map(|r| reason_label(s(r)))
            .collect::<Vec<_>>()
            .join(", ");
        lines.push(format!(
            "  [{mark}] {}{}",
            s(&page["file"]),
            if why.is_empty() {
                String::new()
            } else {
                format!("  ← {why}")
            }
        ));
    }
    lines.extend([String::new(),"요약".into(),format!("  정의와 의미가 어긋난 페이지: {}/{total} (라벨·href·aria·로고·2차 탭·모바일 메뉴 기준)",semantic.len()),format!("  동기화 미완료(마커+바이트 동일이 아닌) 페이지: {}/{total}",not_sync.len()),format!("  동기화 완료: {}/{total}",sum["inSync"]),format!("  GNB 보유 전체(면제지만 GNB 마크업이 남은 {}개 포함): {}개 중 {}개가 정의와 어긋남",extra.len(),total+extra.len()as u64,semantic.len()+extra.len()),String::new(),"불일치 사유별 페이지 수".into()]);
    if let Some(counts) = sum["reasonCounts"].as_object() {
        let mut entries = counts.iter().collect::<Vec<_>>();
        entries.sort_by_key(|a| std::cmp::Reverse(a.1.as_u64()));
        for (reason, count) in entries {
            lines.push(format!(
                "  {:>3}  {}",
                count.to_string(),
                reason_label(reason)
            ));
        }
    }
    lines.push(String::new());
    lines.push(format!("어긋난 페이지 목록 ({})", semantic.len()));
    lines.extend(semantic.iter().map(|p| format!("  - {}", s(&p["file"]))));
    if !extra.is_empty() {
        lines.push(String::new());
        lines.push(format!(
            "참고: 면제 목록에 있으나 GNB 마크업을 가진 파일 ({})",
            extra.len()
        ));
        for file in extra {
            lines.push(format!(
                "  - {}  ({})",
                s(file),
                s(&definition()["NAV_EXEMPT"][s(file)])
            ));
        }
    }
    lines.join("\n")
}
pub fn plan_sync(root: &Path) -> Result<Value, String> {
    let mut plan = Vec::new();
    for file in definition()["PAGE_MAP"]
        .as_object()
        .expect("page map")
        .keys()
    {
        let abs = root.join(file);
        if !abs.exists() {
            plan.push(json!({"file":file,"action":"missing"}));
            continue;
        }
        let html = js::read(&abs)?;
        let markers = read_all_markers(&html)?;
        if s(&markers["state"]) == "none" {
            plan.push(json!({"file":file,"action":"skip-no-markers"}));
            continue;
        }
        if s(&markers["state"]) == "malformed" {
            plan.push(json!({"file":file,"action":"skip-malformed"}));
            continue;
        }
        let next = apply_all(&html, file)?;
        plan.push(json!({"file":file,"action":if next.as_deref()==Some(&html){"up-to-date"}else{"update"},"next":next}));
    }
    Ok(Value::Array(plan))
}
pub fn write_plan(root: &Path, plan: &Value) -> Result<Vec<String>, String> {
    let mut written = Vec::new();
    for item in list(plan) {
        if s(&item["action"]) != "update" {
            continue;
        }
        let file = s(&item["file"]);
        let text = js::required_string(item.get("next"), "item", "next")?;
        js::write(&root.join(file), text)?;
        written.push(file.into());
    }
    Ok(written)
}
fn action_label(action: &str) -> &str {
    match action {
        "update" => "갱신 예정",
        "up-to-date" => "최신",
        "skip-no-markers" => "건너뜀(마커 없음)",
        "skip-malformed" => "건너뜀(마커 깨짐)",
        "missing" => "파일 없음",
        _ => action,
    }
}
pub fn parse_args(args: &[String], root: &Path) -> Value {
    let mut mode: Option<String> = None;
    let mut target = js::resolve(root, "").display().to_string();
    let mut print: Option<String> = None;
    let mut print_kind = "gnb";
    let mut print_flag: Option<String> = None;
    let mut json = false;
    let mut help = false;
    let mut errors = Vec::new();
    let mut i = 0;
    fn set_mode(mode: &mut Option<String>, next: &str, errors: &mut Vec<String>) {
        if let Some(previous) = mode.as_deref()
            && previous != next
        {
            errors.push(format!(
                "모드는 하나만 지정할 수 있습니다: --{previous} 와 --{next}"
            ));
        }
        *mode = Some(next.into());
    }
    while i < args.len() {
        let arg = args[i].as_str();
        match arg {
            "--dry-run" => set_mode(&mut mode, "dry-run", &mut errors),
            "--check" => set_mode(&mut mode, "check", &mut errors),
            "--write" => set_mode(&mut mode, "write", &mut errors),
            "--json" => json = true,
            "--help" | "-h" => help = true,
            "--root" | "--print" | "--print-drawer" => {
                i += 1;
                let value = args.get(i).filter(|s| !s.is_empty());
                if let Some(value) = value {
                    if arg == "--root" {
                        target = js::resolve(root, value).display().to_string();
                    } else {
                        if let Some(flag) = print_flag.as_deref()
                            && flag != arg
                        {
                            errors
                                .push(format!("모드는 하나만 지정할 수 있습니다: {flag} 와 {arg}"));
                        }
                        print_flag = Some(arg.into());
                        set_mode(&mut mode, "print", &mut errors);
                        print = Some(value.clone());
                        print_kind = if arg == "--print-drawer" {
                            "drawer"
                        } else {
                            "gnb"
                        };
                    }
                } else {
                    errors.push(if arg == "--root" {
                        format!("{arg} 에 경로가 필요합니다")
                    } else {
                        format!("{arg} 에 파일 경로가 필요합니다")
                    });
                }
            }
            _ => errors.push(format!("알 수 없는 옵션: {arg}")),
        }
        i += 1;
    }
    json!({"mode":mode,"root":target,"json":json,"print":print,"printKind":print_kind,"help":help,"errors":errors})
}
pub fn run(args: &[String], root: &Path) -> Result<(String, String, i32), String> {
    let opts = parse_args(args, root);
    let mut lines = Vec::<String>::new();
    if js::truthy(&opts["help"]) {
        return Ok((format!("{USAGE}\n"), String::new(), 0));
    }
    if !list(&opts["errors"]).is_empty() {
        for error in list(&opts["errors"]) {
            lines.push(format!("오류: {}", s(error)));
        }
        lines.push(USAGE.into());
        return Ok((lines.join("\n") + "\n", String::new(), 2));
    }
    let mode = if opts["mode"].is_null() {
        "dry-run"
    } else {
        s(&opts["mode"])
    };
    let target = Path::new(s(&opts["root"]));
    if mode == "print" {
        let file = trim_file(s(&opts["print"]));
        let kind = s(&opts["printKind"]);
        let fragment = if kind == "drawer" {
            render_drawer_fragment(file)
        } else {
            render_fragment(file)
        };
        let Some(fragment) = fragment else {
            return Ok((
                format!(
                    "오류: 분류되지 않았거나 면제된 파일입니다: {}\n",
                    s(&opts["print"])
                ),
                String::new(),
                2,
            ));
        };
        let (start, end) = marker(kind).expect("parsed marker kind");
        return Ok((
            format!("{start}\n{}\n{end}\n", fragment.join("\n")),
            String::new(),
            0,
        ));
    }
    let code = if mode == "check" {
        let result = check_all(target)?;
        let summary = summarize(&result);
        if js::truthy(&opts["json"]) {
            let report = json!({"total":summary["total"],"inSync":summary["inSync"],"semanticMismatch":list(&summary["semanticBad"]).iter().map(|p|p["file"].clone()).collect::<Vec<_>>(),"notInSync":list(&summary["notInSync"]).iter().map(|p|p["file"].clone()).collect::<Vec<_>>(),"reasonCounts":summary["reasonCounts"],"exemptWithGnb":result["exemptWithGnb"],"pages":list(&result["pages"]).iter().map(|p|json!({"file":p["file"],"status":p["status"],"reasons":p["reasons"]})).collect::<Vec<_>>()});
            lines.push(serde_json::to_string_pretty(&report).map_err(|e| e.to_string())?);
        } else {
            lines.push(format_check_report(&result));
        }
        if list(&summary["notInSync"]).is_empty() {
            0
        } else {
            1
        }
    } else {
        let plan = plan_sync(target)?;
        if mode == "write" {
            let written = write_plan(target, &plan)?;
            lines.extend(
                list(&plan)
                    .iter()
                    .map(|p| format!("  [{}] {}", action_label(s(&p["action"])), s(&p["file"]))),
            );
            lines.push(String::new());
            lines.push(format!(
                "쓴 파일 {}개{}",
                written.len(),
                if written.is_empty() {
                    String::new()
                } else {
                    format!(": {}", written.join(", "))
                }
            ));
        } else {
            let mut counts = Map::new();
            for p in list(&plan) {
                let action = s(&p["action"]);
                lines.push(format!("  [{}] {}", action_label(action), s(&p["file"])));
                let count = counts
                    .get(action)
                    .and_then(Value::as_u64)
                    .unwrap_or_default()
                    + 1;
                counts.insert(action.into(), count.into());
            }
            lines.push(String::new());
            lines.push(format!(
                "dry-run 요약: {}",
                counts
                    .iter()
                    .map(|(action, count)| format!("{} {}", action_label(action), count))
                    .collect::<Vec<_>>()
                    .join(", ")
            ));
            lines.push("아무 파일도 쓰지 않았습니다. 실제 쓰기는 --write 로만 가능합니다.".into());
        }
        0
    };
    Ok((lines.join("\n") + "\n", String::new(), code))
}

/// Dynamic API adapter used by the characterization bridge; normal CLI callers use run_tool.
pub fn api(name: &str, args: &[Value], root: &Path) -> Result<Value, String> {
    let arg = |i| args.get(i);
    let text = |i, b, m| js::required_string(arg(i), b, m);
    match name {
        "renderFragment" => Ok(json!(render_fragment(
            &arg(0).map(js::string).unwrap_or_else(|| "undefined".into())
        ))),
        "renderDrawerFragment" => Ok(json!(render_drawer_fragment(
            &arg(0).map(js::string).unwrap_or_else(|| "undefined".into())
        ))),
        "readMarkerRegion" => {
            let kind = arg(1)
                .filter(|v| js::truthy(v))
                .map(js::string)
                .unwrap_or_else(|| "gnb".into());
            read_marker_region(text(0, "html", "split")?, &kind)
        }
        "readAllMarkers" => read_all_markers(text(0, "html", "split")?),
        "applyFragment" => Ok(json!(apply_fragment(
            text(0, "html", "split")?,
            &arg(1).map(js::string).unwrap_or_else(|| "undefined".into())
        )?)),
        "applyDrawerFragment" => Ok(json!(apply_drawer_fragment(
            text(0, "html", "split")?,
            &arg(1).map(js::string).unwrap_or_else(|| "undefined".into())
        )?)),
        "applyAll" => Ok(json!(apply_all(
            text(0, "html", "split")?,
            &arg(1).map(js::string).unwrap_or_else(|| "undefined".into())
        )?)),
        "inspectPage" => Ok(inspect_page(
            text(0, "html", "match")?,
            text(1, "file", "split")?,
            root,
        )),
        "resolveHref" => Ok(json!(resolve_href(
            text(0, "file", "startsWith")?,
            text(1, "href", "startsWith")?
        ))),
        "extractPrimaryLinks" => Ok(extract_primary_links(
            &arg(0).map(js::string).unwrap_or_else(|| "undefined".into()),
            &arg(1).map(js::string).unwrap_or_else(|| "undefined".into()),
        )),
        "cssHidesGnbNavOnMobile" => {
            Ok(css_hides_gnb_nav_on_mobile(text(0, "css", "replace")?).into())
        }
        "gnbNavHidingOnMobile" => Ok(json!(gnb_nav_hiding_on_mobile(text(0, "css", "replace")?))),
        "hasGnbMarkup" => Ok(has_gnb_markup(
            &arg(0).map(js::string).unwrap_or_else(|| "undefined".into()),
        )
        .into()),
        "linksSharedDrawerCss" => Ok(links_shared_drawer_css(
            &arg(0).map(js::string).unwrap_or_else(|| "undefined".into()),
        )
        .into()),
        "checkAll" => check_all(root),
        "planSync" => plan_sync(root),
        "writePlan" => Ok(json!(write_plan(root, arg(0).unwrap_or(&Value::Null))?)),
        "summarize" => Ok(summarize(arg(0).unwrap_or(&Value::Null))),
        "formatCheckReport" => Ok(format_check_report(arg(0).unwrap_or(&Value::Null)).into()),
        "parseArgs" => {
            let values = arg(0).and_then(Value::as_array).ok_or_else(|| {
                if arg(0).is_some_and(Value::is_null) {
                    "TypeError: Cannot read properties of null (reading 'length')".to_owned()
                } else {
                    "TypeError: Cannot read properties of undefined (reading 'length')".to_owned()
                }
            })?;
            Ok(parse_args(
                &values.iter().map(js::string).collect::<Vec<_>>(),
                root,
            ))
        }
        _ => Err(format!("unknown navigation function: {name}")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn markers_use_utf16_offsets_and_do_not_accept_overlap() {
        let html = "한국😀\n  <!-- gnb:start -->old<!-- gnb:end -->";
        let region = read_marker_region(html, "gnb").unwrap();
        assert_eq!(region["index"], 5);
        assert_eq!(region["indent"], "  ");
        assert_eq!(read_all_markers("<!-- gnb:start -->\n<!-- drawer-nav:start -->\n<!-- gnb:end -->\n<!-- drawer-nav:end -->").unwrap()["state"],"malformed");
    }
    #[test]
    fn replacement_is_literal_and_preserves_outer_bytes() {
        let html = "한국😀\n\t<!-- gnb:start -->$&<!-- gnb:end -->\r\n끝";
        let next = apply_fragment(html, "lint.html").unwrap().unwrap();
        assert!(next.starts_with("한국😀\n\t<!-- gnb:start -->\n\t<nav"));
        assert!(next.ends_with("<!-- gnb:end -->\r\n끝"));
        assert_eq!(
            apply_fragment(&next, "lint.html").unwrap().as_deref(),
            Some(next.as_str())
        );
    }
    #[test]
    fn css_hiding_detects_multiple_kinds_in_discovery_order() {
        assert_eq!(
            gnb_nav_hiding_on_mobile(
                "@media(max-width:768px){.gnb-nav{visibility:hidden;display:none}.x>.gnb-nav{width:0;overflow:hidden}}"
            ),
            vec!["display", "visibility", "width"]
        );
        assert!(!css_hides_gnb_nav_on_mobile(
            "@media(max-width:７６８px){.gnb-nav{display:none}}"
        ));
        assert!(!css_hides_gnb_nav_on_mobile(
            "@media(max-width:768px){.gnb-nav:hover{display:none}}"
        ));
    }
    #[test]
    fn href_resolution_preserves_fragment_and_absolute_dot_segments() {
        assert_eq!(
            resolve_href("a/b/index.html", "../../dictionary/index.html?x=😀#한국"),
            Some("/dictionary#한국".into())
        );
        assert_eq!(
            resolve_href("index.html", "/a/../lint.html"),
            Some("/a/../lint".into())
        );
        assert_eq!(resolve_href("index.html", "https://x.test"), None);
    }
    #[test]
    fn help_wins_and_print_flags_keep_conflict_order() {
        let root = Path::new("/fixture");
        let opts = parse_args(
            &[
                "--print".into(),
                "lint.html".into(),
                "--print-drawer".into(),
                "lint.html".into(),
                "--check".into(),
            ],
            root,
        );
        assert_eq!(
            opts["errors"][0],
            "모드는 하나만 지정할 수 있습니다: --print 와 --print-drawer"
        );
        assert_eq!(
            opts["errors"][1],
            "모드는 하나만 지정할 수 있습니다: --print 와 --check"
        );
        assert_eq!(run(&["--bad".into(), "--help".into()], root).unwrap().2, 0);
    }
}
