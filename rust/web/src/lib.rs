//! One browser entry point joins the gated Rust domain and DOM libraries.
#![forbid(unsafe_code)]

#[cfg(target_arch = "wasm32")]
use wasm_bindgen::prelude::*;

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen(start)]
pub fn start() -> Result<(), JsValue> {
    let document = web_sys::window()
        .and_then(|window| window.document())
        .ok_or_else(|| js_sys::Error::new("document is unavailable"))?;
    if let Some(script) = document.query_selector("script[data-krds-wasm]")?
        && let Some(script) = script.dyn_ref::<web_sys::HtmlScriptElement>()
        && let Some(root) = document.document_element()
    {
        let url = web_sys::Url::new(&script.src())?;
        if let Some(prefix) = url.pathname().strip_suffix("/wasm/boot.js") {
            root.set_attribute("data-krds-site-root", prefix)?;
        }
    }
    krds_web_common::set_lint_value_handler(|text| {
        let text = js_sys::JsString::from(text.clone());
        let units = (0..text.length())
            .map(|index| text.char_code_at(index) as u16)
            .collect::<Vec<_>>();
        let output = domain::port::lint(
            serde_json::json!({"$utf16": units}),
            serde_json::json!({"$undefined": true}),
        )
        .map_err(|error| js_sys::Error::new(&error))?;
        let output = domain::port::json_stringify(&output, false)
            .map_err(|error| js_sys::Error::new(&error))?;
        js_sys::JSON::parse(&output)
    });
    krds_web_common::init()?;
    krds_web_product::init()
}
