use crate::text as t;
use crate::{core as c, dom as d};
use js_sys::Uint8Array;
use serde_json::{Value, json};
use std::{cell::RefCell, rc::Rc};
use wasm_bindgen::{JsCast, JsValue};
use wasm_bindgen_futures::JsFuture;
use web_sys::{AbortController, Event, KeyboardEvent, TextDecoder};

#[derive(Default)]
struct State {
    markdown: Vec<u16>,
    agency: Vec<u16>,
    mode: String,
    run: u64,
    abort: Option<AbortController>,
    focus: Option<i32>,
    status: Vec<i32>,
}
type App = Rc<RefCell<State>>;
const REQUIRED: &[&str] = &[
    "generator-form",
    "submit-btn",
    "agency-name",
    "agency-type",
    "sample-1",
    "sample-2",
    "sample-3",
    "form-alert",
    "stream-output",
    "generating-status",
    "generating-error",
    "fallback-area",
    "cancel-btn",
    "fallback-btn",
    "output-title",
    "output-content",
    "copy-md-btn",
    "download-btn",
    "restart-btn",
    "download-error",
    "dl-chevron",
    "dl-menu",
];
fn active(app: &App, run: u64) -> bool {
    app.borrow().run == run
}
fn mode() -> String {
    let mode = d::value("generator-mode");
    if mode.is_empty() {
        "guide-draft".into()
    } else {
        mode
    }
}
fn clear_status(app: &App) {
    let timers = std::mem::take(&mut app.borrow_mut().status);
    for id in timers {
        d::cancel_timer(Some(id));
    }
}
fn clear_focus(app: &App) {
    d::cancel_timer(app.borrow_mut().focus.take());
}
fn screen(app: &App, id: &str) -> d::Result {
    if id != "screen-output" {
        clear_focus(app);
    }
    for e in d::all(".screen") {
        e.class_list().remove_1("active")?;
    }
    if let Some(e) = d::optional(id) {
        e.class_list().add_1("active")?;
        d::window()?.scroll_to_with_x_and_y(0.0, 0.0);
    }
    Ok(())
}
fn field_error(id: &str, on: bool) -> d::Result {
    if d::optional(id).is_none() || d::optional(&format!("{id}-error")).is_none() {
        return Ok(());
    }
    d::class(id, "has-error", on)?;
    d::class(&format!("{id}-error"), "visible", on)
}
fn validate() -> d::Result {
    d::disabled(
        "submit-btn",
        t::trim(&d::value_units("agency-name")).is_empty()
            || d::value("agency-type").is_empty()
            || t::trim(&d::value_units("sample-1")).is_empty(),
    )
}
fn fill_samples(mode: &str) -> d::Result {
    if ["sample-1", "sample-2", "sample-3"]
        .iter()
        .any(|id| !t::trim(&d::value_units(id)).is_empty())
    {
        return Ok(());
    }
    let samples = c::mode_samples(mode, &d::value("agency-type"));
    for (idx, id) in ["sample-1", "sample-2", "sample-3"].iter().enumerate() {
        d::set_value(id, samples[idx].as_str().unwrap_or(""))?;
    }
    field_error("sample-1", false)
}
fn apply_mode(app: &App, selected: &str) -> d::Result {
    app.borrow_mut().mode = selected.into();
    let config = c::mode_config(selected);
    d::set_html("page-subtitle", c::text(&config, "subtitle"));
    for (id, key) in [
        ("mode-help", "modeHelp"),
        ("samples-legend", "samplesLegend"),
        ("samples-help", "samplesHelp"),
        ("task-brief-help", "taskBriefHelp"),
        ("usage-guide", "usageGuide"),
    ] {
        d::set_text(id, c::text(&config, key));
    }
    for (idx, id) in ["sample-1", "sample-2", "sample-3"].iter().enumerate() {
        let mark = if idx == 0 {
            "<span class=\"required-mark\" aria-hidden=\"true\"> *</span>"
        } else {
            "<span class=\"optional-mark\">(선택)</span>"
        };
        d::set_html(
            &format!("{id}-label"),
            &(c::escape_generator(config["sampleLabels"][idx].as_str().unwrap_or("")) + mark),
        );
        if let Some(e) = d::optional(id) {
            d::set(
                e.as_ref(),
                "placeholder",
                &JsValue::from_str(config["placeholders"][idx].as_str().unwrap_or("")),
            )?;
        }
    }
    d::display(
        "tone-target-group",
        if config["showToneTarget"].as_bool() == Some(true) {
            ""
        } else {
            "none"
        },
    )?;
    fill_samples(selected)?;
    validate()
}
fn reset_quality() -> d::Result {
    if d::optional("quality-review").is_none() {
        return Ok(());
    }
    d::hidden("quality-review", true)?;
    d::set_text("quality-score", "-");
    for id in ["quality-errors", "quality-warnings", "quality-infos"] {
        d::set_text(id, "0");
    }
    d::set_html("quality-gates", "");
    d::set_html("quality-issues-list", "");
    d::hidden("quality-empty", true)
}
fn quality(markdown: &[u16], mode: &str) -> d::Result {
    if ["quality-review", "quality-gates", "quality-issues-list"]
        .iter()
        .any(|id| d::optional(id).is_none())
    {
        return Ok(());
    }
    let masked = t::Masked::new(&[markdown]);
    let masked_review = c::review_text(&masked.encode(markdown));
    let review = masked.decode(&masked_review);
    reset_quality()?;
    d::hidden("quality-review", false)?;
    if review.is_empty() {
        d::set_html(
            "quality-gates",
            "<div class=\"quality-empty\">자동 검수 엔진을 불러오지 못했습니다. 최종 점검은 lint 도구에서 다시 확인해 주세요.</div>",
        );
        d::hidden("quality-empty", false)?;
        d::set_text(
            "quality-empty",
            "자동 검수 결과를 만들지 못했습니다. lint 도구에서 다시 검사해 주세요.",
        );
        return Ok(());
    }
    let result = match crate::engine::lint_units(&review, None) {
        Ok(result) => result,
        Err(_) => {
            d::set_html(
                "quality-gates",
                "<div class=\"quality-empty\">자동 검수 계산 중 오류가 발생했습니다. lint 도구에서 다시 확인해 주세요.</div>",
            );
            d::hidden("quality-empty", false)?;
            d::set_text(
                "quality-empty",
                "자동 검수 계산에 실패했습니다. lint 도구에서 다시 확인해 주세요.",
            );
            return Ok(());
        }
    };
    d::set_text("quality-score", &c::string(&result["score"]));
    for (id, key) in [
        ("quality-errors", "errors"),
        ("quality-warnings", "warnings"),
        ("quality-infos", "infos"),
    ] {
        d::set_text(id, &c::string(&result["summary"][key]));
    }
    let long = t::long_sentences(&review);
    let gates = c::quality_gates_with_long(&result, &masked_review, mode, long);
    let mut html = String::new();
    for gate in gates.as_array().map_or(&[][..], Vec::as_slice) {
        let class = match c::text(gate, "status") {
            "통과" => "pass",
            "주의" => "warn",
            _ => "fail",
        };
        html.push_str(&format!("<article class=\"quality-gate quality-gate--{class}\"><div class=\"quality-gate-head\"><div class=\"quality-gate-label\">{}</div><span class=\"quality-gate-status\">{}</span></div><div class=\"quality-gate-desc\">{}</div><div class=\"quality-gate-action\">다음 조치: {}</div></article>",c::escape_generator(c::text(gate,"label")),c::escape_generator(c::text(gate,"status")),c::escape_generator(c::text(gate,"description")),c::escape_generator(c::text(gate,"action"))));
    }
    d::set_html("quality-gates", &html);
    let top = c::issues(&result).iter().take(5).collect::<Vec<_>>();
    d::hidden("quality-empty", !top.is_empty())?;
    d::set_html_units("quality-issues-list",&top.iter().flat_map(|issue| {
        let category=if !c::text(issue,"category").is_empty(){c::text(issue,"category")}else if !c::text(issue,"type").is_empty(){c::text(issue,"type")}else{"검수 항목"};
        t::format("<li class=\"quality-issue-item\"><div class=\"quality-issue-category\">{}</div><div class=\"quality-issue-message\">{}</div><div class=\"quality-issue-suggestion\">{}</div></li>",&[t::escape(&t::units(category),true,true,false),t::escape(&t::field(issue,"message"),true,true,false),t::escape(&t::field(issue,"suggestion"),true,true,false)])
    }).collect::<Vec<_>>());
    Ok(())
}
fn show_output(app: &App, markdown: Vec<u16>, agency: &[u16], selected: &str) -> d::Result {
    clear_status(app);
    let name = if agency.is_empty() {
        let saved = app.borrow().agency.clone();
        if saved.is_empty() {
            t::units("기관")
        } else {
            saved
        }
    } else {
        agency.to_vec()
    };
    let mode = if selected.is_empty() {
        let saved = app.borrow().mode.clone();
        if saved.is_empty() {
            "guide-draft".into()
        } else {
            saved
        }
    } else {
        selected.into()
    };
    {
        let mut s = app.borrow_mut();
        s.markdown = markdown.clone();
        s.agency = name.clone();
        s.mode = mode.clone();
    }
    let masked = t::Masked::new(&[&name]);
    d::set_text_units(
        "output-title",
        &masked.decode(&c::output_heading(&masked.encode(&name), &mode)),
    );
    d::set_html_units("output-content", &d::markdown_units(&markdown)?);
    quality(&markdown, &mode)?;
    d::set_text("usage-guide", c::text(&c::mode_config(&mode), "usageGuide"));
    screen(app, "screen-output")?;
    clear_focus(app);
    let delayed = app.clone();
    let id = d::timeout(50, move || {
        delayed.borrow_mut().focus = None;
        if d::optional("screen-output").is_some_and(|e| e.class_list().contains("active")) {
            d::focus_id("output-title")?;
        }
        Ok(())
    })?;
    app.borrow_mut().focus = Some(id);
    Ok(())
}
fn show_error(app: &App, message: &str, run: u64) -> d::Result {
    show_error_units(app, &t::units(message), run)
}
fn show_error_units(app: &App, message: &[u16], run: u64) -> d::Result {
    if !active(app, run) {
        return Ok(());
    }
    let fallback = t::units("가이드라인 생성 중 오류가 발생했습니다.");
    d::set_text_units(
        "generating-error",
        if message.is_empty() {
            &fallback
        } else {
            message
        },
    );
    d::class("generating-error", "visible", true)?;
    clear_status(app);
    d::set_text("generating-status", "오류가 발생했습니다.");
    d::attr("stream-output", "aria-busy", "false")?;
    d::display("fallback-area", "block")
}
fn sse_line(app: &App, line: &str, payload: &Value, run: u64) -> d::Result<bool> {
    let Some(data) = c::sse_data(line) else {
        return Ok(false);
    };
    let Ok(event) = d::parse_json(&data) else {
        return Ok(false);
    };
    if !event.is_object() && !event.is_array() {
        return Ok(false);
    }
    if !active(app, run) {
        return Ok(true);
    }
    match c::text(&event, "type") {
        "chunk" => {
            let text = if c::truthy(&event["text"]) {
                // processSseLine catches parsing and handleSseEvent coercion
                // together. A failed concatenation never changes markdown.
                let Ok(text) = t::try_string(&event["text"]) else {
                    return Ok(false);
                };
                text
            } else {
                Vec::new()
            };
            let mut s = app.borrow_mut();
            s.markdown.extend(text);
            d::set_text_units("stream-output", &s.markdown);
            Ok(false)
        }
        "done" => {
            d::attr("stream-output", "aria-busy", "false")?;
            let markdown = app.borrow().markdown.clone();
            show_output(
                app,
                markdown,
                &t::field(payload, "agencyName"),
                c::text(payload, "mode"),
            )?;
            Ok(true)
        }
        "error" => {
            d::attr("stream-output", "aria-busy", "false")?;
            let msg = if c::truthy(&event["message"]) {
                // The busy attribute changes before the original textContent
                // coercion; processSseLine then catches that conversion error.
                let Ok(message) = t::try_string(&event["message"]) else {
                    return Ok(false);
                };
                message
            } else {
                t::units("가이드라인 생성 중 오류가 발생했습니다.")
            };
            show_error_units(app, &msg, run)?;
            Ok(true)
        }
        _ => Ok(false),
    }
}
fn api_path() -> d::Result<String> {
    // The shared facade is installed by web-common in Rust. Preserve the
    // original API and its custom preview root without any legacy fallback.
    let base = d::property(d::window()?.as_ref(), "KRDSBasePath");
    if d::property(&base, "buildSitePath").is_function() {
        return d::call(
            &base,
            "buildSitePath",
            &[JsValue::from_str("/api/generate")],
        )?
        .as_string()
        .ok_or_else(|| JsValue::from_str("site path is not a string"));
    }
    Ok("/api/generate".into())
}
async fn read_stream(
    app: &App,
    response: &web_sys::Response,
    payload: &Value,
    run: u64,
) -> d::Result {
    let body = d::property(response.as_ref(), "body");
    let reader = match d::call(&body, "getReader", &[]) {
        Ok(r) => r,
        Err(_) => {
            show_error(
                app,
                "응답 스트림을 읽을 수 없습니다. 다시 시도해 주세요.",
                run,
            )?;
            return Ok(());
        }
    };
    let decoder = TextDecoder::new_with_label("utf-8")?;
    let options = web_sys::TextDecodeOptions::new();
    options.set_stream(true);
    let mut buffer = String::new();
    loop {
        let next = d::call(&reader, "read", &[])?.dyn_into::<js_sys::Promise>()?;
        let chunk = JsFuture::from(next).await?;
        if !active(app, run) {
            return Ok(());
        }
        if d::property(&chunk, "done").as_bool() == Some(true) {
            break;
        }
        let bytes = Uint8Array::new(&d::property(&chunk, "value")).to_vec();
        buffer.push_str(&decoder.decode_with_u8_array_and_options(&bytes, &options)?);
        while let Some(end) = buffer.find('\n') {
            let line = buffer[..end].to_owned();
            buffer = buffer[end + 1..].to_owned();
            if sse_line(app, c::trim(&line), payload, run)? {
                return Ok(());
            }
        }
    }
    if !active(app, run) {
        return Ok(());
    }
    buffer.push_str(&decoder.decode()?);
    if sse_line(app, c::trim(&buffer), payload, run)? {
        return Ok(());
    }
    d::attr("stream-output", "aria-busy", "false")?;
    let markdown = app.borrow().markdown.clone();
    if !markdown.is_empty() {
        show_output(
            app,
            markdown,
            &t::field(payload, "agencyName"),
            c::text(payload, "mode"),
        )?;
    } else {
        show_error(
            app,
            "응답을 끝까지 받지 못했습니다. 다시 시도하거나 기본 양식을 사용해 주세요.",
            run,
        )?;
    }
    Ok(())
}
fn start(app: &App, payload: Value) -> d::Result {
    let abort = AbortController::new()?;
    let run = {
        let mut s = app.borrow_mut();
        s.run += 1;
        s.markdown.clear();
        s.mode = c::text(&payload, "mode").into();
        s.abort = Some(abort.clone());
        s.run
    };
    d::set_text("stream-output", "");
    d::attr("stream-output", "aria-busy", "true")?;
    d::class("generating-error", "visible", false)?;
    d::set_text("generating-error", "");
    d::display("fallback-area", "none")?;
    d::set_text("cancel-btn", "취소하기");
    reset_quality()?;
    clear_status(app);
    let config = c::mode_config(c::text(&payload, "mode"));
    for step in config["statusSteps"]
        .as_array()
        .map_or(&[][..], Vec::as_slice)
    {
        let timed = app.clone();
        let message = c::text(step, "msg").to_owned();
        let id = d::timeout(step["delay"].as_i64().unwrap_or(0) as i32, move || {
            if active(&timed, run) {
                d::set_text("generating-status", &message);
            }
            Ok(())
        })?;
        app.borrow_mut().status.push(id);
    }
    screen(app, "screen-generating")?;
    let app = app.clone();
    let path = api_path()?;
    wasm_bindgen_futures::spawn_local(async move {
        let flow=async {
            let response=match d::request(&path,&payload,Some(&abort)).await {
                Ok(r)=>r,Err(error)=>{if !d::is_abort(&error)&&active(&app,run){d::attr("stream-output","aria-busy","false")?;show_error(&app,"네트워크 오류가 발생했습니다. 인터넷 연결을 확인하고 다시 시도해 주세요.",run)?;}return Ok::<(),JsValue>(());}
            };
            if !active(&app,run){return Ok(());}
            if !response.ok() {
                let data=match response.json(){Ok(p)=>JsFuture::from(p).await.ok().map(|value|d::from_js(&value)),Err(_)=>None};
                let supplied=data.as_ref().and_then(|v|v.get("error")).filter(|v|c::truthy(v));
                let message=if response.status()==429 {
                    t::units("요청이 너무 많습니다. 1시간 후 다시 시도해 주세요.")
                } else if let Some(value)=supplied {
                    match t::try_string(value) {
                        Ok(message)=>message,
                        Err(_)=>{
                            // showGeneratingError's DOMString failure belongs
                            // to startGeneration's outer fetch catch, unlike
                            // the per-line catch in processSseLine.
                            d::attr("stream-output","aria-busy","false")?;
                            return show_error(&app,"네트워크 오류가 발생했습니다. 인터넷 연결을 확인하고 다시 시도해 주세요.",run);
                        }
                    }
                } else if response.status()==400 {
                    t::units("입력값을 확인해 주세요.")
                } else {
                    t::units(&format!("서버 오류가 발생했습니다. ({})",response.status()))
                };
                return show_error_units(&app,&message,run);
            }
            if let Err(error)=read_stream(&app,&response,&payload,run).await
                && !d::is_abort(&error)&&active(&app,run) {d::attr("stream-output","aria-busy","false")?;show_error(&app,"연결이 끊겼습니다. 다시 시도하거나 기본 양식을 사용해 주세요.",run)?;}
            Ok(())
        }.await;
        if let Err(e) = flow {
            web_sys::console::error_1(&e);
        }
    });
    Ok(())
}
fn submit(app: &App, event: Event) -> d::Result {
    event.prevent_default();
    let name = t::trim(&d::value_units("agency-name")).to_vec();
    let agency_type = d::value("agency-type");
    let samples: Vec<Vec<u16>> = ["sample-1", "sample-2", "sample-3"]
        .iter()
        .map(|id| t::trim(&d::value_units(id)).to_vec())
        .collect();
    d::class("form-alert", "visible", false)?;
    d::set_text("form-alert", "");
    let mut error = false;
    for (id, invalid) in [
        ("agency-name", name.is_empty() || name.len() > 50),
        ("agency-type", agency_type.is_empty()),
        ("sample-1", samples[0].is_empty()),
    ] {
        if invalid {
            field_error(id, true)?;
            error = true;
        }
    }
    if error {
        if let Some(first) = d::query(".has-error") {
            d::focus(&first)?;
        }
        return Ok(());
    }
    start(
        app,
        json!({"mode":mode(),"agencyName":t::value(&name),"agencyType":agency_type,"screenType":d::value("screen-type"),"toneTarget":d::value("tone-target"),"taskBrief":t::value(t::trim(&d::value_units("task-brief"))),"samples":samples.into_iter().filter(|v|!v.is_empty()).map(|sample|t::value(&sample)).collect::<Vec<_>>() }),
    )
}
fn close_menu(focus: bool) -> d::Result {
    d::class("dl-menu", "open", false)?;
    d::attr("dl-chevron", "aria-expanded", "false")?;
    if focus {
        d::focus_id("dl-chevron")?;
    }
    Ok(())
}
fn download(app: &App) -> d::Result {
    d::class("download-error", "visible", false)?;
    let s = app.borrow();
    let agency = if s.agency.is_empty() {
        &t::units("기관")
    } else {
        &s.agency
    };
    let mode = if s.mode.is_empty() {
        "guide-draft"
    } else {
        &s.mode
    };
    let content = d::markdown_units(&s.markdown)?;
    let masked = t::Masked::new(&[agency, &content]);
    let html = masked.decode(&c::standalone_html(
        &masked.encode(agency),
        mode,
        &masked.encode(&content),
        &d::date(),
    ));
    let filename = masked.decode(&format!(
        "{}.html",
        c::output_heading(&masked.encode(agency), mode)
    ));
    if d::download_js(
        &d::js_string(&html),
        "text/html;charset=utf-8",
        &d::js_string(&filename),
        60000,
    )
    .is_err()
    {
        d::set_text(
            "download-error",
            "HTML 다운로드에 실패했습니다. 다시 시도해 주세요.",
        );
        d::class("download-error", "visible", true)?;
    }
    Ok(())
}
pub fn init() -> d::Result {
    if d::optional("generator-form").is_none() {
        return Ok(());
    }
    if REQUIRED.iter().any(|id| d::optional(id).is_none()) {
        return Ok(());
    }
    let app = Rc::new(RefCell::new(State {
        mode: "guide-draft".into(),
        ..State::default()
    }));
    for id in ["agency-name", "sample-1"] {
        let field = id.to_owned();
        d::on(id, "input", move |_| {
            field_error(&field, false)?;
            validate()
        })?;
    }
    for id in ["sample-2", "sample-3"] {
        d::on(id, "input", move |_| validate())?;
    }
    d::on("agency-type", "change", move |_| {
        field_error("agency-type", false)?;
        fill_samples(&mode())?;
        validate()
    })?;
    let changed = app.clone();
    d::on("generator-mode", "change", move |_| {
        apply_mode(&changed, &mode())
    })?;
    let submitted = app.clone();
    d::on("generator-form", "submit", move |e| submit(&submitted, e))?;
    let cancelled = app.clone();
    d::on("cancel-btn", "click", move |_| {
        {
            let mut s = cancelled.borrow_mut();
            if let Some(a) = s.abort.take() {
                a.abort();
            }
            s.run += 1;
            s.markdown.clear();
        }
        d::attr("stream-output", "aria-busy", "false")?;
        clear_status(&cancelled);
        reset_quality()?;
        screen(&cancelled, "screen-input")
    })?;
    let fallback = app.clone();
    d::on("fallback-btn", "click", move |_| {
        let name = t::trim(&d::value_units("agency-name")).to_vec();
        let name = if name.is_empty() {
            t::units("기관")
        } else {
            name
        };
        let mode = mode();
        let masked = t::Masked::new(&[&name]);
        show_output(
            &fallback,
            masked.decode(&c::fallback_markdown(&masked.encode(&name), &mode)),
            &name,
            &mode,
        )
    })?;
    let copied = app.clone();
    d::on("copy-md-btn", "click", move |_| {
        let content = copied.borrow().markdown.clone();
        if !content.is_empty() {
            d::copy_button_js(
                "copy-md-btn",
                d::js_string(&content),
                "텍스트 복사".into(),
                false,
            )?;
        }
        Ok(())
    })?;
    let downloaded = app.clone();
    d::on("download-btn", "click", move |_| download(&downloaded))?;
    let restarted = app.clone();
    d::on("restart-btn", "click", move |_| {
        reset_quality()?;
        screen(&restarted, "screen-input")
    })?;
    d::on("dl-chevron", "click", move |e| {
        e.stop_propagation();
        if d::get("dl-menu")?.class_list().contains("open") {
            close_menu(false)?;
        } else {
            d::class("dl-menu", "open", true)?;
            d::attr("dl-chevron", "aria-expanded", "true")?;
            if let Some(first) = d::get("dl-menu")?.query_selector(".dl-menu-item")? {
                d::focus(&first)?;
            }
        }
        Ok(())
    })?;
    let formats = app.clone();
    d::on("dl-menu", "click", move |e| {
        let Some(item) = d::closest(&e, ".dl-menu-item") else {
            return Ok(());
        };
        let format = item.get_attribute("data-format").unwrap_or_default();
        close_menu(true)?;
        if format == "html" {
            download(&formats)?;
        } else {
            d::class("download-error", "visible", false)?;
            d::set_text(
                "download-error",
                &format!(
                    "{} 변환에 실패했습니다. HTML로 다운로드해 주세요.",
                    if format == "hwp" { "HWP" } else { "Word" }
                ),
            );
            d::class("download-error", "visible", true)?;
        }
        Ok(())
    })?;
    d::on("dl-menu", "keydown", move |e| {
        let Some(key) = e.dyn_ref::<KeyboardEvent>() else {
            return Ok(());
        };
        let items = d::all("#dl-menu .dl-menu-item");
        let idx = items
            .iter()
            .position(|i| {
                d::document()
                    .ok()
                    .and_then(|doc| doc.active_element())
                    .as_ref()
                    == Some(i)
            })
            .map_or(-1, |n| n as isize);
        match key.key().as_str() {
            "ArrowDown" | "ArrowUp" if !items.is_empty() => {
                e.prevent_default();
                let n = items.len() as isize;
                let next = if key.key() == "ArrowDown" {
                    (idx + 1) % n
                } else {
                    (idx - 1 + n) % n
                };
                d::focus(&items[next.max(0) as usize])?;
            }
            "Tab" => {
                e.prevent_default();
                close_menu(key.shift_key())?;
                if !key.shift_key() {
                    d::focus_id("restart-btn")?;
                }
            }
            "Escape" => {
                if items.is_empty() {
                    e.prevent_default();
                }
                close_menu(true)?;
            }
            _ => {}
        }
        Ok(())
    })?;
    d::bind(d::document()?.as_ref(), "click", move |e| {
        if d::closest(&e, ".dl-btn-group").is_none() {
            close_menu(false)?;
        }
        Ok(())
    })?;
    if let Ok(params) = web_sys::UrlSearchParams::new_with_str(&d::window()?.location().search()?) {
        let selected = params.get("mode").filter(|v| !v.is_empty()).or_else(|| {
            params.get("template").map(|t| match t.as_str() {
                "error-message" => "message-pack".into(),
                _ => t,
            })
        });
        if let Some(m) = selected
            && c::modes().get(&m).is_some()
        {
            d::set_value("generator-mode", &m)?;
        }
        for (param, id) in [
            ("agency", "agency-name"),
            ("agency-type", "agency-type"),
            ("screen-type", "screen-type"),
        ] {
            if let Some(v) = params.get(param).filter(|v| !v.is_empty()) {
                d::set_value(id, &v)?;
            }
        }
    }
    apply_mode(&app, &mode())
}
