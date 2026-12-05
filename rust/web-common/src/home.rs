use crate::{dom::*, functional, shared};
use std::{cell::RefCell, rc::Rc};
use wasm_bindgen::{JsCast, JsValue};
use web_sys::{Element, KeyboardEvent};

pub fn init() -> Result {
    shared::init_theme(shared::Theme::Home)?;
    shared::init_drawer(false)?;
    if let Some(gnb) = id("gnb") {
        on_passive(window()?.as_ref(), "scroll", move |_| {
            class(&gnb, "scrolled", window()?.scroll_y()? > 10.0)
        })?;
    }
    for link in all("a[href]") {
        let element = link.clone();
        on(link.as_ref(), "click", move |event| {
            let Some(hash) = same_page_anchor(&attr(&element, "href")) else {
                return Ok(());
            };
            let Some(target) = id(&hash) else {
                return Ok(());
            };
            event.prevent_default();
            if element.class_list().contains("skip-nav") {
                return shared::focus_anchor(&target, true);
            }
            let options = object();
            put(
                &options,
                "top",
                &(target.get_bounding_client_rect().top() + window()?.scroll_y()? - 86.0).into(),
            )?;
            put(&options, "behavior", &"smooth".into())?;
            call(window()?.as_ref(), "scrollTo", &[options]).map(|_| ())
        })?;
    }
    init_explorer()?;
    init_inline()
}
fn same_page_anchor(href: &str) -> Option<String> {
    if href == "#" || href.is_empty() {
        return None;
    }
    if let Some(hash) = href.strip_prefix('#') {
        return Some(hash.into());
    }
    let location = window().ok()?.location();
    let current = location.href().ok()?;
    let constructor: js_sys::Function = get(&js_sys::global(), "URL").dyn_into().ok()?;
    let args = [JsValue::from(href), JsValue::from(current)]
        .into_iter()
        .collect::<js_sys::Array>();
    let target = js_sys::Reflect::construct(&constructor, &args).ok()?;
    let path = string_or_empty(&get(&target, "pathname"));
    let hash = string_or_empty(&get(&target, "hash"));
    if get(&target, "origin").as_string()? != location.origin().ok()?
        || functional::normalize_comparable(&path)
            != functional::normalize_comparable(&location.pathname().ok()?)
        || get(&target, "search").as_string()? != location.search().ok()?
        || hash.is_empty()
    {
        return None;
    }
    Some(hash[1..].into())
}
#[derive(Clone)]
struct Explorer {
    input: Element,
    status: Element,
    clear: Option<Element>,
    empty: Option<Element>,
    items: Vec<Element>,
    chips: Vec<Element>,
    filter: Rc<RefCell<JsValue>>,
}
impl Explorer {
    fn chip_state(&self, filter: JsValue) -> Result {
        let filter = if filter.is_truthy() {
            filter
        } else {
            "all".into()
        };
        *self.filter.borrow_mut() = filter.clone();
        for chip in &self.chips {
            let value = call(
                chip.as_ref(),
                "getAttribute",
                &["data-section-filter".into()],
            )?;
            chip.set_attribute(
                "aria-pressed",
                if (if value.is_truthy() {
                    value
                } else {
                    "all".into()
                }) == filter
                {
                    "true"
                } else {
                    "false"
                },
            )?;
        }
        Ok(())
    }
    fn apply(&self) -> Result {
        let all = JsValue::from("all");
        let query = functional::normalize_section_value(&get(self.input.as_ref(), "value"))?;
        let filter = self.filter.borrow().clone();
        let mut count = 0;
        for item in &self.items {
            let keywords = functional::normalize_section_value(&call(
                item.as_ref(),
                "getAttribute",
                &["data-filter-keywords".into()],
            )?)?;
            let group = call(item.as_ref(), "getAttribute", &["data-filter-group".into()])?;
            let group = if group.is_truthy() { group } else { "".into() };
            let show = (filter == all || group == filter)
                && (!query.is_truthy()
                    || call(&keywords, "indexOf", std::slice::from_ref(&query))?.as_f64()
                        != Some(-1.0));
            hidden(item, !show)?;
            if show {
                count += 1;
            }
        }
        if let Some(clear) = &self.clear {
            hidden(clear, !query.is_truthy())?;
        }
        if let Some(empty) = &self.empty {
            hidden(empty, count != 0)?;
        }
        let status: JsValue = if count == 0 {
            "일치하는 섹션이 없어요. 검색어를 바꾸거나 전체 섹션을 다시 열어 보세요.".into()
        } else if !query.is_truthy() && filter == all {
            format!("{}개 섹션이 준비되어 있어요.", self.items.len()).into()
        } else {
            let parts = js_sys::Array::new();
            if query.is_truthy() {
                parts.push(&call(&"\"".into(), "concat", &[query, "\"".into()])?);
            }
            if filter != all {
                let mut label = JsValue::from("");
                for chip in &self.chips {
                    let candidate = call(
                        chip.as_ref(),
                        "getAttribute",
                        &["data-section-filter".into()],
                    )?;
                    if (if candidate.is_truthy() {
                        candidate
                    } else {
                        "all".into()
                    }) == filter
                    {
                        label = functional::normalize_section_value(&get(
                            chip.as_ref(),
                            "textContent",
                        ))?;
                        break;
                    }
                }
                parts.push(&label);
            }
            call(
                &call(parts.as_ref(), "join", &[" · ".into()])?,
                "concat",
                &[format!(" 기준으로 {count}개 섹션이 보여요.").into()],
            )?
        };
        put(self.status.as_ref(), "textContent", &status)?;
        Ok(())
    }
}
fn init_explorer() -> Result {
    let (Some(input), Some(status)) = (id("sectionSearchInput"), id("sectionFilterStatus")) else {
        return Ok(());
    };
    let items = all(".editorial-item[data-filter-keywords]");
    if items.is_empty() {
        return Ok(());
    }
    let state = Explorer {
        input,
        status,
        clear: id("sectionSearchClear"),
        empty: id("sectionEditorialEmpty"),
        items,
        chips: all(".section-filter-chip"),
        filter: Rc::new(RefCell::new("all".into())),
    };
    for chip in &state.chips {
        let controller = state.clone();
        let element = chip.clone();
        on(chip.as_ref(), "click", move |_| {
            let filter = call(
                element.as_ref(),
                "getAttribute",
                &["data-section-filter".into()],
            )?;
            controller.chip_state(filter)?;
            controller.apply()
        })?;
    }
    let controller = state.clone();
    on(state.input.as_ref(), "input", move |_| controller.apply())?;
    let controller = state.clone();
    on(state.input.as_ref(), "keydown", move |event| {
        if event
            .dyn_ref::<KeyboardEvent>()
            .is_some_and(|key| key.key() == "Escape")
            && get(controller.input.as_ref(), "value").is_truthy()
        {
            set_value(&controller.input, "")?;
            controller.apply()?;
        }
        Ok(())
    })?;
    if let Some(clear) = &state.clear {
        let controller = state.clone();
        on(clear.as_ref(), "click", move |_| {
            set_value(&controller.input, "")?;
            controller.apply()?;
            focus(&controller.input, false)
        })?;
    }
    if let Some(reset) = id("sectionFilterReset") {
        let controller = state.clone();
        on(reset.as_ref(), "click", move |_| {
            set_value(&controller.input, "")?;
            controller.chip_state("all".into())?;
            controller.apply()?;
            focus(&controller.input, false)
        })?;
    }
    state.chip_state("all".into())?;
    state.apply()
}
fn init_inline() -> Result {
    for item in all(".faq-item") {
        if let (Some(button), Some(answer)) = (
            item.query_selector(".faq-question")?,
            item.query_selector(".faq-answer")?,
        ) {
            let btn = button.clone();
            on(button.as_ref(), "click", move |_| {
                let open = item.class_list().toggle("open")?;
                btn.set_attribute("aria-expanded", if open { "true" } else { "false" })?;
                answer.set_attribute("aria-hidden", if open { "false" } else { "true" })
            })?;
        }
    }
    let location = window()?.location();
    let current_path = functional::normalize_comparable(&location.pathname()?);
    let current_search = location.search()?;
    let current_href = format!("{current_path}{current_search}{}", location.hash()?);
    for link in all(".gnb-nav-link") {
        let href = attr(&link, "href");
        let (pre_hash, hash) = href
            .find('#')
            .map_or((href.as_str(), ""), |i| href.split_at(i));
        let (path, search) = pre_hash
            .find('?')
            .map_or((pre_hash, ""), |i| pre_hash.split_at(i));
        let path = functional::normalize_comparable(if path.is_empty() { "/" } else { path });
        if (!hash.is_empty() && format!("{path}{search}{hash}") == current_href)
            || (hash.is_empty()
                && (path == current_path || (current_path.starts_with(&path) && path != "/")))
        {
            class(&link, "active", true)?;
        }
    }
    if let Some(list) = query(".dg-tabs") {
        let tabs = within(list.as_ref(), ".dg-tab");
        for (index, tab) in tabs.iter().enumerate() {
            let buttons = tabs.clone();
            let element = tab.clone();
            on(tab.as_ref(), "click", move |_| {
                for tab in &buttons {
                    tab.set_attribute("aria-selected", "false")?;
                }
                for panel in all(".dg-panel") {
                    hidden(&panel, true)?;
                }
                element.set_attribute("aria-selected", "true")?;
                if let Some(panel) = id(&attr(&element, "aria-controls")) {
                    hidden(&panel, false)?;
                }
                Ok(())
            })?;
            let buttons = tabs.clone();
            on(tab.as_ref(), "keydown", move |event| {
                let Some(key) = event.dyn_ref::<KeyboardEvent>() else {
                    return Ok(());
                };
                let next = match key.key().as_str() {
                    "ArrowRight" => Some((index + 1) % buttons.len()),
                    "ArrowLeft" => Some((index + buttons.len() - 1) % buttons.len()),
                    _ => None,
                };
                if let Some(next) = next {
                    event.prevent_default();
                    focus(&buttons[next], false)?;
                    click(&buttons[next])?;
                }
                Ok(())
            })?;
        }
    }
    Ok(())
}

pub fn init_prompt_library() -> Result {
    let chips = all(".pl-chip");
    let cards = all(".pl-card");
    for chip in &chips {
        let buttons = chips.clone();
        let cards = cards.clone();
        let element = chip.clone();
        on(chip.as_ref(), "click", move |_| {
            for button in &buttons {
                class(button, "active", false)?;
                button.set_attribute("aria-pressed", "false")?;
            }
            class(&element, "active", true)?;
            element.set_attribute("aria-pressed", "true")?;
            let filter = attr(&element, "data-filter");
            let mut count = 0;
            for card in &cards {
                let show = filter == "all" || attr(card, "data-category") == filter;
                style(card, "display", if show { "" } else { "none" })?;
                if show {
                    count += 1;
                }
            }
            set_text(id("pl-visible-count").as_ref(), &count.to_string());
            Ok(())
        })?;
    }
    Ok(())
}
