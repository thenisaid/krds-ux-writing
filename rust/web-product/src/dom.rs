use crate::text;
use js_sys::{Array, Function, JsString, Reflect};
use std::{
    cell::{Cell, RefCell},
    collections::BTreeMap,
    rc::Rc,
};
use wasm_bindgen::{JsCast, JsValue, closure::Closure};
use wasm_bindgen_futures::JsFuture;
use web_sys::{Document, Element, Event, EventTarget, HtmlElement, HtmlTextAreaElement, Window};

pub type Result<T = ()> = std::result::Result<T, JsValue>;
pub fn window() -> Result<Window> {
    web_sys::window().ok_or_else(|| JsValue::from_str("window unavailable"))
}
pub fn document() -> Result<Document> {
    window()?
        .document()
        .ok_or_else(|| JsValue::from_str("document unavailable"))
}
pub fn optional(id: &str) -> Option<Element> {
    document().ok()?.get_element_by_id(id)
}
pub fn get(id: &str) -> Result<Element> {
    optional(id).ok_or_else(|| JsValue::from_str(&format!("missing DOM node: {id}")))
}
pub fn query(selector: &str) -> Option<Element> {
    document().ok()?.query_selector(selector).ok().flatten()
}
pub fn all(selector: &str) -> Vec<Element> {
    document()
        .ok()
        .and_then(|d| d.query_selector_all(selector).ok())
        .map(|list| {
            (0..list.length())
                .filter_map(|i| list.item(i)?.dyn_into().ok())
                .collect()
        })
        .unwrap_or_default()
}
pub fn property(target: &JsValue, key: &str) -> JsValue {
    Reflect::get(target, &JsValue::from_str(key)).unwrap_or(JsValue::UNDEFINED)
}
pub fn set(target: &JsValue, key: &str, value: &JsValue) -> Result {
    Reflect::set(target, &JsValue::from_str(key), value).map(|_| ())
}
pub fn call(target: &JsValue, method: &str, args: &[JsValue]) -> Result<JsValue> {
    let f = property(target, method).dyn_into::<Function>()?;
    let array = Array::new();
    for arg in args {
        array.push(arg);
    }
    f.apply(target, &array)
}
pub fn value(id: &str) -> String {
    optional(id)
        .and_then(|e| property(e.as_ref(), "value").as_string())
        .unwrap_or_default()
}
pub fn js_string(source: &[u16]) -> JsValue {
    let parts = Array::new();
    for chunk in source.chunks(16384) {
        parts.push(&JsString::from_char_code(chunk));
    }
    parts.join("").into()
}
pub fn string_units(value: &JsValue) -> Vec<u16> {
    if !value.is_string() {
        return Vec::new();
    }
    let text = JsString::from(value.clone());
    (0..text.length())
        .map(|index| text.char_code_at(index) as u16)
        .collect()
}
pub fn value_units(id: &str) -> Vec<u16> {
    optional(id).map_or_else(Vec::new, |element| {
        string_units(&property(element.as_ref(), "value"))
    })
}
pub fn set_value_units(id: &str, value: &[u16]) -> Result {
    if let Some(element) = optional(id) {
        set(element.as_ref(), "value", &js_string(value))?;
    }
    Ok(())
}
pub fn set_text_units(id: &str, value: &[u16]) {
    if let Some(element) = optional(id) {
        let _ = set(element.as_ref(), "textContent", &js_string(value));
    }
}
pub fn set_html_units(id: &str, value: &[u16]) {
    if let Some(element) = optional(id) {
        let _ = set(element.as_ref(), "innerHTML", &js_string(value));
    }
}
pub fn from_js(value: &JsValue) -> serde_json::Value {
    use serde_json::{Value, json};
    if value.is_string() {
        return text::value(&string_units(value));
    }
    if value.is_undefined() {
        return json!({"$undefined":true});
    }
    if value.is_null() {
        return Value::Null;
    }
    if let Some(value) = value.as_bool() {
        return Value::Bool(value);
    }
    if let Some(value) = value.as_f64() {
        return if value.is_finite() {
            crate::core::numeric(value)
        } else {
            json!({"$num": if value.is_nan(){"NaN"}else if value>0.0{"Infinity"}else{"-Infinity"}})
        };
    }
    if Array::is_array(value) {
        return Value::Array(
            Array::from(value)
                .iter()
                .map(|value| from_js(&value))
                .collect(),
        );
    }
    let mut object = serde_json::Map::new();
    for key in js_sys::Object::keys(&js_sys::Object::from(value.clone()))
        .iter()
        .filter_map(|key| key.as_string())
    {
        object.insert(key.clone(), from_js(&property(value, &key)));
    }
    Value::Object(object)
}
pub fn parse_json(source: &str) -> Result<serde_json::Value> {
    js_sys::JSON::parse(source).map(|value| from_js(&value))
}
pub fn set_value(id: &str, value: &str) -> Result {
    if let Some(e) = optional(id) {
        set(e.as_ref(), "value", &JsValue::from_str(value))?;
    }
    Ok(())
}
pub fn set_text(id: &str, text: &str) {
    if let Some(e) = optional(id) {
        e.set_text_content(Some(text));
    }
}
pub fn set_html(id: &str, html: &str) {
    if let Some(e) = optional(id) {
        e.set_inner_html(html);
    }
}
pub fn attr(id: &str, key: &str, value: &str) -> Result {
    if let Some(e) = optional(id) {
        e.set_attribute(key, value)?;
    }
    Ok(())
}
pub fn class(id: &str, name: &str, on: bool) -> Result {
    if let Some(e) = optional(id) {
        e.class_list().toggle_with_force(name, on)?;
    }
    Ok(())
}
pub fn style(e: &Element, name: &str, value: &str) -> Result {
    if let Ok(style) = property(e.as_ref(), "style").dyn_into::<web_sys::CssStyleDeclaration>() {
        style.set_property(name, value)?;
    }
    Ok(())
}
pub fn display(id: &str, value: &str) -> Result {
    if let Some(e) = optional(id) {
        style(&e, "display", value)?;
    }
    Ok(())
}
pub fn disabled(id: &str, value: bool) -> Result {
    if let Some(e) = optional(id) {
        set(e.as_ref(), "disabled", &JsValue::from_bool(value))?;
    }
    Ok(())
}
pub fn hidden(id: &str, value: bool) -> Result {
    if let Some(e) = optional(id) {
        set(e.as_ref(), "hidden", &JsValue::from_bool(value))?;
    }
    Ok(())
}
pub fn focus(e: &Element) -> Result {
    if let Some(h) = e.dyn_ref::<HtmlElement>() {
        h.focus()?;
    }
    Ok(())
}
pub fn focus_id(id: &str) -> Result {
    if let Some(e) = optional(id) {
        focus(&e)?;
    }
    Ok(())
}
pub fn closest(event: &Event, selector: &str) -> Option<Element> {
    event
        .target()?
        .dyn_into::<Element>()
        .ok()?
        .closest(selector)
        .ok()
        .flatten()
}
pub fn bind(
    target: &EventTarget,
    event: &str,
    mut callback: impl FnMut(Event) -> Result + 'static,
) -> Result {
    let c = Closure::<dyn FnMut(Event)>::new(move |event| {
        if let Err(e) = callback(event) {
            web_sys::console::error_1(&e);
        }
    });
    target.add_event_listener_with_callback(event, c.as_ref().unchecked_ref())?;
    c.forget();
    Ok(())
}
pub fn on(id: &str, event: &str, callback: impl FnMut(Event) -> Result + 'static) -> Result {
    if let Some(e) = optional(id) {
        bind(e.as_ref(), event, callback)?;
    }
    Ok(())
}
pub fn append(parent: &Element, tag: &str, class: &str, text: &str) -> Result<Element> {
    let e = document()?.create_element(tag)?;
    if !class.is_empty() {
        e.set_class_name(class);
    }
    e.set_text_content(Some(text));
    parent.append_child(&e)?;
    Ok(e)
}
pub fn append_units(parent: &Element, tag: &str, class: &str, text: &[u16]) -> Result<Element> {
    let element = append(parent, tag, class, "")?;
    set(element.as_ref(), "textContent", &js_string(text))?;
    Ok(element)
}
pub fn clear(e: &Element) {
    e.set_text_content(Some(""));
}
/// Rust controls the allowed element/attribute set. The inert template uses
/// the browser's HTML parser and serializer, as the original sanitizer did.
pub fn markdown(source: &str) -> Result<String> {
    let units = markdown_units(&text::units(source))?;
    String::from_utf16(&units).map_err(|error| JsValue::from_str(&error.to_string()))
}
pub fn markdown_units(source: &[u16]) -> Result<Vec<u16>> {
    let masked = text::Masked::new(&[source]);
    let template = document()?.create_element("template")?;
    set(
        template.as_ref(),
        "innerHTML",
        &js_string(&masked.decode(&crate::core::markdown(&masked.encode(source)))),
    )?;
    let content = property(template.as_ref(), "content").dyn_into::<web_sys::DocumentFragment>()?;
    let elements = content.query_selector_all("*")?;
    for i in 0..elements.length() {
        let Some(element) = elements
            .item(i)
            .and_then(|node| node.dyn_into::<Element>().ok())
        else {
            continue;
        };
        let tag = element.tag_name().to_ascii_lowercase();
        if !matches!(
            tag.as_str(),
            "h1" | "h2"
                | "h3"
                | "h4"
                | "h5"
                | "h6"
                | "p"
                | "ul"
                | "ol"
                | "li"
                | "strong"
                | "em"
                | "code"
                | "pre"
                | "table"
                | "thead"
                | "tbody"
                | "tr"
                | "th"
                | "td"
                | "blockquote"
                | "br"
                | "hr"
        ) {
            if let Some(parent) = element.parent_node() {
                while let Some(child) = element.first_child() {
                    parent.insert_before(&child, Some(&element))?;
                }
                parent.remove_child(&element)?;
            }
            continue;
        }
        let attributes = element.attributes();
        let names: Vec<_> = (0..attributes.length())
            .filter_map(|j| attributes.item(j).map(|a| a.name()))
            .collect();
        for name in names {
            if !matches!(name.as_str(), "class" | "style" | "start" | "align") {
                element.remove_attribute(&name)?;
            }
        }
    }
    Ok(string_units(&property(template.as_ref(), "innerHTML")))
}
pub fn render_nodes(parent: &Element, node: &crate::core::DomNode) -> Result {
    clear(parent);
    for child in &node.children {
        render_node(parent, child)?;
    }
    Ok(())
}
fn render_node(parent: &Element, node: &crate::core::DomNode) -> Result<Element> {
    let e = append(parent, &node.tag, &node.class_name, &node.text)?;
    if let Some(units) = &node.units {
        set(e.as_ref(), "textContent", &js_string(units))?;
    }
    for child in &node.children {
        render_node(&e, child)?;
    }
    Ok(e)
}

thread_local! {static TIMERS: RefCell<BTreeMap<i32, Closure<dyn FnMut()>>> = RefCell::new(BTreeMap::new());}
pub fn timeout(delay: i32, callback: impl FnOnce() -> Result + 'static) -> Result<i32> {
    let id = Rc::new(Cell::new(0));
    let callback_id = id.clone();
    let mut callback = Some(callback);
    let closure = Closure::<dyn FnMut()>::new(move || {
        if let Some(f) = callback.take()
            && let Err(e) = f()
        {
            web_sys::console::error_1(&e);
        }
        TIMERS.with(|timers| {
            timers.borrow_mut().remove(&callback_id.get());
        });
    });
    let handle = window()?.set_timeout_with_callback_and_timeout_and_arguments_0(
        closure.as_ref().unchecked_ref(),
        delay,
    )?;
    id.set(handle);
    TIMERS.with(|timers| {
        timers.borrow_mut().insert(handle, closure);
    });
    Ok(handle)
}
pub fn cancel_timer(id: Option<i32>) {
    if let Some(id) = id {
        if let Ok(w) = window() {
            w.clear_timeout_with_handle(id);
        }
        TIMERS.with(|timers| {
            timers.borrow_mut().remove(&id);
        });
    }
}
pub fn storage_get(key: &str) -> Option<String> {
    window().ok()?.local_storage().ok()??.get_item(key).ok()?
}
pub fn storage_set(key: &str, value: &str) {
    if let Ok(Some(s)) = window().and_then(|w| w.local_storage()) {
        let _ = s.set_item(key, value);
    }
}
pub fn storage_remove(key: &str) {
    if let Ok(Some(s)) = window().and_then(|w| w.local_storage()) {
        let _ = s.remove_item(key);
    }
}
pub fn date() -> String {
    js_sys::Date::new_0()
        .to_locale_date_string("ko-KR", &JsValue::UNDEFINED)
        .as_string()
        .unwrap_or_default()
}
pub fn legacy_copy(text: &str) -> bool {
    legacy_copy_js(&JsValue::from_str(text))
}
pub fn legacy_copy_js(text: &JsValue) -> bool {
    let attempt = || -> Result<bool> {
        let doc = document()?;
        let body = doc.body().ok_or(JsValue::NULL)?;
        let ta = doc
            .create_element("textarea")?
            .dyn_into::<HtmlTextAreaElement>()?;
        set(ta.as_ref(), "value", text)?;
        ta.style().set_property("position", "fixed")?;
        ta.style().set_property("opacity", "0")?;
        body.append_child(&ta)?;
        ta.select();
        let copied = call(doc.as_ref(), "execCommand", &[JsValue::from_str("copy")])
            .ok()
            .and_then(|v| v.as_bool())
            .unwrap_or(false);
        let _ = body.remove_child(&ta);
        Ok(copied)
    };
    attempt().unwrap_or(false)
}
pub async fn copy(text: &str) -> bool {
    copy_js(&JsValue::from_str(text)).await
}
pub async fn copy_js(text: &JsValue) -> bool {
    if let Ok(w) = window() {
        let clipboard = property(w.navigator().as_ref(), "clipboard");
        if let Ok(promise) = call(&clipboard, "writeText", std::slice::from_ref(text))
            .and_then(|v| v.dyn_into::<js_sys::Promise>())
            && JsFuture::from(promise).await.is_ok()
        {
            return true;
        }
    }
    legacy_copy_js(text)
}
pub fn copy_button(id: &str, content: String, reset: String, reset_html: bool) -> Result {
    copy_button_js(id, JsValue::from_str(&content), reset, reset_html)
}
pub fn copy_button_js(id: &str, content: JsValue, reset: String, reset_html: bool) -> Result {
    let button = get(id)?;
    let action = property(button.as_ref(), "__rustCopyAction")
        .as_f64()
        .unwrap_or(0.0)
        + 1.0;
    set(
        button.as_ref(),
        "__rustCopyAction",
        &JsValue::from_f64(action),
    )?;
    wasm_bindgen_futures::spawn_local(async move {
        let ok = copy_js(&content).await;
        if property(button.as_ref(), "__rustCopyAction").as_f64() != Some(action) {
            return;
        }
        button.set_text_content(Some(if ok {
            "✅ 복사됨"
        } else {
            "❌ 복사 실패"
        }));
        cancel_timer(
            property(button.as_ref(), "__rustCopyTimer")
                .as_f64()
                .map(|v| v as i32),
        );
        let reset_button = button.clone();
        if let Ok(timer) = timeout(2000, move || {
            if reset_html {
                reset_button.set_inner_html(&reset);
            } else {
                reset_button.set_text_content(Some(&reset));
            }
            set(reset_button.as_ref(), "__rustCopyTimer", &JsValue::NULL)
        }) {
            let _ = set(
                button.as_ref(),
                "__rustCopyTimer",
                &JsValue::from_f64(timer as f64),
            );
        }
    });
    Ok(())
}
pub fn download(text: &str, mime: &str, filename: &str, revoke_delay: i32) -> Result {
    download_js(
        &JsValue::from_str(text),
        mime,
        &JsValue::from_str(filename),
        revoke_delay,
    )
}
pub fn download_js(text: &JsValue, mime: &str, filename: &JsValue, revoke_delay: i32) -> Result {
    let parts = Array::new();
    parts.push(text);
    let options = web_sys::BlobPropertyBag::new();
    options.set_type(mime);
    let blob = web_sys::Blob::new_with_str_sequence_and_options(&parts, &options)?;
    let url = web_sys::Url::create_object_url_with_blob(&blob)?;
    let result = (|| -> Result {
        let d = document()?;
        let body = d.body().ok_or(JsValue::NULL)?;
        let a = d
            .create_element("a")?
            .dyn_into::<web_sys::HtmlAnchorElement>()?;
        a.set_href(&url);
        set(a.as_ref(), "download", filename)?;
        body.append_child(&a)?;
        let clicked = call(a.as_ref(), "click", &[]).map(|_| ());
        let _ = body.remove_child(&a);
        clicked
    })();
    if revoke_delay > 0 {
        let _ = timeout(revoke_delay, move || web_sys::Url::revoke_object_url(&url));
    } else {
        let _ = web_sys::Url::revoke_object_url(&url);
    }
    result
}
pub struct FileRead {
    reader: web_sys::FileReader,
    promise: js_sys::Promise,
    loaded: Closure<dyn FnMut(Event)>,
    failed: Closure<dyn FnMut(Event)>,
}
impl FileRead {
    pub async fn text(self) -> Option<String> {
        JsFuture::from(self.promise.clone()).await.ok()?.as_string()
    }
}
impl Drop for FileRead {
    fn drop(&mut self) {
        self.reader.set_onload(None);
        self.reader.set_onerror(None);
        self.reader.set_onabort(None);
    }
}
/// Start FileReader during the change event, before another selection can alter
/// the input. The owner retains its callbacks until the original load completes.
pub fn read_file(id: &str, max: f64) -> Result<Option<FileRead>> {
    let Some(input) = optional(id) else {
        return Ok(None);
    };
    let Ok(files) = property(input.as_ref(), "files").dyn_into::<web_sys::FileList>() else {
        return Ok(None);
    };
    let Some(file) = files.item(0) else {
        return Ok(None);
    };
    if file.size() > max {
        set(input.as_ref(), "value", &JsValue::from_str(""))?;
        return Err(JsValue::from_str(&format!(
            "파일 크기가 최대 허용치({}KB)를 초과했습니다.",
            max / 1024.0
        )));
    }
    let reader = web_sys::FileReader::new()?;
    let mut resolve = None;
    let promise = js_sys::Promise::new(&mut |done, _| resolve = Some(done));
    let resolve = resolve.ok_or_else(|| JsValue::from_str("FileReader promise unavailable"))?;
    let completed = reader.clone();
    let loaded_resolve = resolve.clone();
    let loaded = Closure::new(move |_: Event| {
        let result = completed.result().unwrap_or(JsValue::UNDEFINED);
        let _ = loaded_resolve.call1(&JsValue::UNDEFINED, &result);
    });
    // The original has no error callback and keeps the current input/status.
    // Resolve without text to retain that behavior and release Rust callbacks.
    let failed = Closure::new(move |_: Event| {
        let _ = resolve.call1(&JsValue::UNDEFINED, &JsValue::UNDEFINED);
    });
    let pending = FileRead {
        reader,
        promise,
        loaded,
        failed,
    };
    pending
        .reader
        .set_onload(Some(pending.loaded.as_ref().unchecked_ref()));
    pending
        .reader
        .set_onerror(Some(pending.failed.as_ref().unchecked_ref()));
    pending
        .reader
        .set_onabort(Some(pending.failed.as_ref().unchecked_ref()));
    pending.reader.read_as_text(&file)?;
    Ok(Some(pending))
}
pub fn json_value(value: &serde_json::Value) -> Result<JsValue> {
    js_sys::JSON::parse(
        &domain::port::json_stringify(value, false).map_err(|e| JsValue::from_str(&e))?,
    )
}
pub async fn request(
    url: &str,
    body: &serde_json::Value,
    abort: Option<&web_sys::AbortController>,
) -> Result<web_sys::Response> {
    let init = web_sys::RequestInit::new();
    init.set_method("POST");
    let headers = web_sys::Headers::new()?;
    headers.set("Content-Type", "application/json")?;
    init.set_headers(&headers);
    init.set_body(&JsValue::from_str(
        &domain::port::json_stringify(body, false).map_err(|e| JsValue::from_str(&e))?,
    ));
    if let Some(a) = abort {
        init.set_signal(Some(&a.signal()));
    }
    JsFuture::from(window()?.fetch_with_str_and_init(url, &init))
        .await?
        .dyn_into()
}
pub fn is_abort(error: &JsValue) -> bool {
    property(error, "name").as_string().as_deref() == Some("AbortError")
}
pub fn theme(button: &str, generator: bool) -> Result {
    let saved = storage_get("krds-theme");
    let prefers = window()?
        .match_media(if generator {
            "(prefers-color-scheme:dark)"
        } else {
            "(prefers-color-scheme: dark)"
        })?
        .is_some_and(|m| m.matches());
    let initial = if generator {
        saved
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| if prefers { "dark" } else { "light" }.into())
    } else {
        if saved.as_deref() == Some("dark") || (saved.is_none() && prefers) {
            "dark".into()
        } else {
            "light".into()
        }
    };
    apply_theme(button, &initial, generator)?;
    let id = button.to_owned();
    on(button, "click", move |_| {
        let dark = document()?
            .document_element()
            .and_then(|e| e.get_attribute("data-theme"))
            .as_deref()
            == Some("dark");
        let next = if dark { "light" } else { "dark" };
        apply_theme(&id, next, generator)?;
        if !generator {
            storage_set("krds-theme", next);
        }
        Ok(())
    })
}
fn apply_theme(button: &str, theme: &str, generator: bool) -> Result {
    if let Some(root) = document()?.document_element() {
        root.set_attribute("data-theme", theme)?;
    }
    attr(
        button,
        "aria-label",
        if theme == "dark" {
            "라이트모드 전환"
        } else {
            "다크모드 전환"
        },
    )?;
    if generator {
        if let Some(moon) = query(".gen-icon-moon") {
            style(
                &moon,
                "display",
                if theme == "dark" { "none" } else { "block" },
            )?;
        }
        if let Some(sun) = query(".gen-icon-sun") {
            style(
                &sun,
                "display",
                if theme == "dark" { "block" } else { "none" },
            )?;
        }
        storage_set("krds-theme", theme);
    }
    Ok(())
}
pub fn js_slice(s: &str, end: u32) -> JsValue {
    JsString::from(s).slice(0, end).into()
}
