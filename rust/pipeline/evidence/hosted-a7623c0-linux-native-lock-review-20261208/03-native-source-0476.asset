//! Verification-only facade calling the production Rust graph constructors.

#![forbid(unsafe_code)]

use js_sys::{Function, Reflect};
use wasm_bindgen::{JsCast, JsValue, closure::Closure};

fn error(value: JsValue) -> String {
    let field = |key: &str| {
        Reflect::get(&value, &key.into())
            .ok()
            .and_then(|v| v.as_string())
            .unwrap_or_default()
    };
    format!("{}: {}", field("name"), field("message"))
}

/// Characterizes primitive inputs, property getters and default-hint string addition.
pub fn graph_boundary(input: String) -> Result<String, String> {
    let spec = js_sys::JSON::parse(&input).map_err(error)?;
    let field = |key: &str| Reflect::get(&spec, &key.into()).map_err(error);
    let value = if field("absent")?.is_truthy() {
        JsValue::UNDEFINED
    } else {
        field("value")?
    };
    let mut callbacks = Vec::<Closure<dyn FnMut() -> JsValue>>::new();
    let color_spec = field("colorObject")?;
    if color_spec.is_truthy() {
        let color = js_sys::Object::new();
        for (method, key) in [("valueOf", "primitive"), ("toString", "string")] {
            let result = Reflect::get(&color_spec, &key.into()).map_err(error)?;
            let callback = Closure::<dyn FnMut() -> JsValue>::new(move || result.clone());
            Reflect::set(&color, &method.into(), callback.as_ref()).map_err(error)?;
            callbacks.push(callback);
        }
        Reflect::set(&value, &"color".into(), &color).map_err(error)?;
    }
    let getter = field("getter")?;
    if getter.is_truthy() {
        let name = Reflect::get(&getter, &"name".into()).map_err(error)?;
        let constructor: Function = Reflect::get(&js_sys::global(), &name)
            .map_err(error)?
            .dyn_into()
            .map_err(error)?;
        let message = Reflect::get(&getter, &"message".into()).map_err(error)?;
        let failure = constructor
            .call1(&JsValue::UNDEFINED, &message)
            .map_err(error)?;
        let callback = Closure::<dyn FnMut() -> JsValue>::new(move || {
            wasm_bindgen::throw_val(failure.clone())
        });
        let descriptor = js_sys::Object::new();
        Reflect::set(&descriptor, &"enumerable".into(), &true.into()).map_err(error)?;
        Reflect::set(&descriptor, &"get".into(), callback.as_ref()).map_err(error)?;
        let key = Reflect::get(&getter, &"key".into()).map_err(error)?;
        Reflect::define_property(value.unchecked_ref::<js_sys::Object>(), &key, &descriptor)
            .map_err(error)?;
        callbacks.push(callback);
    }
    let index = field("index")?;
    let index = if index.is_truthy() { index } else { 0.into() };
    let result = if field("fn")? == "buildVisNode" {
        krds_web_common::functional::vis_node(&value)
    } else {
        krds_web_common::functional::vis_edge_value(&value, &index)
    };
    let output = js_sys::Object::new();
    let serialized = result.and_then(|result| {
        Reflect::set(&output, &"value".into(), &result)?;
        js_sys::JSON::stringify(&output)
    });
    match serialized {
        Ok(json) => Ok(String::from(json)),
        Err(failure) => {
            let details = js_sys::Object::new();
            for key in ["name", "message"] {
                Reflect::set(
                    &details,
                    &key.into(),
                    &Reflect::get(&failure, &key.into()).map_err(error)?,
                )
                .map_err(error)?;
            }
            let output = js_sys::Object::new();
            Reflect::set(&output, &"error".into(), &details).map_err(error)?;
            js_sys::JSON::stringify(&output)
                .map(String::from)
                .map_err(error)
        }
    }
}
