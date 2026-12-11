#![forbid(unsafe_code)]
mod archive;
mod before_after;
mod dictionary;
mod dom;
pub mod functional;
mod graph;
mod graph_physics;
mod graph_radar;
mod home;
mod ontology;
mod presentations;
mod shared;
pub use before_after::{set_lint_handler, set_lint_value_handler};

use std::cell::Cell;
thread_local! { static INITIALIZED: Cell<bool> = const { Cell::new(false) }; }

/// Initialize common/page browser behavior once after the DOM is available.
pub fn init() -> Result<(), wasm_bindgen::JsValue> {
    if INITIALIZED.with(|flag| flag.replace(true)) {
        return Ok(());
    }
    if dom::id("graph").is_some() && dom::id("btn-cross").is_some() {
        return graph::init();
    }
    if dom::id("question").is_some() && dom::id("askBtn").is_some() {
        return ontology::init();
    }
    if dom::id("wrapper").is_some() && dom::id("btn-prev").is_some() {
        return presentations::init_sema();
    }
    if dom::id("slide-container").is_some() && dom::id("help-overlay").is_some() {
        return presentations::init_deck(false);
    }
    if dom::id("sc").is_some() && dom::id("pbar").is_some() {
        return presentations::init_deck(true);
    }
    shared::init_base()?;
    let path = shared::base().relative(&dom::window()?.location().pathname()?);
    if dom::query(".arc-tab").is_some() {
        shared::bootstrap_theme(false)?;
        return archive::init();
    }
    if dom::id("seminarOverlay").is_some() || path.ends_with("/before-after.html") {
        shared::bootstrap_theme(false)?;
        return before_after::init();
    }
    if dom::id("dictBody").is_some() {
        shared::bootstrap_theme(false)?;
        shared::init_navigation()?;
        return dictionary::init(
            dom::id("fullGlossaryTotal").is_some() || path.ends_with("/full.html"),
        );
    }
    if dom::query(".pl-card").is_some() || path.ends_with("/prompt-library.html") {
        shared::bootstrap_theme(false)?;
        shared::init_navigation()?;
        shared::init_prompt_copy()?;
        return home::init_prompt_library();
    }
    if dom::id("sectionSearchInput").is_some() || path == "/" || path == "/index.html" {
        shared::bootstrap_theme(false)?;
        return home::init();
    }
    if dom::query(".lnb-tree").is_some()
        || ["/principles/", "/corpus/", "/case-studies/"]
            .iter()
            .any(|prefix| path.starts_with(prefix))
    {
        shared::bootstrap_theme(false)?;
        return shared::init_navigation();
    }
    if dom::query(".site-drawer").is_some() {
        shared::init_drawer(false)?;
    }
    Ok(())
}

/// Standalone browser verification binding; integrated Rust callers use init directly.
#[wasm_bindgen::prelude::wasm_bindgen(js_name = initCommon)]
pub fn init_common_binding() -> Result<(), wasm_bindgen::JsValue> {
    init()
}
