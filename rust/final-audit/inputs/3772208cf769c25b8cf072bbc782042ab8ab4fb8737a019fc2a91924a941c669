pub mod core;
pub mod text;

#[cfg(target_arch = "wasm32")]
pub mod dom;
#[cfg(target_arch = "wasm32")]
mod engine;
#[cfg(target_arch = "wasm32")]
mod generator;
#[cfg(target_arch = "wasm32")]
mod lint;
#[cfg(target_arch = "wasm32")]
mod offline;

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen::prelude::wasm_bindgen]
pub fn init() -> Result<(), wasm_bindgen::JsValue> {
    let path = dom::window()?.location().pathname()?;
    if dom::optional("genThemeToggle").is_some()
        || dom::optional("generator-form").is_some()
        || path.ends_with("/generator/")
        || path.ends_with("/generator/index.html")
    {
        dom::theme("genThemeToggle", true)?;
    }
    generator::init()?;
    lint::init()?;
    offline::init()?;
    Ok(())
}
