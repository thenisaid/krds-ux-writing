use crate::text as t;
use crate::{core as c, dom as d};
use js_sys::{Array, JsString, Object};
use serde_json::{Value, json};
use std::{cell::RefCell, rc::Rc};
use wasm_bindgen::{JsCast, JsValue};
use wasm_bindgen_futures::JsFuture;
use web_sys::{AbortController, KeyboardEvent, TextDecoder};

const REQUIRED: &[&str] = &[
    "themeToggle",
    "inputText",
    "sampleBtn",
    "clearBtn",
    "scoreSection",
    "highlightCard",
    "issuesCard",
    "improvedCard",
    "highlightedText",
    "issuesList",
    "issuesTitle",
    "lintBtn",
    "copyBtn",
    "downloadBtn",
    "shareLinkBtn",
    "improvedText",
    "copyImprovedBtn",
    "historyCard",
    "historyList",
    "clearHistoryBtn",
    "cliBanner",
    "cliBannerClose",
    "copyCliBtn",
    "charCount",
    "toast",
];
const SAMPLE: &str = "귀하의 소득 및 재산 현황을 검토한 결과, 지원 대상에 해당되지 않음을 알려드립니다.\nERROR 4023: 인증 실패. 다시 시도해 주세요.\n더욱 빠르게, 간편하게, 안전하게 처리되시겠습니다!!!\n해당 파일이 업로드되어지다. 잠시 후 다시 시도해 주세요.\n수급권자는 소명자료를 첨부하여 제출하시기 바랍니다.\n귀책사유가 없는 경우 변상금 부과가 면제됩니다.";
const COPY_RESET: &str = "<svg width=\"13\" height=\"13\" viewBox=\"0 0 24 24\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"2\" stroke-linecap=\"round\" aria-hidden=\"true\" style=\"vertical-align:-2px;margin-right:4px;\"><rect x=\"9\" y=\"2\" width=\"13\" height=\"13\" rx=\"2\"/><path d=\"M5 15H4a2 2 0 0 1-2-2V4a2 2 0 0 1 2-2h9a2 2 0 0 1 2 2v1\"/></svg>결과 복사";
const EMPTY: &str = "<div class=\"empty-state\"><div class=\"empty-icon\" aria-hidden=\"true\"><svg viewBox=\"0 0 48 48\" fill=\"none\" xmlns=\"http://www.w3.org/2000/svg\"><rect x=\"8\" y=\"4\" width=\"32\" height=\"40\" rx=\"4\" stroke=\"currentColor\" stroke-width=\"2.5\"/><path d=\"M16 14h16M16 22h16M16 30h10\" stroke=\"currentColor\" stroke-width=\"2.5\" stroke-linecap=\"round\"/><circle cx=\"38\" cy=\"38\" r=\"8\" fill=\"var(--accent)\"/><path d=\"M35 38l2 2 4-4\" stroke=\"white\" stroke-width=\"2\" stroke-linecap=\"round\" stroke-linejoin=\"round\"/></svg></div><div class=\"empty-title\">텍스트를 입력하고 검사해 주세요</div><div class=\"empty-desc\">품질 점수와 이슈 목록이 여기에 표시됩니다</div></div>";
#[derive(Default)]
struct State {
    last: Option<Value>,
    dirty: bool,
    opts: Value,
    filter: String,
    exceptions: Vec<Value>,
    share_consent: bool,
    ai_consent: bool,
    ai_abort: Option<AbortController>,
    toast_action: u64,
    toast_timer: Option<i32>,
}
type App = Rc<RefCell<State>>;
fn reset(app: &App) -> d::Result {
    app.borrow_mut().last = None;
    d::set_html("scoreSection", EMPTY);
    for id in ["highlightCard", "issuesCard", "improvedCard", "cliBanner"] {
        d::display(id, "none")?;
    }
    d::set_html("highlightedText", "");
    d::set_html("issuesList", "");
    d::set_text("issuesTitle", "이슈 목록");
    d::set_text("improvedText", "");
    app.borrow_mut().filter = "all".into();
    for tab in d::all(".filter-tab") {
        let all = tab.get_attribute("data-filter").as_deref() == Some("all");
        tab.class_list().toggle_with_force("active", all)?;
        tab.set_attribute("aria-pressed", if all { "true" } else { "false" })?;
    }
    update_share(app)
}
fn invalidate(app: &App) -> d::Result {
    if app.borrow().last.is_none() {
        return update_share(app);
    }
    app.borrow_mut().dirty = true;
    reset(app)
}
fn effective(state: &State) -> Vec<Value> {
    state.last.as_ref().map_or_else(Vec::new, |r| {
        c::effective_issues(c::issues(r), &state.exceptions)
    })
}
fn score(app: &App, result: &Value) {
    let s = c::number(result.get("score"));
    let circumference = 2.0 * std::f64::consts::PI * 42.0;
    let offset = circumference * (1.0 - s / 100.0);
    let (class, desc, color) = if s >= 80.0 {
        ("score-good", "좋음", "var(--color-success-50)")
    } else if s >= 50.0 {
        ("score-warning", "개선 필요", "var(--color-warning-50)")
    } else {
        ("score-danger", "주의 필요", "var(--color-danger-50)")
    };
    let visible = c::effective_issues(c::issues(result), &app.borrow().exceptions);
    let exempt = c::issues(result).len() - visible.len();
    let original = &result["summary"];
    let excluded: Vec<_> = c::issues(result)
        .iter()
        .filter(|i| {
            app.borrow()
                .exceptions
                .iter()
                .any(|e| e.get("term") == i.get("match"))
        })
        .cloned()
        .collect();
    let counts = c::summary(&excluded);
    let mut html = format!(
        "<div class=\"score-ring\" aria-label=\"품질 점수 {s}점\"><svg width=\"100\" height=\"100\" viewBox=\"0 0 100 100\"><circle class=\"track\" cx=\"50\" cy=\"50\" r=\"42\" stroke-dasharray=\"{circumference}\" stroke-dashoffset=\"0\"/><circle class=\"fill {class}\" cx=\"50\" cy=\"50\" r=\"42\" stroke-dasharray=\"{circumference}\" stroke-dashoffset=\"{offset}\"/></svg><div class=\"score-num\">{s}</div></div><div class=\"score-label\">/100점</div><div class=\"score-desc\" style=\"color:{color}\">{desc}</div><div class=\"stat-row\">"
    );
    for (sev, key, label) in [
        ("error", "errors", "오류"),
        ("warning", "warnings", "경고"),
        ("info", "infos", "안내"),
    ] {
        let n = c::number(original.get(key)) - c::number(counts.get(key));
        html.push_str(&format!("<div class=\"stat-badge stat-{sev}\"><div class=\"num\">{n}</div><div class=\"lbl\">{label}</div></div>"));
    }
    html.push_str("</div>");
    if exempt > 0 {
        html.push_str(&format!("<div style=\"font-size:12px; color:var(--text-muted); margin-top:8px;\">기관 승인 예외 {exempt}건 제외 · 위 품질 점수는 예외 적용 전 기준입니다</div>"));
    }
    d::set_html("scoreSection", &html);
}
fn filtered_issues(app: &App, all: &[Value]) {
    let state = app.borrow();
    let mut html = Vec::new();
    for issue in all
        .iter()
        .filter(|i| state.filter == "all" || c::text(i, "severity") == state.filter)
    {
        let exception = state
            .exceptions
            .iter()
            .rev()
            .find(|e| e.get("term") == issue.get("match"));
        let sev = c::text(issue, "severity");
        let matched = t::field(issue, "match");
        let label = if exception.is_some() {
            "기관 승인 예외"
        } else {
            match sev {
                "error" => "오류",
                "warning" => "경고",
                "info" => "안내",
                s => s,
            }
        };
        let suggestion = if let Some(e) = exception {
            t::format(
                "승인 근거: {} ({} · {}, 재검토일 {})",
                &["rationale", "agencyName", "approver", "reviewDate"]
                    .map(|key| t::escape(&t::field(e, key), true, false, false)),
            )
        } else {
            t::escape(&t::field(issue, "suggestion"), true, false, false)
        };
        let message = t::remove_first(
            &t::field(issue, "message"),
            &t::format("\"{}\"", std::slice::from_ref(&matched)),
        );
        html.extend(t::format("<div class=\"issue-item sev-{}{}\" role=\"listitem\"><div class=\"issue-row1\"><span class=\"issue-sev\">{}</span><span class=\"issue-cat\">{}</span><span class=\"issue-pos\">{}줄 {}열</span></div><div class=\"issue-msg\">{}<span class=\"issue-match\">{}</span></div><div class=\"issue-suggest\">{}</div></div>",&[
            t::units(sev),t::units(if exception.is_some(){" issue-exempt"}else{""}), t::escape(&t::units(label),true,false,false),
            t::escape(&t::field(issue,"category"),true,false,false),t::string(&issue["line"]),t::string(&issue["col"]),
            t::escape(&message,true,false,false),t::escape(&matched,true,false,false),suggestion,
        ]));
    }
    if html.is_empty() {
        html = t::units(
            "<div class=\"empty-state\"><div class=\"empty-desc\">선택한 필터에 이슈가 없습니다.</div></div>",
        );
    }
    d::set_html_units("issuesList", &html);
}
fn render_issues(app: &App, all: &[Value]) -> d::Result {
    d::display("issuesCard", "block")?;
    if all.is_empty() {
        d::set_html(
            "issuesList",
            "<div class=\"empty-state empty-success\"><div class=\"empty-icon\" aria-hidden=\"true\"><svg width=\"48\" height=\"48\" viewBox=\"0 0 48 48\" fill=\"none\"><circle cx=\"24\" cy=\"24\" r=\"22\" stroke=\"var(--color-success-50,#228738)\" stroke-width=\"2.5\"/><path d=\"M14 25l8 8 14-16\" stroke=\"var(--color-success-50,#228738)\" stroke-width=\"3\" stroke-linecap=\"round\" stroke-linejoin=\"round\"/></svg></div><div class=\"empty-title\">이슈가 없습니다!</div><div class=\"empty-desc\">KRDS UX 라이팅 가이드라인을 준수하고 있습니다.</div></div>",
        );
        d::set_text("issuesTitle", "이슈 없음");
        return Ok(());
    }
    let effective = c::effective_issues(all, &app.borrow().exceptions);
    let exempt = all.len() - effective.len();
    d::set_text(
        "issuesTitle",
        &format!(
            "이슈 목록 ({}건){}",
            effective.len(),
            if exempt > 0 {
                format!(" · 기관 승인 예외 {exempt}건 제외")
            } else {
                String::new()
            }
        ),
    );
    filtered_issues(app, all);
    Ok(())
}
fn improved(source: &[u16], all: &[Value]) -> d::Result {
    let (text, shown) = t::improve(source, all);
    d::display("improvedCard", if shown { "block" } else { "none" })?;
    if shown {
        d::set_text_units("improvedText", &text);
    }
    Ok(())
}
fn reserve_toast(app: &App) -> u64 {
    let mut state = app.borrow_mut();
    state.toast_action += 1;
    state.toast_action
}
fn toast(app: &App, message: &str, action: Option<u64>) -> d::Result {
    let action = action.unwrap_or_else(|| reserve_toast(app));
    if app.borrow().toast_action != action {
        return Ok(());
    }
    d::set_text("toast", message);
    d::class("toast", "show", true)?;
    d::cancel_timer(app.borrow_mut().toast_timer.take());
    let app2 = app.clone();
    let id = d::timeout(2000, move || {
        if app2.borrow().toast_action == action {
            d::class("toast", "show", false)?;
        }
        Ok(())
    })?;
    app.borrow_mut().toast_timer = Some(id);
    Ok(())
}
fn copy_toast(app: &App, text: String, ok: &str, error: &str) {
    copy_toast_js(app, JsValue::from_str(&text), ok, error);
}
fn copy_toast_js(app: &App, text: JsValue, ok: &str, error: &str) {
    let action = reserve_toast(app);
    let app = app.clone();
    let ok = ok.to_owned();
    let error = error.to_owned();
    wasm_bindgen_futures::spawn_local(async move {
        let copied = d::copy_js(&text).await;
        let _ = toast(&app, if copied { &ok } else { &error }, Some(action));
    });
}
fn update_share(app: &App) -> d::Result {
    let state = app.borrow();
    let size = t::trim(&d::value_units("inputText")).len();
    let (disabled, title) = if state.last.is_none() {
        (
            true,
            if state.dirty {
                "텍스트가 변경되었습니다. 다시 검사해 주세요"
            } else {
                "먼저 검사를 실행해 주세요"
            },
        )
    } else if size > 500 {
        (
            true,
            "텍스트가 500자를 초과하면 URL 공유를 사용할 수 없습니다",
        )
    } else {
        (false, "")
    };
    d::disabled("shareLinkBtn", disabled)?;
    d::attr("shareLinkBtn", "title", title)
}
fn update_ai(app: &App) -> d::Result {
    d::disabled("aiSuggestBtn", effective(&app.borrow()).is_empty())
}
fn numeric_property(e: &JsValue, key: &str) -> f64 {
    let v = d::property(e, key);
    if v.is_undefined() {
        return f64::NAN;
    }
    if let Some(n) = v.as_f64() {
        return n;
    }
    if v.is_null() {
        return 0.0;
    }
    if let Some(b) = v.as_bool() {
        return if b { 1.0 } else { 0.0 };
    }
    if let Some(s) = v.as_string() {
        return c::number(Some(&json!(s)));
    }
    if let Ok(s) = js_sys::JSON::stringify(&v)
        && let Some(s) = s.as_string()
        && let Ok(v) = serde_json::from_str(&s)
    {
        return c::number(Some(&v));
    }
    f64::NAN
}
fn read_history() -> Vec<JsValue> {
    let Some(saved) = d::storage_get("krds-lint-history") else {
        return Vec::new();
    };
    let Ok(parsed) = js_sys::JSON::parse(&saved) else {
        return Vec::new();
    };
    if !Array::is_array(&parsed) {
        return Vec::new();
    }
    let list = Array::from(&parsed);
    let now = js_sys::Date::now();
    let mut dirty = false;
    let mut entries = Vec::new();
    for e in list.iter() {
        if e.is_null() || !e.is_object() {
            dirty = true;
            continue;
        }
        let full = d::property(&e, "fullText");
        let full = if full.is_string() {
            full
        } else {
            d::property(&e, "text")
        };
        if !full.is_string() || JsString::from(full.clone()).length() == 0 {
            dirty = true;
            continue;
        }
        let mut saved_at = numeric_property(&e, "savedAt");
        if !saved_at.is_finite() {
            saved_at = now;
            dirty = true;
        }
        if now - saved_at > c::HISTORY_TTL_MS {
            dirty = true;
            continue;
        }
        let preview = d::property(&e, "text");
        let preview = if preview.is_string() && JsString::from(preview.clone()).length() > 0 {
            preview
        } else {
            JsString::from(full.clone()).slice(0, 80).into()
        };
        let date = d::property(&e, "date");
        let date = if date.is_string() {
            date
        } else {
            JsValue::from_str("")
        };
        let item = Object::new();
        let score = numeric_property(&e, "score");
        let count = numeric_property(&e, "issueCount");
        for (key, value) in [
            ("date", date),
            ("savedAt", JsValue::from_f64(saved_at)),
            (
                "score",
                JsValue::from_f64(if score.is_finite() { score } else { 0.0 }),
            ),
            ("text", preview),
            ("fullText", full),
            (
                "issueCount",
                JsValue::from_f64(if count.is_finite() { count } else { 0.0 }),
            ),
        ] {
            let _ = d::set(item.as_ref(), key, &value);
        }
        entries.push(item.into());
    }
    entries.truncate(5);
    if dirty {
        write_history(&entries);
    }
    entries
}
fn write_history(entries: &[JsValue]) {
    let array = Array::new();
    for e in entries {
        array.push(e);
    }
    if let Ok(s) = js_sys::JSON::stringify(&array)
        && let Some(s) = s.as_string()
    {
        d::storage_set("krds-lint-history", &s);
    }
}
fn save_history(text: &[u16], score: &Value, count: usize) {
    let mut history = read_history();
    let item = Object::new();
    for (key, value) in [
        ("date", JsValue::from_str(&d::date())),
        ("savedAt", JsValue::from_f64(js_sys::Date::now())),
        ("score", JsValue::from_f64(c::number(Some(score)))),
        (
            "text",
            JsString::from(d::js_string(text)).slice(0, 80).into(),
        ),
        ("fullText", d::js_string(text)),
        ("issueCount", JsValue::from_f64(count as f64)),
    ] {
        let _ = d::set(item.as_ref(), key, &value);
    }
    history.insert(0, item.into());
    history.truncate(5);
    write_history(&history);
}
fn render_history() -> d::Result {
    let history = read_history();
    d::display(
        "historyCard",
        if history.is_empty() { "none" } else { "block" },
    )?;
    if history.is_empty() {
        return Ok(());
    }
    let list = d::get("historyList")?;
    d::clear(&list);
    for (idx, item) in history.iter().enumerate() {
        let score = numeric_property(item, "score");
        let color = if score >= 80.0 {
            "var(--color-success-50)"
        } else if score >= 50.0 {
            "var(--color-warning-50)"
        } else {
            "var(--color-danger-50)"
        };
        let button = d::append(&list, "button", "", "")?;
        button.set_attribute("data-idx", &idx.to_string())?;
        button.set_attribute("style","text-align:left; width:100%; background:var(--color-surface-sub); border:1px solid var(--color-border); border-radius:8px; padding:10px 14px; cursor:pointer; display:flex; justify-content:space-between; align-items:center;")?;
        let body = d::append(&button, "div", "", "")?;
        let date = d::property(item, "date").as_string().unwrap_or_default();
        let count = numeric_property(item, "issueCount");
        let header = d::append(&body, "div", "", &format!("{date} · 이슈 {count}개"))?;
        header.set_attribute("style", "font-size:12px; color:var(--color-text-sub);")?;
        let preview = d::append(&body, "div", "", "")?;
        preview.set_attribute(
            "style",
            "font-size:13px; color:var(--color-text); margin-top:2px;",
        )?;
        let value = d::property(item, "text");
        let value = if JsString::from(value.clone()).length() >= 80 {
            let parts = Array::new();
            parts.push(&value);
            parts.push(&JsValue::from_str("…"));
            parts.join("").into()
        } else {
            value
        };
        d::set(preview.as_ref(), "textContent", &value)?;
        let score_el = d::append(&button, "span", "", &score.to_string())?;
        score_el.set_attribute(
            "style",
            &format!("font-weight:700; color:{color}; font-size:16px; margin-left:12px;"),
        )?;
    }
    Ok(())
}
fn run(app: &App, text: &[u16], show_toast: bool) -> d::Result {
    let result = match crate::engine::lint_units(text, Some(&app.borrow().opts)) {
        Ok(result) => result,
        Err(_) => {
            app.borrow_mut().dirty = false;
            reset(app)?;
            if show_toast {
                toast(
                    app,
                    "❌ 검사 중 오류가 발생했습니다. 다시 시도해 주세요",
                    None,
                )?;
            }
            return Ok(());
        }
    };
    {
        let mut state = app.borrow_mut();
        state.last = Some(result.clone());
        state.dirty = false;
    }
    score(app, &result);
    d::display(
        "highlightCard",
        if c::issues(&result).is_empty() {
            "none"
        } else {
            "block"
        },
    )?;
    if !c::issues(&result).is_empty() {
        d::set_html_units("highlightedText", &t::highlighted(text, c::issues(&result)));
    }
    render_issues(app, c::issues(&result))?;
    improved(text, &effective(&app.borrow()))?;
    save_history(text, &result["score"], c::issues(&result).len());
    render_history()?;
    d::display(
        "cliBanner",
        if c::number(result.get("score")) < 60.0 || text.len() > 300 {
            "block"
        } else {
            "none"
        },
    )?;
    update_share(app)?;
    update_ai(app)?;
    d::display("aiSuggestCard", "none")
}
fn rulepack_status(result: &Value) -> d::Result {
    if let Some(e) = d::optional("rulepackStatus") {
        d::render_nodes(&e, &c::rulepack_status(result, false))?;
    }
    Ok(())
}
fn apply_rulepack(app: &App) -> d::Result {
    if d::optional("rulepackInput").is_none() {
        return Ok(());
    }
    let result = crate::engine::validate_units(&d::value_units("rulepackInput"));
    rulepack_status(&result)?;
    if result["valid"].as_bool() != Some(true) {
        return Ok(());
    }
    app.borrow_mut().exceptions = result["data"]["entries"]
        .as_array()
        .cloned()
        .unwrap_or_default();
    let last = app.borrow().last.clone();
    if let Some(result) = last {
        score(app, &result);
        render_issues(app, c::issues(&result))?;
        improved(&d::value_units("inputText"), &effective(&app.borrow()))?;
        update_ai(app)?;
    }
    Ok(())
}
fn ai_error(message: &str) -> d::Result {
    d::display("aiSuggestCard", "block")?;
    d::set_text(
        "aiSuggestText",
        if message.is_empty() {
            "AI 제안을 생성할 수 없습니다. 잠시 후 다시 시도해 주세요."
        } else {
            message
        },
    );
    d::disabled("copyAiSuggestBtn", true)
}
fn ai_done(message: &[u16]) -> d::Result {
    d::set_text_units("aiSuggestText", message);
    d::disabled("copyAiSuggestBtn", false)
}
async fn ai_stream(app: &App, reader: JsValue) -> d::Result {
    let decoder = TextDecoder::new_with_label("utf-8")?;
    let opts = web_sys::TextDecodeOptions::new();
    opts.set_stream(true);
    let mut buffer = String::new();
    let mut accumulated = Vec::new();
    loop {
        let result =
            JsFuture::from(d::call(&reader, "read", &[])?.dyn_into::<js_sys::Promise>()?).await;
        let chunk = match result {
            Ok(c) => c,
            Err(e) => {
                if !d::is_abort(&e) {
                    ai_error("연결이 끊겼습니다. 다시 시도해 주세요.")?;
                    update_ai(app)?;
                }
                return Ok(());
            }
        };
        if d::property(&chunk, "done").as_bool() == Some(true) {
            if !t::trim(&accumulated).is_empty() {
                ai_done(&accumulated)?;
            }
            update_ai(app)?;
            return Ok(());
        }
        let bytes = js_sys::Uint8Array::new(&d::property(&chunk, "value")).to_vec();
        buffer.push_str(&decoder.decode_with_u8_array_and_options(&bytes, &opts)?);
        while let Some(end) = buffer.find('\n') {
            let line = buffer[..end].to_owned();
            buffer = buffer[end + 1..].into();
            let trimmed = c::trim(&line);
            let Some(data) = trimmed.strip_prefix("data:").map(c::trim) else {
                continue;
            };
            if data.is_empty() || data == "[DONE]" {
                continue;
            }
            let Ok(event) = d::parse_json(data) else {
                continue;
            };
            match c::text(&event, "type") {
                "chunk" => {
                    let converted = event
                        .get("text")
                        .map_or_else(|| Ok(t::units("undefined")), t::try_string);
                    // The original line-level try/catch covers += and its
                    // subsequent DOM write. Failed array/object coercion is
                    // atomic and leaves the previous accumulation untouched.
                    let Ok(text) = converted else {
                        continue;
                    };
                    accumulated.extend(text);
                    d::set_text_units(
                        "aiSuggestText",
                        &t::format("{}▋", std::slice::from_ref(&accumulated)),
                    );
                }
                "error" => ai_error("AI 처리 중 오류가 발생했습니다.")?,
                "done" => {
                    ai_done(&accumulated)?;
                    update_ai(app)?;
                }
                _ => {}
            }
        }
    }
}
fn generate_ai(app: &App) -> d::Result {
    if app
        .borrow()
        .last
        .as_ref()
        .is_none_or(|r| c::issues(r).is_empty())
    {
        return Ok(());
    }
    let all = effective(&app.borrow());
    if all.is_empty() {
        return ai_error("기관 승인 예외 처리된 이슈뿐이라 AI 제안이 필요하지 않습니다.");
    }
    if !app.borrow().ai_consent {
        if !d::window()?.confirm_with_message("감지된 문구 일부(최대 3개)가 외부 AI 서비스로 전송됩니다. 민감정보가 포함되지 않았는지 확인했나요?\n\n계속하려면 확인을 눌러주세요.")?{return Ok(());}
        app.borrow_mut().ai_consent = true;
    }
    {
        if let Some(old) = app.borrow_mut().ai_abort.take() {
            old.abort();
        }
    }
    let abort = AbortController::new()?;
    app.borrow_mut().ai_abort = Some(abort.clone());
    let samples: Vec<_> = all
        .iter()
        .take(3)
        .map(|i| {
            if c::truthy(&i["match"]) {
                i["match"].clone()
            } else {
                i["message"].clone()
            }
        })
        .collect();
    d::display("aiSuggestCard", "block")?;
    d::set_text("aiSuggestText", "AI가 개선안을 생성하는 중입니다...");
    d::disabled("copyAiSuggestBtn", true)?;
    d::disabled("aiSuggestBtn", true)?;
    let timed = app.clone();
    let timeout = d::timeout(15000, move || {
        if let Some(abort) = &timed.borrow().ai_abort {
            abort.abort();
        }
        ai_error("AI 서비스 응답이 지연되고 있습니다. 잠시 후 다시 시도해 주세요.")?;
        update_ai(&timed)
    })?;
    let body = json!({"agencyName":"공공기관","agencyType":"중앙행정기관","mode":"rewrite","samples":samples});
    let base = d::property(
        &d::property(d::window()?.as_ref(), "KRDSBasePath"),
        "siteRootPath",
    )
    .as_string()
    .unwrap_or_default();
    let url = format!("{base}/api/generate");
    let app = app.clone();
    wasm_bindgen_futures::spawn_local(async move {
        let result = async {
            let response = d::request(&url, &body, Some(&abort)).await?;
            d::cancel_timer(Some(timeout));
            if !response.ok() {
                ai_error(&if response.status() == 429 {
                    "AI 제안 한도를 초과했습니다. 1시간 후 다시 시도해 주세요.".into()
                } else {
                    format!(
                        "AI 서비스 연결에 실패했습니다. (오류 코드: {})",
                        response.status()
                    )
                })?;
                update_ai(&app)?;
                return Ok::<(), JsValue>(());
            }
            let reader = d::call(&d::property(response.as_ref(), "body"), "getReader", &[])?;
            ai_stream(&app, reader).await
        }
        .await;
        if let Err(error) = result {
            d::cancel_timer(Some(timeout));
            if !d::is_abort(&error) {
                let offline = d::window().is_ok_and(|w| !w.navigator().on_line());
                let _ = ai_error(if offline {
                    "AI 제안 일시 불가 — 린팅 결과는 정상 이용 가능합니다. (오프라인 상태)"
                } else {
                    "AI 서비스에 연결할 수 없습니다. 잠시 후 다시 시도해 주세요."
                });
                let _ = update_ai(&app);
            }
        }
    });
    Ok(())
}
pub fn init() -> d::Result {
    if d::optional("lintBtn").is_none() || REQUIRED.iter().any(|id| d::optional(id).is_none()) {
        return Ok(());
    }
    d::theme("themeToggle", false)?;
    let app = Rc::new(RefCell::new(State {
        opts: json!({"checkAdminJargon":true,"checkPatterns":true}),
        filter: "all".into(),
        ..State::default()
    }));
    for chip in d::all(".opt-chip") {
        let toggled = chip.clone();
        let app2 = app.clone();
        d::bind(chip.as_ref(), "click", move |_| {
            let key = toggled.get_attribute("data-opt").unwrap_or_default();
            let next = !app2
                .borrow()
                .opts
                .get(&key)
                .and_then(Value::as_bool)
                .unwrap_or(false);
            app2.borrow_mut().opts[&key] = json!(next);
            toggled.class_list().toggle_with_force("active", next)?;
            toggled.set_attribute("aria-checked", if next { "true" } else { "false" })?;
            invalidate(&app2)
        })?;
        let keyboard = chip.clone();
        d::bind(chip.as_ref(), "keydown", move |e| {
            if e.dyn_ref::<KeyboardEvent>()
                .is_some_and(|k| matches!(k.key().as_str(), "Enter" | " "))
            {
                e.prevent_default();
                d::call(keyboard.as_ref(), "click", &[])?;
            }
            Ok(())
        })?;
    }
    let input = app.clone();
    d::on("inputText", "input", move |_| {
        d::set_text("charCount", &d::value_units("inputText").len().to_string());
        invalidate(&input)
    })?;
    let sampled = app.clone();
    d::on("sampleBtn", "click", move |_| {
        d::set_value("inputText", SAMPLE)?;
        d::set_text("charCount", &c::len(SAMPLE).to_string());
        invalidate(&sampled)
    })?;
    let cleared = app.clone();
    d::on("clearBtn", "click", move |_| {
        d::set_value("inputText", "")?;
        d::set_text("charCount", "0");
        cleared.borrow_mut().dirty = false;
        reset(&cleared)
    })?;
    let checked = app.clone();
    d::on("lintBtn", "click", move |_| {
        let text = t::trim(&d::value_units("inputText")).to_vec();
        if text.is_empty() {
            return d::focus_id("inputText");
        }
        run(&checked, &text, true)
    })?;
    for tab in d::all(".filter-tab") {
        let selected = tab.clone();
        let app2 = app.clone();
        d::bind(tab.as_ref(), "click", move |_| {
            app2.borrow_mut().filter = selected.get_attribute("data-filter").unwrap_or_default();
            for t in d::all(".filter-tab") {
                t.class_list().remove_1("active")?;
                t.set_attribute("aria-pressed", "false")?;
            }
            selected.class_list().add_1("active")?;
            selected.set_attribute("aria-pressed", "true")?;
            if let Some(last) = &app2.borrow().last {
                filtered_issues(&app2, c::issues(last));
            }
            Ok(())
        })?;
    }
    let copied = app.clone();
    d::on("copyBtn", "click", move |_| {
        let state = copied.borrow();
        let Some(last) = &state.last else {
            return Ok(());
        };
        let all = effective(&state);
        let result = c::effective_result(last, &all);
        let mut text = crate::engine::format_units(&result).unwrap_or_default();
        if t::trim(&text).is_empty() {
            text = t::units(&c::cli_fallback(&result));
        }
        if text.is_empty() {
            drop(state);
            return toast(&copied, "❌ 결과 복사 형식을 만들지 못했습니다", None);
        }
        if all.len() < c::issues(last).len() {
            text.extend("\n\n※ 위 품질 점수는 기관 승인 예외 적용 전 기준입니다.".encode_utf16());
        }
        d::copy_button_js("copyBtn", d::js_string(&text), COPY_RESET.into(), true)
    })?;
    let exported = app.clone();
    d::on("downloadBtn", "click", move |_| {
        let state = exported.borrow();
        let Some(last) = &state.last else {
            return Ok(());
        };
        if c::issues(last).is_empty() {
            return Ok(());
        }
        let all = effective(&state);
        drop(state);
        if all.is_empty() {
            return toast(
                &exported,
                "❌ 내보낼 이슈가 없습니다(전부 기관 승인 예외)",
                None,
            );
        }
        if d::download_js(
            &d::js_string(&t::csv(&all)),
            "text/csv;charset=utf-8;",
            &JsValue::from_str("krds-lint-result.csv"),
            0,
        )
        .is_err()
        {
            toast(&exported, "❌ CSV 다운로드에 실패했습니다", None)?;
        }
        Ok(())
    })?;
    let shared = app.clone();
    d::on("shareLinkBtn", "click", move |_| {
        let input = t::trim(&d::value_units("inputText")).to_vec();
        if input.is_empty() || input.len() > 500 {
            return toast(
                &shared,
                "⚠️ 500자 이하 텍스트만 링크로 공유할 수 있습니다",
                None,
            );
        }
        if !shared.borrow().share_consent {
            if !d::window()?.confirm_with_message("이 링크에는 입력한 전체 텍스트가 그대로 담깁니다. 민감정보가 포함되지 않았는지 확인했나요?\n\n계속하려면 확인을 눌러주세요.")?{return Ok(());}
            shared.borrow_mut().share_consent = true;
        }
        let url = web_sys::Url::new(&d::window()?.location().href()?)?;
        url.set_search("");
        url.set_hash("");
        d::call(
            url.search_params().as_ref(),
            "set",
            &[JsValue::from_str("t"), d::js_string(&input)],
        )?;
        copy_toast(
            &shared,
            url.href(),
            "✅ 링크가 클립보드에 복사되었습니다",
            "❌ 링크 복사에 실패했습니다",
        );
        Ok(())
    })?;
    let improved = app.clone();
    d::on("copyImprovedBtn", "click", move |_| {
        let text = d::property(d::get("improvedText")?.as_ref(), "textContent");
        if !d::string_units(&text).is_empty() {
            copy_toast_js(
                &improved,
                text,
                "✅ 개선문이 복사되었습니다",
                "❌ 개선문 복사에 실패했습니다",
            );
        }
        Ok(())
    })?;
    let restored = app.clone();
    d::on("historyList", "click", move |e| {
        let Some(button) = d::closest(&e, "[data-idx]") else {
            return Ok(());
        };
        let idx = button
            .get_attribute("data-idx")
            .unwrap_or_default()
            .split(|c: char| !c.is_ascii_digit())
            .next()
            .unwrap_or("")
            .parse::<usize>()
            .ok();
        if let Some(item) = idx.and_then(|i| read_history().get(i).cloned()) {
            let full = d::property(&item, "fullText");
            let full = if full.is_string() && JsString::from(full.clone()).length() > 0 {
                full
            } else {
                d::property(&item, "text")
            };
            d::set(d::get("inputText")?.as_ref(), "value", &full)?;
            d::set_text("charCount", &JsString::from(full).length().to_string());
            invalidate(&restored)?;
        }
        Ok(())
    })?;
    d::on("clearHistoryBtn", "click", move |_| {
        d::storage_remove("krds-lint-history");
        render_history()
    })?;
    d::on("cliBannerClose", "click", move |_| {
        d::display("cliBanner", "none")
    })?;
    let cli = app.clone();
    d::on("copyCliBtn", "click", move |_| {
        copy_toast(
            &cli,
            "npm install -g github:thenisaid/krds-ux-writing".into(),
            "✅ 설치 명령어가 복사되었습니다",
            "❌ 설치 명령어 복사에 실패했습니다",
        );
        Ok(())
    })?;
    let rulepack = app.clone();
    d::on("rulepackApplyBtn", "click", move |_| {
        apply_rulepack(&rulepack)
    })?;
    d::on("rulepackFile", "change", move |_| {
        match d::read_file("rulepackFile", 102400.0) {
            Ok(Some(pending)) => wasm_bindgen_futures::spawn_local(async move {
                if let Some(text) = pending.text().await {
                    let _ = d::set_value("rulepackInput", &text);
                }
            }),
            Ok(None) => {}
            Err(error) => {
                if let Some(message) = error.as_string() {
                    rulepack_status(&json!({"valid":false,"errors":[message]}))?;
                }
            }
        }
        Ok(())
    })?;
    let ai = app.clone();
    d::on("aiSuggestBtn", "click", move |_| generate_ai(&ai))?;
    let copy_ai = app.clone();
    d::on("copyAiSuggestBtn", "click", move |_| {
        let text = d::optional("aiSuggestText")
            .map(|element| d::property(element.as_ref(), "textContent"))
            .unwrap_or_else(|| JsValue::from_str(""));
        copy_toast_js(
            &copy_ai,
            text,
            "✅ AI 제안이 복사되었습니다",
            "❌ 복사에 실패했습니다",
        );
        Ok(())
    })?;
    if let Ok(params) = web_sys::UrlSearchParams::new_with_str(&d::window()?.location().search()?)
        && let Some(t) = params.get("t").filter(|t| !t.is_empty())
    {
        d::set_value("inputText", &t)?;
        d::set_text("charCount", &c::len(&t).to_string());
        run(&app, &crate::text::units(&t), false)?;
    }
    update_share(&app)?;
    render_history()
}
