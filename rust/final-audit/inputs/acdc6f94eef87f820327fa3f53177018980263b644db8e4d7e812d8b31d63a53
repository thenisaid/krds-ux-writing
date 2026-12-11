//! Verification-only host: calls the real Rust common library and Rust domain linter.
use wasm_bindgen::prelude::*;

#[wasm_bindgen(js_name = physicsFixture)]
pub fn physics_fixture(input: String) -> Result<String, JsValue> {
    krds_web_common::functional::physics_api(input)
}

#[wasm_bindgen(js_name = initFixture)]
pub fn init_fixture() -> Result<(), JsValue> {
    // Verification-only exposure of the real Rust constructors for live-object cases.
    let node = wasm_bindgen::closure::Closure::<dyn FnMut(JsValue) -> JsValue>::new(|value| {
        krds_web_common::functional::vis_node(&value)
            .unwrap_or_else(|error| wasm_bindgen::throw_val(error))
    });
    js_sys::Reflect::set(&js_sys::global(), &"buildVisNode".into(), node.as_ref())?;
    node.forget();
    let edge = wasm_bindgen::closure::Closure::<dyn FnMut(JsValue, JsValue) -> JsValue>::new(
        |value, index| {
            krds_web_common::functional::vis_edge_value(&value, &index)
                .unwrap_or_else(|error| wasm_bindgen::throw_val(error))
        },
    );
    js_sys::Reflect::set(&js_sys::global(), &"buildVisEdge".into(), edge.as_ref())?;
    edge.forget();
    let pending = js_sys::Reflect::get(&js_sys::global(), &"__lintMode".into())?
        .as_string()
        .as_deref()
        == Some("pending");
    if !pending {
        krds_web_common::set_lint_value_handler(|text| {
            let mode = js_sys::Reflect::get(&js_sys::global(), &"__lintMode".into())?
                .as_string()
                .unwrap_or_default();
            if mode == "error" {
                return Err(js_sys::Error::new("fixture engine error").into());
            }
            if mode == "invalid" {
                return js_sys::JSON::parse("{\"issues\":[],\"summary\":{}}");
            }
            if mode == "custom" {
                return js_sys::Reflect::get(&js_sys::global(), &"__lintResult".into());
            }
            let text = text.unchecked_ref::<js_sys::JsString>();
            let units = (0..text.length())
                .map(|index| text.char_code_at(index) as u16)
                .collect::<Vec<_>>();
            let input = match String::from_utf16(&units) {
                Ok(text) => serde_json::Value::String(text),
                Err(_) => serde_json::json!({"$utf16":units}),
            };
            let value = domain::port::lint(input, serde_json::Value::Null)
                .map_err(|error| js_sys::Error::new(&error))?;
            let json = domain::port::json_stringify(&value, false)
                .map_err(|error| js_sys::Error::new(&error))?;
            js_sys::JSON::parse(&json)
        });
    }
    krds_web_common::init()
}
