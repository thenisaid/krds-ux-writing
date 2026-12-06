//! The authored graph controller and a Rust canvas/force-layout renderer.
use crate::{dom::*, functional, presentations::number};
use js_sys::{Array, Function, Math};
use std::{cell::RefCell, collections::HashMap, f64::consts::PI, rc::Rc};
use wasm_bindgen::{JsCast, JsValue, closure::Closure};
use web_sys::{CanvasRenderingContext2d, Element, HtmlCanvasElement, KeyboardEvent, PointerEvent};

const AGENCIES: [(&str, &str, &str); 3] = [
    ("jeongbu24", "정부24", "#3b82f6"),
    ("hometax", "홈택스", "#f59e0b"),
    ("efamily", "전가등록", "#10b981"),
];
#[derive(Clone, Debug)]
struct Vertex {
    id: String,
    kind: String,
    label: String,
    search: String,
    color: String,
    size: f64,
    hits: Vec<(String, bool)>,
    hidden: bool,
    x: f64,
    y: f64,
    vx: f64,
    vy: f64,
}
#[derive(Clone, Debug)]
struct Edge {
    from: String,
    to: String,
    kind: String,
    color: String,
    width: f64,
    hidden: bool,
}
#[derive(Default, Debug)]
struct Model {
    nodes: Vec<Vertex>,
    edges: Vec<Edge>,
    selected: Vec<String>,
    view: String,
    cross: bool,
}
impl Model {
    fn filter(&mut self) {
        for node in &mut self.nodes {
            node.hidden = node.kind == "term"
                && ((self.view != "all"
                    && !node
                        .hits
                        .iter()
                        .any(|(key, value)| key == &self.view && *value))
                    || (self.cross && node.hits.len() < 2));
        }
        for edge in &mut self.edges {
            edge.hidden = self
                .nodes
                .iter()
                .find(|node| node.id == edge.to)
                .is_some_and(|node| node.hidden);
        }
    }
    fn clear_search(&mut self) {
        for node in &mut self.nodes {
            node.hidden = false;
        }
    }
    fn reset(&mut self) {
        self.view = "all".into();
        self.cross = false;
        self.clear_search();
        for edge in &mut self.edges {
            edge.hidden = false;
        }
    }
    fn neighbors(&self, id: &str) -> Vec<String> {
        let mut result = vec![];
        for edge in &self.edges {
            let other = if edge.from == id {
                Some(&edge.to)
            } else if edge.to == id {
                Some(&edge.from)
            } else {
                None
            };
            if let Some(other) = other
                && !result.contains(other)
            {
                result.push(other.clone());
            }
        }
        result
    }
    fn matched(&self, query: &str) -> Vec<usize> {
        self.nodes
            .iter()
            .enumerate()
            .filter(|(_, node)| node.search.contains(query))
            .map(|(index, _)| index)
            .collect()
    }
    fn stabilize(&mut self) {
        let index = self
            .nodes
            .iter()
            .enumerate()
            .map(|(i, n)| (n.id.clone(), i))
            .collect::<HashMap<_, _>>();
        let edges = self
            .edges
            .iter()
            .filter_map(|e| Some((*index.get(&e.from)?, *index.get(&e.to)?)))
            .collect::<Vec<_>>();
        let mut points = self
            .nodes
            .iter()
            .map(|n| crate::graph_physics::Point {
                x: n.x,
                y: n.y,
                vx: n.vx,
                vy: n.vy,
                radius: n.size,
                mass: 1.0,
                degree: 1.0,
            })
            .collect::<Vec<_>>();
        for &(a, b) in &edges {
            points[a].degree += 1.0;
            points[b].degree += 1.0;
        }
        #[cfg(target_arch = "wasm32")]
        let seed = id_element("graph")
            .and_then(|el| el.get_attribute("data-layout-seed"))
            .unwrap_or_else(|| {
                format!(
                    "{}:{}",
                    number(js_sys::Math::random()),
                    number(js_sys::Date::now())
                )
            });
        #[cfg(not(target_arch = "wasm32"))]
        let seed = String::from("graph-native-test");
        crate::graph_physics::initialize(&mut points, &seed);
        crate::graph_physics::stabilize(&mut points, &edges, 300);
        for (node, point) in self.nodes.iter_mut().zip(points) {
            node.x = point.x;
            node.y = point.y;
            node.vx = point.vx;
            node.vy = point.vy;
        }
    }
}
#[derive(Clone, Copy)]
struct Camera {
    x: f64,
    y: f64,
    scale: f64,
}
impl Default for Camera {
    fn default() -> Self {
        Self {
            x: 0.0,
            y: 0.0,
            scale: 1.0,
        }
    }
}
#[derive(Clone, Copy, PartialEq)]
enum KeyAction {
    Up,
    Down,
    Left,
    Right,
    ZoomIn,
    ZoomOut,
}
fn key_action(key: &KeyboardEvent) -> Option<KeyAction> {
    match get(key.as_ref(), "keyCode").as_f64().unwrap_or_default() as u32 {
        38 => Some(KeyAction::Up),
        40 => Some(KeyAction::Down),
        37 => Some(KeyAction::Left),
        39 => Some(KeyAction::Right),
        187 | 107 | 221 | 33 => Some(KeyAction::ZoomIn),
        189 | 109 | 219 | 34 => Some(KeyAction::ZoomOut),
        _ => None,
    }
}
#[derive(Clone)]
struct Drag {
    x: f64,
    y: f64,
    camera: Camera,
    nodes: Vec<(usize, f64, f64)>,
}
struct State {
    model: Model,
    raw_nodes: Vec<JsValue>,
    dataset_nodes: Vec<JsValue>,
    dataset_edges: Vec<JsValue>,
    camera: Camera,
    screen: Option<(f64, f64, f64, f64)>,
    hover: Option<usize>,
    drag: Option<Drag>,
    dragged: bool,
    animation: u32,
    handlers: HashMap<String, Vec<Function>>,
    api: JsValue,
    fitted: bool,
    keys: Vec<KeyAction>,
    key_frame: bool,
}
impl State {
    fn translation(&self, w: f64, h: f64) -> (f64, f64) {
        self.screen.map_or_else(
            || {
                (
                    w / 2.0 - self.camera.x * self.camera.scale,
                    h / 2.0 - self.camera.y * self.camera.scale,
                )
            },
            |(x, y, cx, cy)| (x + (w / 2.0 - cx), y + (h / 2.0 - cy)),
        )
    }
    fn set_translation(&mut self, tx: f64, ty: f64, scale: f64, w: f64, h: f64) {
        self.camera = Camera {
            x: (w / 2.0 - tx) / scale,
            y: (h / 2.0 - ty) / scale,
            scale,
        };
        self.screen = Some((tx, ty, w / 2.0, h / 2.0));
    }
}
#[derive(Clone)]
struct Graph {
    state: Rc<RefCell<State>>,
    canvas: HtmlCanvasElement,
    context: CanvasRenderingContext2d,
    wrapper: Element,
}
impl Graph {
    fn sync_hidden(&self, nodes: bool, edges: bool) -> Result {
        let state = self.state.borrow();
        if nodes {
            for (node, data) in state.model.nodes.iter().zip(&state.dataset_nodes) {
                put(data, "hidden", &node.hidden.into())?;
            }
        }
        if edges {
            for (edge, data) in state.model.edges.iter().zip(&state.dataset_edges) {
                put(data, "hidden", &edge.hidden.into())?;
            }
        }
        Ok(())
    }
    fn resize(&self) -> Result {
        let ratio = window()?.device_pixel_ratio();
        let width = self.wrapper.client_width().max(1) as f64;
        let height = self.wrapper.client_height().max(1) as f64;
        self.canvas.set_width((width * ratio).round() as u32);
        self.canvas.set_height((height * ratio).round() as u32);
        style(self.canvas.unchecked_ref(), "width", "100%")?;
        style(self.canvas.unchecked_ref(), "height", "100%")?;
        self.draw()
    }
    fn dimensions(&self) -> (f64, f64) {
        (
            self.wrapper.client_width().max(1) as f64,
            self.wrapper.client_height().max(1) as f64,
        )
    }
    fn draw(&self) -> Result {
        let state = self.state.borrow();
        let (w, h) = self.dimensions();
        let ratio = window()?.device_pixel_ratio();
        self.context
            .set_transform(ratio, 0.0, 0.0, ratio, 0.0, 0.0)?;
        self.context.clear_rect(0.0, 0.0, w, h);
        self.context.save();
        let camera = state.camera;
        let (tx, ty) = state.translation(w, h);
        self.context.translate(tx, ty)?;
        self.context.scale(camera.scale, camera.scale)?;
        let nodes = &state.model.nodes;
        let by_id = nodes
            .iter()
            .map(|node| (node.id.as_str(), node))
            .collect::<HashMap<_, _>>();
        let mut arrows = Vec::new();
        for edge in &state.model.edges {
            if edge.hidden {
                continue;
            }
            let (Some(from), Some(to)) =
                (by_id.get(edge.from.as_str()), by_id.get(edge.to.as_str()))
            else {
                continue;
            };
            if from.hidden || to.hidden {
                continue;
            }
            self.context.begin_path();
            self.context.move_to(from.x, from.y);
            let control = edge_control(from, to, &edge.kind);
            self.context
                .quadratic_curve_to(control.0, control.1, to.x, to.y);
            let highlighted = state.model.selected.contains(&edge.from)
                || state.model.selected.contains(&edge.to)
                || state
                    .hover
                    .is_some_and(|i| nodes[i].id == edge.from || nodes[i].id == edge.to);
            let color = if highlighted {
                "rgba(132,132,132,0.6)"
            } else {
                &edge.color
            };
            let line_width = if highlighted {
                (edge.width + 1.5).max(0.3 / camera.scale)
            } else {
                edge.width.max(0.3 / camera.scale)
            };
            self.context.set_stroke_style_str(color);
            self.context.set_line_width(line_width);
            self.context.set_global_alpha(1.0);
            let dash = if edge.kind == "principle_dist" {
                self.context.set_line_cap("round");
                arr([5.into(), 5.into()])
            } else {
                Array::new().into()
            };
            self.context.set_line_dash(&dash)?;
            self.context.stroke();
            self.context.set_global_alpha(1.0);
            if edge.kind == "agency_uses" {
                arrows.push((edge_arrow(from, to, control, line_width), color.to_owned()));
            }
        }
        self.context.set_line_dash(&Array::new())?;
        let mut ordered = nodes
            .iter()
            .enumerate()
            .filter(|(_, n)| !n.hidden)
            .collect::<Vec<_>>();
        ordered.sort_by_key(|(index, node)| {
            if state.hover == Some(*index) {
                2
            } else if state.model.selected.contains(&node.id) {
                1
            } else {
                0
            }
        });
        for &(index, node) in &ordered {
            let selected = state.model.selected.contains(&node.id);
            let suffix = if selected {
                "50"
            } else if state.hover == Some(index) {
                "40"
            } else if node.kind == "category" || node.kind == "agency" {
                "25"
            } else {
                "60"
            };
            self.context
                .set_fill_style_str(&format!("{}{suffix}", node.color));
            self.context.set_stroke_style_str(&node.color);
            let border = match node.kind.as_str() {
                "category" => 2.5,
                "agency" => 3.0,
                "principle" => 2.0,
                "alt" => 1.5,
                _ => 1.2,
            } * if selected { 2.0 } else { 1.0 };
            self.context
                .set_line_width((border / camera.scale).min(node.size * 2.0));
            self.context.begin_path();
            match node.kind.as_str() {
                "category" => {
                    self.context.line_to(node.x, node.y + node.size);
                    self.context.line_to(node.x + node.size, node.y);
                    self.context.line_to(node.x, node.y - node.size);
                    self.context.line_to(node.x - node.size, node.y);
                    self.context.close_path();
                }
                "agency" => {
                    self.context.rect(
                        node.x - node.size,
                        node.y - node.size,
                        node.size * 2.0,
                        node.size * 2.0,
                    );
                    self.context.close_path();
                }
                "principle" => polygon(&self.context, node.x, node.y, node.size, 6, 0.0),
                "alt" => {
                    let radius = node.size * 0.82;
                    let y = node.y + 0.1 * radius;
                    for i in 0..10 {
                        let angle = i as f64 * 2.0 * PI / 10.0;
                        let r = if i % 2 == 0 {
                            radius * 1.3
                        } else {
                            radius * 0.5
                        };
                        self.context
                            .line_to(node.x + r * Math::sin(angle), y - r * Math::cos(angle));
                    }
                    self.context.close_path();
                }
                _ => {
                    self.context.arc_with_anticlockwise(
                        node.x,
                        node.y,
                        node.size,
                        0.0,
                        PI * 2.0,
                        false,
                    )?;
                    self.context.close_path();
                }
            };
            self.context.save();
            self.context.fill();
            self.context.restore();
            self.context.save();
            self.context.stroke();
            self.context.restore();
        }
        // vis renders arrows above node shapes and external labels above arrows.
        for (arrow, color) in arrows {
            self.context.set_fill_style_str(&color);
            self.context.begin_path();
            for (index, (x, y)) in [(0.0, 0.0), (-1.0, 0.3), (-0.9, 0.0), (-1.0, -0.3)]
                .into_iter()
                .enumerate()
            {
                let px = arrow.x
                    + arrow.length * (x * Math::cos(arrow.angle) - y * Math::sin(arrow.angle));
                let py = arrow.y
                    + arrow.length * (x * Math::sin(arrow.angle) + y * Math::cos(arrow.angle));
                if index == 0 {
                    self.context.move_to(px, py);
                } else {
                    self.context.line_to(px, py);
                }
            }
            self.context.close_path();
            self.context.fill();
        }
        for &(index, node) in &ordered {
            let selected = state.model.selected.contains(&node.id);
            let font = if node.kind == "agency" {
                14
            } else if node.kind == "category" {
                12
            } else {
                10
            };
            if font as f64 * camera.scale < 4.0 {
                continue;
            }
            self.context.set_font(&format!(
                "{}{font}px arial",
                if selected || state.hover == Some(index) {
                    "bold "
                } else {
                    ""
                }
            ));
            self.context.set_text_align("left");
            self.context.set_text_baseline("hanging");
            self.context.set_line_width(2.0);
            self.context.set_line_join("round");
            self.context.set_stroke_style_str("#0d1117");
            self.context.set_fill_style_str("#c9d1d9");
            self.context
                .set_global_alpha((font as f64 * camera.scale - 4.0).clamp(0.0, 1.0));
            for (line, text) in node.label.split('\n').enumerate() {
                let y = node.y + node.size + 0.5 * font as f64 + 4.0 + line as f64 * font as f64;
                let x = node.x - self.context.measure_text(text)?.width() / 2.0;
                self.context.stroke_text(text, x, y)?;
                self.context.fill_text(text, x, y)?;
            }
            self.context.set_global_alpha(1.0);
        }
        self.context.restore();
        Ok(())
    }
    fn world(&self, client_x: f64, client_y: f64) -> (f64, f64) {
        let rect = self.canvas.get_bounding_client_rect();
        let (w, h) = self.dimensions();
        let state = self.state.borrow();
        let camera = state.camera;
        let (tx, ty) = state.translation(w, h);
        (
            (client_x - rect.left() - tx) / camera.scale,
            (client_y - rect.top() - ty) / camera.scale,
        )
    }
    fn hit(&self, client_x: f64, client_y: f64) -> Option<usize> {
        let (x, y) = self.world(client_x, client_y);
        let state = self.state.borrow();
        state
            .model
            .nodes
            .iter()
            .enumerate()
            .rev()
            .find(|(_, node)| !node.hidden && (node.x - x).hypot(node.y - y) <= node.size.max(10.0))
            .map(|(i, _)| i)
    }
    fn fit(&self) -> Result {
        let (w, h) = self.dimensions();
        let mut state = self.state.borrow_mut();
        state.screen = None;
        let visible = state
            .model
            .nodes
            .iter()
            .filter(|node| !node.hidden)
            .collect::<Vec<_>>();
        if visible.is_empty() {
            state.camera = Camera::default();
        } else {
            let width = |n: &&Vertex| -> f64 {
                let font = if n.kind == "agency" {
                    14
                } else if n.kind == "category" {
                    12
                } else {
                    10
                };
                self.context.set_font(&format!("{font}px arial"));
                n.label
                    .split('\n')
                    .filter_map(|line| self.context.measure_text(line).ok().map(|m| m.width()))
                    .fold(n.size * 2.0, f64::max)
                    / 2.0
            };
            let min_x = visible
                .iter()
                .map(|n| {
                    if state.fitted {
                        n.x - width(n)
                    } else {
                        (n.x - n.size).min(0.0)
                    }
                })
                .fold(f64::INFINITY, f64::min);
            let max_x = visible
                .iter()
                .map(|n| {
                    if state.fitted {
                        n.x + width(n)
                    } else {
                        (n.x + n.size).max(width(n) * 2.0)
                    }
                })
                .fold(f64::NEG_INFINITY, f64::max);
            let min_y = visible
                .iter()
                .map(|n| n.y - n.size)
                .fold(f64::INFINITY, f64::min);
            let max_y = visible
                .iter()
                .map(|n| {
                    n.y + n.size
                        + n.label.split('\n').count() as f64
                            * if n.kind == "agency" {
                                14.0
                            } else if n.kind == "category" {
                                12.0
                            } else {
                                10.0
                            }
                })
                .fold(f64::NEG_INFINITY, f64::max);
            state.camera = Camera {
                x: (min_x + max_x) / 2.0,
                y: (min_y + max_y) / 2.0,
                scale: (w / ((max_x - min_x) * 1.1))
                    .min(h / ((max_y - min_y) * 1.1))
                    .min(1.0),
            };
        }
        state.fitted = true;
        state.animation += 1;
        drop(state);
        self.draw()
    }
    fn focus_node(&self, id: &str, scale: f64, duration: f64) -> Result {
        let mut state = self.state.borrow_mut();
        let Some(node) = state.model.nodes.iter().find(|node| node.id == id) else {
            return Ok(());
        };
        let destination = Camera {
            x: node.x,
            y: node.y,
            scale,
        };
        let initial = state.camera;
        state.animation += 1;
        let token = state.animation;
        if duration <= 0.0 {
            state.camera = destination;
            state.screen = None;
            drop(state);
            return self.draw();
        }
        drop(state);
        self.animate(initial, destination, js_sys::Date::now(), duration, token)
    }
    fn animate(
        &self,
        initial: Camera,
        destination: Camera,
        start: f64,
        duration: f64,
        token: u32,
    ) -> Result {
        let graph = self.clone();
        frame(move || {
            let mut state = graph.state.borrow_mut();
            if state.animation != token {
                return Ok(());
            }
            let progress = ((js_sys::Date::now() - start) / duration).clamp(0.0, 1.0);
            let eased = if progress < 0.5 {
                2.0 * progress * progress
            } else {
                1.0 - (-2.0 * progress + 2.0).powi(2) / 2.0
            };
            state.camera = Camera {
                x: initial.x + (destination.x - initial.x) * eased,
                y: initial.y + (destination.y - initial.y) * eased,
                scale: initial.scale + (destination.scale - initial.scale) * eased,
            };
            state.screen = None;
            drop(state);
            graph.draw()?;
            if progress < 1.0 {
                graph.animate(initial, destination, start, duration, token)?;
            }
            Ok(())
        })
    }
    fn select(&self, ids: Vec<String>) -> Result {
        self.state.borrow_mut().model.selected = ids;
        self.draw()
    }
    fn detail(&self, id: Option<&str>) -> Result {
        let Some(id) = id else {
            if let Some(detail) = id_element("detail") {
                style(&detail, "display", "none")?;
            }
            if let Some(empty) = query(".empty-msg") {
                style(&empty, "display", "")?;
            }
            return Ok(());
        };
        let state = self.state.borrow();
        let Some(index) = state.model.nodes.iter().position(|node| node.id == id) else {
            return Ok(());
        };
        let node = state.raw_nodes[index].clone();
        let kind = string_or_empty(&get(&node, "type"));
        if kind == "category" || kind == "principle" {
            return Ok(());
        }
        if kind == "agency" {
            drop(state);
            if let Some(tab) = all(".vtab").get(1) {
                click(tab)?;
            }
            return Ok(());
        }
        let neighbors = state.model.neighbors(id);
        let raw_nodes = state.raw_nodes.clone();
        drop(state);
        if let Some(empty) = query(".empty-msg") {
            style(&empty, "display", "none")?;
        }
        if let Some(detail) = id_element("detail") {
            style(&detail, "display", "flex")?;
            style(&detail, "flex-direction", "column")?;
            style(&detail, "gap", "8px")?;
        }
        let cat = string_or_empty(&get(&node, "cat"));
        if let Some(element) = id_element("dCat") {
            set_text(Some(&element), &cat);
            style(
                &element,
                "background",
                match cat.as_str() {
                    "행정 관습어" => "#1e3a5f",
                    "전문 용어" => "#3b1f60",
                    "과도한 수식" => "#451a03",
                    "이중 부정" => "#450a0a",
                    "과도한 경어" => "#022c22",
                    _ => "#21262d",
                },
            )?;
        }
        let banned = get(&node, "banned");
        set_text(
            id_element("dBanned").as_ref(),
            &if banned.is_truthy() {
                js_string(&banned)
            } else {
                js_string(&get(&node, "label"))
            },
        );
        let alt = get(&node, "alt");
        set_text(
            id_element("dAlt").as_ref(),
            &if alt.is_truthy() {
                js_string(&alt)
            } else {
                "(대체어 없음)".into()
            },
        );
        let hits = get(&node, "agencyHits");
        let hits = if hits.is_truthy() { hits } else { object() };
        let mut maximum = 1.0_f64;
        for value in js_sys::Object::values(&hits.clone().into()).iter() {
            maximum = maximum.max(value.as_f64().unwrap_or_default());
        }
        let cross = js_sys::Object::keys(&hits.clone().into()).length() >= 2;
        let mut bars = String::new();
        for (key, label, color) in AGENCIES {
            let count = get(&hits, key);
            if !count.is_truthy() {
                bars.push_str(&format!("<div class=\"abar\"><div class=\"abar-fill\" style=\"background:#30363d;width:8px\"></div><span style=\"color:#30363d\">{label}: 0건</span></div>"));
            } else {
                let width =
                    js_sys::Math::round(count.as_f64().unwrap_or_default() / maximum * 100.0)
                        .max(8.0);
                bars.push_str(&format!("<div class=\"abar\"><div class=\"abar-fill\" style=\"background:{color};width:{}px\"></div><span style=\"color:{color}\">{label}: {}건</span>{}</div>",number(width),js_string(&count),if cross{"<span class=\"cross-badge\">교차</span>"}else{""}));
            }
        }
        if let Some(element) = id_element("dAgencyBar") {
            element.set_inner_html(&bars);
        }
        let neighbor_html = neighbors
            .iter()
            .take(6)
            .filter_map(|id| {
                raw_nodes
                    .iter()
                    .find(|n| get(n, "id").as_string().as_deref() == Some(id))
            })
            .map(|node| {
                format!(
                    "<div class=\"nb-item\" data-neighbor-id=\"{}\">{}</div>",
                    js_string(&get(node, "id")),
                    js_string(&get(node, "label"))
                )
            })
            .collect::<String>();
        if let Some(element) = id_element("dNeighbors") {
            element.set_inner_html(if neighbor_html.is_empty() {
                "<span class=\"empty-msg\">연결 없음</span>"
            } else {
                &neighbor_html
            });
        }
        Ok(())
    }
    fn emit(&self, name: &str, params: &JsValue) -> Result {
        if matches!(name, "click" | "doubleClick") {
            let ids = Array::from(&get(params, "nodes"))
                .iter()
                .map(|id| js_string(&id))
                .collect::<Vec<_>>();
            if name == "click" {
                self.detail(ids.first().map(String::as_str))?;
            } else if let Some(id) = ids.first() {
                self.focus_node(id, 1.5, 400.0)?;
            }
        }
        let state = self.state.borrow();
        let handlers = state.handlers.get(name).cloned().unwrap_or_default();
        let api = state.api.clone();
        drop(state);
        for callback in handlers {
            callback.call1(&api, params)?;
        }
        Ok(())
    }
    fn controls(&self) -> Result {
        if let Some(neighbors) = id_element("dNeighbors") {
            let graph = self.clone();
            on(neighbors.as_ref(), "click", move |event| {
                if let Some(item) = closest(target(&event).as_ref(), "[data-neighbor-id]") {
                    let id = attr(&item, "data-neighbor-id");
                    graph.select(vec![id.clone()])?;
                    graph.focus_node(&id, 1.3, 1000.0)?;
                }
                Ok(())
            })?;
        }
        if let Some(search) = id_element("search") {
            let graph = self.clone();
            let element = search.clone();
            on(search.as_ref(), "input", move |_| {
                let query = lower(&js_trim(&value(&element)));
                if query.is_empty() {
                    graph.state.borrow_mut().model.clear_search();
                    graph.sync_hidden(true, false)?;
                    graph.draw()?;
                    return Ok(());
                }
                let state = graph.state.borrow();
                let matched = state.model.matched(&query);
                let ids = matched
                    .iter()
                    .map(|i| state.model.nodes[*i].id.clone())
                    .collect::<Vec<_>>();
                drop(state);
                if !ids.is_empty() {
                    graph.select(ids.clone())?;
                    graph.focus_node(&ids[0], 1.4, 1000.0)?;
                }
                Ok(())
            })?;
        }
        let buttons = all("[data-view]");
        for button in &buttons {
            let graph = self.clone();
            let element = button.clone();
            let buttons = buttons.clone();
            on(button.as_ref(), "click", move |_| {
                for button in &buttons {
                    class(button, "active", false)?;
                }
                class(&element, "active", true)?;
                {
                    let mut state = graph.state.borrow_mut();
                    state.model.view = attr(&element, "data-view");
                    state.model.cross = false;
                    state.model.filter();
                }
                if let Some(cross) = id_element("btn-cross") {
                    class(&cross, "active", false)?;
                }
                graph.sync_hidden(true, true)?;
                graph.draw()
            })?;
        }
        if let Some(button) = id_element("btn-cross") {
            let graph = self.clone();
            let element = button.clone();
            on(button.as_ref(), "click", move |_| {
                let mut state = graph.state.borrow_mut();
                state.model.cross = !state.model.cross;
                let cross = state.model.cross;
                state.model.filter();
                drop(state);
                class(&element, "active", cross)?;
                graph.sync_hidden(true, true)?;
                graph.draw()
            })?;
        }
        if let Some(button) = id_element("btn-reset") {
            let graph = self.clone();
            on(button.as_ref(), "click", move |_| {
                graph.state.borrow_mut().model.reset();
                for button in all("[data-view]") {
                    class(&button, "active", false)?;
                }
                if let Some(button) = id_element("btn-all") {
                    class(&button, "active", true)?;
                }
                if let Some(button) = id_element("btn-cross") {
                    class(&button, "active", false)?;
                }
                graph.sync_hidden(true, true)?;
                graph.fit()
            })?;
        }
        let graph = self.clone();
        on(self.canvas.as_ref(), "pointerdown", move |event| {
            if let Some(pointer) = event.dyn_ref::<PointerEvent>() {
                focus(&graph.wrapper, false)?;
                let selected = graph.hit(pointer.client_x() as f64, pointer.client_y() as f64);
                let mut state = graph.state.borrow_mut();
                let camera = state.camera;
                let selected_ids = selected
                    .map(|index| {
                        let id = &state.model.nodes[index].id;
                        if state.model.selected.contains(id) {
                            state.model.selected.clone()
                        } else {
                            vec![id.clone()]
                        }
                    })
                    .unwrap_or_default();
                let nodes = selected_ids
                    .iter()
                    .filter_map(|id| {
                        state
                            .model
                            .nodes
                            .iter()
                            .enumerate()
                            .find(|(_, node)| &node.id == id)
                            .map(|(i, node)| (i, node.x, node.y))
                    })
                    .collect();
                state.animation += 1;
                state.drag = Some(Drag {
                    x: pointer.client_x() as f64,
                    y: pointer.client_y() as f64,
                    camera,
                    nodes,
                });
                state.dragged = false;
                call(
                    graph.canvas.as_ref(),
                    "setPointerCapture",
                    &[pointer.pointer_id().into()],
                )
                .ok();
            }
            Ok(())
        })?;
        let graph = self.clone();
        on(self.canvas.as_ref(), "pointermove", move |event| {
            let Some(pointer) = event.dyn_ref::<PointerEvent>() else {
                return Ok(());
            };
            let (x, y) = (pointer.client_x() as f64, pointer.client_y() as f64);
            focus(&graph.wrapper, false)?;
            let drag = graph.state.borrow().drag.clone();
            if let Some(drag) = drag {
                let dx = x - drag.x;
                let dy = y - drag.y;
                let (w, h) = graph.dimensions();
                let mut state = graph.state.borrow_mut();
                if !state.dragged && dx.hypot(dy) <= 10.0 {
                    return Ok(());
                }
                state.dragged = true;
                if !drag.nodes.is_empty() {
                    state.model.selected = drag
                        .nodes
                        .iter()
                        .map(|(i, _, _)| state.model.nodes[*i].id.clone())
                        .collect();
                    let (tx, ty) = state.translation(w, h);
                    let scale = state.camera.scale;
                    for (i, nx, ny) in drag.nodes {
                        state.model.nodes[i].x = ((nx * scale + tx) + dx - tx) / scale;
                        state.model.nodes[i].y = ((ny * scale + ty) + dy - ty) / scale;
                    }
                } else {
                    let tx = w / 2.0 - drag.camera.x * drag.camera.scale + dx;
                    let ty = h / 2.0 - drag.camera.y * drag.camera.scale + dy;
                    state.set_translation(tx, ty, drag.camera.scale, w, h);
                }
                drop(state);
            } else {
                let hit = graph.hit(x, y);
                graph.state.borrow_mut().hover = hit;
            }
            graph.draw()
        })?;
        let graph = self.clone();
        on(self.canvas.as_ref(), "pointerup", move |_| {
            graph.state.borrow_mut().drag = None;
            Ok(())
        })?;
        let graph = self.clone();
        on(self.canvas.as_ref(), "click", move |event| {
            if graph.state.borrow().dragged {
                return Ok(());
            }
            let x = get(event.as_ref(), "clientX").as_f64().unwrap_or_default();
            let y = get(event.as_ref(), "clientY").as_f64().unwrap_or_default();
            let index = graph.hit(x, y);
            let ids = index
                .map(|i| graph.state.borrow().model.nodes[i].id.clone())
                .into_iter()
                .collect::<Vec<_>>();
            graph.select(ids.clone())?;
            let params = object();
            put(&params, "nodes", &arr(ids.into_iter().map(JsValue::from)))?;
            graph.emit("click", &params)
        })?;
        let graph = self.clone();
        on(self.canvas.as_ref(), "dblclick", move |event| {
            let x = get(event.as_ref(), "clientX").as_f64().unwrap_or_default();
            let y = get(event.as_ref(), "clientY").as_f64().unwrap_or_default();
            if let Some(index) = graph.hit(x, y) {
                let id = graph.state.borrow().model.nodes[index].id.clone();
                graph.focus_node(&id, 1.5, 400.0)?;
            }
            Ok(())
        })?;
        let graph = self.clone();
        on(self.canvas.as_ref(), "wheel", move |event| {
            event.prevent_default();
            let delta = get(event.as_ref(), "deltaY").as_f64().unwrap_or_default();
            if delta == 0.0 {
                return Ok(());
            }
            let rect = graph.canvas.get_bounding_client_rect();
            let px = get(event.as_ref(), "clientX").as_f64().unwrap_or_default() - rect.left();
            let py = get(event.as_ref(), "clientY").as_f64().unwrap_or_default() - rect.top();
            let (w, h) = graph.dimensions();
            let mut state = graph.state.borrow_mut();
            state.animation += 1;
            let old = state.camera;
            let (old_tx, old_ty) = state.translation(w, h);
            let scale =
                (old.scale * (1.0 + if delta < 0.0 { 0.1 } else { -0.1 })).clamp(0.00001, 10.0);
            let fraction = scale / old.scale;
            let tx = (1.0 - fraction) * px + old_tx * fraction;
            let ty = (1.0 - fraction) * py + old_ty * fraction;
            state.set_translation(tx, ty, scale, w, h);
            drop(state);
            graph.draw()?;
            let params = object();
            let pointer = object();
            put(&pointer, "x", &px.into())?;
            put(&pointer, "y", &py.into())?;
            put(
                &params,
                "direction",
                &if delta < 0.0 { "+" } else { "-" }.into(),
            )?;
            put(&params, "scale", &scale.into())?;
            put(&params, "pointer", &pointer)?;
            graph.emit("zoom", &params)
        })?;
        let graph = self.clone();
        on(self.wrapper.as_ref(), "keydown", move |event| {
            let Some(key) = event.dyn_ref::<KeyboardEvent>() else {
                return Ok(());
            };
            let Some(action) = key_action(key) else {
                return Ok(());
            };
            event.prevent_default();
            if key.shift_key() {
                return Ok(());
            }
            let mut state = graph.state.borrow_mut();
            if !state.keys.contains(&action) {
                state.keys.push(action);
            }
            if state.key_frame {
                return Ok(());
            }
            state.key_frame = true;
            drop(state);
            graph.keyboard_frame()
        })?;
        let graph = self.clone();
        on(self.wrapper.as_ref(), "keyup", move |event| {
            let Some(key) = event.dyn_ref::<KeyboardEvent>() else {
                return Ok(());
            };
            let Some(action) = key_action(key) else {
                return Ok(());
            };
            event.prevent_default();
            if !key.shift_key() {
                graph.state.borrow_mut().keys.retain(|item| *item != action);
            }
            Ok(())
        })?;
        let graph = self.clone();
        on(window()?.as_ref(), "resize", move |_| graph.resize())?;
        Ok(())
    }
    fn keyboard_frame(&self) -> Result {
        let graph = self.clone();
        frame(move || {
            let actions = graph.state.borrow().keys.clone();
            if actions.is_empty() {
                graph.state.borrow_mut().key_frame = false;
                return Ok(());
            }
            let (w, h) = graph.dimensions();
            for action in actions {
                let mut state = graph.state.borrow_mut();
                let (mut tx, mut ty) = state.translation(w, h);
                let old_scale = state.camera.scale;
                let mut scale = old_scale;
                match action {
                    KeyAction::Up => ty += 10.0,
                    KeyAction::Down => ty -= 10.0,
                    KeyAction::Left => tx += 10.0,
                    KeyAction::Right => tx -= 10.0,
                    KeyAction::ZoomIn | KeyAction::ZoomOut => {
                        scale = if action == KeyAction::ZoomIn {
                            old_scale * 1.02
                        } else {
                            old_scale / 1.02
                        };
                        let fraction = scale / old_scale;
                        tx = (1.0 - fraction) * (w / 2.0) + tx * fraction;
                        ty = (1.0 - fraction) * (h / 2.0) + ty * fraction;
                    }
                }
                state.set_translation(tx, ty, scale, w, h);
                drop(state);
                if matches!(action, KeyAction::ZoomIn | KeyAction::ZoomOut) {
                    let params = object();
                    put(
                        &params,
                        "direction",
                        &if action == KeyAction::ZoomIn {
                            "+"
                        } else {
                            "-"
                        }
                        .into(),
                    )?;
                    put(&params, "scale", &scale.into())?;
                    put(&params, "pointer", &JsValue::NULL)?;
                    graph.emit("zoom", &params)?;
                }
            }
            graph.draw()?;
            graph.keyboard_frame()
        })
    }
    fn expose(&self) -> Result {
        let api = object();
        let graph = self.clone();
        let callback = Closure::<dyn FnMut(JsValue)>::new(move |ids: JsValue| {
            if let Err(error) =
                graph.select(Array::from(&ids).iter().map(|id| js_string(&id)).collect())
            {
                wasm_bindgen::throw_val(error);
            }
        });
        put(&api, "selectNodes", callback.as_ref())?;
        callback.forget();
        let graph = self.clone();
        let callback =
            Closure::<dyn FnMut(JsValue, JsValue)>::new(move |id: JsValue, options: JsValue| {
                let scale = get(&options, "scale")
                    .as_f64()
                    .unwrap_or_else(|| graph.state.borrow().camera.scale);
                let animation = get(&options, "animation");
                let duration = if animation.as_bool() == Some(true) {
                    1000.0
                } else {
                    get(&animation, "duration").as_f64().unwrap_or_default()
                };
                if let Err(error) = graph.focus_node(&js_string(&id), scale, duration) {
                    wasm_bindgen::throw_val(error);
                }
            });
        put(&api, "focus", callback.as_ref())?;
        callback.forget();
        let graph = self.clone();
        let callback = Closure::<dyn FnMut()>::new(move || {
            if let Err(error) = graph.fit() {
                wasm_bindgen::throw_val(error);
            }
        });
        put(&api, "fit", callback.as_ref())?;
        callback.forget();
        for name in [
            "getConnectedNodes",
            "getSelectedNodes",
            "getPositions",
            "getScale",
            "getViewPosition",
        ] {
            let graph = self.clone();
            let callback = Closure::<dyn FnMut(JsValue) -> JsValue>::new(move |id: JsValue| {
                let state = graph.state.borrow();
                match name {
                    "getConnectedNodes" => arr(state
                        .model
                        .neighbors(&js_string(&id))
                        .into_iter()
                        .map(JsValue::from)),
                    "getSelectedNodes" => {
                        arr(state.model.selected.iter().cloned().map(JsValue::from))
                    }
                    "getScale" => state.camera.scale.into(),
                    "getViewPosition" => {
                        let value = object();
                        let (w, h) = graph.dimensions();
                        let camera = state.camera;
                        let (tx, ty) = state.translation(w, h);
                        put(&value, "x", &((w / 2.0 - tx) / camera.scale).into()).ok();
                        put(&value, "y", &((h / 2.0 - ty) / camera.scale).into()).ok();
                        value
                    }
                    _ => {
                        let output = object();
                        let ids = if id.is_undefined() {
                            state
                                .model
                                .nodes
                                .iter()
                                .map(|node| node.id.clone())
                                .collect::<Vec<_>>()
                        } else if Array::is_array(&id) {
                            Array::from(&id).iter().map(|id| js_string(&id)).collect()
                        } else {
                            vec![js_string(&id)]
                        };
                        for id in ids {
                            if let Some(node) = state.model.nodes.iter().find(|node| node.id == id)
                            {
                                let point = object();
                                put(&point, "x", &js_sys::Math::round(node.x).into()).ok();
                                put(&point, "y", &js_sys::Math::round(node.y).into()).ok();
                                put(&output, &id, &point).ok();
                            }
                        }
                        output
                    }
                }
            });
            put(&api, name, callback.as_ref())?;
            callback.forget();
        }
        let graph = self.clone();
        let callback =
            Closure::<dyn FnMut(String, JsValue)>::new(move |name: String, params: JsValue| {
                if let Err(error) = graph.emit(&name, &params) {
                    wasm_bindgen::throw_val(error);
                }
            });
        put(&api, "emit", callback.as_ref())?;
        callback.forget();
        let emitter = object();
        put(&emitter, "emit", &get(&api, "emit"))?;
        let graph = self.clone();
        let callback = Closure::<dyn FnMut(String, Function)>::new(move |name, handler| {
            graph
                .state
                .borrow_mut()
                .handlers
                .entry(name)
                .or_default()
                .push(handler)
        });
        put(&api, "on", callback.as_ref())?;
        callback.forget();
        let graph = self.clone();
        let callback = Closure::<dyn FnMut(JsValue)>::new(move |options: JsValue| {
            if get(&get(&options, "physics"), "enabled").as_bool() == Some(true) {
                graph.state.borrow_mut().model.stabilize();
                if let Err(error) = graph.fit() {
                    wasm_bindgen::throw_val(error);
                }
            }
        });
        put(&api, "setOptions", callback.as_ref())?;
        callback.forget();
        let body = object();
        put(&body, "emitter", &emitter)?;
        let data = object();
        for (name, nodes) in [("nodes", true), ("edges", false)] {
            let dataset = object();
            let graph = self.clone();
            let callback = Closure::<dyn FnMut(JsValue) -> JsValue>::new(move |id: JsValue| {
                let state = graph.state.borrow();
                let rows = if nodes {
                    &state.dataset_nodes
                } else {
                    &state.dataset_edges
                };
                if id.is_undefined() {
                    arr(rows.clone())
                } else {
                    rows.iter()
                        .find(|row| get(row, "id") == id)
                        .cloned()
                        .unwrap_or(JsValue::NULL)
                }
            });
            put(&dataset, "get", callback.as_ref())?;
            callback.forget();
            put(&data, name, &dataset)?;
        }
        put(&body, "data", &data)?;
        put(&api, "body", &body)?;
        self.state.borrow_mut().api = api.clone();
        put(window()?.as_ref(), "network", &api)
    }
}
fn id_element(name: &str) -> Option<Element> {
    crate::dom::id(name)
}
struct Arrow {
    x: f64,
    y: f64,
    angle: f64,
    length: f64,
}
fn edge_arrow(from: &Vertex, to: &Vertex, via: (f64, f64), width: f64) -> Arrow {
    let point = |t: f64| {
        (
            (1.0 - t).powi(2) * from.x + 2.0 * t * (1.0 - t) * via.0 + t.powi(2) * to.x,
            (1.0 - t).powi(2) * from.y + 2.0 * t * (1.0 - t) * via.1 + t.powi(2) * to.y,
        )
    };
    let (mut low, mut high) = (0.0, 1.0);
    let (mut t, mut position) = (0.5, point(0.5));
    for _ in 0..10 {
        t = (low + high) * 0.5;
        position = point(t);
        let difference =
            to.size - ((position.0 - to.x).powi(2) + (position.1 - to.y).powi(2)).sqrt();
        if difference.abs() < 0.2 {
            break;
        }
        if difference < 0.0 {
            low = t;
        } else {
            high = t;
        }
    }
    let length = 15.0 * 0.5 + 3.0 * width;
    let relative = length / Math::hypot(to.x - from.x, to.y - from.y);
    let guide = point(t - relative);
    Arrow {
        x: position.0,
        y: position.1,
        angle: Math::atan2(position.1 - guide.1, position.0 - guide.0),
        length,
    }
}
fn edge_control(from: &Vertex, to: &Vertex, kind: &str) -> (f64, f64) {
    if kind == "agency_uses" {
        let dx = to.x - from.x;
        let dy = from.y - to.y;
        let radius = (dx * dx + dy * dy).sqrt();
        let angle = (Math::atan2(dy, dx) + 0.6 * PI) % (2.0 * PI);
        return (
            from.x + 0.6 * radius * Math::sin(angle),
            from.y + 0.6 * radius * Math::cos(angle),
        );
    }
    let dx = (from.x - to.x).abs();
    let dy = (from.y - to.y).abs();
    let step = 0.2 * dx.max(dy);
    let mut x = from.x + if from.x > to.x { -step } else { step };
    let mut y = from.y + if from.y >= to.y { -step } else { step };
    if dx <= dy {
        x = if from.x <= to.x {
            to.x.min(x)
        } else {
            to.x.max(x)
        };
    } else {
        y = if from.y >= to.y {
            to.y.max(y)
        } else {
            to.y.min(y)
        };
    }
    (x, y)
}
fn polygon(
    context: &CanvasRenderingContext2d,
    x: f64,
    y: f64,
    radius: f64,
    sides: usize,
    offset: f64,
) {
    for i in 0..sides {
        let angle = offset + i as f64 * PI * 2.0 / sides as f64;
        let px = x + radius * Math::cos(angle);
        let py = y + radius * Math::sin(angle);
        if i == 0 {
            context.move_to(px, py);
        } else {
            context.line_to(px, py);
        }
    }
    context.close_path();
}
fn make_dataset(raw: &JsValue, name: &str, nodes: bool) -> Result<(Vec<JsValue>, Vec<JsValue>)> {
    if raw.is_null() || raw.is_undefined() {
        return Err(js_sys::TypeError::new(&format!(
            "Cannot read properties of {} (reading 'map')",
            if raw.is_null() { "null" } else { "undefined" }
        ))
        .into());
    }
    if !Array::is_array(raw) {
        return Err(js_sys::TypeError::new(&format!("{name}.map is not a function")).into());
    }
    let raw = Array::from(raw).iter().collect::<Vec<_>>();
    let converted = raw
        .iter()
        .enumerate()
        .map(|(index, value)| {
            if nodes {
                functional::vis_node(value)
            } else {
                functional::vis_edge(value, index as f64)
            }
        })
        .collect::<Result<Vec<_>>>()?;
    if nodes {
        let ids = js_sys::Map::new();
        for value in &converted {
            let id = get(value, "id");
            if id.is_null() || id.is_undefined() {
                continue;
            }
            if ids.has(&id) {
                let message = call(
                    &"Cannot add item: item with id ".into(),
                    "concat",
                    &[functional::addition_text(&id)?, " already exists".into()],
                )?;
                return Err(call(&js_sys::global(), "Error", &[message])?);
            }
            ids.set(&id, &true.into());
        }
    }
    Ok((raw, converted))
}
fn make_graph(data: &JsValue) -> Result<Graph> {
    // Source maps and inserts all nodes before it maps any edge.
    let (raw_nodes, dataset_nodes) =
        make_dataset(&functional::member(data, "nodes")?, "rawNodes", true)?;
    let (raw_edges, dataset_edges) =
        make_dataset(&functional::member(data, "edges")?, "rawEdges", false)?;
    let mut model = Model {
        view: "all".into(),
        ..Model::default()
    };
    for node in &raw_nodes {
        let hits = get(node, "agencyHits");
        let hits = if hits.is_truthy() {
            js_sys::Object::entries(&hits.into())
                .iter()
                .map(|pair| {
                    let pair = Array::from(&pair);
                    (js_string(&pair.get(0)), pair.get(1).is_truthy())
                })
                .collect()
        } else {
            vec![]
        };
        let label = js_string(&get(node, "label"));
        let banned = string_or_empty(&get(node, "banned"));
        model.nodes.push(Vertex {
            id: js_string(&get(node, "id")),
            kind: string_or_empty(&get(node, "type")),
            search: lower(&format!("{label} {banned}")),
            label,
            color: js_string(&get(node, "color")),
            size: get(node, "size").as_f64().unwrap_or(15.0),
            hits,
            hidden: false,
            x: 0.0,
            y: 0.0,
            vx: 0.0,
            vy: 0.0,
        });
    }
    for edge in &raw_edges {
        model.edges.push(Edge {
            from: js_string(&get(edge, "from")),
            to: js_string(&get(edge, "to")),
            kind: string_or_empty(&get(edge, "type")),
            color: if get(edge, "color").is_truthy() {
                js_string(&get(edge, "color"))
            } else {
                "#30363d60".into()
            },
            width: get(edge, "width")
                .as_f64()
                .filter(|width| *width != 0.0)
                .unwrap_or(1.0),
            hidden: false,
        });
    }
    model.stabilize();
    let container =
        id_element("graph").ok_or_else(|| js_sys::Error::new("graph is unavailable"))?;
    let wrapper = document()?.create_element("div")?;
    wrapper.set_attribute("class", "vis-network")?;
    wrapper.set_attribute("tabindex", "0")?;
    style(&wrapper, "position", "relative")?;
    style(&wrapper, "overflow", "hidden")?;
    style(&wrapper, "touch-action", "pan-y")?;
    style(&wrapper, "width", "100%")?;
    style(&wrapper, "height", "100%")?;
    let canvas: HtmlCanvasElement = document()?.create_element("canvas")?.dyn_into()?;
    style(canvas.unchecked_ref(), "position", "relative")?;
    style(canvas.unchecked_ref(), "touch-action", "none")?;
    style(canvas.unchecked_ref(), "user-select", "none")?;
    style(canvas.unchecked_ref(), "-webkit-user-drag", "none")?;
    style(
        canvas.unchecked_ref(),
        "-webkit-tap-highlight-color",
        "rgba(0, 0, 0, 0)",
    )?;
    wrapper.append_child(&canvas)?;
    container.append_child(&wrapper)?;
    let context: CanvasRenderingContext2d = canvas
        .get_context("2d")?
        .ok_or_else(|| js_sys::Error::new("2D canvas is unavailable"))?
        .dyn_into()?;
    Ok(Graph {
        state: Rc::new(RefCell::new(State {
            model,
            raw_nodes,
            dataset_nodes,
            dataset_edges,
            camera: Camera::default(),
            screen: None,
            hover: None,
            drag: None,
            dragged: false,
            animation: 0,
            handlers: HashMap::new(),
            api: JsValue::UNDEFINED,
            fitted: false,
            keys: vec![],
            key_frame: false,
        })),
        canvas,
        context,
        wrapper,
    })
}
fn render_behavior(behavior: &JsValue) -> Result {
    for (key, _, _) in AGENCIES {
        let value = get(behavior, key);
        if value.is_null() || value.is_undefined() {
            return Err(js_sys::TypeError::new(&format!(
                "Cannot read properties of {} (reading 'radar')",
                if value.is_null() { "null" } else { "undefined" }
            ))
            .into());
        }
    }
    let descriptions = parse(include_str!("../assets/behavior-descriptions.json"))?;
    let mut html = String::new();
    for (key, _, color) in AGENCIES {
        let desc = get(&descriptions, key);
        let data = get(behavior, key);
        let principle = get(&data, "principle");
        let principle = if principle.is_truthy() {
            principle
        } else {
            object()
        };
        let values = call(
            &get(&js_sys::global(), "Object"),
            "values",
            std::slice::from_ref(&principle),
        )?;
        let mut total: JsValue = 0.into();
        for value in Array::from(&values).iter() {
            total = functional::add_values(&total, &value)?;
        }
        let total = if total.is_truthy() { total } else { 1.into() };
        let pct = |key| -> Result<String> {
            let value = functional::member(&principle, key)?;
            let value = if value.is_truthy() { value } else { 0.into() };
            let numerator = call(&js_sys::global(), "Number", &[value])?
                .as_f64()
                .unwrap_or(f64::NAN);
            let denominator = call(&js_sys::global(), "Number", std::slice::from_ref(&total))?
                .as_f64()
                .unwrap_or(f64::NAN);
            Ok(number(js_sys::Math::round(numerator / denominator * 100.0)))
        };
        let habits = Array::from(&get(&desc, "habits"))
            .iter()
            .map(|habit| format!("• {}", js_string(&habit)))
            .collect::<Vec<_>>()
            .join("<br>");
        html.push_str(&format!("<div style=\"background:#161b22;border:1px solid {color}40;border-left:3px solid {color};border-radius:6px;padding:10px 12px\">\n      <div style=\"font-size:12px;font-weight:700;color:{color};margin-bottom:6px\">{}</div>\n      <div style=\"font-size:10px;color:#6e7681;margin-bottom:4px\">📍 {}</div>\n      <div style=\"font-size:11px;color:#8b949e;margin-bottom:6px;line-height:1.6\">{habits}</div>\n      <div style=\"background:#0d1117;border-radius:4px;padding:6px 8px;font-size:10px;color:{color}80;font-style:italic;margin-bottom:6px;line-height:1.4\">\"{}\"</div>\n      <div style=\"display:flex;gap:4px;font-size:10px\">\n        <span style=\"background:#21262d;padding:2px 6px;border-radius:4px;color:#60a5fa\">A:무번역 {}%</span>\n        <span style=\"background:#21262d;padding:2px 6px;border-radius:4px;color:#a78bfa\">B:정보핵심화 {}%</span>\n        <span style=\"background:#21262d;padding:2px 6px;border-radius:4px;color:#34d399\">C:심리적안전망 {}%</span>\n      </div>\n    </div>",js_string(&get(&desc,"title")),js_string(&get(&desc,"domain")),js_string(&get(&desc,"signature")),pct("A")?,pct("B")?,pct("C")?));
    }
    if let Some(cards) = id_element("behaviorCards") {
        cards.set_inner_html(&html);
    }
    draw_radar(behavior)
}
fn draw_radar(behavior: &JsValue) -> Result {
    crate::graph_radar::draw(behavior)
}

pub fn init() -> Result {
    let tabs = all(".vtab");
    for tab in &tabs {
        let tabs = tabs.clone();
        let element = tab.clone();
        on(tab.as_ref(), "click", move |_| {
            for tab in &tabs {
                class(tab, "active", false)?;
                tab.set_attribute("aria-selected", "false")?;
            }
            class(&element, "active", true)?;
            element.set_attribute("aria-selected", "true")?;
            let selected = attr(&element, "data-tab");
            for name in ["node", "agency", "behavior"] {
                if let Some(panel) = id_element(&format!("tab-{name}")) {
                    style(
                        &panel,
                        "display",
                        if selected == name { "flex" } else { "none" },
                    )?;
                }
            }
            if selected == "node"
                && let Some(panel) = id_element("tab-node")
            {
                style(&panel, "flex-direction", "column")?;
                style(&panel, "gap", "8px")?;
            }
            if selected == "behavior" {
                if let Some(panel) = id_element("tab-behavior") {
                    style(&panel, "flex-direction", "column")?;
                }
                if let Some(behavior) = BEHAVIOR.with(|value| value.borrow().clone()) {
                    draw_radar(&behavior)?;
                }
            }
            Ok(())
        })?;
    }
    wasm_bindgen_futures::spawn_local(async move {
        let result = async {
            let response: web_sys::Response = wasm_bindgen_futures::JsFuture::from(
                window()?.fetch_with_str("./agency-graph-data.json"),
            )
            .await?
            .dyn_into()?;
            let data = wasm_bindgen_futures::JsFuture::from(response.json()?).await?;
            let meta = get(&data, "meta");
            if meta.is_truthy() {
                for (name, key, fallback) in [
                    ("sTerms", "totalTerms", 283),
                    ("sIssues", "totalIssues", 820),
                    ("sCross", "crossTerms", 11),
                ] {
                    let value = get(&meta, key);
                    if let Some(element) = id_element(name) {
                        put(
                            element.as_ref(),
                            "textContent",
                            &if value.is_truthy() {
                                value
                            } else {
                                fallback.into()
                            },
                        )?;
                    }
                }
            }
            let graph = make_graph(&data)?;
            graph.resize()?;
            graph.fit()?;
            graph.controls()?;
            graph.expose()?;
            let behavior = get(&data, "behavior");
            if behavior.is_truthy() {
                render_behavior(&behavior)?;
                BEHAVIOR.with(|value| *value.borrow_mut() = Some(behavior.clone()));
            }
            Ok::<(), JsValue>(())
        }
        .await;
        if let Err(error) = result {
            // The original fetch/then chain exposes an unhandled Promise rejection.
            let _ = js_sys::Promise::reject(&error);
        }
    });
    Ok(())
}
thread_local! {static BEHAVIOR:RefCell<Option<JsValue>>=const{RefCell::new(None)};}

#[cfg(test)]
mod tests {
    use super::*;
    fn node(id: &str, hits: Vec<(&str, bool)>) -> Vertex {
        Vertex {
            id: id.into(),
            kind: "term".into(),
            label: id.into(),
            search: id.into(),
            color: "#123456".into(),
            size: 10.0,
            hits: hits.into_iter().map(|(k, v)| (k.into(), v)).collect(),
            hidden: false,
            x: 0.0,
            y: 0.0,
            vx: 0.0,
            vy: 0.0,
        }
    }
    fn edge(from: &str, to: &str) -> Edge {
        Edge {
            from: from.into(),
            to: to.into(),
            kind: "".into(),
            color: "#123456".into(),
            width: 1.0,
            hidden: false,
        }
    }
    #[test]
    fn filters_use_key_count_for_cross_and_only_target_hidden_for_edge_flag() {
        let mut model = Model {
            nodes: vec![
                node("한국😀", vec![("a", true), ("b", false)]),
                node("single", vec![("a", true)]),
                node("missing", vec![]),
            ],
            edges: vec![edge("single", "한국😀"), edge("한국😀", "single")],
            view: "a".into(),
            cross: true,
            ..Model::default()
        };
        model.filter();
        assert!(!model.nodes[0].hidden);
        assert!(model.nodes[1].hidden);
        assert!(!model.edges[0].hidden);
        assert!(model.edges[1].hidden);
        model.clear_search();
        assert!(!model.nodes.iter().any(|n| n.hidden));
        assert!(model.edges[1].hidden);
        model.reset();
        assert!(!model.edges.iter().any(|e| e.hidden));
    }
    #[test]
    fn graph_neighbors_keep_first_edge_order_and_search_keeps_node_order() {
        let model = Model {
            nodes: vec![node("한국😀", vec![]), node("다른한국", vec![])],
            edges: vec![
                edge("한국😀", "나"),
                edge("가", "한국😀"),
                edge("한국😀", "나"),
                edge("한국😀", "다"),
            ],
            ..Model::default()
        };
        assert_eq!(model.neighbors("한국😀"), vec!["나", "가", "다"]);
        assert_eq!(model.matched("한국"), vec![0, 1]);
    }
    #[test]
    fn force_layout_is_finite_and_reproducible_for_same_order() {
        let mut one = Model {
            nodes: vec![
                node("한국😀", vec![]),
                node("나", vec![]),
                node("다", vec![]),
            ],
            edges: vec![edge("한국😀", "나")],
            ..Model::default()
        };
        let mut two = Model {
            nodes: one.nodes.clone(),
            edges: one.edges.clone(),
            ..Model::default()
        };
        one.stabilize();
        two.stabilize();
        for (a, b) in one.nodes.iter().zip(&two.nodes) {
            assert!(a.x.is_finite() && a.y.is_finite());
            assert_eq!((a.x, a.y), (b.x, b.y));
        }
    }
}
