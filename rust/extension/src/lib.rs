#[cfg(target_arch = "wasm32")]
mod content;
pub mod core;
#[cfg(not(target_arch = "wasm32"))]
pub mod icons;
#[cfg(target_arch = "wasm32")]
mod page_hook;
#[cfg(target_arch = "wasm32")]
mod popup;

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen::prelude::wasm_bindgen]
pub fn init_popup() -> Result<(), wasm_bindgen::JsValue> {
    popup::init()
}
#[cfg(target_arch = "wasm32")]
#[wasm_bindgen::prelude::wasm_bindgen]
pub fn init_content() -> Result<(), wasm_bindgen::JsValue> {
    content::init()
}
#[cfg(target_arch = "wasm32")]
#[wasm_bindgen::prelude::wasm_bindgen]
pub fn init_page_hook() -> Result<(), wasm_bindgen::JsValue> {
    page_hook::init()
}
