use crate::{core, dom as d};
use serde_json::{Value, json};
use std::{cell::RefCell, rc::Rc};

#[derive(Default)]
struct State {
    exceptions: Vec<Value>,
    last: Option<Value>,
}
const EMPTY: &str = "검사 버튼을 누르면 결과가 여기에 표시됩니다.";
fn empty(message: &str) -> d::Result {
    let panel = d::get("result-panel")?;
    d::clear(&panel);
    d::append(&panel, "p", "empty-state", message)?;
    Ok(())
}
fn status(result: &Value) -> d::Result {
    d::render_nodes(
        &d::get("rulepack-status")?,
        &core::rulepack_status(result, true),
    )
}
fn render(state: &State) -> d::Result {
    if let Some(result) = &state.last {
        d::render_nodes(
            &d::get("result-panel")?,
            &core::offline_result(result, &state.exceptions),
        )?;
    }
    Ok(())
}
pub fn init() -> d::Result {
    if d::optional("input-text").is_none() {
        return Ok(());
    }
    if [
        "lint-btn",
        "clear-btn",
        "result-panel",
        "rulepack-input",
        "rulepack-file",
        "rulepack-apply-btn",
        "rulepack-status",
    ]
    .iter()
    .any(|id| d::optional(id).is_none())
    {
        return Ok(());
    }
    let state = Rc::new(RefCell::new(State::default()));
    let checked = state.clone();
    d::on("lint-btn", "click", move |_| {
        let input = d::value_units("input-text");
        if crate::text::trim(&input).is_empty() {
            return empty("검사할 문구를 입력하세요.");
        }
        checked.borrow_mut().last = Some(
            crate::engine::lint_units(&input, None)
                .map_err(|error| wasm_bindgen::JsValue::from_str(&error))?,
        );
        render(&checked.borrow())
    })?;
    let cleared = state.clone();
    d::on("clear-btn", "click", move |_| {
        d::set_value("input-text", "")?;
        cleared.borrow_mut().last = None;
        empty(EMPTY)?;
        d::focus_id("input-text")
    })?;
    let applied = state.clone();
    d::on("rulepack-apply-btn", "click", move |_| {
        let result = crate::engine::validate_units(&d::value_units("rulepack-input"));
        status(&result)?;
        if result["valid"].as_bool() == Some(true) {
            applied.borrow_mut().exceptions = result["data"]["entries"]
                .as_array()
                .cloned()
                .unwrap_or_default();
            render(&applied.borrow())?;
        }
        Ok(())
    })?;
    d::on("rulepack-file", "change", move |_| {
        match d::read_file("rulepack-file", 102400.0) {
            Ok(Some(pending)) => wasm_bindgen_futures::spawn_local(async move {
                if let Some(text) = pending.text().await {
                    let _ = d::set_value("rulepack-input", &text);
                }
            }),
            Ok(None) => {}
            Err(e) => {
                let message = e.as_string().unwrap_or_default();
                if !message.is_empty() {
                    status(&json!({"valid":false,"errors":[message]}))?;
                }
            }
        }
        Ok(())
    })?;
    Ok(())
}
