use crate::{
    dom::*,
    functional::{self, BasePath},
};
use js_sys::Array;
use std::{cell::RefCell, rc::Rc};
use wasm_bindgen::{JsCast, JsValue, closure::Closure};
use web_sys::{Element, Event, KeyboardEvent};

thread_local! { static BASE_PATH: RefCell<BasePath> = RefCell::new(BasePath::default()); }
pub fn base() -> BasePath {
    BASE_PATH.with(|base| base.borrow().clone())
}

pub fn init_base() -> Result {
    let doc = document()?;
    let root = doc.document_element();
    let mut base = BasePath::default();
    if let Some(value) = root
        .as_ref()
        .and_then(|el| el.get_attribute("data-krds-site-root"))
    {
        base.root = value;
    } else if let Some(value) =
        get(&get(window()?.as_ref(), "KRDSBasePath"), "siteRootPath").as_string()
    {
        base.root = value;
    } else {
        for script in all("script[src]").iter().rev() {
            let src = string_or_empty(&get(script.as_ref(), "src"));
            if src.contains("shared/base-path.js") {
                base = BasePath::from_script(&src, &window()?.location().href()?);
                break;
            }
        }
    }
    BASE_PATH.with(|state| *state.borrow_mut() = base.clone());
    let api = object();
    put(&api, "deploymentPrefix", &functional::BASE.into())?;
    put(&api, "siteRootPath", &base.root.clone().into())?;
    for name in [
        "buildSitePath",
        "normalizeSitePath",
        "stripDeploymentPrefix",
        "toSiteRelativePath",
    ] {
        let base = base.clone();
        let callback = Closure::<dyn FnMut(JsValue) -> JsValue>::new(move |value| {
            let result = match name {
                "buildSitePath" => base.build_value(&value),
                "normalizeSitePath" => base.normalize_value(&value),
                "stripDeploymentPrefix" => base.strip_value(&value),
                _ => base.relative_value(&value),
            };
            match result {
                Ok(value) => value,
                Err(error) => wasm_bindgen::throw_val(error),
            }
        });
        put(&api, name, callback.as_ref())?;
        callback.forget();
    }
    let callback = Closure::<dyn FnMut()>::new(|| {
        if let Err(error) = rewrite_links() {
            wasm_bindgen::throw_val(error);
        }
    });
    put(&api, "rewriteStaticLinks", callback.as_ref())?;
    callback.forget();
    put(window()?.as_ref(), "KRDSBasePath", &api)?;
    rewrite_links()?;
    init_definition()
}
pub fn rewrite_links() -> Result {
    let prefix = JsValue::from(functional::BASE);
    for attribute in ["href", "src"] {
        for element in all(&format!("[{attribute}]")) {
            let value = call(element.as_ref(), "getAttribute", &[attribute.into()])?;
            let path = Array::from(&call(
                &value,
                "split",
                &[js_sys::RegExp::new("[?#]", "").into()],
            )?)
            .get(0);
            if path == prefix
                || call(&path, "indexOf", &[format!("{}/", functional::BASE).into()])?.as_f64()
                    == Some(0.0)
            {
                let next = base().normalize_value(&value)?;
                if next != value {
                    call(element.as_ref(), "setAttribute", &[attribute.into(), next])?;
                }
            }
        }
    }
    Ok(())
}
fn init_definition() -> Result {
    let nav = parse(functional::NAVIGATION)?;
    for name in [
        "normalizePath",
        "activeTabFor",
        "activeSubFor",
        "ariaCurrentFor",
        "pathForFile",
        "labelProblems",
        "getTab",
    ] {
        let definition = nav.clone();
        let callback = Closure::<dyn FnMut(JsValue) -> JsValue>::new(move |input| {
            let result = match name {
                "normalizePath" => functional::normalize_nav_value(&input),
                "activeTabFor" => functional::active_tab(&input),
                "activeSubFor" => functional::active_sub(&input),
                "ariaCurrentFor" => functional::aria_current(&input),
                "pathForFile" => functional::path_for_file_js(&input),
                "labelProblems" => Ok(functional::label_problems_value(&input)),
                _ => Ok(Array::from(&get(&definition, "PRIMARY_TABS"))
                    .iter()
                    .find(|item| get(item, "id") == input)
                    .unwrap_or(JsValue::NULL)),
            };
            match result {
                Ok(value) => value,
                Err(error) => wasm_bindgen::throw_val(error),
            }
        });
        put(&nav, name, callback.as_ref())?;
        callback.forget();
    }
    let callback = Closure::<dyn FnMut(JsValue, JsValue) -> JsValue>::new(|path, items| {
        functional::longest_match(&js_string(&path), &items)
    });
    put(&nav, "longestMatch", callback.as_ref())?;
    callback.forget();
    let definition = nav.clone();
    let callback = Closure::<dyn FnMut() -> JsValue>::new(move || {
        let mut labels = Array::from(&get(&definition, "PRIMARY_TABS"))
            .iter()
            .map(|item| get(&item, "label"))
            .collect::<Vec<_>>();
        let secondary = get(&definition, "SECONDARY_TABS");
        for key in js_sys::Object::keys(&secondary.clone().into()).iter() {
            labels.extend(
                Array::from(&get(&secondary, &js_string(&key)))
                    .iter()
                    .map(|item| get(&item, "label")),
            );
        }
        arr(labels)
    });
    put(&nav, "allLabels", callback.as_ref())?;
    callback.forget();
    freeze(&nav);
    put(window()?.as_ref(), "KRDSNavDefinition", &nav)
}
fn freeze(value: &JsValue) {
    if !value.is_object() || value.is_function() {
        return;
    }
    for key in js_sys::Object::get_own_property_names(&value.clone().into()).iter() {
        let child = get(value, &js_string(&key));
        if child.is_object() && !js_sys::Object::is_frozen(&child.clone().into()) {
            freeze(&child);
        }
    }
    js_sys::Object::freeze(&value.clone().into());
}

#[derive(Clone, Copy, PartialEq)]
pub enum Theme {
    Shared,
    Home,
    Archive,
    Before,
}
pub fn bootstrap_theme(ontology: bool) -> Result {
    let Some(root) = document()?.document_element() else {
        return Ok(());
    };
    if ontology {
        if let Ok(Some(storage)) = window()?.local_storage()
            && let Ok(theme) = storage.get_item("krds-theme")
        {
            let theme = theme.filter(|s| !s.is_empty()).unwrap_or_else(|| {
                if prefers_dark() {
                    "dark".into()
                } else {
                    "light".into()
                }
            });
            root.set_attribute("data-theme", &theme)?;
        }
    } else {
        let theme = storage_get(false, "krds-theme")
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| {
                if prefers_dark() {
                    "dark".into()
                } else {
                    "light".into()
                }
            });
        root.set_attribute("data-theme", if theme == "dark" { "dark" } else { "light" })?;
    }
    Ok(())
}
const SHARED_SUN: &str = "<svg width=\"16\" height=\"16\" viewBox=\"0 0 16 16\" fill=\"none\" aria-hidden=\"true\"><circle cx=\"8\" cy=\"8\" r=\"4\" fill=\"currentColor\"/><path d=\"M8 1v1.5M8 13.5V15M1 8h1.5M13.5 8H15M3.22 3.22l1.06 1.06M11.72 11.72l1.06 1.06M11.72 3.22l-1.06 1.06M4.28 11.72l-1.06 1.06\" stroke=\"currentColor\" stroke-width=\"1.5\" stroke-linecap=\"round\"/></svg>";
const SHARED_MOON: &str = "<svg width=\"16\" height=\"16\" viewBox=\"0 0 16 16\" fill=\"none\" aria-hidden=\"true\"><path d=\"M13.5 10A6 6 0 0 1 6 2.5a6.002 6.002 0 1 0 7.5 7.5z\" fill=\"currentColor\"/></svg>";
fn stored_theme() -> Option<String> {
    storage_get(false, "krds-theme").filter(|s| s == "dark" || s == "light")
}
fn resolve_theme() -> String {
    stored_theme().unwrap_or_else(|| {
        if prefers_dark() {
            "dark".into()
        } else {
            "light".into()
        }
    })
}
pub fn apply_theme(theme: &str, kind: Theme, persist: bool) -> Result {
    if let Some(root) = document()?.document_element() {
        root.set_attribute("data-theme", theme)?;
    }
    if persist {
        storage_set(false, "krds-theme", theme);
    }
    let dark = theme == "dark";
    if let Some(btn) = id("themeToggle") {
        let label = match kind {
            Theme::Shared => {
                if dark {
                    "라이트 모드로 전환"
                } else {
                    "다크 모드로 전환"
                }
            }
            Theme::Home => {
                if dark {
                    "라이트모드로 전환"
                } else {
                    "다크모드로 전환"
                }
            }
            _ => {
                if dark {
                    "라이트모드 전환"
                } else {
                    "다크모드 전환"
                }
            }
        };
        btn.set_attribute("aria-label", label)?;
        if kind == Theme::Shared {
            btn.set_inner_html(if dark { SHARED_SUN } else { SHARED_MOON });
        }
    }
    if let Some(icon) = id("themeIcon") {
        let path = match kind {
            Theme::Home if dark => "M13.5 10A6 6 0 0 1 6 2.5a6.002 6.002 0 1 0 7.5 7.5z",
            Theme::Before if dark => {
                "M8 1v2M8 13v2M1 8h2M13 8h2M3.22 3.22l1.42 1.42M11.36 11.36l1.42 1.42M3.22 12.78l1.42-1.42M11.36 4.64l1.42-1.42M8 5.5a2.5 2.5 0 1 0 0 5 2.5 2.5 0 0 0 0-5z"
            }
            _ => "M8 2a6 6 0 1 0 0 12A6 6 0 0 0 8 2zm0 1.5a4.5 4.5 0 1 1 0 9 4.5 4.5 0 0 1 0-9z",
        };
        if kind == Theme::Home || kind == Theme::Before {
            icon.set_attribute("d", path)?;
        }
    }
    Ok(())
}
pub fn init_theme(kind: Theme) -> Result {
    let theme = if kind == Theme::Shared {
        resolve_theme()
    } else {
        document()?
            .document_element()
            .and_then(|root| root.get_attribute("data-theme"))
            .unwrap_or_else(|| "light".into())
    };
    apply_theme(&theme, kind, false)?;
    if let Some(btn) = id("themeToggle") {
        let local_theme = Rc::new(RefCell::new(theme));
        on(btn.as_ref(), "click", move |_| {
            let current = if kind == Theme::Before {
                local_theme.borrow().clone()
            } else {
                document()?
                    .document_element()
                    .map(|root| attr(&root, "data-theme"))
                    .unwrap_or_default()
            };
            let next = if current == "dark" { "light" } else { "dark" };
            *local_theme.borrow_mut() = next.into();
            apply_theme(next, kind, true)
        })?;
    }
    if kind == Theme::Shared
        && let Some(media) = window()?.match_media("(prefers-color-scheme: dark)")?
    {
        let callback = Closure::<dyn FnMut()>::new(|| {
            if stored_theme().is_none()
                && let Err(error) = apply_theme(&resolve_theme(), Theme::Shared, false)
            {
                wasm_bindgen::throw_val(error);
            }
        });
        if get(media.as_ref(), "addEventListener").is_function() {
            call(
                media.as_ref(),
                "addEventListener",
                &["change".into(), callback.as_ref().clone()],
            )?;
        } else {
            call(media.as_ref(), "addListener", &[callback.as_ref().clone()])?;
        }
        callback.forget();
    }
    Ok(())
}

type Trap = Option<Closure<dyn FnMut(Event)>>;
#[derive(Clone)]
pub struct Drawer {
    pub panel: Element,
    pub backdrop: Option<Element>,
    pub hamburger: Option<Element>,
    trap: Rc<RefCell<Trap>>,
}
impl Drawer {
    pub fn close(&self, restore: bool) -> Result {
        if !self.panel.class_list().contains("open") {
            return Ok(());
        }
        class(&self.panel, "open", false)?;
        if let Some(el) = &self.backdrop {
            class(el, "open", false)?;
        }
        self.hamburger_state(false)?;
        if let Some(body) = document()?.body() {
            body.style().set_property("overflow", "")?;
        }
        if let Some(callback) = self.trap.borrow_mut().take() {
            self.panel.remove_event_listener_with_callback(
                "keydown",
                callback.as_ref().unchecked_ref(),
            )?;
        }
        if restore && let Some(el) = &self.hamburger {
            focus(el, false)?;
        }
        Ok(())
    }
    fn hamburger_state(&self, open: bool) -> Result {
        if let Some(el) = &self.hamburger {
            el.set_attribute("aria-expanded", if open { "true" } else { "false" })?;
            el.set_attribute(
                "aria-label",
                if open {
                    "메뉴 닫기"
                } else {
                    "메뉴 열기"
                },
            )?;
        }
        Ok(())
    }
    fn open(&self) -> Result {
        class(&self.panel, "open", true)?;
        if let Some(el) = &self.backdrop {
            class(el, "open", true)?;
        }
        self.hamburger_state(true)?;
        if let Some(body) = document()?.body() {
            body.style().set_property("overflow", "hidden")?;
        }
        let focusable = within(self.panel.as_ref(), "a[href], button:not([disabled]), input, select, textarea, [tabindex]:not([tabindex=\"-1\"])").into_iter().filter(|el| !el.has_attribute("hidden") && !get(el.as_ref(), "offsetParent").is_null()).collect::<Vec<_>>();
        if focusable.is_empty() {
            return Ok(());
        }
        focus(&focusable[0], false)?;
        let callback = Closure::<dyn FnMut(Event)>::new(move |event: Event| {
            let Some(key) = event.dyn_ref::<KeyboardEvent>() else {
                return;
            };
            if key.key() != "Tab" {
                return;
            }
            let first = &focusable[0];
            let last = &focusable[focusable.len() - 1];
            let destination = if key.shift_key() && active().as_ref() == Some(first) {
                Some(last)
            } else if !key.shift_key() && active().as_ref() == Some(last) {
                Some(first)
            } else {
                None
            };
            if let Some(el) = destination {
                event.prevent_default();
                if let Err(error) = focus(el, false) {
                    wasm_bindgen::throw_val(error);
                }
            }
        });
        self.panel
            .add_event_listener_with_callback("keydown", callback.as_ref().unchecked_ref())?;
        *self.trap.borrow_mut() = Some(callback);
        Ok(())
    }
    pub fn mobile_link(&self, link: &Element, event: &Event) -> Result {
        if width() > 900.0 {
            return Ok(());
        }
        let target = same_page_hash(&attr(link, "href")).and_then(|hash| id(&hash));
        if let Some(target) = target {
            event.prevent_default();
            self.close(false)?;
            focus_anchor(&target, false)?;
        } else {
            self.close(false)?;
        }
        Ok(())
    }
}
pub fn init_drawer(shared_nav: bool) -> Result<Option<Drawer>> {
    let panel = query(if shared_nav {
        ".sidebar"
    } else {
        ".site-drawer"
    });
    let Some(panel) = panel else {
        return Ok(None);
    };
    if !shared_nav && let Some(root) = document()?.document_element() {
        if root.has_attribute("data-krds-drawer") {
            return Ok(None);
        }
        root.set_attribute("data-krds-drawer", "")?;
    }
    let drawer = Drawer {
        panel,
        backdrop: query(".sidebar-backdrop"),
        hamburger: id("gnbHamburger"),
        trap: Rc::new(RefCell::new(None)),
    };
    drawer.hamburger_state(false)?;
    if let Some(el) = &drawer.hamburger {
        let state = drawer.clone();
        on(el.as_ref(), "click", move |_| {
            if state.panel.class_list().contains("open") {
                state.close(true)
            } else {
                state.open()
            }
        })?;
    }
    if let Some(el) = &drawer.backdrop {
        let state = drawer.clone();
        on(el.as_ref(), "click", move |_| state.close(true))?;
    }
    let state = drawer.clone();
    on(document()?.as_ref(), "keydown", move |event| {
        if event
            .dyn_ref::<KeyboardEvent>()
            .is_some_and(|key| key.key() == "Escape")
        {
            state.close(true)?;
        }
        Ok(())
    })?;
    let state = drawer.clone();
    on(window()?.as_ref(), "resize", move |_| {
        if width() > 900.0 {
            state.close(false)?;
        }
        Ok(())
    })?;
    if shared_nav {
        for link in within(drawer.panel.as_ref(), ".sidebar-link") {
            let state = drawer.clone();
            let element = link.clone();
            on(link.as_ref(), "click", move |event| {
                state.mobile_link(&element, &event)
            })?;
        }
        let state = drawer.clone();
        let api = object();
        let callback =
            Closure::<dyn FnMut(JsValue, Event)>::new(move |link: JsValue, event: Event| {
                if let Some(link) = link.dyn_ref::<Element>()
                    && let Err(error) = state.mobile_link(link, &event)
                {
                    wasm_bindgen::throw_val(error);
                }
            });
        put(&api, "handleMobileSidebarLinkClick", callback.as_ref())?;
        callback.forget();
        put(window()?.as_ref(), "KRDSSharedNav", &api)?;
    }
    Ok(Some(drawer))
}
pub fn focus_anchor(target: &Element, prevent_scroll: bool) -> Result {
    if !target.has_attribute("tabindex") {
        target.set_attribute("tabindex", "-1")?;
    }
    focus(target, prevent_scroll)?;
    let position = target.get_bounding_client_rect().top() + window()?.scroll_y()?;
    let options = object();
    put(&options, "top", &position.into())?;
    put(&options, "behavior", &"auto".into())?;
    call(window()?.as_ref(), "scrollTo", &[options]).map(|_| ())
}
pub fn same_page_hash(href: &str) -> Option<String> {
    let index = href.find('#')?;
    if index == href.len() - 1 {
        return None;
    }
    if index == 0 {
        return Some(href[1..].into());
    }
    let mut path = &href[..index];
    if let Some(i) = path.find("://") {
        path = path[i + 3..]
            .find('/')
            .map_or("/", |slash| &path[i + 3 + slash..]);
    } else if let Some(rest) = path.strip_prefix("//") {
        path = rest.find('/').map_or("/", |slash| &rest[slash..]);
    }
    let (path, search) = path.find('?').map_or((path, ""), |i| path.split_at(i));
    let location = window().ok()?.location();
    let current = location.pathname().ok()?;
    if base().comparable(if path.is_empty() { &current } else { path })
        != base().comparable(&current)
        || search != location.search().ok()?
    {
        return None;
    }
    Some(href[index + 1..].into())
}

pub fn init_navigation() -> Result {
    let path = base().comparable(&window()?.location().pathname()?);
    let section = replace(
        path.trim_start_matches('/')
            .split('/')
            .next()
            .unwrap_or_default(),
        "\\.html$",
        "i",
        "",
    );
    for link in all(".gnb-nav-link[data-section]") {
        if attr(&link, "data-section") == section {
            class(&link, "active", true)?;
        }
    }
    init_theme(Theme::Shared)?;
    let drawer = init_drawer(true)?;
    if let Some(nav) = query(".gnb-nav") {
        let root = nav.clone();
        on(nav.as_ref(), "keydown", move |event| {
            let Some(key) = event.dyn_ref::<KeyboardEvent>() else {
                return Ok(());
            };
            let links = within(root.as_ref(), ".gnb-nav-link");
            let index = links
                .iter()
                .position(|link| active().as_ref() == Some(link))
                .map_or(-1, |i| i as isize);
            match key.key().as_str() {
                "ArrowDown" | "ArrowRight" => {
                    event.prevent_default();
                    if let Some(el) = links.get((index + 1) as usize) {
                        focus(el, false)?;
                    }
                }
                "ArrowUp" | "ArrowLeft" => {
                    event.prevent_default();
                    if index > 0 {
                        focus(&links[(index - 1) as usize], false)?;
                    }
                }
                "Escape" => {
                    if let Some(item) = query(".gnb-item.open") {
                        class(&item, "open", false)?;
                        if let Some(btn) = item.query_selector(".gnb-link")? {
                            btn.set_attribute("aria-expanded", "false")?;
                            focus(&btn, false)?;
                        }
                    }
                }
                _ => {}
            }
            Ok(())
        })?;
    }
    on(document()?.as_ref(), "keydown", move |event| {
        let Some(key) = event.dyn_ref::<KeyboardEvent>() else {
            return Ok(());
        };
        if (key.ctrl_key() || key.meta_key())
            && key.key() == "k"
            && !text_entry(target(&event).as_ref())
        {
            if let Some(btn) = id("gnbSearch") {
                event.prevent_default();
                click(&btn)?;
            } else if let Some(input) = id("searchInput") {
                event.prevent_default();
                focus(&input, false)?;
                call(input.as_ref(), "select", &[])?;
            } else if section == "principles" {
                event.prevent_default();
                window()?.location().set_href(&base().build("/"))?;
            }
        }
        Ok(())
    })?;
    if let Some(drawer) = &drawer {
        let links = within(drawer.panel.as_ref(), ".sidebar-link[href^=\"#\"]");
        let observed = links
            .iter()
            .filter_map(|link| id(&attr(link, "href")[1..]))
            .collect::<Vec<_>>();
        if !links.is_empty() {
            observe(observed, "-20% 0px -70% 0px", 0.0, move |target| {
                for link in &links {
                    class(
                        link,
                        "active",
                        attr(link, "href") == format!("#{}", target.id()),
                    )?;
                }
                Ok(())
            })?;
        }
    }
    init_tree(drawer)
}

thread_local! { static OBSERVERS: RefCell<Vec<web_sys::IntersectionObserver>> = const { RefCell::new(Vec::new()) }; }
pub fn observe(
    elements: Vec<Element>,
    root_margin: &str,
    threshold: f64,
    mut action: impl FnMut(Element) -> Result + 'static,
) -> Result {
    if !get(&js_sys::global(), "IntersectionObserver").is_function() {
        return Ok(());
    }
    let callback = Closure::<dyn FnMut(Array, web_sys::IntersectionObserver)>::new(
        move |entries: Array, _| {
            for entry in entries.iter() {
                let entry: web_sys::IntersectionObserverEntry = entry.unchecked_into();
                if entry.is_intersecting()
                    && let Err(error) = action(entry.target())
                {
                    wasm_bindgen::throw_val(error);
                }
            }
        },
    );
    let options = web_sys::IntersectionObserverInit::new();
    options.set_root_margin(root_margin);
    options.set_threshold(&threshold.into());
    let observer = web_sys::IntersectionObserver::new_with_options(
        callback.as_ref().unchecked_ref(),
        &options,
    )?;
    callback.forget();
    for el in elements {
        observer.observe(&el);
    }
    OBSERVERS.with(|observers| observers.borrow_mut().push(observer));
    Ok(())
}
fn expand(item: &Element, open: bool) -> Result {
    item.set_attribute("aria-expanded", if open { "true" } else { "false" })?;
    if let Some(toggle) = item.query_selector(".lnb-tog")? {
        toggle.set_attribute("aria-expanded", if open { "true" } else { "false" })?;
        let label = js_trim(&replace(
            &attr(&toggle, "aria-label"),
            "\\s*(펼치기/접기|펼치기|접기)$",
            "",
            "",
        ));
        toggle.set_attribute(
            "aria-label",
            &format!("{label} {}", if open { "접기" } else { "펼치기" }),
        )?;
    }
    if let Some(sub) = item.query_selector(".lnb-sub")? {
        if open {
            sub.remove_attribute("hidden")?;
        } else {
            sub.set_attribute("hidden", "")?;
        }
    }
    Ok(())
}
fn save_tree(items: &[Element]) -> Result {
    let open = items
        .iter()
        .filter(|el| attr(el, "aria-expanded") == "true")
        .map(|el| attr(el, "data-path"))
        .filter(|s| !s.is_empty())
        .map(JsValue::from)
        .collect::<Array>();
    storage_set(true, "krds-lnb-open", &json(open.as_ref())?);
    Ok(())
}
fn init_tree(drawer: Option<Drawer>) -> Result {
    let Some(tree) = query(".lnb-tree") else {
        return Ok(());
    };
    let path = window()?.location().pathname()?;
    let current = base().comparable(&path);
    let items = within(tree.as_ref(), ".lnb-item");
    for (index, item) in items.iter().enumerate() {
        let toggle = item.query_selector(".lnb-tog")?;
        let sub = item.query_selector(".lnb-sub")?;
        if let Some(sub) = &sub
            && sub.id().is_empty()
        {
            let path = attr(item, "data-path");
            let key = if path.is_empty() {
                format!("section-{index}")
            } else {
                path
            };
            let key = lower(&replace(
                &replace(&key, "[^a-z0-9]+", "gi", "-"),
                "^-+|-+$",
                "g",
                "",
            ));
            sub.set_id(&format!("lnb-sub-{key}"));
        }
        if let Some(toggle) = toggle {
            let expanded = attr(item, "aria-expanded");
            toggle.set_attribute(
                "aria-expanded",
                if expanded.is_empty() {
                    "false"
                } else {
                    &expanded
                },
            )?;
            if let Some(sub) = sub {
                toggle.set_attribute("aria-controls", &sub.id())?;
            }
        }
        item.set_attribute("aria-selected", "false")?;
    }
    for item in &items {
        let item_path = base().comparable(&attr(item, "data-path"));
        if current == item_path || current.starts_with(&format!("{item_path}/")) {
            expand(item, true)?;
            item.set_attribute("aria-selected", "true")?;
            if let Some(link) = item.query_selector(".lnb-item-a")? {
                class(&link, "active", true)?;
                link.set_attribute("aria-current", "page")?;
            }
        }
    }
    if let Some(saved) = storage_get(true, "krds-lnb-open")
        .and_then(|value| parse(&value).ok())
        .filter(Array::is_array)
    {
        let saved = Array::from(&saved);
        for item in &items {
            if saved.includes(&attr(item, "data-path").into(), 0)
                && attr(item, "aria-expanded") != "true"
            {
                expand(item, true)?;
            }
        }
    }
    for item in &items {
        if let Some(toggle) = item.query_selector(".lnb-tog")? {
            let element = item.clone();
            let items = items.clone();
            on(toggle.as_ref(), "click", move |event| {
                event.stop_propagation();
                expand(&element, attr(&element, "aria-expanded") != "true")?;
                save_tree(&items)
            })?;
        }
        if let Some(link) = item.query_selector(".lnb-item-a")? {
            let item = item.clone();
            on(link.as_ref(), "click", move |_| expand(&item, true))?;
        }
        if let Some(drawer) = &drawer {
            for link in within(item.as_ref(), ".lnb-item-a, .lnb-sub-a") {
                let drawer = drawer.clone();
                let element = link.clone();
                on(link.as_ref(), "click", move |event| {
                    drawer.mobile_link(&element, &event)
                })?;
            }
        }
    }
    let root = tree.clone();
    on(tree.as_ref(), "keydown", move |event| {
        let Some(key) = event.dyn_ref::<KeyboardEvent>() else {
            return Ok(());
        };
        let name = key.key();
        if ![
            "ArrowDown",
            "ArrowUp",
            "ArrowRight",
            "ArrowLeft",
            "Enter",
            " ",
        ]
        .contains(&name.as_str())
        {
            return Ok(());
        }
        let focusable = within(root.as_ref(), ".lnb-item-a, .lnb-tog, .lnb-sub-a")
            .into_iter()
            .filter(|el| {
                closest(Some(el), ".lnb-sub").is_none_or(|sub| !sub.has_attribute("hidden"))
            })
            .collect::<Vec<_>>();
        let active = active();
        let index = focusable
            .iter()
            .position(|el| active.as_ref() == Some(el))
            .map_or(-1, |i| i as isize);
        match name.as_str() {
            "ArrowDown" => {
                event.prevent_default();
                if let Some(el) = focusable.get((index + 1) as usize) {
                    focus(el, false)?;
                }
            }
            "ArrowUp" => {
                event.prevent_default();
                if index > 0 {
                    focus(&focusable[(index - 1) as usize], false)?;
                }
            }
            "ArrowRight" => {
                event.prevent_default();
                if let Some(item) = closest(active.as_ref(), ".lnb-item") {
                    if attr(&item, "aria-expanded") == "false" {
                        if let Some(toggle) = item.query_selector(".lnb-tog")? {
                            click(&toggle)?;
                        }
                    } else if let Some(child) =
                        item.query_selector(".lnb-sub:not([hidden]) .lnb-sub-a")?
                    {
                        focus(&child, false)?;
                    }
                }
            }
            "ArrowLeft" => {
                event.prevent_default();
                if let Some(item) = closest(active.as_ref(), ".lnb-item") {
                    if active
                        .as_ref()
                        .is_some_and(|el| el.class_list().contains("lnb-sub-a"))
                    {
                        if let Some(link) = item.query_selector(".lnb-item-a")? {
                            focus(&link, false)?;
                        }
                    } else if attr(&item, "aria-expanded") == "true"
                        && let Some(toggle) = item.query_selector(".lnb-tog")?
                    {
                        click(&toggle)?;
                    }
                }
            }
            _ => {
                if active
                    .as_ref()
                    .is_some_and(|el| el.class_list().contains("lnb-tog"))
                {
                    event.prevent_default();
                    if let Some(el) = active {
                        click(&el)?;
                    }
                }
            }
        }
        Ok(())
    })?;
    let links = within(tree.as_ref(), ".lnb-sub-a");
    let hash = window()?
        .location()
        .hash()?
        .trim_start_matches('#')
        .to_owned();
    if !hash.is_empty() {
        for link in &links {
            if same_page_hash(&attr(link, "href")).as_deref() == Some(&hash) {
                class(link, "active", true)?;
                link.set_attribute("aria-current", "location")?;
            }
        }
    }
    let observed = links
        .iter()
        .filter_map(|link| same_page_hash(&attr(link, "href")).and_then(|hash| id(&hash)))
        .collect();
    if !links.is_empty() {
        observe(observed, "-20% 0px -70% 0px", 0.0, move |target| {
            for link in &links {
                let active = same_page_hash(&attr(link, "href")).as_deref() == Some(&target.id());
                class(link, "active", active)?;
                if active {
                    link.set_attribute("aria-current", "location")?;
                } else {
                    link.remove_attribute("aria-current")?;
                }
            }
            Ok(())
        })?;
    }
    let clean = base().relative(&path);
    let clean = clean.strip_suffix('/').unwrap_or(&clean);
    for link in all(".lnb-footer-a") {
        let href = base().relative(&attr(&link, "href"));
        let href = href.strip_suffix('/').unwrap_or(&href);
        if !href.is_empty() && clean.starts_with(href) {
            class(&link, "active", true)?;
        }
    }
    Ok(())
}

#[derive(Clone, Copy)]
pub enum CopyFallback {
    Checked,
    Pair,
}
pub fn copy_dispatch(
    text: JsValue,
    mode: CopyFallback,
    action: impl FnOnce(bool) -> Result + 'static,
) -> Result {
    let clipboard = get(&get(&js_sys::global(), "navigator"), "clipboard");
    if get(&clipboard, "writeText").is_function() {
        let promise = call(&clipboard, "writeText", std::slice::from_ref(&text))?;
        wasm_bindgen_futures::spawn_local(async move {
            let copied = wasm_bindgen_futures::JsFuture::from(js_sys::Promise::from(promise))
                .await
                .is_ok()
                || fallback_copy(&text, mode);
            if let Err(error) = action(copied) {
                wasm_bindgen::throw_val(error);
            }
        });
        Ok(())
    } else {
        action(fallback_copy(&text, mode))
    }
}
fn fallback_copy(text: &JsValue, mode: CopyFallback) -> bool {
    let Ok(doc) = document() else {
        return false;
    };
    let Some(body) = doc.body() else {
        return false;
    };
    let Ok(textarea) = doc.create_element("textarea") else {
        return false;
    };
    if put(textarea.as_ref(), "value", text).is_err() {
        return false;
    }
    if matches!(mode, CopyFallback::Pair) {
        put(
            &get(textarea.as_ref(), "style"),
            "cssText",
            &"position:fixed;opacity:0;top:0;left:0".into(),
        )
        .ok();
    } else {
        style(&textarea, "position", "fixed").ok();
        style(&textarea, "opacity", "0").ok();
    }
    if body.append_child(&textarea).is_err() {
        return false;
    }
    call(textarea.as_ref(), "select", &[]).ok();
    let result = call(doc.as_ref(), "execCommand", &["copy".into()]);
    let _ = body.remove_child(&textarea);
    match mode {
        CopyFallback::Pair => result.is_ok(),
        CopyFallback::Checked => result.is_ok_and(|v| v.is_truthy()),
    }
}
pub fn init_prompt_copy() -> Result {
    on(document()?.as_ref(), "click", move |event| {
        let Some(btn) = closest(target(&event).as_ref(), ".pl-copy-btn") else {
            return Ok(());
        };
        let Some(pre) = id(&attr(&btn, "data-target")) else {
            return Ok(());
        };
        let action = get(btn.as_ref(), "_promptCopyActionId")
            .as_f64()
            .unwrap_or_default()
            + 1.0;
        put(btn.as_ref(), "_promptCopyActionId", &action.into())?;
        copy_dispatch(
            get(pre.as_ref(), "textContent"),
            CopyFallback::Checked,
            move |copied| {
                if get(btn.as_ref(), "_promptCopyActionId").as_f64() == Some(action) {
                    flash(&btn, copied)?;
                }
                Ok(())
            },
        )
    })
}
fn flash(btn: &Element, copied: bool) -> Result {
    if let Some(timer) = get(btn.as_ref(), "_promptCopyResetTimer").as_f64() {
        window()?.clear_timeout_with_handle(timer as i32);
    }
    set_text(
        Some(btn),
        if copied {
            "복사됨!"
        } else {
            "복사 실패"
        },
    );
    class(btn, "copied", copied)?;
    let element = btn.clone();
    let timer = later(1800, move || {
        set_text(Some(&element), "복사");
        class(&element, "copied", false)?;
        put(element.as_ref(), "_promptCopyResetTimer", &JsValue::NULL)
    })?;
    put(btn.as_ref(), "_promptCopyResetTimer", &timer.into())
}
