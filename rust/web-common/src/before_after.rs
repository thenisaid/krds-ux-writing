use crate::{dom::*, shared};
use js_sys::{Array, Function, Reflect};
use std::{cell::RefCell, rc::Rc};
use wasm_bindgen::{JsCast, JsValue, closure::Closure};
use web_sys::{Element, KeyboardEvent};

type LintHandler = Rc<dyn Fn(&JsValue) -> Result<JsValue>>;
thread_local! { static LINTER: RefCell<Option<LintHandler>> = const { RefCell::new(None) }; }
/// The integrated Rust web crate supplies its Rust domain linter before init.
pub fn set_lint_handler(handler: impl Fn(&str) -> Result<JsValue> + 'static) {
    set_lint_value_handler(move |text| handler(&js_string(text)));
}
/// Prefer this adapter when the domain linter preserves every UTF16 code unit.
pub fn set_lint_value_handler(handler: impl Fn(&JsValue) -> Result<JsValue> + 'static) {
    LINTER.with(|value| *value.borrow_mut() = Some(Rc::new(handler)));
}

fn marks(panel: &Element, remove_first: bool) -> Result {
    for mark in within(panel.as_ref(), "mark.diff") {
        if remove_first {
            class(&mark, "animate", false)?;
        }
        reflow(&mark);
        class(&mark, "animate", true)?;
    }
    Ok(())
}
fn activate_tab(button: &Element) -> Result {
    for button in all(".tab-btn") {
        class(&button, "active", false)?;
        button.set_attribute("aria-selected", "false")?;
    }
    for panel in all(".tab-panel") {
        class(&panel, "active", false)?;
    }
    class(button, "active", true)?;
    button.set_attribute("aria-selected", "true")?;
    if let Some(panel) = id(&attr(button, "aria-controls")) {
        class(&panel, "active", true)?;
        marks(&panel, true)?;
    }
    Ok(())
}
#[derive(Clone)]
struct Slide {
    context: JsValue,
    principle: JsValue,
    before: JsValue,
    after: JsValue,
}
#[derive(Clone)]
struct Seminar {
    overlay: Element,
    slide: Element,
    slides: Rc<RefCell<Vec<Slide>>>,
    index: Rc<RefCell<usize>>,
}
impl Seminar {
    fn render(&self) -> Result {
        let index = *self.index.borrow();
        let slides = self.slides.borrow();
        let Some(slide) = slides.get(index) else {
            return Ok(());
        };
        let names = parse(r#"{"A":"무번역","B":"정보핵심화","C":"심리적안전망"}"#)?;
        let name = js_sys::Reflect::get(&names, &slide.principle)?;
        let name = if name.is_truthy() {
            name
        } else {
            slide.principle.clone()
        };
        if let Some(element) = id("seminarPrinciple") {
            put(
                element.as_ref(),
                "textContent",
                &call(
                    &"원칙 ".into(),
                    "concat",
                    &[slide.principle.clone(), " — ".into(), name],
                )?,
            )?;
        }
        set_text(
            id("seminarCounter").as_ref(),
            &format!("{} / {}", index + 1, slides.len()),
        );
        if let Some(prev) = id("seminarPrev") {
            disabled(&prev, index == 0)?;
        }
        if let Some(next) = id("seminarNext") {
            disabled(&next, index == slides.len() - 1)?;
        }
        let html = call(&"<div class=\"seminar-context-label\">".into(), "concat", &[
            escape_raw_value(&slide.context, false)?,
            "</div><div class=\"seminar-pair\"><div class=\"seminar-card before\"><span class=\"seminar-card-label\">✗ Before</span><p class=\"seminar-card-text\">".into(), slide.before.clone(),
            "</p></div><div class=\"seminar-card after\"><span class=\"seminar-card-label\">✓ After</span><p class=\"seminar-card-text\">".into(), slide.after.clone(), "</p></div></div>".into(),
        ])?;
        put(self.slide.as_ref(), "innerHTML", &html)?;
        marks(&self.slide, false)
    }
    fn open(&self) -> Result {
        let mut slides = vec![];
        for pair in all(".pair") {
            if let (Some(before), Some(after)) = (
                pair.query_selector(".ba-card.before .ba-text")?,
                pair.query_selector(".ba-card.after .ba-text")?,
            ) {
                let context = call(pair.as_ref(), "getAttribute", &["data-context".into()])?;
                let principle = call(pair.as_ref(), "getAttribute", &["data-principle".into()])?;
                slides.push(Slide {
                    context: if context.is_truthy() {
                        context
                    } else {
                        "".into()
                    },
                    principle: if principle.is_truthy() {
                        principle
                    } else {
                        "".into()
                    },
                    before: get(before.as_ref(), "innerHTML"),
                    after: get(after.as_ref(), "innerHTML"),
                });
            }
        }
        *self.slides.borrow_mut() = slides;
        if self.slides.borrow().is_empty() {
            return Ok(());
        }
        *self.index.borrow_mut() = 0;
        self.render()?;
        class(&self.overlay, "active", true)?;
        if let Some(body) = document()?.body() {
            body.style().set_property("overflow", "hidden")?;
        }
        if let Some(close) = id("seminarClose") {
            focus(&close, false)?;
        }
        Ok(())
    }
    fn close(&self) -> Result {
        class(&self.overlay, "active", false)?;
        if let Some(body) = document()?.body() {
            body.style().set_property("overflow", "")?;
        }
        if let Some(button) = id("seminarBtn") {
            focus(&button, false)?;
        }
        Ok(())
    }
    fn move_by(&self, direction: i32) -> Result {
        let index = *self.index.borrow() as i32 + direction;
        if index >= 0 && (index as usize) < self.slides.borrow().len() {
            *self.index.borrow_mut() = index as usize;
            self.render()?;
        }
        Ok(())
    }
}
fn lint_member(value: &JsValue, key: &str) -> Result<JsValue> {
    if value.is_null() || value.is_undefined() {
        let kind = if value.is_null() { "null" } else { "undefined" };
        return Err(js_sys::TypeError::new(&format!(
            "Cannot read properties of {kind} (reading '{key}')"
        ))
        .into());
    }
    // Ordinary JS property access boxes primitives and propagates getter exceptions.
    let boxed = call(&js_sys::global(), "Object", std::slice::from_ref(value))?;
    Reflect::get(&boxed, &key.into())
}
fn valid_lint_result(result: &JsValue) -> Result<bool> {
    if !result.is_object() || !Array::is_array(&lint_member(result, "issues")?) {
        return Ok(false);
    }
    if !lint_member(result, "summary")?.is_truthy() || !lint_member(result, "summary")?.is_object()
    {
        return Ok(false);
    }
    for field in ["errors", "warnings", "infos"] {
        if lint_member(&lint_member(result, "summary")?, field)?
            .as_f64()
            .is_none()
        {
            return Ok(false);
        }
    }
    Ok(true)
}
fn lint_issue(issue: &JsValue) -> Result<JsValue> {
    let e = |field| escape_raw_value(&lint_member(issue, field)?, false);
    call(
        &"<div class=\"lint-issue ".into(),
        "concat",
        &[
            e("severity")?,
            "\"><div class=\"lint-issue-top\"><span class=\"lint-issue-cat\">".into(),
            e("category")?,
            "</span><span class=\"lint-issue-match\">".into(),
            e("match")?,
            "</span></div><div class=\"lint-issue-msg\">".into(),
            e("message")?,
            "</div><div class=\"lint-issue-suggestion\">".into(),
            e("suggestion")?,
            "</div></div>".into(),
        ],
    )
}
fn reset_lint() -> Result {
    if let Some(results) = id("lintResults") {
        class(&results, "visible", false)?;
        results.set_inner_html("");
    }
    Ok(())
}
fn lint_empty(results: &Element, message: &str) -> Result {
    results.set_inner_html(&format!(
        "<div class=\"lint-empty\">{}</div>",
        escape(message, false)
    ));
    class(results, "visible", true)
}
fn run_lint() -> Result {
    let (Some(input), Some(results)) = (id("lintInput"), id("lintResults")) else {
        return Ok(());
    };
    let text = call(&get(input.as_ref(), "value"), "trim", &[])?;
    if !text.is_truthy() {
        return lint_empty(&results, "텍스트를 입력해 주세요.");
    }
    let Some(handler) = LINTER.with(|handler| handler.borrow().clone()) else {
        return lint_empty(&results, "린팅 엔진을 불러오는 중입니다.");
    };
    let result = match handler(&text) {
        Ok(result) => result,
        Err(_) => {
            return lint_empty(
                &results,
                "린팅 엔진 오류가 발생했습니다. 다시 시도해 주세요.",
            );
        }
    };
    if !valid_lint_result(&result)? {
        return lint_empty(
            &results,
            "린팅 엔진 오류가 발생했습니다. 다시 시도해 주세요.",
        );
    }
    let score = lint_member(&result, "score")?;
    let class_name = if score.ge(&80.into()) {
        "good"
    } else if score.ge(&50.into()) {
        "ok"
    } else {
        "bad"
    };
    let issue_html: JsValue = if lint_member(&lint_member(&result, "issues")?, "length")? == 0 {
        "<div class=\"lint-empty\">원칙 위반이 없습니다. 잘 작성된 텍스트입니다!</div>".into()
    } else {
        let fragments = Rc::new(RefCell::new(JsValue::from(
            "<div class=\"lint-issue-list\">",
        )));
        let output = fragments.clone();
        let callback = Closure::<dyn FnMut(JsValue)>::new(move |issue| match lint_issue(&issue) {
            Ok(html) => {
                let current = output.borrow().clone();
                *output.borrow_mut() = &current + &html;
            }
            Err(error) => wasm_bindgen::throw_val(error),
        });
        // Native forEach skips sparse holes and preserves inherited entries and getters.
        let issues = lint_member(&result, "issues")?;
        let for_each: Function = lint_member(&issues, "forEach")?
            .dyn_into()
            .map_err(|_| js_sys::TypeError::new("result.issues.forEach is not a function"))?;
        let arguments = Array::new();
        arguments.push(callback.as_ref());
        for_each.apply(&issues, &arguments)?;
        &fragments.borrow().clone() + &JsValue::from("</div>")
    };
    // String addition uses the default primitive hint, unlike String.concat.
    let score = &JsValue::from("") + &score;
    let errors = &JsValue::from("") + &lint_member(&lint_member(&result, "summary")?, "errors")?;
    let warnings =
        &JsValue::from("") + &lint_member(&lint_member(&result, "summary")?, "warnings")?;
    let infos = &JsValue::from("") + &lint_member(&lint_member(&result, "summary")?, "infos")?;
    let html = call(&format!("<div class=\"lint-score-bar\"><div><div class=\"lint-score-num {class_name}\">").into(), "concat", &[
        score, "</div><div class=\"lint-score-label\">/ 100 점</div></div><div class=\"lint-summary\"><span class=\"lint-summary-item error\">✗ 오류 ".into(), errors,
        "</span><span class=\"lint-summary-item warn\">⚠ 경고 ".into(), warnings,
        "</span><span class=\"lint-summary-item ok\">ℹ 안내 ".into(), infos, "</span></div></div>".into(),
        issue_html,
    ])?;
    put(results.as_ref(), "innerHTML", &html)?;
    class(&results, "visible", true)
}
fn activate_hash() -> Result {
    let hash = window()?.location().hash()?;
    if hash.len() < 2 {
        return Ok(());
    }
    let Some(pair) = id(&hash[1..]) else {
        return Ok(());
    };
    let principle = attr(&pair, "data-principle");
    if !principle.is_empty()
        && let Some(button) = query(&format!(
            ".tab-btn[aria-controls=\"panel-{}\"]",
            lower(&principle)
        ))
    {
        activate_tab(&button)?;
    }
    later(150, move || {
        let options = object();
        put(&options, "behavior", &"smooth".into())?;
        put(&options, "block", &"center".into())?;
        call(pair.as_ref(), "scrollIntoView", &[options])?;
        class(&pair, "pair--highlighted", false)?;
        reflow(&pair);
        class(&pair, "pair--highlighted", true)?;
        later(2000, move || class(&pair, "pair--highlighted", false))?;
        Ok(())
    })?;
    Ok(())
}
const LINK_ICON: &str = "<svg width=\"14\" height=\"14\" viewBox=\"0 0 16 16\" fill=\"none\" aria-hidden=\"true\"><path d=\"M6.5 9.5a3 3 0 0 0 4.243 0l2-2a3 3 0 0 0-4.243-4.243L7.25 4.5\" stroke=\"currentColor\" stroke-width=\"1.5\" stroke-linecap=\"round\"/><path d=\"M9.5 6.5a3 3 0 0 0-4.243 0l-2 2a3 3 0 0 0 4.243 4.243L8.75 11.5\" stroke=\"currentColor\" stroke-width=\"1.5\" stroke-linecap=\"round\"/></svg>";
pub fn init() -> Result {
    shared::init_theme(shared::Theme::Before)?;
    shared::init_drawer(false)?;
    let tabs = all(".tab-btn");
    for (index, button) in tabs.iter().enumerate() {
        let element = button.clone();
        on(button.as_ref(), "click", move |_| activate_tab(&element))?;
        let buttons = tabs.clone();
        on(button.as_ref(), "keydown", move |event| {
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
    if let Some(panel) = id("panel-a") {
        later(200, move || marks(&panel, true))?;
    }
    if let (Some(overlay), Some(slide)) = (id("seminarOverlay"), id("seminarSlide")) {
        let seminar = Seminar {
            overlay,
            slide,
            slides: Rc::new(RefCell::new(vec![])),
            index: Rc::new(RefCell::new(0)),
        };
        for (name, direction) in [("seminarPrev", -1), ("seminarNext", 1)] {
            if let Some(button) = id(name) {
                let state = seminar.clone();
                on(button.as_ref(), "click", move |_| state.move_by(direction))?;
            }
        }
        if let Some(button) = id("seminarBtn") {
            let state = seminar.clone();
            on(button.as_ref(), "click", move |_| state.open())?;
        }
        if let Some(button) = id("seminarClose") {
            let state = seminar.clone();
            on(button.as_ref(), "click", move |_| state.close())?;
        }
        on(document()?.as_ref(), "keydown", move |event| {
            if !seminar.overlay.class_list().contains("active") {
                return Ok(());
            }
            let Some(key) = event.dyn_ref::<KeyboardEvent>() else {
                return Ok(());
            };
            match key.key().as_str() {
                "Tab" => {
                    let focusable = within(
                        seminar.overlay.as_ref(),
                        "button:not([disabled]), [href], input, select, textarea, [tabindex]:not([tabindex=\"-1\"])",
                    );
                    if focusable.is_empty() {
                        event.prevent_default();
                        return Ok(());
                    }
                    let current = active();
                    let first = &focusable[0];
                    let last = &focusable[focusable.len() - 1];
                    let outside = !focusable.iter().any(|el| current.as_ref() == Some(el));
                    if key.shift_key() && (outside || current.as_ref() == Some(first)) {
                        event.prevent_default();
                        focus(last, false)?;
                    } else if !key.shift_key() && (outside || current.as_ref() == Some(last)) {
                        event.prevent_default();
                        focus(first, false)?;
                    }
                }
                "Escape" => seminar.close()?,
                "ArrowRight" | "ArrowDown" => {
                    event.prevent_default();
                    seminar.move_by(1)?;
                }
                "ArrowLeft" | "ArrowUp" => {
                    event.prevent_default();
                    seminar.move_by(-1)?;
                }
                _ => {}
            }
            Ok(())
        })?;
    }
    if let Some(button) = id("lintRunBtn") {
        on(button.as_ref(), "click", move |_| run_lint())?;
    }
    if let Some(button) = id("lintClearBtn") {
        on(button.as_ref(), "click", move |_| {
            if let Some(input) = id("lintInput") {
                set_value(&input, "")?;
                reset_lint()?;
                focus(&input, false)?;
            } else {
                reset_lint()?;
            }
            Ok(())
        })?;
    }
    if let Some(input) = id("lintInput") {
        on(input.as_ref(), "input", move |_| reset_lint())?;
        on(input.as_ref(), "keydown", move |event| {
            if event
                .dyn_ref::<KeyboardEvent>()
                .is_some_and(|key| key.key() == "Enter" && (key.ctrl_key() || key.meta_key()))
            {
                event.prevent_default();
                run_lint()?;
            }
            Ok(())
        })?;
    }
    if !window()?.location().hash()?.is_empty() {
        activate_hash()?;
    }
    on(window()?.as_ref(), "hashchange", move |_| activate_hash())?;
    for button in all(".pair-link-btn") {
        let element = button.clone();
        on(button.as_ref(), "click", move |_| {
            let location = window()?.location();
            let url = format!(
                "{}{}#{}",
                location.origin()?,
                location.pathname()?,
                attr(&element, "data-pair")
            );
            let button = element.clone();
            shared::copy_dispatch(url.into(), shared::CopyFallback::Pair, move |copied| {
                if copied {
                    set_text(Some(&button), "✓");
                    later(2000, move || {
                        button.set_inner_html(LINK_ICON);
                        Ok(())
                    })?;
                }
                Ok(())
            })
        })?;
    }
    Ok(())
}
