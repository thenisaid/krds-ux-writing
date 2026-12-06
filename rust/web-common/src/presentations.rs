use crate::dom::*;
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};
use wasm_bindgen::{JsCast, JsValue, closure::Closure};
use web_sys::{Element, Event, KeyboardEvent, PointerEvent};

pub fn number(value: f64) -> String {
    js_string(&value.into())
}
type Completion = Rc<RefCell<Option<Box<dyn FnOnce() -> Result>>>>;
pub fn wait_transition(
    element: &Element,
    timeout: i32,
    action: impl FnOnce() -> Result + 'static,
) -> Result {
    let done = Rc::new(Cell::new(false));
    let callback_ref = Rc::new(RefCell::new(None::<JsValue>));
    let timer = Rc::new(Cell::new(None::<i32>));
    let action: Completion = Rc::new(RefCell::new(Some(Box::new(action))));
    let finish: Rc<dyn Fn() -> Result> = {
        let element = element.clone();
        let callback_ref = callback_ref.clone();
        let timer = timer.clone();
        let action = action.clone();
        let done = done.clone();
        Rc::new(move || {
            if done.replace(true) {
                return Ok(());
            }
            if let Some(timer) = timer.get() {
                window()?.clear_timeout_with_handle(timer);
            }
            if let Some(callback) = callback_ref.borrow_mut().take() {
                element.remove_event_listener_with_callback(
                    "transitionend",
                    callback.unchecked_ref(),
                )?;
            }
            if let Some(action) = action.borrow_mut().take() {
                action()?;
            }
            Ok(())
        })
    };
    let target = element.clone();
    let completion = finish.clone();
    let callback = Closure::<dyn FnMut(Event)>::new(move |event: Event| {
        if crate::dom::target(&event).as_ref() != Some(&target) {
            return;
        }
        if let Err(error) = completion() {
            wasm_bindgen::throw_val(error);
        }
    });
    *callback_ref.borrow_mut() = Some(callback.as_ref().clone());
    element.add_event_listener_with_callback("transitionend", callback.as_ref().unchecked_ref())?;
    callback.forget();
    timer.set(Some(later(timeout + 80, move || finish())?));
    Ok(())
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Kind {
    Demo,
    Guide,
}
#[derive(Debug)]
struct DeckState {
    kind: Kind,
    current: usize,
    animating: bool,
    counts: Vec<usize>,
    progressed: Vec<usize>,
}
impl DeckState {
    fn reveal_next(&mut self) -> Option<usize> {
        if self.kind == Kind::Guide && self.animating {
            return None;
        }
        let index = self.progressed[self.current];
        if index < self.counts[self.current] {
            self.progressed[self.current] += 1;
            Some(index)
        } else {
            None
        }
    }
    fn start(&mut self, index: usize) -> bool {
        if index >= self.counts.len() || index == self.current || self.animating {
            return false;
        }
        self.progressed[self.current] = 0;
        self.current = index;
        self.animating = true;
        if self.kind == Kind::Guide {
            self.progressed[index] = 0;
        }
        true
    }
    fn show_all(&mut self) {
        if self.kind == Kind::Demo {
            self.progressed[self.current] = self.counts[self.current];
        }
    }
}
#[derive(Clone)]
struct Deck {
    state: Rc<RefCell<DeckState>>,
    slides: Vec<Element>,
    container: Element,
    stage: Element,
    help: Option<Element>,
    help_box: Option<Element>,
    help_focus: Rc<RefCell<Option<Element>>>,
}
impl Deck {
    fn build_items(&self, index: usize) -> Vec<Element> {
        let mut items = within(
            self.slides[index].as_ref(),
            if self.state.borrow().kind == Kind::Demo {
                ".build-item"
            } else {
                ".b"
            },
        );
        if self.state.borrow().kind == Kind::Demo {
            items.sort_by(|a, b| {
                let value =
                    |el: &Element| attr(el, "data-build").parse::<f64>().unwrap_or_default();
                value(a)
                    .partial_cmp(&value(b))
                    .unwrap_or(std::cmp::Ordering::Equal)
            });
        }
        items
    }
    fn scale(&self) -> Result {
        style(
            &self.stage,
            "transform",
            &format!(
                "scale({})",
                number((width() / 1024.0).min(height() / 576.0))
            ),
        )
    }
    fn show_all(&self, index: usize) -> Result {
        for item in self.build_items(index) {
            class(&item, "shown", true)?;
        }
        self.state.borrow_mut().show_all();
        Ok(())
    }
    fn update_ui(&self) -> Result {
        let state = self.state.borrow();
        if state.kind != Kind::Guide {
            return Ok(());
        }
        let total = self.slides.len();
        if let Some(bar) = id("pbar") {
            style(
                &bar,
                "width",
                &format!(
                    "{}%",
                    number(if total > 1 {
                        state.current as f64 / (total - 1) as f64 * 100.0
                    } else {
                        100.0
                    })
                ),
            )?;
        }
        let dark = [0, 4, 11].contains(&state.current);
        if let Some(counter) = id("snum") {
            set_text(
                Some(&counter),
                &format!("{:02} / {:02}", state.current + 1, total),
            );
            counter.set_attribute("class", if dark { "slide-num" } else { "slide-num dark" })?;
        }
        if let Some(dots) = id("dots") {
            for (index, dot) in within(dots.as_ref(), ".dot").iter().enumerate() {
                dot.set_attribute(
                    "class",
                    &format!(
                        "dot{}{}",
                        if dark { "" } else { " dark" },
                        if index == state.current {
                            " active"
                        } else {
                            ""
                        }
                    ),
                )?;
                dot.set_attribute(
                    "aria-current",
                    if index == state.current {
                        "true"
                    } else {
                        "false"
                    },
                )?;
            }
        }
        Ok(())
    }
    fn go_to(&self, index: i64, show_all: bool) -> Result {
        if index < 0 || index as usize >= self.slides.len() {
            return Ok(());
        }
        let index = index as usize;
        let (kind, current, animating) = {
            let state = self.state.borrow();
            (state.kind, state.current, state.animating)
        };
        if index == current {
            if show_all {
                self.show_all(index)?;
                if kind == Kind::Demo {
                    focus(&self.slides[index], true)?;
                }
            }
            return Ok(());
        }
        if animating {
            return Ok(());
        }
        for item in self.build_items(current) {
            class(&item, "shown", false)?;
        }
        self.state.borrow_mut().start(index);
        let controller = self.clone();
        frame(move || {
            style(
                &controller.container,
                "transform",
                &format!("translateX(-{}%)", index * 100),
            )?;
            window()?.history()?.replace_state_with_url(
                &JsValue::NULL,
                "",
                Some(&format!("#slide-{}", index + 1)),
            )?;
            let state = controller.clone();
            wait_transition(&controller.container, 550, move || {
                if show_all {
                    state.show_all(index)?;
                }
                if kind == Kind::Demo {
                    focus(&state.slides[index], true)?;
                } else {
                    state.update_ui()?;
                }
                state.state.borrow_mut().animating = false;
                Ok(())
            })
        })
    }
    fn next(&self) -> Result {
        let (kind, current, animating) = {
            let state = self.state.borrow();
            (state.kind, state.current, state.animating)
        };
        if kind == Kind::Guide && animating {
            return Ok(());
        }
        let reveal = self.state.borrow_mut().reveal_next();
        if let Some(index) = reveal {
            if let Some(item) = self.build_items(current).get(index) {
                class(item, "shown", true)?;
            }
            Ok(())
        } else {
            self.go_to(current as i64 + 1, false)
        }
    }
    fn prev(&self) -> Result {
        let current = self.state.borrow().current;
        self.go_to(current as i64 - 1, true)
    }
    fn close_help(&self) -> Result {
        let Some(help) = &self.help else {
            return Ok(());
        };
        if !help.class_list().contains("visible") {
            return Ok(());
        }
        class(help, "visible", false)?;
        let restore = self
            .help_focus
            .borrow_mut()
            .take()
            .unwrap_or_else(|| self.slides[self.state.borrow().current].clone());
        focus(&restore, true)
    }
    fn toggle_help(&self) -> Result {
        let Some(help) = &self.help else {
            return Ok(());
        };
        if help.class_list().contains("visible") {
            self.close_help()
        } else {
            *self.help_focus.borrow_mut() = active();
            class(help, "visible", true)?;
            if let Some(help_box) = &self.help_box {
                focus(help_box, false)?;
            }
            Ok(())
        }
    }
}
fn hash_index() -> Option<i64> {
    matches(&window().ok()?.location().hash().ok()?, "slide-(\\d+)", "")
        .map(|m| m[1].parse::<f64>().unwrap_or(f64::INFINITY) as i64 - 1)
}
pub fn init_deck(guide: bool) -> Result {
    let stage = query(if guide { "#stage" } else { ".slide-stage" });
    let container = id(if guide { "sc" } else { "slide-container" });
    let slides = all(".slide");
    let (Some(stage), Some(container)) = (stage, container) else {
        return Ok(());
    };
    if slides.is_empty()
        || (!guide && id("help-overlay").is_none())
        || (guide && (id("pbar").is_none() || id("snum").is_none() || id("dots").is_none()))
    {
        return Ok(());
    }
    let kind = if guide { Kind::Guide } else { Kind::Demo };
    let counts = slides
        .iter()
        .map(|slide| within(slide.as_ref(), if guide { ".b" } else { ".build-item" }).len())
        .collect::<Vec<_>>();
    let deck = Deck {
        state: Rc::new(RefCell::new(DeckState {
            kind,
            current: 0,
            animating: false,
            progressed: vec![0; slides.len()],
            counts,
        })),
        slides,
        container,
        stage,
        help: id("help-overlay"),
        help_box: id("help-box"),
        help_focus: Rc::new(RefCell::new(None)),
    };
    if guide && let Some(dots) = id("dots") {
        for index in 0..deck.slides.len() {
            let dot = document()?.create_element("button")?;
            dot.set_attribute("type", "button")?;
            dot.set_attribute("class", if index == 0 { "dot active" } else { "dot" })?;
            dot.set_attribute("aria-label", &format!("{}번 슬라이드로 이동", index + 1))?;
            dot.set_attribute("aria-current", if index == 0 { "true" } else { "false" })?;
            let controller = deck.clone();
            on(dot.as_ref(), "click", move |_| {
                controller.go_to(index as i64, false)
            })?;
            dots.append_child(&dot)?;
        }
    }
    let controller = deck.clone();
    on(window()?.as_ref(), "resize", move |_| controller.scale())?;
    deck.scale()?;
    let controller = deck.clone();
    on(document()?.as_ref(), "keydown", move |event| {
        let Some(key) = event.dyn_ref::<KeyboardEvent>() else {
            return Ok(());
        };
        let name = key.key();
        if kind == Kind::Guide && interactive(target(&event).as_ref()) {
            return Ok(());
        }
        if controller
            .help
            .as_ref()
            .is_some_and(|help| help.class_list().contains("visible"))
        {
            match name.as_str() {
                "Tab" => {
                    event.prevent_default();
                    if let Some(help_box) = &controller.help_box {
                        focus(help_box, false)?;
                    }
                    return Ok(());
                }
                "?" => {
                    event.prevent_default();
                    controller.toggle_help()?;
                    return Ok(());
                }
                "Escape" => {
                    event.prevent_default();
                    controller.close_help()?;
                    return Ok(());
                }
                "ArrowRight" | "ArrowDown" | " " | "ArrowLeft" | "ArrowUp" | "Home" | "End" => {
                    event.prevent_default();
                    return Ok(());
                }
                _ => {}
            }
        }
        match name.as_str() {
            "ArrowRight" | "ArrowDown" | " " => {
                event.prevent_default();
                controller.next()?;
            }
            "ArrowLeft" | "ArrowUp" => {
                event.prevent_default();
                controller.prev()?;
            }
            "Home" => {
                event.prevent_default();
                controller.go_to(0, false)?;
            }
            "End" => {
                event.prevent_default();
                controller.go_to(controller.slides.len() as i64 - 1, true)?;
            }
            "?" if kind == Kind::Demo => {
                event.prevent_default();
                controller.toggle_help()?;
            }
            "Escape" if kind == Kind::Demo => controller.close_help()?,
            _ => {}
        }
        Ok(())
    })?;
    let start = Rc::new(Cell::new(0));
    let pointer_start = start.clone();
    on(deck.container.as_ref(), "pointerdown", move |event| {
        if let Some(pointer) = event.dyn_ref::<PointerEvent>() {
            pointer_start.set(pointer.client_x());
        }
        Ok(())
    })?;
    let controller = deck.clone();
    on(deck.container.as_ref(), "pointerup", move |event| {
        if let Some(pointer) = event.dyn_ref::<PointerEvent>() {
            let delta = pointer.client_x() - start.get();
            if delta.abs() > 50 {
                if delta < 0 {
                    controller.next()?;
                } else {
                    controller.prev()?;
                }
            }
        }
        Ok(())
    })?;
    let controller = deck.clone();
    on(window()?.as_ref(), "hashchange", move |_| {
        if let Some(index) = hash_index() {
            controller.go_to(index, true)?;
        }
        Ok(())
    })?;
    if let Some(help) = &deck.help {
        let controller = deck.clone();
        let overlay = help.clone();
        on(help.as_ref(), "click", move |event| {
            if target(&event).as_ref() == Some(&overlay) {
                controller.close_help()?;
            }
            Ok(())
        })?;
    }
    if guide {
        if let Some(index) = hash_index() {
            deck.state.borrow_mut().current =
                index.max(0).min(deck.slides.len() as i64 - 1) as usize;
        }
        let current = deck.state.borrow().current;
        style(&deck.container, "transition", "none")?;
        style(
            &deck.container,
            "transform",
            &format!("translateX(-{}%)", current * 100),
        )?;
        let controller = deck.clone();
        frame(move || {
            style(&controller.container, "transition", "")?;
            controller.update_ui()
        })?;
        deck.show_all(current)?;
    } else if let Some(index) = hash_index() {
        deck.go_to(index, true)?;
    }
    Ok(())
}

#[derive(Clone)]
struct Sema {
    wrapper: Element,
    slides: Vec<Element>,
    counter: Element,
    prev: Element,
    next: Element,
    dots: Element,
    slide_list: JsValue,
    current: Rc<RefCell<JsValue>>,
}
impl Sema {
    fn scale(&self) -> Result {
        let scale = (width() / 960.0).min(height() / 596.0);
        style(
            &self.wrapper,
            "transform",
            &format!("scale({})", number(scale)),
        )?;
        style(
            &self.wrapper,
            "left",
            &format!("{}px", number((width() - 960.0 * scale) / 2.0)),
        )?;
        style(
            &self.wrapper,
            "top",
            &format!("{}px", number((height() - 596.0 * scale) / 2.0)),
        )
    }
    fn update(&self) -> Result {
        let current = self.current.borrow().clone();
        let next = &current + &JsValue::from(1);
        let next = call(&js_sys::global(), "String", &[next])?;
        let next = call(&next, "padStart", &[2.into(), "0".into()])?;
        let total = format!("{:02}", self.slides.len());
        let counter = call(&next, "concat", &[format!(" / {total}").into()])?;
        put(self.counter.as_ref(), "textContent", &counter)?;
        let first = JsValue::from(0);
        let last = JsValue::from((self.slides.len() - 1) as u32);
        disabled(&self.prev, current == first)?;
        disabled(&self.next, current == last)?;
        for (index, dot) in within(self.dots.as_ref(), ".dot").iter().enumerate() {
            let candidate = JsValue::from(index as u32);
            let is_current = current == candidate;
            class(dot, "active", is_current)?;
            dot.set_attribute("aria-current", if is_current { "true" } else { "false" })?;
        }
        Ok(())
    }
    fn change_class(&self, index: &JsValue, add: bool) -> Result {
        let slide = js_sys::Reflect::get(&self.slide_list, index)?;
        if slide.is_undefined() || slide.is_null() {
            return Err(js_sys::TypeError::new(&format!(
                "Cannot read properties of {} (reading 'classList')",
                if slide.is_null() { "null" } else { "undefined" }
            ))
            .into());
        }
        let list = js_sys::Reflect::get(&slide, &"classList".into())?;
        let method = if add { "add" } else { "remove" };
        if list.is_undefined() || list.is_null() {
            return Err(js_sys::TypeError::new(&format!(
                "Cannot read properties of {} (reading '{method}')",
                if list.is_null() { "null" } else { "undefined" }
            ))
            .into());
        }
        call(&list, method, &["active".into()]).map(|_| ())
    }
    fn go_to(&self, index: JsValue) -> Result {
        if index.lt(&0.into()) || index.ge(&(self.slides.len() as u32).into()) {
            return Ok(());
        }
        let current = self.current.borrow().clone();
        self.change_class(&current, false)?;
        *self.current.borrow_mut() = index.clone();
        self.change_class(&index, true)?;
        self.update()
    }
    fn go(&self, direction: &JsValue) -> Result {
        let current = self.current.borrow().clone();
        self.go_to(&current + direction)
    }
}
pub fn init_sema() -> Result {
    for name in ["go", "goTo"] {
        let callback = Closure::<dyn FnMut(JsValue)>::new(|_| {});
        put(window()?.as_ref(), name, callback.as_ref())?;
        callback.forget();
    }
    let (Some(wrapper), Some(counter), Some(prev), Some(next), Some(dots)) = (
        id("wrapper"),
        id("counter"),
        id("btn-prev"),
        id("btn-next"),
        id("dots"),
    ) else {
        return Ok(());
    };
    let slides = all(".slide");
    if slides.is_empty() {
        return Ok(());
    }
    let sema = Sema {
        wrapper,
        counter,
        prev,
        next,
        dots,
        slides,
        slide_list: document()?.query_selector_all(".slide")?.into(),
        current: Rc::new(RefCell::new(0.into())),
    };
    for index in 0..sema.slides.len() {
        let dot = document()?.create_element("button")?;
        dot.set_attribute("type", "button")?;
        dot.set_attribute("class", if index == 0 { "dot active" } else { "dot" })?;
        dot.set_attribute("aria-label", &format!("{}번 슬라이드로 이동", index + 1))?;
        dot.set_attribute("aria-current", if index == 0 { "true" } else { "false" })?;
        let controller = sema.clone();
        onclick(&dot, move |_| controller.go_to((index as u32).into()))?;
        sema.dots.append_child(&dot)?;
    }
    let controller = sema.clone();
    onclick(&sema.prev, move |_| controller.go(&(-1).into()))?;
    let controller = sema.clone();
    onclick(&sema.next, move |_| controller.go(&1.into()))?;
    for name in ["go", "goTo"] {
        let controller = sema.clone();
        let callback = Closure::<dyn FnMut(JsValue)>::new(move |value| {
            let result = if name == "go" {
                controller.go(&value)
            } else {
                controller.go_to(value)
            };
            if let Err(error) = result {
                wasm_bindgen::throw_val(error);
            }
        });
        put(window()?.as_ref(), name, callback.as_ref())?;
        callback.forget();
    }
    let controller = sema.clone();
    on(window()?.as_ref(), "resize", move |_| controller.scale())?;
    sema.scale()?;
    sema.update()?;
    on(document()?.as_ref(), "keydown", move |event| {
        if interactive(target(&event).as_ref()) {
            return Ok(());
        }
        let Some(key) = event.dyn_ref::<KeyboardEvent>() else {
            return Ok(());
        };
        match key.key().as_str() {
            "ArrowRight" | " " => {
                event.prevent_default();
                sema.go(&1.into())?;
            }
            "ArrowLeft" => {
                event.prevent_default();
                sema.go(&(-1).into())?;
            }
            _ => {}
        }
        Ok(())
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    fn state(kind: Kind) -> DeckState {
        DeckState {
            kind,
            current: 0,
            animating: false,
            counts: vec![2, 1, 0],
            progressed: vec![0; 3],
        }
    }
    #[test]
    fn demo_builds_then_navigates_and_blocks_a_second_transition() {
        let mut state = state(Kind::Demo);
        assert_eq!(state.reveal_next(), Some(0));
        assert_eq!(state.reveal_next(), Some(1));
        assert_eq!(state.reveal_next(), None);
        assert!(state.start(1));
        assert!(!state.start(2));
        assert_eq!(state.progressed[0], 0);
        assert_eq!(state.reveal_next(), Some(0));
        state.show_all();
        assert_eq!(state.progressed[1], 1);
    }
    #[test]
    fn guide_reveals_again_after_show_all_and_ignores_builds_during_transition() {
        let mut state = state(Kind::Guide);
        state.show_all();
        assert_eq!(state.progressed[0], 0);
        assert_eq!(state.reveal_next(), Some(0));
        assert!(state.start(1));
        assert_eq!(state.reveal_next(), None);
        state.animating = false;
        assert_eq!(state.reveal_next(), Some(0));
        assert!(!state.start(3));
    }
}
