use crate::core;
use js_sys::Array;
use krds_web_product::{core as c, dom as d, text as t};
use serde_json::json;
use std::{cell::RefCell, rc::Rc};
use wasm_bindgen::{JsCast, JsValue, closure::Closure};
use web_sys::{Element, HtmlElement, HtmlTextAreaElement, KeyboardEvent, ResizeObserver};

struct State {
    textarea: HtmlTextAreaElement,
    layer: Element,
    backdrop: Element,
    status: Element,
    live: Element,
    popover: HtmlElement,
    marks: Vec<core::Mark>,
    timer: Option<i32>,
}
type App = Rc<RefCell<State>>;
fn hide(app: &App) {
    app.borrow().popover.set_hidden(true);
}
fn sync_scroll(app: &App) -> d::Result {
    let s = app.borrow();
    d::style(
        &s.layer,
        "transform",
        &format!(
            "translate({}px,{}px)",
            -s.textarea.scroll_left(),
            -s.textarea.scroll_top()
        ),
    )
}
fn sync_style(app: &App) -> d::Result {
    let s = app.borrow();
    let style = d::window()?
        .get_computed_style(&s.textarea)?
        .ok_or(JsValue::NULL)?;
    for key in [
        "padding-top",
        "padding-right",
        "padding-bottom",
        "padding-left",
        "border-top-width",
        "border-right-width",
        "border-bottom-width",
        "border-left-width",
        "font-family",
        "font-size",
        "font-weight",
        "line-height",
        "letter-spacing",
        "text-align",
        "word-spacing",
        "white-space",
        "word-break",
        "overflow-wrap",
        "box-sizing",
    ] {
        d::style(&s.layer, key, &style.get_property_value(key)?)?;
    }
    d::style(
        &s.backdrop,
        "width",
        &format!("{}px", s.textarea.offset_width()),
    )?;
    d::style(
        &s.backdrop,
        "height",
        &format!("{}px", s.textarea.offset_height()),
    )?;
    drop(s);
    sync_scroll(app)
}
fn option(name: &str) -> bool {
    d::query(&format!(".opt-chip[data-opt=\"{name}\"]"))
        .is_none_or(|chip| chip.get_attribute("aria-checked").as_deref() == Some("true"))
}
fn lint(app: &App) -> d::Result {
    let text = d::string_units(&d::property(app.borrow().textarea.as_ref(), "value"));
    let issues = if text.is_empty() {
        Vec::new()
    } else {
        let result = domain::port::lint(t::value(&text), json!({"checkAdminJargon":option("checkAdminJargon"),"checkPatterns":option("checkPatterns")})).map_err(|error| JsValue::from_str(&error))?;
        c::issues(&result).to_vec()
    };
    let mut s = app.borrow_mut();
    s.status.class_list().remove_1("krds-checking")?;
    s.marks = core::marks_units(&text, &issues);
    d::set(
        s.layer.as_ref(),
        "innerHTML",
        &core::html_string(&core::mark_html_units(&text, &s.marks)),
    )?;
    s.live.set_text_content(Some(&if text.is_empty() {
        String::new()
    } else if issues.is_empty() {
        "위반 없음".into()
    } else {
        format!("KRDS 원칙 위반 {}건 발견", issues.len())
    }));
    Ok(())
}
fn schedule(app: &App) -> d::Result {
    hide(app);
    app.borrow().status.class_list().add_1("krds-checking")?;
    d::cancel_timer(app.borrow_mut().timer.take());
    let delayed = app.clone();
    let id = d::timeout(400, move || {
        delayed.borrow_mut().timer = None;
        lint(&delayed)
    })?;
    app.borrow_mut().timer = Some(id);
    Ok(())
}
fn show(app: &App, mark_el: &Element, mark: core::Mark) -> d::Result {
    let s = app.borrow();
    let popover: Element = s.popover.clone().into();
    d::clear(&popover);
    let issue = &mark.issue;
    let category = if !c::text(issue, "category").is_empty() {
        c::text(issue, "category")
    } else {
        c::text(issue, "type")
    };
    d::append(
        &popover,
        "div",
        "krds-popover-problem",
        &format!("문제: {category}"),
    )?;
    d::append_units(
        &popover,
        "div",
        "krds-popover-rationale",
        &t::field(issue, "message"),
    )?;
    if !c::text(issue, "suggestion").is_empty() {
        let alt = c::text(issue, "suggestion");
        let alt = alt
            .strip_prefix('→')
            .map(|s| s.trim_start_matches(c::js_space))
            .unwrap_or(alt);
        d::append(&popover, "div", "krds-popover-alt", &format!("대안: {alt}"))?;
    }
    if c::truthy(&issue["applyable"]) && c::truthy(&issue["applyText"]) {
        let button = d::document()?.create_element("button")?;
        button.set_attribute("type", "button")?;
        button.set_class_name("krds-popover-apply");
        button.set_text_content(Some("적용"));
        popover.append_child(&button)?;
        let applied = app.clone();
        let matched = t::field(issue, "match");
        let replacement = t::field(issue, "applyText");
        let start = mark.start;
        let end = mark.end;
        d::bind(button.as_ref(), "click", move |_| {
            let textarea = applied.borrow().textarea.clone();
            if t::slice(
                &d::string_units(&d::property(textarea.as_ref(), "value")),
                start,
                Some(end),
            ) != matched
            {
                hide(&applied);
                return Ok(());
            }
            textarea.focus()?;
            textarea.set_selection_range(start.max(0) as u32, end.max(0) as u32)?;
            d::call(
                d::document()?.as_ref(),
                "execCommand",
                &[
                    JsValue::from_str("insertText"),
                    JsValue::FALSE,
                    d::js_string(&replacement),
                ],
            )?;
            hide(&applied);
            Ok(())
        })?;
    }
    let rect = mark_el.get_bounding_client_rect();
    s.popover.style().set_property("visibility", "hidden")?;
    s.popover.set_hidden(false);
    let height = s.popover.offset_height() as f64;
    let width = s.popover.offset_width() as f64;
    let window = d::window()?;
    let scroll_y = window.scroll_y()?;
    let scroll_x = window.scroll_x()?;
    let space = window.inner_height()?.as_f64().unwrap_or(0.0) - rect.bottom();
    let top = if space >= height + 8.0 {
        scroll_y + rect.bottom() + 4.0
    } else {
        scroll_y + rect.top() - height - 4.0
    };
    let top = (scroll_y + 8.0).max(top);
    let root_width = d::document()?
        .document_element()
        .map_or(0, |e| e.client_width()) as f64;
    let max_left = scroll_x + root_width - width - 8.0;
    let left = (scroll_x + rect.left()).min((scroll_x + 8.0).max(max_left));
    s.popover.style().set_property("top", &format!("{top}px"))?;
    s.popover
        .style()
        .set_property("left", &format!("{left}px"))?;
    s.popover.style().set_property("visibility", "")?;
    Ok(())
}
fn open_mark(app: &App, event: &web_sys::Event) -> d::Result {
    let Some(element) = d::closest(event, "mark.krds-inline-lint-mark") else {
        return Ok(());
    };
    let Some(idx) = element
        .get_attribute("data-idx")
        .and_then(|v| v.parse::<usize>().ok())
    else {
        return Ok(());
    };
    let mark = app.borrow().marks.get(idx).cloned();
    if let Some(mark) = mark {
        show(app, &element, mark)?;
    }
    Ok(())
}
fn attach(textarea: HtmlTextAreaElement) -> d::Result {
    if textarea
        .get_attribute("data-krds-inline-lint-attached")
        .is_some()
    {
        return Ok(());
    }
    textarea.set_attribute("data-krds-inline-lint-attached", "1")?;
    let Some(wrap) = textarea
        .closest(".textarea-wrap")?
        .or_else(|| textarea.parent_element())
    else {
        return Ok(());
    };
    if d::window()?
        .get_computed_style(&wrap)?
        .is_some_and(|s| s.get_property_value("position").ok().as_deref() == Some("static"))
    {
        d::style(&wrap, "position", "relative")?;
    }
    let backdrop = d::document()?.create_element("div")?;
    backdrop.set_class_name("krds-inline-lint-backdrop");
    wrap.insert_before(&backdrop, Some(&textarea))?;
    let layer = d::append(&backdrop, "div", "krds-inline-lint-highlights", "")?;
    let status = d::append(&wrap, "div", "krds-inline-lint-status", "")?;
    status.set_attribute("aria-hidden", "true")?;
    let live = d::append(&wrap, "div", "sr-only", "")?;
    live.set_attribute("aria-live", "polite")?;
    live.set_attribute(
        "style",
        "position:absolute;width:1px;height:1px;overflow:hidden;clip:rect(0,0,0,0);",
    )?;
    textarea.class_list().add_1("krds-inline-lint-input")?;
    let body = d::document()?.body().ok_or(JsValue::NULL)?;
    let popover =
        d::append(&body, "div", "krds-inline-lint-popover", "")?.dyn_into::<HtmlElement>()?;
    popover.set_attribute("role", "dialog")?;
    popover.set_attribute("aria-label", "KRDS 원칙 위반 상세")?;
    popover.set_hidden(true);
    let app = Rc::new(RefCell::new(State {
        textarea: textarea.clone(),
        layer: layer.clone(),
        backdrop,
        status,
        live,
        popover,
        marks: Vec::new(),
        timer: None,
    }));
    sync_style(&app)?;
    for event in ["input", "krds:value-changed"] {
        let changed = app.clone();
        d::bind(textarea.as_ref(), event, move |_| schedule(&changed))?;
    }
    let scrolled = app.clone();
    d::bind(textarea.as_ref(), "scroll", move |_| sync_scroll(&scrolled))?;
    let resized = app.clone();
    d::bind(d::window()?.as_ref(), "resize", move |_| {
        sync_style(&resized)
    })?;
    let resized = app.clone();
    let observer_callback = Closure::<dyn FnMut(Array, ResizeObserver)>::new(move |_, _| {
        let _ = sync_style(&resized);
    });
    if let Ok(observer) = ResizeObserver::new(observer_callback.as_ref().unchecked_ref()) {
        observer.observe(&textarea);
        observer_callback.forget();
    }
    for chip in d::all(".opt-chip[data-opt]") {
        let changed = app.clone();
        d::bind(chip.as_ref(), "click", move |_| schedule(&changed))?;
    }
    let clicked = app.clone();
    d::bind(layer.as_ref(), "click", move |e| open_mark(&clicked, &e))?;
    let keyboard = app.clone();
    d::bind(layer.as_ref(), "keydown", move |e| {
        if e.dyn_ref::<KeyboardEvent>()
            .is_some_and(|k| matches!(k.key().as_str(), "Enter" | " "))
        {
            e.prevent_default();
            open_mark(&keyboard, &e)?;
        }
        Ok(())
    })?;
    let escaped = app.clone();
    d::bind(d::document()?.as_ref(), "keydown", move |e| {
        if e.dyn_ref::<KeyboardEvent>()
            .is_some_and(|k| k.key() == "Escape")
            && !escaped.borrow().popover.hidden()
        {
            hide(&escaped);
        }
        Ok(())
    })?;
    let outside = app.clone();
    d::bind(d::document()?.as_ref(), "click", move |e| {
        if outside.borrow().popover.hidden() {
            return Ok(());
        }
        let target = e.target().and_then(|t| t.dyn_into::<web_sys::Node>().ok());
        if outside.borrow().popover.contains(target.as_ref())
            || d::closest(&e, "mark.krds-inline-lint-mark").is_some()
        {
            return Ok(());
        }
        hide(&outside);
        Ok(())
    })?;
    lint(&app)
}
pub fn init() -> d::Result {
    if d::document()?.ready_state() == "loading" {
        d::bind(d::document()?.as_ref(), "DOMContentLoaded", move |_| {
            if let Some(textarea) = d::query("#inputText").and_then(|e| e.dyn_into().ok()) {
                attach(textarea)?;
            }
            Ok(())
        })?;
    } else if let Some(textarea) = d::query("#inputText").and_then(|e| e.dyn_into().ok()) {
        attach(textarea)?;
    }
    Ok(())
}
