use crate::{
    dom::*,
    functional::{self, Issue},
    shared,
};
use std::{cell::RefCell, collections::HashMap, rc::Rc};
use wasm_bindgen::JsCast;
use web_sys::{Element, KeyboardEvent};

#[derive(Default)]
struct Agency {
    all: Vec<Issue>,
    loaded: bool,
    loading: bool,
    request: u32,
    filter: String,
    search: String,
    timer: Option<i32>,
}
#[derive(Clone)]
struct Archive {
    agencies: Rc<RefCell<HashMap<String, Agency>>>,
}
impl Archive {
    fn apply(&self, key: &str) -> Result {
        let states = self.agencies.borrow();
        let Some(state) = states.get(key).filter(|state| state.loaded) else {
            return Ok(());
        };
        let query = lower(&state.search);
        let result = state
            .all
            .iter()
            .filter(|issue| {
                let group = state.filter == "all"
                    || (state.filter == "ai" && issue.ai_configurator)
                    || (state.filter != "ai" && issue.principle.contains(&state.filter));
                let search = query.is_empty()
                    || [
                        &issue.id,
                        &issue.title,
                        &issue.original,
                        &issue.problem,
                        &issue.recommendation,
                    ]
                    .iter()
                    .any(|value| lower(value).contains(&query))
                    || issue
                        .principle
                        .split('/')
                        .any(|code| principle_name(js_trim(code).as_str()).contains(&query));
                group && search
            })
            .collect::<Vec<_>>();
        if let Some(grid) = id(&format!("arc-grid-{key}")) {
            let data = result
                .iter()
                .map(|issue| issue.to_js())
                .collect::<Result<Vec<_>>>()?;
            grid.set_inner_html(&functional::archive_html(&arr(data))?);
        }
        set_text(
            id(&format!("arc-result-{key}")).as_ref(),
            &format!("{}개 표시 / 전체 {}개", result.len(), state.all.len()),
        );
        Ok(())
    }
    fn load(&self, key: &str) -> Result {
        let filename = match key {
            "jeongbu24" => "jeongbu24-guide.md",
            "hometax" => "hometax-guide.md",
            "efamily" => "efamily-court-guide.md",
            _ => return Ok(()),
        };
        let mut states = self.agencies.borrow_mut();
        let Some(state) = states.get_mut(key) else {
            return Ok(());
        };
        if state.loaded {
            drop(states);
            return self.apply(key);
        }
        if state.loading {
            return Ok(());
        }
        state.loading = true;
        state.request += 1;
        let request = state.request;
        drop(states);
        let controller = self.clone();
        let key = key.to_owned();
        let url = shared::base().build(&format!("/derived/{filename}"));
        wasm_bindgen_futures::spawn_local(async move {
            let result = fetch_text(&url).await;
            let mut states = controller.agencies.borrow_mut();
            let Some(state) = states
                .get_mut(&key)
                .filter(|state| state.request == request)
            else {
                return;
            };
            state.loading = false;
            match result {
                Ok(md) => {
                    state.all = functional::parse_guide(&md);
                    state.loaded = true;
                    let count = state.all.len();
                    drop(states);
                    set_text(
                        id(&format!("arc-count-badge-{key}")).as_ref(),
                        &count.to_string(),
                    );
                    if let Err(error) = controller.apply(&key) {
                        wasm_bindgen::throw_val(error);
                    }
                }
                Err(error) => {
                    if let Some(grid) = id(&format!("arc-grid-{key}")) {
                        grid.set_inner_html(&format!(
                            "<div class=\"arc-state\">로딩 실패: {}</div>",
                            escape(&string_or_empty(&get(&error, "message")), false)
                        ));
                    }
                }
            }
        });
        Ok(())
    }
}
pub fn principle_name(code: &str) -> &'static str {
    match code {
        "A" => "무번역",
        "B" => "정보핵심화",
        "C" => "심리적안전망",
        _ => "",
    }
}
fn agency_from(tab: &Element) -> String {
    attr(tab, "aria-controls")
        .strip_prefix("arc-panel-")
        .map(str::to_owned)
        .unwrap_or_else(|| attr(tab, "aria-controls"))
}
fn activate(tab: &Element) -> Result {
    let panel = attr(tab, "aria-controls");
    for button in all(".arc-tab") {
        button.set_attribute(
            "aria-selected",
            if button == *tab { "true" } else { "false" },
        )?;
    }
    for item in all(".arc-panel") {
        class(&item, "active", item.id() == panel)?;
    }
    Ok(())
}
pub fn init() -> Result {
    shared::init_theme(shared::Theme::Archive)?;
    shared::init_drawer(false)?;
    let tabs = all(".arc-tab");
    if tabs.is_empty() || all(".arc-panel").is_empty() {
        return Ok(());
    }
    let controller = Archive {
        agencies: Rc::new(RefCell::new(HashMap::new())),
    };
    for key in ["jeongbu24", "hometax", "efamily"] {
        let input = id(&format!("arc-search-{key}"));
        let buttons = all(&format!("[data-agency=\"{key}\"]"));
        let active = buttons
            .iter()
            .find(|btn| btn.class_list().contains("active"));
        let filter = active
            .map(|btn| attr(btn, "data-principle"))
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| "all".into());
        controller.agencies.borrow_mut().insert(
            key.into(),
            Agency {
                filter,
                search: input
                    .as_ref()
                    .map(|el| js_trim(&value(el)))
                    .unwrap_or_default(),
                ..Agency::default()
            },
        );
        for button in &buttons {
            button.set_attribute(
                "aria-pressed",
                if Some(button) == active {
                    "true"
                } else {
                    "false"
                },
            )?;
        }
        for button in &buttons {
            let buttons = buttons.clone();
            let button_copy = button.clone();
            let controller = controller.clone();
            on(button.as_ref(), "click", move |_| {
                if let Some(state) = controller.agencies.borrow_mut().get_mut(key) {
                    let filter = attr(&button_copy, "data-principle");
                    state.filter = if filter.is_empty() {
                        "all".into()
                    } else {
                        filter
                    };
                }
                for button in &buttons {
                    let active = *button == button_copy;
                    class(button, "active", active)?;
                    button.set_attribute("aria-pressed", if active { "true" } else { "false" })?;
                }
                controller.apply(key)
            })?;
        }
        if let Some(input) = input {
            let element = input.clone();
            let state = controller.clone();
            on(input.as_ref(), "input", move |_| {
                if let Some(agency) = state.agencies.borrow_mut().get_mut(key) {
                    if let Some(timer) = agency.timer.take() {
                        window()?.clear_timeout_with_handle(timer);
                    }
                    agency.search = js_trim(&value(&element));
                }
                let controller = state.clone();
                let timer = later(200, move || controller.apply(key))?;
                if let Some(agency) = state.agencies.borrow_mut().get_mut(key) {
                    agency.timer = Some(timer);
                }
                Ok(())
            })?;
            let element = input.clone();
            let state = controller.clone();
            on(input.as_ref(), "keydown", move |event| {
                if event
                    .dyn_ref::<KeyboardEvent>()
                    .is_some_and(|key| key.key() == "Escape")
                {
                    set_value(&element, "")?;
                    if let Some(agency) = state.agencies.borrow_mut().get_mut(key) {
                        agency.search.clear();
                    }
                    state.apply(key)?;
                }
                Ok(())
            })?;
        }
    }
    for (index, tab) in tabs.iter().enumerate() {
        let controller = controller.clone();
        let element = tab.clone();
        on(tab.as_ref(), "click", move |_| {
            activate(&element)?;
            controller.load(&agency_from(&element))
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
    let initial = tabs
        .iter()
        .find(|tab| attr(tab, "aria-selected") == "true")
        .unwrap_or(&tabs[0]);
    activate(initial)?;
    controller.load(&agency_from(initial))
}
