#![cfg(target_arch = "wasm32")]
use krds_web_product::{core as c, dom as d, text as t};
use serde_json::{Value, json};
use wasm_bindgen::{JsCast, JsValue};
use wasm_bindgen_futures::JsFuture;
use wasm_bindgen_test::*;

wasm_bindgen_test_configure!(run_in_browser);
#[wasm_bindgen::prelude::wasm_bindgen(module = "/tests/host.js")]
extern "C" {
    #[wasm_bindgen(js_name = resetMocks)]
    fn reset_mocks();
    #[wasm_bindgen(js_name = queueResponse)]
    fn queue_response(value: JsValue);
    #[wasm_bindgen(js_name = setMockFlags)]
    fn set_mock_flags(value: JsValue);
    #[wasm_bindgen(js_name = stateJson)]
    fn state_json() -> String;
    #[wasm_bindgen(js_name = setApiRoot)]
    fn set_api_root(value: &str);
    #[wasm_bindgen(js_name = fileInput)]
    fn file_input(selector: &str, text: &str, size: i32);
    fn sleep(ms: u32) -> js_sys::Promise;
    #[wasm_bindgen(js_name = renderOriginalMarkdown)]
    fn original_markdown(text: &str) -> String;
    #[wasm_bindgen(js_name = renderOriginalMarkdown)]
    fn original_markdown_js(text: &JsValue) -> JsValue;
    #[wasm_bindgen(js_name = originalSnapshot)]
    fn original_snapshot(kind: &str, spec: JsValue) -> js_sys::Promise;
}
#[wasm_bindgen::prelude::wasm_bindgen(module = "/characterization/browser/reference.js")]
extern "C" {
    #[wasm_bindgen(js_name = installReferenceSources)]
    fn install_reference_sources();
}

const GENERATOR: &str = include_str!("../../../generator/index.html");
const LINT: &str = include_str!("../../../lint.html");
const OFFLINE: &str = include_str!("../../../offline-app/index.html");
const RULEPACK: &str = r#"{"agencyName":"서울😀시","version":"1.0","entries":[{"term":"귀하","rationale":"공식 서식에서 사용","agencyName":"서울😀시","approver":"김검토","approvedDate":"2026-01-01","reviewDate":"2027-12-31"}]}"#;
fn mount(html: &str) {
    reset_mocks();
    let doc = d::document().unwrap();
    let start = html.find("<body").unwrap();
    let body = &html[start + html[start..].find('>').unwrap() + 1..html.rfind("</body>").unwrap()];
    if let Some(old) = d::optional("test-fixture") {
        old.remove();
    }
    let fixture = doc.create_element("div").unwrap();
    fixture.set_id("test-fixture");
    fixture.set_inner_html(body);
    doc.body().unwrap().append_child(&fixture).unwrap();
    let scripts = fixture.query_selector_all("script").unwrap();
    for i in 0..scripts.length() {
        if let Some(node) = scripts
            .item(i)
            .and_then(|node| node.dyn_into::<web_sys::Element>().ok())
        {
            node.remove();
        }
    }
    let root = doc.document_element().unwrap();
    root.remove_attribute("data-theme").unwrap();
    d::storage_remove("krds-lint-history");
    d::storage_remove("krds-theme");
}
fn dispatch(id: &str, event: &str) {
    d::get(id)
        .unwrap()
        .dispatch_event(&web_sys::Event::new(event).unwrap())
        .unwrap();
}
fn click(id: &str) {
    d::call(d::get(id).unwrap().as_ref(), "click", &[]).unwrap();
}
fn put(id: &str, value: &str, event: &str) {
    d::set_value(id, value).unwrap();
    if !event.is_empty() {
        dispatch(id, event);
    }
}
fn text(id: &str) -> String {
    d::get(id).unwrap().text_content().unwrap_or_default()
}
fn attr(id: &str, key: &str) -> String {
    d::get(id).unwrap().get_attribute(key).unwrap_or_default()
}
fn disabled(id: &str) -> bool {
    d::property(d::get(id).unwrap().as_ref(), "disabled").as_bool() == Some(true)
}
fn html(id: &str) -> String {
    d::get(id).unwrap().inner_html()
}
fn visible(id: &str, name: &str) -> bool {
    d::get(id).unwrap().class_list().contains(name)
}
fn queue(value: Value) {
    queue_response(d::json_value(&value).unwrap());
}
fn flags(value: Value) {
    set_mock_flags(d::json_value(&value).unwrap());
}
fn state() -> Value {
    serde_json::from_str(&state_json()).unwrap()
}
async fn pause(ms: u32) {
    JsFuture::from(sleep(ms)).await.unwrap();
}
async fn imported(id: &str, expected: &str) {
    for _ in 0..50 {
        if d::value(id) == expected {
            break;
        }
        pause(20).await;
    }
    assert_eq!(d::value(id), expected);
}
async fn reference(kind: &str, spec: Value) -> Value {
    install_reference_sources();
    let value = JsFuture::from(original_snapshot(kind, d::json_value(&spec).unwrap()))
        .await
        .unwrap();
    serde_json::from_str(
        &js_sys::JSON::stringify(&value)
            .unwrap()
            .as_string()
            .unwrap(),
    )
    .unwrap()
}
fn generator_setup() {
    mount(GENERATOR);
    krds_web_product::init().unwrap();
    assert!(disabled("submit-btn"));
    put("agency-name", "서울😀시", "input");
    put("agency-type", "지방자치단체", "change");
    assert!(!d::value("sample-1").is_empty());
    put("sample-1", "귀하의 신청이 반려되었습니다.", "input");
    assert!(!disabled("submit-btn"));
}
fn submit() {
    dispatch("generator-form", "submit");
}
fn keyboard(id: &str, key: &str) {
    keyboard_shift(id, key, false);
}
fn keyboard_shift(id: &str, key: &str, shift: bool) {
    // Construct a real KeyboardEvent through its native constructor.
    let constructor = d::property(d::window().unwrap().as_ref(), "KeyboardEvent")
        .dyn_into::<js_sys::Function>()
        .unwrap();
    let args = js_sys::Array::new();
    args.push(&"keydown".into());
    args.push(
        &d::json_value(&json!({"key":key,"shiftKey":shift,"bubbles":true,"cancelable":true}))
            .unwrap(),
    );
    let event = js_sys::Reflect::construct(&constructor, &args)
        .unwrap()
        .dyn_into::<web_sys::Event>()
        .unwrap();
    d::get(id).unwrap().dispatch_event(&event).unwrap();
}

#[wasm_bindgen_test(async)]
async fn lint_filters_and_keyboard_options_match_original_dom() {
    let source =
        "😀귀하의 신청이 반려되었습니다.\n구비서류를 제출하시기 바랍니다. 오류가 발생했습니다.";
    let mut expected = Vec::new();
    for filter in ["all", "error", "warning", "info"] {
        expected.push((
            filter,
            reference("lint", json!({"text":source,"filter":filter})).await,
        ));
    }
    let no_jargon = reference(
        "lint",
        json!({"text":source,"options":{"checkAdminJargon":false}}),
    )
    .await;
    mount(LINT);
    krds_web_product::init().unwrap();
    put("inputText", source, "input");
    click("lintBtn");
    for (filter, result) in &expected {
        let tab = d::query(&format!(".filter-tab[data-filter='{filter}']")).unwrap();
        d::call(tab.as_ref(), "click", &[]).unwrap();
        assert_eq!(html("issuesList"), result["issues"], "filter {filter}");
        assert_eq!(text("issuesTitle"), result["title"]);
        assert_eq!(html("highlightedText"), result["highlight"]);
        for candidate in d::all(".filter-tab") {
            assert_eq!(
                candidate.get_attribute("aria-pressed").as_deref(),
                Some(if candidate == tab { "true" } else { "false" })
            );
        }
    }
    let chip = d::query(".opt-chip[data-opt='checkAdminJargon']").unwrap();
    chip.set_id("test-jargon-chip");
    keyboard("test-jargon-chip", " ");
    assert_eq!(attr("test-jargon-chip", "aria-checked"), "false");
    assert!(disabled("shareLinkBtn"));
    assert_eq!(text("issuesTitle"), "이슈 목록");
    click("lintBtn");
    assert_eq!(html("issuesList"), no_jargon["issues"]);
    assert_eq!(html("highlightedText"), no_jargon["highlight"]);
    keyboard("test-jargon-chip", "Enter");
    assert_eq!(attr("test-jargon-chip", "aria-checked"), "true");
    click("lintBtn");
    assert_eq!(html("issuesList"), expected[0].1["issues"]);
    assert_eq!(html("highlightedText"), expected[0].1["highlight"]);
    assert_eq!(state()["requests"], json!([]));
}

#[wasm_bindgen_test(async)]
async fn clipboard_rejection_unavailability_and_failure_match_original() {
    let raw = "data:{\"type\":\"chunk\",\"text\":\"# 서울😀시\\n\\n귀하의 신청이 반려되었습니다.\"}\ndata:{\"type\":\"done\"}\n";
    for kind in ["lint", "generator"] {
        for flag in [
            json!({"asyncCopyFailure":true}),
            json!({"clipboardAvailable":false}),
            json!({"copyFailures":true}),
        ] {
            let mut spec = flag.clone();
            spec["copy"] = json!(true);
            spec["text"] = json!("😀귀하의 신청이 반려되었습니다.");
            if kind == "generator" {
                spec["raw"] = json!(raw);
            }
            let expected = reference(kind, spec).await;
            let button = if kind == "generator" {
                generator_setup();
                queue(json!({"raw":raw,"byteChunkSize":1}));
                submit();
                pause(100).await;
                "copy-md-btn"
            } else {
                mount(LINT);
                krds_web_product::init().unwrap();
                put("inputText", "😀귀하의 신청이 반려되었습니다.", "input");
                click("lintBtn");
                "copyBtn"
            };
            flags(flag.clone());
            click(button);
            pause(25).await;
            assert_eq!(text(button), expected["copyLabel"], "{kind} {flag}");
            assert_eq!(state()["copies"], expected["copied"], "{kind} {flag}");
            assert_eq!(
                state()["temporaryTextareas"],
                expected["temporaryTextareas"]
            );
            assert_eq!(state()["temporaryTextareas"], 0);
            if kind == "generator" {
                click("restart-btn");
            }
        }
    }
}

#[wasm_bindgen_test(async)]
async fn share_limits_use_trimmed_utf16_units_at_499_500_and_501() {
    for size in [499usize, 500, 501] {
        let source = "😀".repeat(249) + &"가".repeat(size - 498);
        let input = format!(" \u{feff}{source}\u{a0}\n");
        let expected = reference("lint", json!({"text":input,"share":true})).await;
        mount(LINT);
        krds_web_product::init().unwrap();
        put("inputText", &input, "input");
        assert_eq!(text("charCount"), c::len(&input).to_string());
        click("lintBtn");
        assert_eq!(disabled("shareLinkBtn"), expected["shareDisabled"]);
        assert_eq!(attr("shareLinkBtn", "title"), expected["shareTitle"]);
        click("shareLinkBtn");
        pause(25).await;
        assert_eq!(
            state()["copies"].as_array().unwrap().len(),
            expected["copied"].as_array().unwrap().len()
        );
        if size <= 500 {
            let shared = state()["copies"][0].as_str().unwrap().to_owned();
            let url = web_sys::Url::new(&shared).unwrap();
            assert_eq!(
                url.search_params().get("t").as_deref(),
                Some(source.as_str())
            );
            assert_eq!(url.hash(), "");
            assert_eq!(state()["confirmations"].as_array().unwrap().len(), 1);
            click("shareLinkBtn");
            pause(25).await;
            assert_eq!(state()["confirmations"].as_array().unwrap().len(), 1);
            assert_eq!(state()["copies"].as_array().unwrap().len(), 2);
        } else {
            assert!(state()["copies"].as_array().unwrap().is_empty());
            dispatch("shareLinkBtn", "click");
            assert_eq!(
                text("toast"),
                "⚠️ 500자 이하 텍스트만 링크로 공유할 수 있습니다"
            );
        }
        assert!(state()["requests"].as_array().unwrap().is_empty());
    }
}

#[wasm_bindgen_test(async)]
async fn generator_query_prefill_and_menu_keyboard_keep_original_routes_and_focus() {
    // Expected prefill behavior is characterized by the unchanged original
    // generator-app URL tests, including the error-message template alias.
    let window = d::window().unwrap();
    let old_href = window.location().href().unwrap();
    let url = web_sys::Url::new(&old_href).unwrap();
    url.set_search("");
    let params = url.search_params();
    for (key, value) in [
        ("template", "error-message"),
        ("agency", "울산😀시"),
        ("agency-type", "지방자치단체"),
        ("screen-type", "에러/경고"),
    ] {
        params.set(key, value);
    }
    let history = d::property(window.as_ref(), "history");
    d::call(
        &history,
        "replaceState",
        &[JsValue::NULL, "".into(), url.href().into()],
    )
    .unwrap();
    mount(GENERATOR);
    krds_web_product::init().unwrap();
    for (id, value) in [
        ("generator-mode", "message-pack"),
        ("agency-name", "울산😀시"),
        ("agency-type", "지방자치단체"),
        ("screen-type", "에러/경고"),
    ] {
        assert_eq!(d::value(id), value, "query field {id}");
    }
    put("task-brief", "신청 접수 실패😀 안내", "input");
    put("sample-1", "오류가 발생했습니다.", "input");
    queue(
        json!({"raw":"data:{\"type\":\"chunk\",\"text\":\"# 신청😀 안내\"}\ndata:{\"type\":\"done\"}\n"}),
    );
    submit();
    pause(100).await;
    let payload = &state()["requests"][0]["body"];
    assert_eq!(payload["mode"], "message-pack");
    assert_eq!(payload["agencyName"], "울산😀시");
    assert_eq!(payload["screenType"], "에러/경고");
    let active_format = || {
        d::document()
            .unwrap()
            .active_element()
            .unwrap()
            .get_attribute("data-format")
            .unwrap_or_default()
    };
    click("dl-chevron");
    assert_eq!(active_format(), "html");
    keyboard("dl-menu", "ArrowUp");
    assert_eq!(active_format(), "docx");
    keyboard("dl-menu", "ArrowDown");
    assert_eq!(active_format(), "html");
    keyboard("dl-menu", "ArrowDown");
    assert_eq!(active_format(), "hwp");
    keyboard_shift("dl-menu", "Tab", true);
    assert!(!visible("dl-menu", "open"));
    assert_eq!(
        d::document().unwrap().active_element().unwrap().id(),
        "dl-chevron"
    );
    click("dl-chevron");
    keyboard("dl-menu", "Tab");
    assert_eq!(
        d::document().unwrap().active_element().unwrap().id(),
        "restart-btn"
    );
    assert!(!visible("dl-menu", "open"));
    for (format, message) in [
        ("hwp", "HWP 변환에 실패했습니다. HTML로 다운로드해 주세요."),
        (
            "docx",
            "Word 변환에 실패했습니다. HTML로 다운로드해 주세요.",
        ),
    ] {
        click("dl-chevron");
        let item = d::query(&format!("#dl-menu [data-format='{format}']")).unwrap();
        d::call(item.as_ref(), "click", &[]).unwrap();
        assert_eq!(text("download-error"), message);
        assert!(visible("download-error", "visible"));
        assert!(!visible("dl-menu", "open"));
    }
    assert!(state()["downloads"].as_array().unwrap().is_empty());
    click("dl-chevron");
    let item = d::query("#dl-menu [data-format='html']").unwrap();
    d::call(item.as_ref(), "click", &[]).unwrap();
    pause(25).await;
    assert_eq!(state()["downloads"].as_array().unwrap().len(), 1);
    click("dl-chevron");
    click("output-title");
    assert!(!visible("dl-menu", "open"));
    for item in d::all("#dl-menu .dl-menu-item") {
        item.remove();
    }
    click("dl-chevron");
    keyboard("dl-menu", "Escape");
    assert!(!visible("dl-menu", "open"));
    assert_eq!(
        d::document().unwrap().active_element().unwrap().id(),
        "dl-chevron"
    );
    click("dl-chevron");
    keyboard("dl-menu", "Tab");
    assert_eq!(
        d::document().unwrap().active_element().unwrap().id(),
        "restart-btn"
    );
    click("restart-btn");
    for (search, mode) in [
        ("?mode=rewrite&template=error-message", "rewrite"),
        ("?template=unknown", "guide-draft"),
        ("?mode=unknown&template=error-message", "guide-draft"),
    ] {
        url.set_search(search);
        d::call(
            &history,
            "replaceState",
            &[JsValue::NULL, "".into(), url.href().into()],
        )
        .unwrap();
        mount(GENERATOR);
        krds_web_product::init().unwrap();
        assert_eq!(d::value("generator-mode"), mode, "query {search}");
    }
    d::call(
        &history,
        "replaceState",
        &[JsValue::NULL, "".into(), old_href.into()],
    )
    .unwrap();
}

#[wasm_bindgen_test]
fn markdown_matches_pinned_original_libraries() {
    install_reference_sources();
    let mut cases = vec![
        "# 서울😀시\n\n안녕하세요.\n다시 시도해 주세요.",
        "**강조**와 *설명* ~~삭제~~ [링크](https://example.test/)",
        "<script>alert('한글😀')</script>\n\n<img src=x onerror=alert(1)>",
        "![대체 텍스트](https://example.test/x.png)",
        "| 문구 | 안내 |\n| :--- | ---: |\n| 귀하 | 사용자😀 |",
        "> 인용\n> 다음 줄\n\n---\n\n3. 신청\n4. 완료",
        "\u{0060}\u{0060}\u{0060}rust\nlet x = \"<귀하😀>\";\n\u{0060}\u{0060}\u{0060}",
        "&copy; &amp; &lt; &quot; &#39; &#x1f600;",
        "https://example.test/\n<a href='javascript:alert(1)'>클릭</a>",
        "[위험](javascript:alert(1)) ![위험](javascript:alert(1))",
        "a  \nb\n\n<div>문구</div>\n",
        "😀_한글_\\\n끝",
        "| a | b |\n| --- | --- |\n| <b>안내</b> | \\| 문자 |",
        "    <b>코드😀</b>\n\n&nbsp;\u{a0}\u{feff}\n",
        "## [제목](mailto:test@example.test)\n\n<https://example.test/>",
    ];
    cases.push("");
    for case in cases {
        assert_eq!(
            d::markdown(case).unwrap(),
            original_markdown(case),
            "markdown case: {case:?}"
        );
    }
}

#[wasm_bindgen_test]
fn generator_theme_keeps_storage_icons_and_incomplete_dom() {
    mount(GENERATOR);
    d::storage_set("krds-theme", "dark");
    d::get("generator-form").unwrap().remove();
    krds_web_product::init().unwrap();
    assert_eq!(
        d::document()
            .unwrap()
            .document_element()
            .unwrap()
            .get_attribute("data-theme")
            .as_deref(),
        Some("dark")
    );
    assert_eq!(attr("genThemeToggle", "aria-label"), "라이트모드 전환");
    click("genThemeToggle");
    assert_eq!(d::storage_get("krds-theme").as_deref(), Some("light"));
    assert_eq!(attr("genThemeToggle", "aria-label"), "다크모드 전환");
    assert_eq!(
        d::property(d::query(".gen-icon-sun").unwrap().as_ref(), "style")
            .dyn_into::<web_sys::CssStyleDeclaration>()
            .unwrap()
            .get_property_value("display")
            .unwrap(),
        "none"
    );
}

#[wasm_bindgen_test(async)]
async fn generator_validation_streams_cancel_errors_download_and_dom_parity() {
    let raw = "data:null\n\ndata:bad\n\ndata:{\"type\":\"chunk\",\"text\":\"# 서울😀시\\n\\n귀하의 신청입니다.\\n다시 시도해 주세요.\"}\n\ndata:{\"type\":\"done\"}\n";
    let expected = reference("generator", json!({"raw":raw})).await;
    generator_setup();
    set_api_root("/preview/krds");
    queue(json!({"raw":raw,"byteChunkSize":1}));
    submit();
    assert_eq!(attr("stream-output", "aria-busy"), "true");
    pause(100).await;
    assert!(visible("screen-output", "active"));
    assert_eq!(html("output-content"), expected["output"]);
    assert_eq!(text("output-title"), expected["title"]);
    assert_eq!(html("quality-gates"), expected["gates"]);
    assert_eq!(html("quality-issues-list"), expected["issues"]);
    assert_eq!(text("quality-score"), expected["score"]);
    assert_eq!(attr("stream-output", "aria-busy"), "false");
    assert_eq!(state()["requests"][0]["url"], "/preview/krds/api/generate");
    assert_eq!(state()["requests"][0]["body"]["agencyName"], "서울😀시");
    assert_eq!(
        state()["requests"][0]["body"]["samples"][0],
        "귀하의 신청이 반려되었습니다."
    );
    click("copy-md-btn");
    pause(15).await;
    assert!(state()["copies"][0].as_str().unwrap().contains("서울😀시"));
    assert_eq!(text("copy-md-btn"), "✅ 복사됨");
    click("download-btn");
    pause(15).await;
    assert_eq!(
        state()["downloads"][0]["filename"],
        "서울😀시 UX Writing 가이드라인.html"
    );
    assert!(
        state()["downloads"][0]["text"]
            .as_str()
            .unwrap()
            .contains(&html("output-content"))
    );
    assert!(
        !state()["downloads"][0]["text"]
            .as_str()
            .unwrap()
            .contains("<script")
    );
    click("dl-chevron");
    assert!(visible("dl-menu", "open"));
    assert_eq!(attr("dl-chevron", "aria-expanded"), "true");
    keyboard("dl-menu", "Escape");
    assert!(!visible("dl-menu", "open"));
    flags(json!({"downloadFailure":true}));
    click("download-btn");
    assert!(visible("download-error", "visible"));
    assert_eq!(
        text("download-error"),
        "HTML 다운로드에 실패했습니다. 다시 시도해 주세요."
    );
    flags(json!({}));
    click("restart-btn");
    assert!(visible("screen-input", "active"));
    put("agency-name", &"😀".repeat(26), "input");
    submit();
    assert!(visible("agency-name", "has-error"));
    assert_eq!(state()["requests"].as_array().unwrap().len(), 1);
    put("agency-name", "서울😀시", "input");
    assert!(!visible("agency-name", "has-error"));
    put("sample-1", "", "input");
    submit();
    assert!(visible("sample-1", "has-error"));
    put("sample-1", "새 문구", "input");
    queue(
        json!({"raw":"data:{\"type\":\"chunk\",\"text\":\"오래된 결과\"}\ndata:{\"type\":\"done\"}\n","delay":65,"ignoreAbort":true}),
    );
    submit();
    pause(10).await;
    click("cancel-btn");
    assert_eq!(attr("stream-output", "aria-busy"), "false");
    queue(json!({"raw":"data:{\"type\":\"chunk\",\"text\":\"최신😀 결과\"}\n","delay":5}));
    submit();
    pause(100).await;
    assert!(text("output-content").contains("최신😀 결과"));
    assert!(!text("output-content").contains("오래된"));
    click("restart-btn");
    for (spec, message) in [
        (
            json!({"raw":"","status":429}),
            "요청이 너무 많습니다. 1시간 후 다시 시도해 주세요.",
        ),
        (
            json!({"raw":"{\"error\":\"기관😀 오류\"}","status":400}),
            "기관😀 오류",
        ),
        (
            json!({"raw":"not json","status":500}),
            "서버 오류가 발생했습니다. (500)",
        ),
        (
            json!({"raw":"data:{\"type\":\"error\"}\n"}),
            "가이드라인 생성 중 오류가 발생했습니다.",
        ),
        (
            json!({"raw":""}),
            "응답을 끝까지 받지 못했습니다. 다시 시도하거나 기본 양식을 사용해 주세요.",
        ),
        (
            json!({"noBody":true}),
            "응답 스트림을 읽을 수 없습니다. 다시 시도해 주세요.",
        ),
    ] {
        queue(spec);
        submit();
        pause(30).await;
        assert_eq!(text("generating-error"), message);
        assert_eq!(attr("stream-output", "aria-busy"), "false");
        assert_eq!(
            d::get("fallback-area")
                .unwrap()
                .dyn_into::<web_sys::HtmlElement>()
                .unwrap()
                .style()
                .get_property_value("display")
                .unwrap(),
            "block"
        );
        click("cancel-btn");
    }
    queue(json!({"error":"network denied"}));
    submit();
    pause(30).await;
    assert!(visible("generating-error", "visible"));
    click("cancel-btn");
    put("generator-mode", "derivative-guide", "change");
    click("fallback-btn");
    assert!(text("output-title").contains("Layer 3"));
    assert!(text("output-content").contains("기본 양식"));
    click("restart-btn");
    // With screen CSS absent from this body-only fixture, existing focus stays
    // on the heading in both implementations. Test the cancelled timer by
    // putting focus on the next screen before the timer could run.
    d::focus_id("agency-name").unwrap();
    pause(60).await;
    assert!(!visible("screen-output", "active"));
    assert_eq!(
        d::document()
            .unwrap()
            .active_element()
            .map(|e| e.id())
            .as_deref(),
        Some("agency-name")
    );
}

#[wasm_bindgen_test(async)]
async fn lint_dom_utf16_rulepack_history_export_consent_and_ai_errors() {
    let source = "😀귀하의 신청이 반려되었습니다.\n다시 시도해 주세요.";
    let expected = reference("lint", json!({"text":source})).await;
    mount(LINT);
    krds_web_product::init().unwrap();
    put("inputText", source, "input");
    assert_eq!(text("charCount"), c::len(source).to_string());
    assert!(disabled("shareLinkBtn"));
    click("lintBtn");
    assert_eq!(html("highlightedText"), expected["highlight"]);
    assert_eq!(html("issuesList"), expected["issues"]);
    assert_eq!(text("improvedText"), expected["improved"]);
    assert_eq!(text("issuesTitle"), expected["title"]);
    assert_eq!(html("scoreSection"), expected["score"]);
    assert!(!disabled("shareLinkBtn"));
    click("copyBtn");
    pause(15).await;
    assert!(state()["copies"][0].as_str().unwrap().contains("[1:3]"));
    click("downloadBtn");
    pause(15).await;
    assert_eq!(state()["downloads"][0]["filename"], "krds-lint-result.csv");
    assert_eq!(
        state()["downloads"][0]["firstBytes"],
        json!([239, 187, 191])
    );
    assert_eq!(state()["revoked"].as_array().unwrap().len(), 1);
    flags(json!({"confirmAnswer":false}));
    click("shareLinkBtn");
    pause(15).await;
    let before = state()["copies"].as_array().unwrap().len();
    flags(json!({}));
    click("shareLinkBtn");
    pause(15).await;
    assert_eq!(state()["copies"].as_array().unwrap().len(), before + 1);
    let shared = state()["copies"]
        .as_array()
        .unwrap()
        .last()
        .unwrap()
        .as_str()
        .unwrap()
        .to_owned();
    assert_eq!(
        web_sys::Url::new(&shared)
            .unwrap()
            .search_params()
            .get("t")
            .as_deref(),
        Some(source)
    );
    assert!(
        state()["confirmations"][0]
            .as_str()
            .unwrap()
            .contains("전체 텍스트")
    );
    let expected_rulepack = reference("lint", json!({"text":source,"rulepack":RULEPACK})).await;
    put("rulepackInput", RULEPACK, "");
    click("rulepackApplyBtn");
    assert_eq!(html("issuesList"), expected_rulepack["issues"]);
    assert_eq!(text("issuesTitle"), expected_rulepack["title"]);
    assert_eq!(html("rulepackStatus"), expected_rulepack["status"]);
    assert!(!text("improvedText").contains("당신"));
    put("rulepackInput", "{invalid😀}", "");
    click("rulepackApplyBtn");
    assert!(text("rulepackStatus").contains("실패"));
    assert!(html("issuesList").contains("기관 승인 예외"));
    file_input("#rulepackFile", RULEPACK, -1);
    assert_eq!(state()["fileReads"], 1);
    imported("rulepackInput", RULEPACK).await;
    file_input("#rulepackFile", RULEPACK, 102401);
    assert_eq!(state()["fileReads"], 1);
    assert!(text("rulepackStatus").contains("최대 허용치(100KB)"));
    put("inputText", "변경😀", "input");
    assert!(disabled("shareLinkBtn"));
    assert!(attr("shareLinkBtn", "title").contains("다시 검사"));
    assert_eq!(text("issuesTitle"), "이슈 목록");
    let button = d::query("#historyList [data-idx]").unwrap();
    d::call(button.as_ref(), "click", &[]).unwrap();
    assert_eq!(d::value("inputText"), source);
    click("clearHistoryBtn");
    assert_eq!(d::storage_get("krds-lint-history"), None);
    put("inputText", &("가".repeat(79) + "😀귀하"), "input");
    click("lintBtn");
    let stored = js_sys::JSON::parse(&d::storage_get("krds-lint-history").unwrap()).unwrap();
    let item = js_sys::Array::from(&stored).get(0);
    let preview = js_sys::JsString::from(d::property(&item, "text"));
    assert_eq!(preview.length(), 80);
    assert_eq!(preview.char_code_at(79), 0xD83D as f64);
    put(
        "rulepackInput",
        r#"{"agencyName":"기관","version":1,"entries":[]}"#,
        "",
    );
    click("rulepackApplyBtn");
    put("inputText", source, "input");
    click("lintBtn");
    set_api_root("/preview/krds");
    flags(json!({"confirmAnswer":false}));
    click("aiSuggestBtn");
    pause(15).await;
    assert!(state()["requests"].as_array().unwrap().is_empty());
    flags(json!({}));
    queue(
        json!({"raw":"data:null\ndata:bad\ndata:{\"type\":\"chunk\",\"text\":\"새 안내😀\"}\ndata:{\"type\":\"done\"}\n","byteChunkSize":1}),
    );
    click("aiSuggestBtn");
    pause(50).await;
    assert_eq!(text("aiSuggestText"), "새 안내😀");
    assert!(!disabled("copyAiSuggestBtn"));
    let request = &state()["requests"][0];
    assert_eq!(request["url"], "/preview/krds/api/generate");
    assert_eq!(request["body"]["mode"], "rewrite");
    let snippets = request["body"]["samples"].as_array().unwrap();
    assert!(snippets.len() <= 3);
    assert!(!snippets.iter().any(|v| v.as_str() == Some(source)));
    click("copyAiSuggestBtn");
    pause(15).await;
    assert_eq!(
        state()["copies"].as_array().unwrap().last().unwrap(),
        "새 안내😀"
    );
    queue(json!({"raw":"","status":429}));
    click("aiSuggestBtn");
    pause(30).await;
    assert_eq!(
        text("aiSuggestText"),
        "AI 제안 한도를 초과했습니다. 1시간 후 다시 시도해 주세요."
    );
    queue(json!({"raw":"","status":503}));
    click("aiSuggestBtn");
    pause(30).await;
    assert_eq!(
        text("aiSuggestText"),
        "AI 서비스 연결에 실패했습니다. (오류 코드: 503)"
    );
    flags(json!({"fastTimeout":true}));
    queue(json!({"raw":"","delay":90}));
    click("aiSuggestBtn");
    pause(60).await;
    assert_eq!(
        text("aiSuggestText"),
        "AI 서비스 응답이 지연되고 있습니다. 잠시 후 다시 시도해 주세요."
    );
    assert_eq!(
        state()["requests"].as_array().unwrap().last().unwrap()["aborted"],
        true
    );
    flags(json!({}));
    queue(json!({"error":"offline network"}));
    click("aiSuggestBtn");
    pause(30).await;
    assert_eq!(
        text("aiSuggestText"),
        "AI 서비스에 연결할 수 없습니다. 잠시 후 다시 시도해 주세요."
    );
    assert_eq!(state()["temporaryTextareas"], 0);
    click("clearBtn");
}

#[wasm_bindgen_test(async)]
async fn offline_ui_has_no_network_and_matches_original_rulepack_results() {
    let source = "😀귀하의 신청이 반려되었습니다.";
    let expected = reference("offline", json!({"text":source,"rulepack":RULEPACK})).await;
    mount(OFFLINE);
    krds_web_product::init().unwrap();
    click("lint-btn");
    assert_eq!(text("result-panel"), "검사할 문구를 입력하세요.");
    put("input-text", source, "");
    click("lint-btn");
    put("rulepack-input", RULEPACK, "");
    click("rulepack-apply-btn");
    assert_eq!(html("result-panel"), expected["result"]);
    assert_eq!(html("rulepack-status"), expected["status"]);
    put("rulepack-input", "not json😀", "");
    click("rulepack-apply-btn");
    assert!(text("rulepack-status").contains("실패"));
    assert!(text("result-panel").contains("기관 승인 예외"));
    file_input("#rulepack-file", RULEPACK, -1);
    assert_eq!(state()["fileReads"], 1);
    imported("rulepack-input", RULEPACK).await;
    file_input("#rulepack-file", RULEPACK, 102401);
    assert_eq!(state()["fileReads"], 1);
    assert!(text("rulepack-status").contains("100KB"));
    flags(json!({"fileReadFailure":true}));
    put("rulepack-input", "현재 입력😀", "");
    let status_before = html("rulepack-status");
    file_input("#rulepack-file", RULEPACK, -1);
    pause(20).await;
    assert_eq!(d::value("rulepack-input"), "현재 입력😀");
    assert_eq!(html("rulepack-status"), status_before);
    click("clear-btn");
    assert_eq!(d::value("input-text"), "");
    assert_eq!(
        text("result-panel"),
        "검사 버튼을 누르면 결과가 여기에 표시됩니다."
    );
    assert_eq!(
        d::document()
            .unwrap()
            .active_element()
            .map(|e| e.id())
            .as_deref(),
        Some("input-text")
    );
    assert!(state()["requests"].as_array().unwrap().is_empty());
}

#[wasm_bindgen_test(async)]
async fn lone_surrogate_input_history_rulepacks_streams_copy_and_markdown_match_original() {
    let source = [
        vec![0xD800],
        t::units("😀귀하의 신청이 반려되었습니다."),
        vec![0xDC00],
    ]
    .concat();
    let spec = json!({"text":t::value(&source)});
    install_reference_sources();
    let expected = JsFuture::from(original_snapshot("lint", d::json_value(&spec).unwrap()))
        .await
        .unwrap();
    mount(LINT);
    krds_web_product::init().unwrap();
    d::set_value_units("inputText", &source).unwrap();
    dispatch("inputText", "input");
    assert_eq!(text("charCount"), source.len().to_string());
    click("lintBtn");
    for (id, key) in [
        ("highlightedText", "highlight"),
        ("issuesList", "issues"),
        ("improvedText", "improved"),
    ] {
        let property = if id == "improvedText" {
            "textContent"
        } else {
            "innerHTML"
        };
        assert_eq!(
            d::string_units(&d::property(d::get(id).unwrap().as_ref(), property)),
            d::string_units(&d::property(&expected, key)),
            "{id}"
        );
    }
    click("copyImprovedBtn");
    pause(20).await;
    let saved_state = d::from_js(&js_sys::JSON::parse(&state_json()).unwrap());
    let copied = t::from_value(saved_state["copies"].as_array().unwrap().last().unwrap()).unwrap();
    assert_eq!(copied[0], 0xD800);
    assert_eq!(copied.last(), Some(&0xDC00));
    let history = js_sys::JSON::parse(&d::storage_get("krds-lint-history").unwrap()).unwrap();
    let full = d::property(&js_sys::Array::from(&history).get(0), "fullText");
    assert_eq!(d::string_units(&full), source);
    let rulepack = r#"{"agencyName":"서울\ud800😀시","version":"1.0","entries":[{"term":"귀하","rationale":"공식\udc00서식","agencyName":"서울\ud800😀시","approver":"김검토","approvedDate":"2026-01-01","reviewDate":"2027-12-31"}]}"#;
    let spec = json!({"text":t::value(&source),"rulepack":rulepack});
    let expected = JsFuture::from(original_snapshot("lint", d::json_value(&spec).unwrap()))
        .await
        .unwrap();
    put("rulepackInput", rulepack, "");
    click("rulepackApplyBtn");
    for (id, key) in [("issuesList", "issues"), ("rulepackStatus", "status")] {
        assert_eq!(
            d::string_units(&d::property(d::get(id).unwrap().as_ref(), "innerHTML")),
            d::string_units(&d::property(&expected, key)),
            "{id}"
        );
    }
    let expected = JsFuture::from(original_snapshot("offline", d::json_value(&spec).unwrap()))
        .await
        .unwrap();
    mount(OFFLINE);
    krds_web_product::init().unwrap();
    d::set_value_units("input-text", &source).unwrap();
    click("lint-btn");
    put("rulepack-input", rulepack, "");
    click("rulepack-apply-btn");
    for (id, key) in [("result-panel", "result"), ("rulepack-status", "status")] {
        assert_eq!(
            d::string_units(&d::property(d::get(id).unwrap().as_ref(), "innerHTML")),
            d::string_units(&d::property(&expected, key)),
            "{id}"
        );
    }
    assert_eq!(d::value_units("input-text"), source);
    let raw = "data:{\"type\":\"chunk\",\"text\":\"# 서울\\ud800😀시\\n\\n\\udc00귀하의 신청입니다.\\n다시 시도해 주세요.\"}\ndata:{\"type\":\"done\"}\n";
    let agency = [t::units("서울"), vec![0xD800], t::units("😀시")].concat();
    let expected = JsFuture::from(original_snapshot(
        "generator",
        d::json_value(&json!({"raw":raw,"agency":t::value(&agency)})).unwrap(),
    ))
    .await
    .unwrap();
    generator_setup();
    d::set_value_units("agency-name", &agency).unwrap();
    dispatch("agency-name", "input");
    d::set_value_units("sample-1", &source).unwrap();
    dispatch("sample-1", "input");
    queue(json!({"raw":raw,"byteChunkSize":1}));
    submit();
    pause(100).await;
    for (id, key, property) in [
        ("output-content", "output", "innerHTML"),
        ("output-title", "title", "textContent"),
        ("quality-issues-list", "issues", "innerHTML"),
        ("quality-gates", "gates", "innerHTML"),
    ] {
        assert_eq!(
            d::string_units(&d::property(d::get(id).unwrap().as_ref(), property)),
            d::string_units(&d::property(&expected, key)),
            "{id}"
        );
    }
    let saved_state = d::from_js(&js_sys::JSON::parse(&state_json()).unwrap());
    assert_eq!(
        t::from_value(&saved_state["requests"][0]["body"]["agencyName"]),
        Some(agency)
    );
    assert_eq!(
        t::from_value(&saved_state["requests"][0]["body"]["samples"][0]),
        Some(source)
    );
    click("copy-md-btn");
    pause(20).await;
    let saved_state = d::from_js(&js_sys::JSON::parse(&state_json()).unwrap());
    let markdown = t::from_value(&saved_state["copies"][0]).unwrap();
    assert!(markdown.contains(&0xD800));
    assert!(markdown.contains(&0xDC00));
    let snippets = [
        vec![0xD800],
        [t::units("**"), vec![0xDC00], t::units("문구**")].concat(),
        [t::units("`"), vec![0xDFFF], t::units("귀하`")].concat(),
        [
            t::units("# \u{e000}"),
            vec![0xD800],
            t::units("😀시\n\n- "),
            vec![0xDC00],
        ]
        .concat(),
        [
            t::units("["),
            vec![0xD800],
            t::units("문구](https://example.test/)"),
        ]
        .concat(),
    ];
    for snippet in snippets {
        let expected = d::string_units(&original_markdown_js(&d::js_string(&snippet)));
        assert_eq!(
            d::markdown_units(&snippet).unwrap(),
            expected,
            "Markdown {snippet:?}"
        );
    }
}
