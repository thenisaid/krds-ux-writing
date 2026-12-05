use js_sys::{Array, Function, Reflect};
use wasm_bindgen::{JsCast, JsValue, closure::Closure};
use web_sys::{Document, Element, Event, EventTarget, HtmlElement, Window};

pub type Result<T = ()> = std::result::Result<T, JsValue>;

pub fn window() -> Result<Window> {
    web_sys::window().ok_or_else(|| js_sys::Error::new("window is unavailable").into())
}
pub fn document() -> Result<Document> {
    window()?
        .document()
        .ok_or_else(|| js_sys::Error::new("document is unavailable").into())
}
pub fn id(name: &str) -> Option<Element> {
    document().ok()?.get_element_by_id(name)
}
pub fn query(selector: &str) -> Option<Element> {
    document().ok()?.query_selector(selector).ok().flatten()
}
pub fn all(selector: &str) -> Vec<Element> {
    document()
        .map(|d| within(d.as_ref(), selector))
        .unwrap_or_default()
}
pub fn within(root: &JsValue, selector: &str) -> Vec<Element> {
    let Ok(value) = call(root, "querySelectorAll", &[selector.into()]) else {
        return vec![];
    };
    let length = get(&value, "length").as_f64().unwrap_or_default() as u32;
    (0..length)
        .filter_map(|i| Reflect::get(&value, &i.into()).ok()?.dyn_into().ok())
        .collect()
}
pub fn get(object: &JsValue, key: &str) -> JsValue {
    Reflect::get(object, &key.into()).unwrap_or(JsValue::UNDEFINED)
}
pub fn put(object: &JsValue, key: &str, value: &JsValue) -> Result {
    Reflect::set(object, &key.into(), value).map(|_| ())
}
pub fn call(object: &JsValue, method: &str, args: &[JsValue]) -> Result<JsValue> {
    // Reflect requires an object; native string methods accept the primitive as this.
    let boxed = if object.is_string() {
        let constructor: Function =
            Reflect::get(&js_sys::global(), &"Object".into())?.dyn_into()?;
        constructor.call1(&JsValue::UNDEFINED, object)?
    } else {
        object.clone()
    };
    let function: Function = Reflect::get(&boxed, &method.into())?.dyn_into()?;
    let values = args.iter().cloned().collect::<Array>();
    function.apply(object, &values)
}
pub fn js_string(value: &JsValue) -> String {
    call(&js_sys::global(), "String", std::slice::from_ref(value))
        .ok()
        .and_then(|s| s.as_string())
        .unwrap_or_default()
}
pub fn native_string(value: &JsValue) -> Result<JsValue> {
    call(&js_sys::global(), "String", std::slice::from_ref(value))
}
pub fn replace_value(
    value: &JsValue,
    pattern: &str,
    flags: &str,
    replacement: &str,
) -> Result<JsValue> {
    call(
        value,
        "replace",
        &[
            js_sys::RegExp::new(pattern, flags).into(),
            replacement.into(),
        ],
    )
}
pub fn escape_value(value: &JsValue, apostrophe: bool) -> Result<JsValue> {
    escape_raw_value(
        &if value.is_truthy() {
            value.clone()
        } else {
            "".into()
        },
        apostrophe,
    )
}
pub fn escape_raw_value(value: &JsValue, apostrophe: bool) -> Result<JsValue> {
    let mut value = native_string(value)?;
    for (pattern, replacement) in [
        ("&", "&amp;"),
        ("<", "&lt;"),
        (">", "&gt;"),
        ("\"", "&quot;"),
    ] {
        value = replace_value(&value, pattern, "g", replacement)?;
    }
    if apostrophe {
        value = replace_value(&value, "'", "g", "&#39;")?;
    }
    Ok(value)
}
pub fn string_or_empty(value: &JsValue) -> String {
    if value.is_truthy() {
        js_string(value)
    } else {
        String::new()
    }
}
pub fn json(value: &JsValue) -> Result<String> {
    js_sys::JSON::stringify(value).map(String::from)
}
pub fn parse(value: &str) -> Result<JsValue> {
    js_sys::JSON::parse(value)
}
pub fn object() -> JsValue {
    js_sys::Object::new().into()
}
pub fn arr(items: impl IntoIterator<Item = JsValue>) -> JsValue {
    items.into_iter().collect::<Array>().into()
}
pub fn attr(el: &Element, name: &str) -> String {
    el.get_attribute(name).unwrap_or_default()
}
pub fn class(el: &Element, name: &str, value: bool) -> Result {
    el.class_list().toggle_with_force(name, value).map(|_| ())
}
pub fn text(el: &Element) -> String {
    el.text_content().unwrap_or_default()
}
pub fn set_text(el: Option<&Element>, value: &str) {
    if let Some(el) = el {
        el.set_text_content(Some(value));
    }
}
pub fn style(el: &Element, name: &str, value: &str) -> Result {
    if let Some(el) = el.dyn_ref::<HtmlElement>() {
        el.style().set_property(name, value)?;
    }
    Ok(())
}
pub fn value(el: &Element) -> String {
    string_or_empty(&get(el.as_ref(), "value"))
}
pub fn set_value(el: &Element, value: &str) -> Result {
    put(el.as_ref(), "value", &value.into())
}
pub fn hidden(el: &Element, value: bool) -> Result {
    put(el.as_ref(), "hidden", &value.into())?;
    if value {
        el.set_attribute("hidden", "")
    } else {
        el.remove_attribute("hidden")
    }
}
pub fn disabled(el: &Element, value: bool) -> Result {
    put(el.as_ref(), "disabled", &value.into())
}
pub fn target(event: &Event) -> Option<Element> {
    event.target()?.dyn_into().ok()
}
pub fn closest(el: Option<&Element>, selector: &str) -> Option<Element> {
    el?.closest(selector).ok().flatten()
}
pub fn active() -> Option<Element> {
    document().ok()?.active_element()
}
pub fn focus(el: &Element, prevent_scroll: bool) -> Result {
    if !prevent_scroll {
        return call(el.as_ref(), "focus", &[]).map(|_| ());
    }
    let options = object();
    put(&options, "preventScroll", &true.into())?;
    call(el.as_ref(), "focus", &[options]).map(|_| ())
}
pub fn click(el: &Element) -> Result {
    call(el.as_ref(), "click", &[]).map(|_| ())
}
pub fn reflow(el: &Element) {
    let _ = get(el.as_ref(), "offsetWidth");
}
pub fn on(
    target: &EventTarget,
    name: &str,
    mut action: impl FnMut(Event) -> Result + 'static,
) -> Result {
    let callback = Closure::<dyn FnMut(Event)>::new(move |event| {
        if let Err(error) = action(event) {
            wasm_bindgen::throw_val(error);
        }
    });
    target.add_event_listener_with_callback(name, callback.as_ref().unchecked_ref())?;
    callback.forget();
    Ok(())
}
pub fn onclick(el: &Element, mut action: impl FnMut(Event) -> Result + 'static) -> Result {
    let callback = Closure::<dyn FnMut(Event)>::new(move |event| {
        if let Err(error) = action(event) {
            wasm_bindgen::throw_val(error);
        }
    });
    put(el.as_ref(), "onclick", callback.as_ref())?;
    callback.forget();
    Ok(())
}
pub fn on_passive(
    target: &EventTarget,
    name: &str,
    mut action: impl FnMut(Event) -> Result + 'static,
) -> Result {
    let callback = Closure::<dyn FnMut(Event)>::new(move |event| {
        if let Err(error) = action(event) {
            wasm_bindgen::throw_val(error);
        }
    });
    let options = object();
    put(&options, "passive", &true.into())?;
    call(
        target.as_ref(),
        "addEventListener",
        &[name.into(), callback.as_ref().clone(), options],
    )?;
    callback.forget();
    Ok(())
}
pub fn later(ms: i32, action: impl FnOnce() -> Result + 'static) -> Result<i32> {
    let callback = Closure::once_into_js(move || {
        if let Err(error) = action() {
            wasm_bindgen::throw_val(error);
        }
    });
    window()?.set_timeout_with_callback_and_timeout_and_arguments_0(callback.unchecked_ref(), ms)
}
pub fn frame(action: impl FnOnce() -> Result + 'static) -> Result {
    let callback = Closure::once_into_js(move || {
        if let Err(error) = action() {
            wasm_bindgen::throw_val(error);
        }
    });
    window()?
        .request_animation_frame(callback.unchecked_ref())
        .map(|_| ())
}
pub fn lower(value: &str) -> String {
    String::from(js_sys::JsString::from(value).to_lower_case())
}
pub fn replace(value: &str, pattern: &str, flags: &str, replacement: &str) -> String {
    call(
        &value.into(),
        "replace",
        &[
            js_sys::RegExp::new(pattern, flags).into(),
            replacement.into(),
        ],
    )
    .map(|s| js_string(&s))
    .unwrap_or_default()
}
pub fn matches(value: &str, pattern: &str, flags: &str) -> Option<Vec<String>> {
    js_sys::RegExp::new(pattern, flags)
        .exec(value)
        .map(|a| a.iter().map(|v| string_or_empty(&v)).collect())
}
pub fn split(value: &str, pattern: &str, flags: &str) -> Vec<String> {
    call(
        &value.into(),
        "split",
        &[js_sys::RegExp::new(pattern, flags).into()],
    )
    .map(|v| Array::from(&v).iter().map(|v| js_string(&v)).collect())
    .unwrap_or_default()
}
pub fn js_trim(value: &str) -> String {
    String::from(js_sys::JsString::from(value).trim())
}
pub fn storage_get(session: bool, key: &str) -> Option<String> {
    let w = window().ok()?;
    let storage = if session {
        w.session_storage()
    } else {
        w.local_storage()
    }
    .ok()
    .flatten()?;
    storage.get_item(key).ok().flatten()
}
pub fn storage_set(session: bool, key: &str, value: &str) -> bool {
    let Ok(w) = window() else {
        return false;
    };
    let storage = if session {
        w.session_storage()
    } else {
        w.local_storage()
    };
    storage
        .ok()
        .flatten()
        .is_some_and(|s| s.set_item(key, value).is_ok())
}
pub fn prefers_dark() -> bool {
    window()
        .ok()
        .and_then(|w| w.match_media("(prefers-color-scheme: dark)").ok().flatten())
        .is_some_and(|q| q.matches())
}
pub fn width() -> f64 {
    window()
        .ok()
        .and_then(|w| w.inner_width().ok())
        .and_then(|v| v.as_f64())
        .unwrap_or_default()
}
pub fn height() -> f64 {
    window()
        .ok()
        .and_then(|w| w.inner_height().ok())
        .and_then(|v| v.as_f64())
        .unwrap_or_default()
}
pub fn text_entry(el: Option<&Element>) -> bool {
    el.is_some_and(|el| {
        matches!(el.tag_name().as_str(), "INPUT" | "TEXTAREA" | "SELECT")
            || get(el.as_ref(), "isContentEditable").as_bool() == Some(true)
    })
}
pub fn interactive(el: Option<&Element>) -> bool {
    el.is_some_and(|el| {
        matches!(
            el.tag_name().as_str(),
            "BUTTON" | "A" | "INPUT" | "SELECT" | "TEXTAREA" | "SUMMARY"
        ) || get(el.as_ref(), "isContentEditable").as_bool() == Some(true)
    })
}
pub fn escape(value: &str, apostrophe: bool) -> String {
    let result = value
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;");
    if apostrophe {
        result.replace('\'', "&#39;")
    } else {
        result
    }
}

pub async fn fetch_text(url: &str) -> Result<String> {
    let value = wasm_bindgen_futures::JsFuture::from(window()?.fetch_with_str(url)).await?;
    let response: web_sys::Response = value.dyn_into()?;
    if !response.ok() {
        return Err(js_sys::Error::new(&format!("HTTP {}", response.status())).into());
    }
    let text = wasm_bindgen_futures::JsFuture::from(response.text()?).await?;
    Ok(js_string(&text))
}
