#![cfg(target_arch = "wasm32")]
use krds_web_product::text as t;
use krds_web_product::{core as c, dom as d};
use wasm_bindgen::{JsCast, JsValue};
use wasm_bindgen_futures::JsFuture;
use wasm_bindgen_test::*;
wasm_bindgen_test_configure!(run_in_browser);
#[wasm_bindgen::prelude::wasm_bindgen(module = "/tests/host.js")]
extern "C" {
    fn setup();
    #[wasm_bindgen(js_name = tabUrls)]
    fn tab_urls() -> String;
    fn sleep(ms: u32) -> js_sys::Promise;
    #[wasm_bindgen(js_name = installPageHook)]
    fn install_hook();
    #[wasm_bindgen(js_name = preparePageHook)]
    fn prepare_hook(source: &str);
}
fn mount(html: &str) {
    let doc = d::document().unwrap();
    if let Some(old) = d::optional("extension-fixture") {
        old.remove();
    }
    let fixture = doc.create_element("div").unwrap();
    fixture.set_id("extension-fixture");
    fixture.set_inner_html(html);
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
}
fn click(element: &web_sys::Element) {
    d::call(element.as_ref(), "click", &[]).unwrap();
}
fn dispatch(element: &web_sys::Element, name: &str) {
    element
        .dispatch_event(&web_sys::Event::new(name).unwrap())
        .unwrap();
}
fn key(element: &web_sys::Element, key: &str) {
    let constructor = d::property(d::window().unwrap().as_ref(), "KeyboardEvent")
        .dyn_into::<js_sys::Function>()
        .unwrap();
    let args = js_sys::Array::new();
    args.push(&"keydown".into());
    args.push(
        &d::json_value(&serde_json::json!({"key":key,"bubbles":true,"cancelable":true})).unwrap(),
    );
    element
        .dispatch_event(
            &js_sys::Reflect::construct(&constructor, &args)
                .unwrap()
                .dyn_into::<web_sys::Event>()
                .unwrap(),
        )
        .unwrap();
}
async fn pause(ms: u32) {
    JsFuture::from(sleep(ms)).await.unwrap();
}
fn urls() -> Vec<String> {
    serde_json::from_str(&tab_urls()).unwrap()
}

#[wasm_bindgen_test]
fn overlay_html_preserves_utf16_surrogate_splits() {
    let issues = [serde_json::json!({"line":1,"col":2,"match":"귀하","severity":"error"})];
    let selected = krds_extension::core::marks("😀귀하", &issues);
    let units = krds_extension::core::mark_html("😀귀하", &selected);
    let html = krds_extension::core::html_string(&units);
    assert_eq!(html.char_code_at(0), 0xD83D as f64);
    let serialized = js_sys::JSON::stringify(&html).unwrap().as_string().unwrap();
    assert_eq!(serialized, krds_extension::core::json_utf16(&units));
    let node = d::document().unwrap().create_element("div").unwrap();
    d::set(node.as_ref(), "innerHTML", &html).unwrap();
    let mark = node.query_selector("mark").unwrap().unwrap();
    let text = js_sys::JsString::from(d::property(mark.as_ref(), "textContent"));
    assert_eq!(text.char_code_at(0), 0xDE00 as f64);
    assert_eq!(text.char_code_at(1), '귀' as u32 as f64);
}

#[wasm_bindgen_test]
fn popup_search_routes_chips_focus_and_escaping() {
    setup();
    mount(include_str!("../../../krds-extension/popup.html"));
    krds_extension::init_popup().unwrap();
    let input = d::get("searchInput").unwrap();
    assert_eq!(
        d::document().unwrap().active_element().unwrap().id(),
        "searchInput"
    );
    d::set_value("searchInput", "에러").unwrap();
    dispatch(&input, "input");
    let results = d::all("#resultsList .result-item");
    assert!(!results.is_empty());
    assert!(
        d::get("resultsList")
            .unwrap()
            .inner_html()
            .contains("<mark>")
    );
    key(&input, "ArrowDown");
    assert_eq!(
        d::document().unwrap().active_element(),
        Some(results[0].clone())
    );
    key(&results[0], " ");
    let section = results[0].get_attribute("data-section").unwrap();
    assert_eq!(
        urls().last().unwrap(),
        &krds_extension::core::guide_url(&section)
    );
    if results.len() > 1 {
        key(&results[0], "ArrowDown");
        assert_eq!(
            d::document().unwrap().active_element(),
            Some(results[1].clone())
        );
        key(&results[1], "ArrowUp");
    }
    key(&results[0], "ArrowUp");
    assert_eq!(d::document().unwrap().active_element(), Some(input.clone()));
    for query in ["&", "e", "<script>😀", "K", "ſ", "İ", "[", "  "] {
        d::set_value("searchInput", query).unwrap();
        dispatch(&input, "input");
        assert!(d::query("#resultsList script").is_none());
        if c::trim(query).is_empty() {
            assert_eq!(
                d::get("resultsView")
                    .unwrap()
                    .dyn_into::<web_sys::HtmlElement>()
                    .unwrap()
                    .style()
                    .get_property_value("display")
                    .unwrap(),
                "none"
            );
        }
    }
    let chip = d::query("#categoryChips .chip").unwrap();
    click(&chip);
    assert_eq!(chip.get_attribute("aria-pressed").as_deref(), Some("true"));
    click(&d::get("fullGuideBtn").unwrap());
    click(&d::get("openFullBtn").unwrap());
    assert_eq!(urls().last().unwrap(), &krds_extension::core::guide_url(""));
    key(&input, "Escape");
    assert_eq!(d::value("searchInput"), "");
    click(&d::get("clearBtn").unwrap());
    assert_eq!(d::document().unwrap().active_element(), Some(input));
}

#[wasm_bindgen_test(async)]
async fn textarea_overlay_hook_debounce_utf16_stale_guard_and_native_undo() {
    mount(
        r#"<div class="textarea-wrap" style="width:640px"><textarea id="inputText" style="width:620px;height:180px;font-size:18px;padding:12px"></textarea></div><button class="opt-chip" data-opt="checkAdminJargon" aria-checked="true">행정어</button><button class="opt-chip" data-opt="checkPatterns" aria-checked="true">패턴</button>"#,
    );
    prepare_hook(include_str!("../host/page-hook.js"));
    install_hook();
    krds_extension::init_page_hook().unwrap();
    let area = d::get("inputText")
        .unwrap()
        .dyn_into::<web_sys::HtmlTextAreaElement>()
        .unwrap();
    let original = "😀귀하의 신청이 반려되었습니다.\n구비서류를 제출해 주세요.";
    area.set_value(original);
    krds_extension::init_content().unwrap();
    assert_eq!(d::all(".krds-inline-lint-backdrop").len(), 1);
    krds_extension::init_content().unwrap();
    assert_eq!(d::all(".krds-inline-lint-backdrop").len(), 1);
    assert!(
        d::query(".krds-inline-lint-highlights")
            .unwrap()
            .text_content()
            .unwrap()
            .starts_with("😀")
    );
    let marks = d::all("mark.krds-inline-lint-mark");
    assert!(!marks.is_empty());
    let result = domain::port::lint_text(original, None);
    let expected = krds_extension::core::marks(original, c::issues(&result));
    assert_eq!(marks.len(), expected.len());
    let actionable = expected
        .iter()
        .position(|mark| mark.issue["applyable"] == true)
        .unwrap();
    key(&marks[actionable], "Enter");
    let popover = d::query(".krds-inline-lint-popover")
        .unwrap()
        .dyn_into::<web_sys::HtmlElement>()
        .unwrap();
    assert!(!popover.hidden());
    assert_eq!(popover.get_attribute("role").as_deref(), Some("dialog"));
    let replacement = expected[actionable].issue["applyText"].as_str().unwrap();
    click(&d::query(".krds-popover-apply").unwrap());
    assert!(area.value().contains(replacement));
    assert!(area.value().starts_with("😀"));
    assert!(popover.hidden());
    assert!(
        d::call(
            d::document().unwrap().as_ref(),
            "execCommand",
            &[JsValue::from_str("undo")]
        )
        .unwrap()
        .as_bool()
        .unwrap()
    );
    assert_eq!(area.value(), original);
    pause(450).await;
    let mark = d::query("mark.krds-inline-lint-mark").unwrap();
    click(&mark);
    assert!(!popover.hidden());
    area.set_value(&format!("추가😀 {original}"));
    assert!(popover.hidden());
    assert!(
        d::query(".krds-inline-lint-status")
            .unwrap()
            .class_list()
            .contains("krds-checking")
    );
    pause(450).await;
    assert!(
        !d::query(".krds-inline-lint-status")
            .unwrap()
            .class_list()
            .contains("krds-checking")
    );
    assert!(
        d::query(".krds-inline-lint-highlights")
            .unwrap()
            .text_content()
            .unwrap()
            .starts_with("추가😀 ")
    );
    let mark = d::query("mark.krds-inline-lint-mark").unwrap();
    click(&mark);
    key(&d::get("inputText").unwrap(), "Escape");
    assert!(popover.hidden());
    let chip = d::query(".opt-chip[data-opt='checkAdminJargon']").unwrap();
    chip.set_attribute("aria-checked", "false").unwrap();
    click(&chip);
    pause(450).await;
    assert!(
        !d::all("mark.krds-inline-lint-mark")
            .iter()
            .any(|mark| mark.text_content().as_deref() == Some("귀하"))
    );
    area.set_value("");
    pause(450).await;
    assert!(d::all("mark.krds-inline-lint-mark").is_empty());
    assert_eq!(d::query(".sr-only").unwrap().text_content().unwrap(), "");
}

#[wasm_bindgen_test(async)]
async fn isolated_content_preserves_lone_units_when_highlighting_and_applying() {
    mount(r#"<div class="textarea-wrap"><textarea id="inputText"></textarea></div>"#);
    prepare_hook(include_str!("../host/page-hook.js"));
    install_hook();
    krds_extension::init_page_hook().unwrap();
    let source = [
        vec![0xD800],
        t::units("😀귀하의 신청\n구비서류를 제출해 주세요."),
        vec![0xDC00],
    ]
    .concat();
    d::set_value_units("inputText", &source).unwrap();
    krds_extension::init_content().unwrap();
    let overlay = d::query(".krds-inline-lint-highlights").unwrap();
    let rendered = d::string_units(&d::property(overlay.as_ref(), "textContent"));
    assert_eq!(&rendered[..source.len()], source);
    let result = domain::port::lint(t::value(&source), serde_json::json!({})).unwrap();
    let expected = krds_extension::core::marks_units(&source, c::issues(&result));
    assert_eq!(
        expected[0].issue["applyable"], false,
        "multiple alternatives keep the original non-applyable guard"
    );
    let actionable = expected
        .iter()
        .position(|mark| mark.issue["applyable"] == true)
        .unwrap();
    let marks = d::all("mark.krds-inline-lint-mark");
    click(&marks[actionable]);
    click(&d::query(".krds-popover-apply").unwrap());
    let applied = d::value_units("inputText");
    assert_eq!(applied[0], 0xD800);
    assert_eq!(applied.last(), Some(&0xDC00));
    assert!(
        d::call(
            d::document().unwrap().as_ref(),
            "execCommand",
            &[JsValue::from_str("undo")]
        )
        .unwrap()
        .as_bool()
        .unwrap()
    );
    assert_eq!(d::value_units("inputText"), source);
    pause(450).await;
    assert!(
        d::all("mark.krds-inline-lint-mark")
            .iter()
            .all(|mark| mark.get_attribute("role").as_deref() == Some("button"))
    );
    setup();
    mount(include_str!("../../../krds-extension/popup.html"));
    krds_extension::init_popup().unwrap();
    d::set_value_units("searchInput", &[0xD800]).unwrap();
    dispatch(&d::get("searchInput").unwrap(), "input");
    let empty = d::query(".empty-text").unwrap();
    let label = d::string_units(&d::property(empty.as_ref(), "textContent"));
    assert_eq!(label[0], 34);
    assert_eq!(label[1], 0xD800);
}
