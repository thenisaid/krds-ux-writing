use crate::core;
use krds_web_product::{core as c, dom as d, text as t};
use wasm_bindgen::JsCast;
use web_sys::{Element, KeyboardEvent};

fn open(section: &str) -> d::Result {
    let chrome = d::property(d::window()?.as_ref(), "chrome");
    let tabs = d::property(&chrome, "tabs");
    d::call(
        &tabs,
        "create",
        &[d::json_value(
            &serde_json::json!({"url":core::guide_url(section)}),
        )?],
    )?;
    Ok(())
}
fn result(parent: &Element, item: &serde_json::Value, query: &str) -> d::Result {
    let root = d::append(parent, "div", "result-item", "")?;
    let tag = c::text(item, "tag");
    let label = format!("{tag} 섹션 열기");
    for (key, value) in [
        ("role", "button"),
        ("tabindex", "0"),
        ("aria-label", &label),
        ("data-section", c::text(item, "id")),
        ("title", &label),
    ] {
        root.set_attribute(key, value)?;
    }
    let icon = d::append(&root, "div", "result-icon", c::text(item, "icon"))?;
    icon.set_attribute("aria-hidden", "true")?;
    let body = d::append(&root, "div", "result-body", "")?;
    d::append(&body, "div", "result-tag", "")?.set_inner_html(&core::highlight(tag, query));
    d::append(&body, "div", "result-preview", "")?
        .set_inner_html(&core::highlight(c::text(item, "preview"), query));
    Ok(())
}
fn search(raw: &str) -> d::Result {
    search_units(&t::units(raw))
}
fn search_units(raw: &[u16]) -> d::Result {
    let masked = t::Masked::new(&[raw]);
    let query = c::trim(&masked.encode(raw)).to_lowercase();
    let list = d::get("resultsList")?;
    d::clear(&list);
    if query.is_empty() {
        d::display("resultsView", "none")?;
        d::display("tipsView", "block")?;
        d::class("clearBtn", "visible", false)?;
        return Ok(());
    }
    d::class("clearBtn", "visible", true)?;
    d::display("tipsView", "none")?;
    d::display("resultsView", "block")?;
    let hits = core::search(&query);
    let hits = hits.as_array().map_or(&[][..], Vec::as_slice);
    if hits.is_empty() {
        let empty = d::append(&list, "div", "empty-state", "")?;
        d::append(&empty, "div", "empty-icon", "🔍")?;
        d::append_units(
            &empty,
            "div",
            "empty-text",
            &t::format("\"{}\"에 대한 결과가 없습니다.", &[raw.to_vec()]),
        )?;
        return Ok(());
    }
    for hit in hits {
        result(&list, hit, &query)?;
    }
    Ok(())
}
pub fn init() -> d::Result {
    if [
        "searchInput",
        "clearBtn",
        "resultsList",
        "resultsView",
        "tipsView",
        "fullGuideBtn",
        "openFullBtn",
        "categoryChips",
    ]
    .iter()
    .any(|id| d::optional(id).is_none())
    {
        return Ok(());
    }
    d::on("searchInput", "input", move |_| {
        search_units(&d::value_units("searchInput"))
    })?;
    d::on("searchInput", "keydown", move |e| {
        let Some(key) = e.dyn_ref::<KeyboardEvent>() else {
            return Ok(());
        };
        match key.key().as_str() {
            "ArrowDown" => {
                e.prevent_default();
                if let Some(first) = d::query("#resultsList .result-item") {
                    d::focus(&first)?;
                }
            }
            "Escape" => {
                d::set_value("searchInput", "")?;
                search("")?;
                d::call(d::get("searchInput")?.as_ref(), "blur", &[])?;
            }
            _ => {}
        }
        Ok(())
    })?;
    d::on("clearBtn", "click", move |_| {
        d::set_value("searchInput", "")?;
        search("")?;
        d::focus_id("searchInput")
    })?;
    d::on("resultsList", "click", move |e| {
        if let Some(item) = d::closest(&e, ".result-item") {
            open(&item.get_attribute("data-section").unwrap_or_default())?;
        }
        Ok(())
    })?;
    d::on("resultsList", "keydown", move |e| {
        let Some(key) = e.dyn_ref::<KeyboardEvent>() else {
            return Ok(());
        };
        let Some(item) = d::closest(&e, ".result-item") else {
            return Ok(());
        };
        match key.key().as_str() {
            "Enter" | " " => {
                e.prevent_default();
                open(&item.get_attribute("data-section").unwrap_or_default())?;
            }
            "ArrowDown" => {
                e.prevent_default();
                if let Some(next) = item.next_element_sibling() {
                    d::focus(&next)?;
                }
            }
            "ArrowUp" => {
                e.prevent_default();
                if let Some(previous) = item.previous_element_sibling() {
                    d::focus(&previous)?;
                } else {
                    d::focus_id("searchInput")?;
                }
            }
            _ => {}
        }
        Ok(())
    })?;
    d::on("categoryChips", "click", move |e| {
        e.prevent_default();
        let Some(chip) = d::closest(&e, ".chip") else {
            return Ok(());
        };
        for other in d::all(".chip") {
            other.class_list().remove_1("active")?;
            other.set_attribute("aria-pressed", "false")?;
        }
        chip.class_list().add_1("active")?;
        chip.set_attribute("aria-pressed", "true")?;
        open(&chip.get_attribute("data-section").unwrap_or_default())
    })?;
    d::on("fullGuideBtn", "click", move |e| {
        e.prevent_default();
        open("")
    })?;
    d::on("openFullBtn", "click", move |_| open(""))?;
    d::focus_id("searchInput")
}
