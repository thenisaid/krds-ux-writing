//! The radar chart's canvas layout, legend and point interactions in Rust.
use crate::dom::*;
use js_sys::Array;
use std::{
    cell::{Cell, RefCell},
    f64::consts::PI,
    rc::Rc,
};
use wasm_bindgen::{JsCast, JsValue};
use web_sys::{CanvasRenderingContext2d, CanvasWindingRule, HtmlCanvasElement, Path2d};

const KEYS: [&str; 3] = ["jeongbu24", "hometax", "efamily"];
const COLORS: [&str; 3] = ["#3b82f6", "#f59e0b", "#10b981"];
const LABELS: [&str; 5] = [
    "무번역\n위반",
    "정보핵심화\n위반",
    "심리적안전망\n위반",
    "고심각도\n비율",
    "전문용어\n밀도",
];
const AXES: [&str; 5] = [
    "무번역위반",
    "정보핵심화위반",
    "심리적안전망위반",
    "고심각도비율",
    "전문용어밀도",
];
const FAMILY: &str = "'Helvetica Neue', 'Helvetica', 'Arial', sans-serif";

#[derive(Clone, Copy, Debug, PartialEq)]
struct Color([u8; 4]);

impl Color {
    const TRANSPARENT: Self = Self([0; 4]);

    fn dataset(agency: usize, alpha: u8) -> Self {
        let rgb = match agency {
            0 => [59, 130, 246],
            1 => [245, 158, 11],
            _ => [16, 185, 129],
        };
        Self([rgb[0], rgb[1], rgb[2], alpha])
    }

    fn mix(self, from: Self, factor: f64) -> Self {
        // @kurkle/color exposes alpha rounded to two decimal places before
        // mixing, then rounds back to an eight-bit alpha for its hex result.
        let alpha = |n: u8| ((n as f64 / 2.55 + 0.5).trunc() / 100.0).clamp(0.0, 1.0);
        let to_alpha = alpha(self.0[3]);
        let from_alpha = alpha(from.0[3]);
        let weight = 2.0 * factor - 1.0;
        let difference = to_alpha - from_alpha;
        let to_weight = (if weight * difference == -1.0 {
            weight
        } else {
            (weight + difference) / (1.0 + weight * difference)
        } + 1.0)
            / 2.0;
        let from_weight = 1.0 - to_weight;
        let mut rgba = [0; 4];
        for (i, channel) in rgba[..3].iter_mut().enumerate() {
            *channel =
                (to_weight * self.0[i] as f64 + from_weight * from.0[i] as f64 + 0.5).trunc() as u8;
        }
        rgba[3] = (255.0 * (factor * to_alpha + (1.0 - factor) * from_alpha) + 0.5)
            .trunc()
            .clamp(0.0, 255.0) as u8;
        Self(rgba)
    }

    fn css(self) -> String {
        let [r, g, b, a] = self.0;
        format!("#{r:02x}{g:02x}{b:02x}{a:02x}")
    }
}

#[derive(Clone, Copy, Debug)]
struct VisibilityTransition {
    start: f64,
    hidden: bool,
    from: [Color; 2],
}

impl VisibilityTransition {
    fn active(self, now: f64) -> bool {
        now - self.start < 1000.0
    }

    fn colors(self, agency: usize, now: f64) -> [Color; 2] {
        let to = if self.hidden {
            [Color::TRANSPARENT; 2]
        } else {
            [Color::dataset(agency, 37), Color::dataset(agency, 255)]
        };
        if !self.active(now) {
            return to;
        }
        let progress = ((now - self.start) / 1000.0).clamp(0.0, 1.0) - 1.0;
        // The original default easing is easeOutQuart.
        let factor = 1.0 - progress * progress * progress * progress;
        [
            to[0].mix(self.from[0], factor),
            to[1].mix(self.from[1], factor),
        ]
    }
}

fn adjust_color(rgb: [u8; 3], channel: usize, amount: f64) -> [u8; 3] {
    let [r, g, b] = rgb.map(|v| v as f64 / 255.0);
    let max = r.max(g).max(b);
    let min = r.min(g).min(b);
    let lightness = (max + min) / 2.0;
    let (mut hue, mut saturation) = (0.0, 0.0);
    if max != min {
        let difference = max - min;
        saturation = if lightness > 0.5 {
            difference / (2.0 - max - min)
        } else {
            difference / (max + min)
        };
        hue = if r == max {
            (g - b) / difference + if g < b { 6.0 } else { 0.0 }
        } else if g == max {
            (b - r) / difference + 2.0
        } else {
            (r - g) / difference + 4.0
        };
        hue = (60.0 * hue + 0.5).trunc();
    }
    let mut hsl = [hue, saturation, lightness];
    hsl[channel] = (hsl[channel] + hsl[channel] * amount).clamp(0.0, 1.0);
    let [hue, saturation, lightness] = hsl;
    let scale = saturation * lightness.min(1.0 - lightness);
    [0.0, 8.0, 4.0].map(|offset| {
        let phase = (offset + hue / 30.0) % 12.0;
        let value = lightness - scale * (phase - 3.0).min(9.0 - phase).clamp(-1.0, 1.0);
        (255.0 * value + 0.5).trunc().clamp(0.0, 255.0) as u8
    })
}

fn hover_color(color: &str) -> String {
    // Inputs are the existing opaque hexadecimal dataset colors.
    let rgb = u32::from_str_radix(color.trim_start_matches('#'), 16).unwrap_or_default();
    let rgb = [(rgb >> 16) as u8, (rgb >> 8) as u8, rgb as u8];
    let rgb = adjust_color(adjust_color(rgb, 1, 0.5), 2, -0.1);
    if rgb.iter().all(|v| v >> 4 == v & 15) {
        format!("#{:X}{:X}{:X}", rgb[0] & 15, rgb[1] & 15, rgb[2] & 15)
    } else {
        format!("#{:02X}{:02X}{:02X}", rgb[0], rgb[1], rgb[2])
    }
}

#[derive(Clone, Debug)]
struct Label {
    x: f64,
    y: f64,
    align: &'static str,
}
#[derive(Clone, Debug)]
struct Layout {
    width: f64,
    top: f64,
    x: f64,
    y: f64,
    radius: f64,
    labels: Vec<Label>,
    legend: Vec<(f64, f64, f64)>,
}

fn layout(width: f64, label_widths: &[f64], legend_widths: &[f64]) -> Layout {
    let mut rows = vec![0.0];
    let mut row_ids = vec![];
    for (i, &w) in legend_widths.iter().enumerate() {
        if i > 0 && rows[rows.len() - 1] + w + 20.0 > width {
            rows.push(0.0);
        }
        let index = rows.len() - 1;
        row_ids.push(index);
        rows[index] += w + 10.0;
    }
    let mut cursors = rows
        .iter()
        .map(|w| (10.0 + width - w) / 2.0)
        .collect::<Vec<_>>();
    let legend = legend_widths
        .iter()
        .zip(row_ids)
        .map(|(&w, row)| {
            let x = cursors[row];
            cursors[row] += w + 10.0;
            (x, 10.0 + 21.0 * row as f64, w)
        })
        .collect::<Vec<_>>();
    let top = rows.len() as f64 * 21.0 + 10.0;
    let mut x = (width / 2.0).floor();
    let mut y = (top + (width - top) / 2.0).floor();
    let mut radius = ((width - 13.0).min(width - top - 13.0) / 2.0).floor();
    let orig = [6.5, width - 6.5, top + 6.5, width - 6.5];
    let mut limits = orig;
    for (i, &w) in label_widths.iter().enumerate() {
        let a = i as f64 * 2.0 * PI / 5.0;
        let point = (
            x + (radius + 5.0) * (a - PI / 2.0).cos(),
            y + (radius + 5.0) * (a - PI / 2.0).sin(),
        );
        let h = if i == 0 {
            (point.0 - w / 2.0, point.0 + w / 2.0)
        } else if a < PI {
            (point.0, point.0 + w)
        } else {
            (point.0 - w, point.0)
        };
        let v = if a < PI / 2.0 || a > PI * 1.5 {
            (point.1 - 12.0, point.1)
        } else {
            (point.1, point.1 + 12.0)
        };
        let sin = a.sin().abs();
        let cos = a.cos().abs();
        if h.0 < orig[0] {
            limits[0] = limits[0].min(orig[0] - (orig[0] - h.0) / sin);
        } else if h.1 > orig[1] {
            limits[1] = limits[1].max(orig[1] + (h.1 - orig[1]) / sin);
        }
        if v.0 < orig[2] {
            limits[2] = limits[2].min(orig[2] - (orig[2] - v.0) / cos);
        } else if v.1 > orig[3] {
            limits[3] = limits[3].max(orig[3] + (v.1 - orig[3]) / cos);
        }
    }
    let movements = [
        orig[0] - limits[0],
        limits[1] - orig[1],
        orig[2] - limits[2],
        limits[3] - orig[3],
    ];
    x += ((movements[0] - movements[1]) / 2.0).floor();
    y += ((movements[2] - movements[3]) / 2.0).floor();
    radius -= (radius / 2.0).min(movements.into_iter().fold(0.0, f64::max));
    let labels = label_widths
        .iter()
        .enumerate()
        .map(|(i, _)| {
            let a = i as f64 * 2.0 * PI / 5.0;
            Label {
                x: x + (radius + 11.5) * (a - PI / 2.0).cos(),
                y: y + (radius + 11.5) * (a - PI / 2.0).sin()
                    - if a < PI / 2.0 || a > PI * 1.5 {
                        12.0
                    } else {
                        0.0
                    },
                align: if i == 0 {
                    "center"
                } else if a < PI {
                    "left"
                } else {
                    "right"
                },
            }
        })
        .collect();
    Layout {
        width,
        top,
        x,
        y,
        radius,
        labels,
        legend,
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Align {
    Start,
    Center,
    End,
}

#[derive(Debug)]
struct TooltipGeometry {
    x: f64,
    y: f64,
    width: f64,
    height: f64,
    x_align: Align,
    y_align: Align,
    caret: [(f64, f64); 3],
}

fn tooltip_geometry(
    chart_width: f64,
    px: f64,
    py: f64,
    width: f64,
    height: f64,
) -> TooltipGeometry {
    // Chart.js determines alignment from the point before clamping the box.
    let y_align = if py < height / 2.0 {
        Align::Start
    } else if py > chart_width - height / 2.0 {
        Align::End
    } else {
        Align::Center
    };
    let mut x_align = if y_align == Align::Center {
        if px <= chart_width / 2.0 {
            Align::Start
        } else {
            Align::End
        }
    } else if px <= width / 2.0 {
        Align::Start
    } else if px >= chart_width - width / 2.0 {
        Align::End
    } else {
        Align::Center
    };
    if (x_align == Align::Start && px + width + 7.0 > chart_width)
        || (x_align == Align::End && px - width - 7.0 < 0.0)
    {
        x_align = Align::Center;
    }
    let mut x = match x_align {
        Align::Start => px,
        Align::Center => px - width / 2.0,
        Align::End => px - width,
    };
    let y = match y_align {
        Align::Start => py + 7.0,
        Align::Center => py - height / 2.0,
        Align::End => py - (height + 7.0),
    };
    match (y_align, x_align) {
        (Align::Center, Align::Start) => x += 7.0,
        (Align::Center, Align::End) => x -= 7.0,
        (_, Align::Start) => x -= 11.0,
        (_, Align::End) => x += 11.0,
        _ => {}
    }
    // Math.max(Math.min(value, max), 0) also handles a box wider than the canvas.
    let x = x.min(chart_width - width).max(0.0);
    let y = y.min(chart_width - height).max(0.0);
    let caret = if y_align == Align::Center {
        let middle = y + height / 2.0;
        if x_align == Align::Start {
            [(x, middle + 5.0), (x - 5.0, middle), (x, middle - 5.0)]
        } else {
            [
                (x + width, middle - 5.0),
                (x + width + 5.0, middle),
                (x + width, middle + 5.0),
            ]
        }
    } else {
        let middle = match x_align {
            Align::Start => x + 11.0,
            Align::Center => px,
            Align::End => x + width - 11.0,
        };
        if y_align == Align::Start {
            [(middle - 5.0, y), (middle, y - 5.0), (middle + 5.0, y)]
        } else {
            [
                (middle + 5.0, y + height),
                (middle, y + height + 5.0),
                (middle - 5.0, y + height),
            ]
        }
    };
    TooltipGeometry {
        x,
        y,
        width,
        height,
        x_align,
        y_align,
        caret,
    }
}

struct State {
    behavior: JsValue,
    hidden: [bool; 3],
    hover: Vec<(usize, usize)>,
    geometry: Option<Layout>,
    width: f64,
    transitions: [Option<VisibilityTransition>; 3],
    animation_pending: bool,
}
#[derive(Clone)]
struct Radar {
    canvas: HtmlCanvasElement,
    context: CanvasRenderingContext2d,
    state: Rc<RefCell<State>>,
}
thread_local! {static RADAR:RefCell<Option<Radar>>=const{RefCell::new(None)};}

fn on_frame(
    canvas: &HtmlCanvasElement,
    name: &str,
    action: impl FnMut(web_sys::Event) -> Result + 'static,
) -> Result {
    // The original platform coalesces each native event type independently,
    // retaining its last event until the already scheduled animation frame.
    let action = Rc::new(RefCell::new(action));
    let pending = Rc::new(Cell::new(false));
    let latest = Rc::new(RefCell::new(None));
    on_passive(canvas.as_ref(), name, move |event| {
        *latest.borrow_mut() = Some(event);
        if pending.replace(true) {
            return Ok(());
        }
        let action = action.clone();
        let pending = pending.clone();
        let latest = latest.clone();
        frame(move || {
            pending.set(false);
            let event = latest.borrow_mut().take();
            if let Some(event) = event {
                action.borrow_mut()(event)?;
            }
            Ok(())
        })
    })
}

impl Radar {
    fn colors(&self, agency: usize, now: f64) -> [Color; 2] {
        let state = self.state.borrow();
        if let Some(transition) = state.transitions[agency] {
            transition.colors(agency, now)
        } else if state.hidden[agency] {
            [Color::TRANSPARENT; 2]
        } else {
            [Color::dataset(agency, 37), Color::dataset(agency, 255)]
        }
    }

    fn animate(&self) -> Result {
        let now = js_sys::Date::now();
        let mut state = self.state.borrow_mut();
        if state.animation_pending || !state.transitions.iter().flatten().any(|t| t.active(now)) {
            return Ok(());
        }
        state.animation_pending = true;
        drop(state);
        let radar = self.clone();
        frame(move || {
            radar.state.borrow_mut().animation_pending = false;
            radar.draw()
        })
    }

    fn value(&self, agency: usize, axis: usize) -> f64 {
        let state = self.state.borrow();
        let raw = get(
            &get(&get(&state.behavior, KEYS[agency]), "radar"),
            AXES[axis],
        );
        let raw = if raw.is_truthy() { raw } else { 0.into() };
        call(&js_sys::global(), "Number", &[raw])
            .ok()
            .and_then(|n| n.as_f64())
            .unwrap_or_default()
    }
    fn point(&self, g: &Layout, agency: usize, axis: usize) -> (f64, f64) {
        // The original radial scale divides the drawing area before multiplying.
        let distance = self.value(agency, axis) * (g.radius / 10.0);
        let a = axis as f64 * 2.0 * PI / 5.0 - PI / 2.0;
        (g.x + distance * a.cos(), g.y + distance * a.sin())
    }
    fn draw(&self) -> Result {
        let parent = self
            .canvas
            .parent_element()
            .ok_or_else(|| js_sys::Error::new("radar parent is unavailable"))?;
        let width = parent.client_width() as f64;
        if width == 0.0 && self.state.borrow().geometry.is_some() {
            // Chart.js ignores zero-size resize observations for an existing chart.
            return Ok(());
        }
        let ratio = window()?.device_pixel_ratio();
        for (name, value) in [
            ("display", "block".into()),
            ("box-sizing", "border-box".into()),
            ("height", format!("{width}px")),
            ("width", format!("{width}px")),
        ] {
            style(self.canvas.unchecked_ref(), name, &value)?;
        }
        // Reading the style attribute synchronizes Blink's lazy CSS attribute,
        // as the original styled-size measurement does before assigning width.
        let _ = self.canvas.get_attribute("style");
        // The original creates style before the previously absent width attribute.
        self.canvas.set_width((width * ratio).floor() as u32);
        self.canvas.set_height((width * ratio).floor() as u32);
        let ctx = &self.context;
        ctx.set_transform(ratio, 0.0, 0.0, ratio, 0.0, 0.0)?;
        ctx.clear_rect(0.0, 0.0, width, width);
        if width == 0.0 {
            self.state.borrow_mut().width = 0.0;
            return Ok(());
        }
        ctx.set_font(&format!("normal 10px {FAMILY}"));
        let label_widths = LABELS
            .iter()
            .map(|t| ctx.measure_text(t).map(|m| m.width()))
            .collect::<Result<Vec<_>>>()?;
        ctx.set_font(&format!("normal 11px {FAMILY}"));
        let labels = KEYS
            .iter()
            .map(|k| js_string(&get(&get(&self.state.borrow().behavior, k), "label")))
            .collect::<Vec<_>>();
        let legend_widths = labels
            .iter()
            .map(|t| ctx.measure_text(t).map(|m| 45.5 + m.width()))
            .collect::<Result<Vec<_>>>()?;
        let g = layout(width, &label_widths, &legend_widths);
        ctx.set_text_align("left");
        ctx.set_text_baseline("middle");
        ctx.set_line_dash(&Array::new())?;
        for (i, &(x, y, _)) in g.legend.iter().enumerate() {
            ctx.set_fill_style_str(&format!("{}25", COLORS[i]));
            ctx.set_stroke_style_str(COLORS[i]);
            ctx.set_line_width(2.0);
            ctx.begin_path();
            ctx.rect(x, y, 40.0, 11.0);
            ctx.fill();
            ctx.stroke();
            ctx.set_fill_style_str("#8b949e");
            ctx.fill_text(&labels[i], x + 45.5, y + 5.5)?;
            if self.state.borrow().hidden[i] {
                let bounds = ctx.measure_text(&labels[i])?;
                let baseline = y + 5.5;
                let strike_y = (baseline - bounds.actual_bounding_box_ascent()
                    + (baseline + bounds.actual_bounding_box_descent()))
                    / 2.0;
                ctx.begin_path();
                ctx.set_stroke_style_str("#8b949e");
                ctx.set_line_width(2.0);
                ctx.move_to(x + 45.5 - bounds.actual_bounding_box_left(), strike_y);
                ctx.line_to(x + 45.5 + bounds.actual_bounding_box_right(), strike_y);
                ctx.stroke();
            }
        }
        ctx.set_stroke_style_str("#21262d");
        ctx.set_line_width(1.0);
        for ring in 1..=5 {
            ctx.begin_path();
            for axis in 0..5 {
                let a = axis as f64 * 2.0 * PI / 5.0 - PI / 2.0;
                let r = g.radius * ring as f64 / 5.0;
                let (x, y) = (g.x + r * a.cos(), g.y + r * a.sin());
                if axis == 0 {
                    ctx.move_to(x, y);
                } else {
                    ctx.line_to(x, y);
                }
            }
            ctx.close_path();
            ctx.stroke();
        }
        // The radial scale draws spokes in reverse point-label order. Shared
        // antialiased center pixels retain that exact compositing order.
        for axis in (0..5).rev() {
            let a = axis as f64 * 2.0 * PI / 5.0 - PI / 2.0;
            ctx.begin_path();
            ctx.move_to(g.x, g.y);
            ctx.line_to(g.x + g.radius * a.cos(), g.y + g.radius * a.sin());
            ctx.stroke();
        }
        ctx.set_fill_style_str("#8b949e");
        ctx.set_font(&format!("normal 10px {FAMILY}"));
        for (i, l) in g.labels.iter().enumerate().rev() {
            ctx.set_text_align(l.align);
            ctx.fill_text(LABELS[i], l.x, l.y + 6.0)?;
        }
        ctx.set_text_align("center");
        ctx.set_fill_style_str("#6e7681");
        ctx.set_font(&format!("normal 9px {FAMILY}"));
        for ring in 1..=5 {
            ctx.fill_text(
                &(ring * 2).to_string(),
                g.x,
                g.y - g.radius * ring as f64 / 5.0,
            )?;
        }
        let now = js_sys::Date::now();
        for agency in (0..3).rev() {
            let state = self.state.borrow();
            if state.hidden[agency] && !state.transitions[agency].is_some_and(|t| t.active(now)) {
                continue;
            }
            drop(state);
            let [background, border] = self.colors(agency, now);
            ctx.save();
            ctx.begin_path();
            ctx.rect(
                0.0,
                g.legend
                    .iter()
                    .map(|(_, y, _)| y + 11.0)
                    .fold(0.0, f64::max)
                    + 10.0,
                width,
                width,
            );
            ctx.clip();
            ctx.begin_path();
            let path = Path2d::new()?;
            for axis in 0..=5 {
                let (x, y) = self.point(&g, agency, axis % 5);
                if axis == 0 {
                    ctx.move_to(x, y);
                    path.move_to(x, y);
                } else {
                    ctx.line_to(x, y);
                    path.line_to(x, y);
                }
            }
            ctx.close_path();
            path.close_path();
            // The radial filler closes its target at the zero-value center and
            // fills both subpaths with the even-odd rule. The line element uses
            // its separate native Path2D, including the explicit closing point.
            ctx.move_to(g.x, g.y);
            for _ in 0..=5 {
                ctx.line_to(g.x, g.y);
            }
            ctx.close_path();
            ctx.set_fill_style_str(&background.css());
            ctx.set_stroke_style_str(&border.css());
            ctx.set_line_width(2.0);
            ctx.fill_with_canvas_winding_rule(CanvasWindingRule::Evenodd);
            ctx.stroke_with_path(&path);
            for active in [false, true] {
                for axis in 0..5 {
                    if self.state.borrow().hover.contains(&(agency, axis)) != active {
                        continue;
                    }
                    let (x, y) = self.point(&g, agency, axis);
                    let color = if active {
                        hover_color(COLORS[agency])
                    } else {
                        border.css()
                    };
                    ctx.begin_path();
                    ctx.arc(x, y, 4.0, 0.0, 2.0 * PI)?;
                    ctx.set_fill_style_str(&color);
                    ctx.set_stroke_style_str(&color);
                    ctx.set_line_width(if active { 1.0 } else { 2.0 });
                    ctx.fill();
                    ctx.stroke();
                }
            }
            ctx.restore();
        }
        let hover = self.state.borrow().hover.clone();
        if !hover.is_empty() {
            self.tooltip(&g, &hover, &labels)?;
        }
        let mut state = self.state.borrow_mut();
        state.geometry = Some(g);
        state.width = width;
        drop(state);
        self.animate()
    }
    fn tooltip(&self, g: &Layout, hover: &[(usize, usize)], labels: &[String]) -> Result {
        let ctx = &self.context;
        let (mut px, mut py) = (0.0, 0.0);
        let mut bodies = Vec::with_capacity(hover.len());
        for &(agency, axis) in hover {
            let point = self.point(g, agency, axis);
            px += point.0;
            py += point.1;
            let raw_label = get(&get(&self.state.borrow().behavior, KEYS[agency]), "label");
            let prefix = if raw_label.is_truthy() {
                format!("{}: ", labels[agency])
            } else {
                String::new()
            };
            bodies.push((
                agency,
                format!(
                    "{prefix}{}",
                    crate::presentations::number(self.value(agency, axis))
                ),
            ));
        }
        px /= hover.len() as f64;
        py /= hover.len() as f64;
        let title = LABELS[hover[0].1].split('\n').collect::<Vec<_>>();
        let line_height = 12.0 * 1.2;
        let mut height = 12.0;
        if !title.is_empty() {
            height += title.len() as f64 * line_height + (title.len() - 1) as f64 * 2.0 + 6.0;
        }
        let body_count = bodies
            .iter()
            .map(|(_, text)| text.split('\n').count())
            .sum::<usize>();
        height += body_count as f64 * line_height + (body_count - 1) as f64 * 2.0;
        ctx.save();
        ctx.set_font(&format!("bold 12px {FAMILY}"));
        let mut width: f64 = 0.0;
        for line in &title {
            width = width.max(ctx.measure_text(line)?.width());
        }
        ctx.set_font(&format!("normal 12px {FAMILY}"));
        for (_, text) in &bodies {
            for line in text.split('\n') {
                width = width.max(ctx.measure_text(line)?.width() + 14.0);
            }
        }
        ctx.restore();
        width += 12.0;
        let box_geometry = tooltip_geometry(g.width, px, py, width, height);
        let TooltipGeometry {
            x,
            y,
            width,
            height,
            x_align,
            y_align,
            caret,
        } = box_geometry;
        let draw_caret = || {
            for &(cx, cy) in &caret {
                ctx.line_to(cx, cy);
            }
        };
        ctx.save();
        ctx.set_fill_style_str("rgba(0, 0, 0, 0.8)");
        ctx.set_stroke_style_str("rgba(0, 0, 0, 0)");
        ctx.set_line_width(0.0);
        ctx.begin_path();
        ctx.move_to(x + 6.0, y);
        if y_align == Align::Start {
            draw_caret();
        }
        ctx.line_to(x + width - 6.0, y);
        ctx.quadratic_curve_to(x + width, y, x + width, y + 6.0);
        if y_align == Align::Center && x_align == Align::End {
            draw_caret();
        }
        ctx.line_to(x + width, y + height - 6.0);
        ctx.quadratic_curve_to(x + width, y + height, x + width - 6.0, y + height);
        if y_align == Align::End {
            draw_caret();
        }
        ctx.line_to(x + 6.0, y + height);
        ctx.quadratic_curve_to(x, y + height, x, y + height - 6.0);
        if y_align == Align::Center && x_align == Align::Start {
            draw_caret();
        }
        ctx.line_to(x, y + 6.0);
        ctx.quadratic_curve_to(x, y, x + 6.0, y);
        ctx.close_path();
        ctx.fill();
        ctx.set_text_align("left");
        ctx.set_text_baseline("middle");
        ctx.set_fill_style_str("#fff");
        ctx.set_font(&format!("bold 12px {FAMILY}"));
        let mut cursor_y = y + 6.0;
        for (i, line) in title.iter().enumerate() {
            ctx.fill_text(line, x + 6.0, cursor_y + line_height / 2.0)?;
            cursor_y += line_height + 2.0;
            if i + 1 == title.len() {
                cursor_y += 6.0 - 2.0;
            }
        }
        ctx.set_font(&format!("normal 12px {FAMILY}"));
        for (agency, body) in bodies {
            let color_y = cursor_y + (line_height - 12.0) / 2.0;
            ctx.set_line_width(2.0);
            ctx.set_stroke_style_str(COLORS[agency]);
            ctx.set_line_dash(&Array::new())?;
            ctx.set_line_dash_offset(0.0);
            ctx.set_fill_style_str("#fff");
            ctx.fill_rect(x + 6.0, color_y, 12.0, 12.0);
            ctx.stroke_rect(x + 6.0, color_y, 12.0, 12.0);
            ctx.set_fill_style_str(COLORS[agency]);
            ctx.fill_rect(x + 7.0, color_y + 1.0, 10.0, 10.0);
            ctx.set_fill_style_str("#fff");
            for line in body.split('\n') {
                ctx.fill_text(line, x + 20.0, cursor_y + line_height / 2.0)?;
                cursor_y += line_height + 2.0;
            }
        }
        ctx.restore();
        Ok(())
    }
    fn pointer(&self, event: &web_sys::Event) -> Result<(f64, f64)> {
        let native = event.as_ref();
        if js_sys::Reflect::has(native, &"native".into())? {
            return Ok((
                get(native, "x").as_f64().unwrap_or(f64::NAN),
                get(native, "y").as_f64().unwrap_or(f64::NAN),
            ));
        }
        let touches = get(native, "touches");
        let source = if get(&touches, "length").as_f64().is_some_and(|n| n > 0.0) {
            get(&touches, "0")
        } else {
            native.clone()
        };
        let offset_x = get(&source, "offsetX").as_f64().unwrap_or(f64::NAN);
        let offset_y = get(&source, "offsetY").as_f64().unwrap_or(f64::NAN);
        let target = get(native, "target");
        let use_offset = (offset_x > 0.0 || offset_y > 0.0)
            && (!target.is_truthy() || !get(&target, "shadowRoot").is_truthy());
        let (x, y) = if use_offset {
            (offset_x, offset_y)
        } else {
            let rect = self.canvas.get_bounding_client_rect();
            (
                get(&source, "clientX").as_f64().unwrap_or(f64::NAN) - rect.left(),
                get(&source, "clientY").as_f64().unwrap_or(f64::NAN) - rect.top(),
            )
        };
        let computed = window()?.get_computed_style(self.canvas.unchecked_ref())?;
        let dimension = |name: &str| -> Result<f64> {
            let value = computed
                .as_ref()
                .map(|s| s.get_property_value(name))
                .transpose()?
                .unwrap_or_default();
            let number = js_sys::parse_float(&value);
            Ok(if number.is_nan() { 0.0 } else { number })
        };
        let (left, top) = (dimension("padding-left")?, dimension("padding-top")?);
        let (border_left, border_top) = (
            dimension("border-left-width")?,
            dimension("border-top-width")?,
        );
        let mut width = self.state.borrow().width;
        let mut height = width;
        if computed
            .as_ref()
            .map(|s| s.get_property_value("box-sizing"))
            .transpose()?
            .as_deref()
            == Some("border-box")
        {
            width -=
                left + dimension("padding-right")? + border_left + dimension("border-right-width")?;
            height -=
                top + dimension("padding-bottom")? + border_top + dimension("border-bottom-width")?;
        }
        let ratio = window()?.device_pixel_ratio();
        let x = (x - left - if use_offset { 0.0 } else { border_left }) / width
            * self.canvas.width() as f64
            / ratio;
        let y = (y - top - if use_offset { 0.0 } else { border_top }) / height
            * self.canvas.height() as f64
            / ratio;
        Ok((js_sys::Math::round(x), js_sys::Math::round(y)))
    }
    fn update_hover(&self, event: &web_sys::Event) -> Result {
        let (x, y) = self.pointer(event)?;
        let geometry = self.state.borrow().geometry.clone();
        let Some(g) = geometry else {
            return Ok(());
        };
        // Chart.js retains the active points outside its chart area; only a
        // mouseout or the next in-area event changes them. Its default padding
        // test uses half a pixel, including when the configured minimum is zero.
        if !(x > -0.5 && x < g.width + 0.5 && y > g.top - 0.5 && y < g.width + 0.5) {
            return Ok(());
        }
        let mut hit = Vec::new();
        let mut distance = f64::INFINITY;
        for agency in 0..3 {
            if self.state.borrow().hidden[agency] {
                continue;
            }
            for axis in 0..5 {
                let (px, py) = self.point(&g, agency, axis);
                let squared = (px - x) * (px - x) + (py - y) * (py - y);
                if squared >= 25.0 {
                    continue;
                }
                let d = squared.sqrt();
                if d < distance {
                    hit.clear();
                    hit.push((agency, axis));
                    distance = d;
                } else if d == distance {
                    hit.push((agency, axis));
                }
            }
        }
        if self.state.borrow().hover != hit {
            self.state.borrow_mut().hover = hit;
            self.draw()?;
        }
        Ok(())
    }
    fn controls(&self) -> Result {
        for name in ["mousemove", "mouseout", "click", "touchstart", "touchmove"] {
            let radar = self.clone();
            on_frame(&self.canvas, name, move |event| {
                if event.type_() == "mouseout" {
                    let had_hover = !radar.state.borrow().hover.is_empty();
                    if had_hover {
                        radar.state.borrow_mut().hover.clear();
                        radar.draw()?;
                    }
                    return Ok(());
                }
                if event.type_() == "click" {
                    let (x, y) = radar.pointer(&event)?;
                    let index = radar.state.borrow().geometry.as_ref().and_then(|g| {
                        g.legend.iter().position(|&(left, top, w)| {
                            x >= left && x <= left + w && y >= top && y <= top + 11.0
                        })
                    });
                    if let Some(i) = index {
                        let now = js_sys::Date::now().floor();
                        let from = radar.colors(i, now);
                        let mut state = radar.state.borrow_mut();
                        state.hidden[i] = !state.hidden[i];
                        state.transitions[i] = Some(VisibilityTransition {
                            start: now,
                            hidden: state.hidden[i],
                            from,
                        });
                        drop(state);
                        radar.draw()?;
                    }
                }
                radar.update_hover(&event)
            })?;
        }
        let radar = self.clone();
        on(window()?.as_ref(), "resize", move |_| radar.draw())
    }
}
pub(crate) fn draw(behavior: &JsValue) -> Result {
    if let Some(radar) = RADAR.with(|v| v.borrow().clone()) {
        {
            let mut state = radar.state.borrow_mut();
            state.behavior = behavior.clone();
            state.hidden = [false; 3];
            state.hover.clear();
            state.geometry = None;
            state.transitions = [None; 3];
        }
        return radar.draw();
    }
    let Some(canvas) = id("radarChart") else {
        return Ok(());
    };
    let canvas: HtmlCanvasElement = canvas.dyn_into()?;
    let context = canvas
        .get_context("2d")?
        .ok_or_else(|| js_sys::Error::new("2D canvas is unavailable"))?
        .dyn_into()?;
    let radar = Radar {
        canvas,
        context,
        state: Rc::new(RefCell::new(State {
            behavior: behavior.clone(),
            hidden: [false; 3],
            hover: Vec::new(),
            geometry: None,
            width: 0.0,
            transitions: [None; 3],
            animation_pending: false,
        })),
    };
    radar.draw()?;
    radar.controls()?;
    RADAR.with(|v| *v.borrow_mut() = Some(radar));
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn color_interpolation_matches_all_original_byte_cases()
    -> std::result::Result<(), serde_json::Error> {
        #[derive(serde::Deserialize)]
        struct Case {
            from: [u8; 4],
            to: [u8; 4],
            factor: f64,
            result: [u8; 4],
        }
        let cases: Vec<Case> = serde_json::from_str(include_str!(
            "../characterization/browser/original/radar-color-cases.json"
        ))?;
        assert_eq!(cases.len(), 96);
        for (index, case) in cases.into_iter().enumerate() {
            assert_eq!(
                Color(case.to).mix(Color(case.from), case.factor).0,
                case.result,
                "original color case {index}"
            );
        }
        Ok(())
    }

    #[test]
    fn hiding_keeps_active_points_after_colors_fade_until_visibility_finishes() {
        let transition = VisibilityTransition {
            start: 1000.0,
            hidden: true,
            from: [Color::dataset(1, 37), Color::dataset(1, 255)],
        };
        // The native chart still draws its active point at 850 ms, despite
        // both fading dataset colors already having rounded to zero alpha.
        let colors = transition.colors(1, 1850.0);
        assert!(transition.active(1850.0));
        assert_eq!(colors[0].0[3], 0);
        assert_eq!(colors[1].0[3], 0);
        assert!(!transition.active(2000.0));
        assert_eq!(transition.colors(1, 2000.0), [Color::TRANSPARENT; 2]);
    }
    #[test]
    fn labels_and_legend_fit_the_existing_sidebar() {
        let g = layout(
            231.0,
            &[
                46.02996826171875,
                63.3299560546875,
                71.97994995117188,
                54.679962158203125,
                54.679962158203125,
            ],
            &[76.76199340820312, 74.04499816894531, 150.1649932861328],
        );
        assert_eq!((g.x, g.y), (110.0, 149.0));
        assert_eq!(g.legend[2], (40.417503356933594, 31.0, 150.1649932861328));
        assert!(g.labels.iter().all(|l| l.x >= 0.0 && l.y >= 0.0));
    }
    #[test]
    fn tooltip_chooses_sides_and_clamps_without_moving_the_anchor() {
        let left = tooltip_geometry(300.0, 100.0, 150.0, 80.0, 60.0);
        assert_eq!((left.x, left.y), (107.0, 120.0));
        assert_eq!((left.x_align, left.y_align), (Align::Start, Align::Center));
        assert_eq!(left.caret, [(107.0, 155.0), (102.0, 150.0), (107.0, 145.0)]);
        let right = tooltip_geometry(300.0, 200.0, 150.0, 80.0, 60.0);
        assert_eq!((right.x, right.y), (113.0, 120.0));
        assert_eq!((right.x_align, right.y_align), (Align::End, Align::Center));
        let top = tooltip_geometry(300.0, 2.0, 2.0, 80.0, 60.0);
        assert_eq!((top.x, top.y), (0.0, 9.0));
        assert_eq!(top.caret, [(6.0, 9.0), (11.0, 4.0), (16.0, 9.0)]);
        let bottom = tooltip_geometry(300.0, 298.0, 298.0, 80.0, 60.0);
        assert_eq!((bottom.x, bottom.y), (220.0, 231.0));
        assert_eq!(
            bottom.caret,
            [(294.0, 291.0), (289.0, 296.0), (284.0, 291.0)]
        );
        let wide = tooltip_geometry(100.0, 50.0, 50.0, 200.0, 120.0);
        assert_eq!((wide.x, wide.y), (0.0, 0.0));
        assert_eq!(wide.x_align, Align::Center);
    }
    #[test]
    fn hover_color_preserves_the_original_two_rgb_hsl_round_trips() {
        assert_eq!(hover_color("#3b82f6"), "#136EFF");
        assert_eq!(hover_color("#f59e0b"), "#E69200");
        assert_eq!(hover_color("#10b981"), "#00B579");
        assert_eq!(hover_color("#000000"), "#000");
        assert_eq!(hover_color("#ffffff"), "#E6E6E6");
        assert_eq!(hover_color("#ff0000"), "#E60000");
        assert_eq!(hover_color("#00ff00"), "#00E600");
        assert_eq!(hover_color("#0000ff"), "#0000E6");
        assert_eq!(hover_color("#808080"), "#737373");
    }
}
