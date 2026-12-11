use crate::{dom::*, functional};
use js_sys::Array;
use std::{cell::RefCell, rc::Rc};
use wasm_bindgen::JsValue;
use web_sys::Element;

#[derive(Clone)]
struct Dictionary {
    input: Element,
    clear: Element,
    count: Element,
    empty: Element,
    table: Element,
    buttons: Vec<Element>,
    body: Element,
    rows: Vec<Element>,
    entries: Option<JsValue>,
    filter: Rc<RefCell<String>>,
    query: Rc<RefCell<JsValue>>,
}
impl Dictionary {
    fn sync_filter(&self, selected: &Element) -> Result {
        for button in &self.buttons {
            let active = button == selected;
            class(button, "active", active)?;
            button.set_attribute("aria-pressed", if active { "true" } else { "false" })?;
        }
        Ok(())
    }
    fn apply(&self) -> Result {
        let filter = self.filter.borrow().clone();
        let query = self.query.borrow().clone();
        let normalized = functional::normalize_dictionary_value(&query)?;
        let mut count = 0;
        if let Some(entries) = &self.entries {
            let result = Array::new();
            for entry in Array::from(entries).iter() {
                let haystack = native_string(&get(&entry, "banned"))?;
                let haystack = call(
                    &haystack,
                    "concat",
                    &[
                        " ".into(),
                        get(&entry, "alt"),
                        " ".into(),
                        get(&entry, "context"),
                        " ".into(),
                        get(&entry, "catLabel"),
                    ],
                )?;
                let haystack = functional::normalize_dictionary_value(&haystack)?;
                if (filter == "all" || get(&entry, "cat").as_string().as_deref() == Some(&filter))
                    && (!query.is_truthy()
                        || call(&haystack, "includes", std::slice::from_ref(&normalized))?
                            .as_bool()
                            == Some(true))
                {
                    result.push(&entry);
                    count += 1;
                }
            }
            put(
                self.body.as_ref(),
                "innerHTML",
                &functional::full_rows_value(result.as_ref())?,
            )?;
        } else {
            for row in &self.rows {
                let show = (filter == "all" || attr(row, "data-cat") == filter)
                    && (!query.is_truthy()
                        || call(
                            &functional::normalize_dictionary_value(&get(
                                row.as_ref(),
                                "textContent",
                            ))?,
                            "includes",
                            std::slice::from_ref(&normalized),
                        )?
                        .as_bool()
                            == Some(true));
                style(row, "display", if show { "" } else { "none" })?;
                if show {
                    count += 1;
                }
            }
        }
        self.count
            .set_inner_html(&format!("<strong>{count}</strong>개 용어"));
        style(
            &self.empty,
            "display",
            if count == 0 { "block" } else { "none" },
        )?;
        style(&self.table, "display", if count == 0 { "none" } else { "" })
    }
}
pub fn init(full: bool) -> Result {
    let (Some(input), Some(clear), Some(count), Some(empty), Some(table), Some(body)) = (
        id("searchInput"),
        id("searchClear"),
        id("resultCount"),
        id("emptyState"),
        query(".table-wrap table"),
        id("dictBody"),
    ) else {
        return Ok(());
    };
    let buttons = all(".filter-btn");
    let rows = all("#dictBody tr");
    if buttons.is_empty() || (!full && rows.is_empty()) {
        return Ok(());
    }
    let active = buttons
        .iter()
        .find(|btn| btn.class_list().contains("active"))
        .cloned();
    let raw = if full {
        let mut raw = get(window()?.as_ref(), "KRDS_JARGON_DICT");
        if !raw.is_truthy() {
            raw = parse(include_str!("../assets/jargon-dictionary.json"))?;
            put(window()?.as_ref(), "KRDS_JARGON_DICT", &raw)?;
        }
        raw
    } else {
        JsValue::UNDEFINED
    };
    let entries = if full {
        Some(functional::full_entries(&raw)?)
    } else {
        None
    };
    let current = if full {
        "all".into()
    } else {
        active
            .as_ref()
            .map(|btn| attr(btn, "data-cat"))
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| "all".into())
    };
    let state = Dictionary {
        query: Rc::new(RefCell::new(call(
            &get(input.as_ref(), "value"),
            "trim",
            &[],
        )?)),
        filter: Rc::new(RefCell::new(current)),
        input,
        clear,
        count,
        empty,
        table,
        body,
        rows,
        buttons,
        entries,
    };
    if let Some(entries) = &state.entries {
        let list = Array::from(entries);
        let mut counts = std::collections::HashMap::<String, u32>::new();
        counts.insert("all".into(), list.length());
        for entry in list.iter() {
            *counts.entry(js_string(&get(&entry, "cat"))).or_default() += 1;
        }
        for button in &state.buttons {
            if let Some(badge) = button.query_selector(".count")? {
                set_text(
                    Some(&badge),
                    &counts
                        .get(&attr(button, "data-cat"))
                        .copied()
                        .unwrap_or_default()
                        .to_string(),
                );
            }
        }
        set_text(id("fullGlossaryTotal").as_ref(), &list.length().to_string());
        set_text(id("fullGlossaryCategoryCount").as_ref(), "5");
        let generated = get(&raw, "generated");
        if let Some(el) = id("fullGlossaryGenerated") {
            put(
                el.as_ref(),
                "textContent",
                &if generated.is_truthy() {
                    native_string(&generated)?
                } else {
                    "-".into()
                },
            )?;
        }
    }
    for button in &state.buttons {
        let controller = state.clone();
        let element = button.clone();
        on(button.as_ref(), "click", move |_| {
            let filter = attr(&element, "data-cat");
            *controller.filter.borrow_mut() = if filter.is_empty() {
                "all".into()
            } else {
                filter
            };
            controller.sync_filter(&element)?;
            controller.apply()
        })?;
    }
    let controller = state.clone();
    on(state.input.as_ref(), "input", move |_| {
        *controller.query.borrow_mut() =
            call(&get(controller.input.as_ref(), "value"), "trim", &[])?;
        style(
            &controller.clear,
            "display",
            if !controller.query.borrow().is_truthy() {
                "none"
            } else {
                "block"
            },
        )?;
        controller.apply()
    })?;
    let controller = state.clone();
    on(state.clear.as_ref(), "click", move |_| {
        set_value(&controller.input, "")?;
        *controller.query.borrow_mut() = "".into();
        style(&controller.clear, "display", "none")?;
        focus(&controller.input, false)?;
        controller.apply()
    })?;
    style(
        &state.clear,
        "display",
        if !state.query.borrow().is_truthy() {
            "none"
        } else {
            "block"
        },
    )?;
    state.sync_filter(if full {
        &state.buttons[0]
    } else {
        active.as_ref().unwrap_or(&state.buttons[0])
    })?;
    state.apply()
}
