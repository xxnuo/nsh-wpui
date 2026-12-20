//! Metro data visualization charts powered by `nsh_base::plot` and the
//! 5-color Windows Phone chart palette (`tokens::chart(0..5)`):
//! [`LineChart`], [`AreaChart`], [`BarChart`], [`PieChart`],
//! [`ChartContainer`], [`ChartTooltipContent`], and [`ChartLegendContent`].

use std::{f32::consts::TAU, rc::Rc, sync::Arc};

use nsh_base::plot::{
    AreaY0, AxisLabelStyle, AxisPlacement, BandScale, Curve, PlotAccessibilityValue, PlotMotion,
    Scale, TickFormat, TooltipPlacement, arc, area, bar, grid, line, pie, plot, plot_axis,
};
use nsh_core::{
    TouchEvent, TouchPhase,
    element::{RowAccessor, Rows, Style, StyleRefinement, Timing},
    prelude::*,
};

use crate::{
    foundation::{
        feedback::{WpHaptic, trigger_haptic},
        interaction::touch_hit_slop,
        motion::{duration_fast, duration_normal, duration_slow, wp_ease_in, wp_ease_out},
        typography,
    },
    theme::{WpThemeHandle, scoped_theme},
    tokens,
};

const Y_AXIS_ROOM: f32 = 38.0;
const X_AXIS_ROOM: f32 = 20.0;
const SWATCH: f32 = 8.0;
const MAX_X_TICKS: usize = 8;
const INACTIVE_OPACITY: f32 = 0.42;

/// One `(label, value)` data point on a Metro chart.
#[derive(Debug, Clone, PartialEq, JsObject)]
pub struct ChartPoint {
    /// Category / x-axis label or pie slice name.
    pub label: SharedString,
    /// Numeric value.
    pub value: f64,
}

impl ChartPoint {
    /// Creates a new [`ChartPoint`].
    pub fn new(label: impl Into<SharedString>, value: f64) -> Self {
        Self {
            label: label.into(),
            value,
        }
    }
}

impl<S: Into<SharedString>> From<(S, f64)> for ChartPoint {
    fn from((label, value): (S, f64)) -> Self {
        Self::new(label, value)
    }
}

/// Additional named data series aligned to `data` points in cartesian charts.
#[derive(Debug, Clone, PartialEq, JsObject)]
pub struct SeriesData {
    /// Series display name shown in legend and tooltip.
    pub name: SharedString,
    /// Numeric values corresponding to each point in `data`.
    pub values: Vec<f64>,
}

impl SeriesData {
    /// Creates a new [`SeriesData`].
    pub fn new(name: impl Into<SharedString>, values: impl Into<Vec<f64>>) -> Self {
        Self {
            name: name.into(),
            values: values.into(),
        }
    }
}

/// Interpolation curve mode for [`LineChart`] and [`AreaChart`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
#[non_exhaustive]
pub enum ChartCurve {
    /// Straight segments between adjacent points (default).
    #[default]
    Linear,
    /// Smooth natural spline interpolation.
    Natural,
    /// Step-after hold transitions.
    StepAfter,
}

fn formatter(
    decimals: Option<u32>,
    unit: Option<SharedString>,
) -> Option<Rc<dyn Fn(f64) -> SharedString>> {
    if decimals.is_none() && unit.is_none() {
        return None;
    }
    Some(Rc::new(move |value: f64| -> SharedString {
        let unit = unit.as_deref().unwrap_or("");
        if !value.is_finite() {
            return "-".into();
        }
        let digits = match decimals {
            Some(d) => d.min(6) as usize,
            None if value.fract() == 0.0 => 0,
            None => 1,
        };
        format!("{value:.digits$}{unit}").into()
    }))
}

fn default_format(value: f64) -> SharedString {
    if !value.is_finite() {
        "-".into()
    } else if value.fract() == 0.0 {
        format!("{value:.0}").into()
    } else {
        format!("{value:.1}").into()
    }
}

fn series_key(index: usize) -> SharedString {
    format!("s{index}").into()
}

fn plot_motion() -> PlotMotion {
    PlotMotion {
        enter: Some(Timing::new(duration_fast(), wp_ease_out())),
        exit: Some(Timing::new(duration_fast(), wp_ease_in())),
        appear: Some(Timing::new(duration_slow(), wp_ease_out())),
        update: Some(Timing::new(duration_normal(), wp_ease_out())),
        ..PlotMotion::default()
    }
}

fn axis_label_style(t: WpThemeHandle, left: bool) -> AxisLabelStyle {
    let style = StyleRefinement::default()
        .text_color(move || t.subtle())
        .text_size(px(tokens::TYPE_CAPTION));
    let style = if left {
        style.pr(px(tokens::SPACE_1))
    } else {
        style.pt(px(tokens::SPACE_1))
    };
    AxisLabelStyle::from(Style::from(style))
}

fn point_style(
    t: WpThemeHandle,
    index: usize,
    hover: bool,
) -> impl FnOnce(StyleRefinement) -> StyleRefinement {
    move |s| {
        let side = if hover { SWATCH } else { SWATCH - 2.0 };
        let s = s.w(px(side)).h(px(side)).bg(move || t.chart(index));
        if hover {
            s.border_1().border_color(move || t.background())
        } else {
            s
        }
    }
}

fn swatch(t: WpThemeHandle, index: usize) -> View {
    view()
        .w(px(SWATCH))
        .h(px(SWATCH))
        .flex_shrink_0()
        .bg(move || t.chart(index))
}

fn tooltip_box(t: WpThemeHandle) -> View {
    view()
        .gap(px(tokens::SPACE_1))
        .p(px(tokens::SPACE_2))
        .bg(move || t.chrome())
        .border_2()
        .border_color(move || t.control_border())
        .text_size(px(tokens::TYPE_CAPTION))
        .text_color(move || t.foreground())
}

fn resolve_series_color(t: WpThemeHandle, name: &str, fallback_index: usize) -> AdaptiveColor {
    match name.trim().to_ascii_lowercase().as_str() {
        "chart-1" | "chart_1" => t.chart(0),
        "chart-2" | "chart_2" => t.chart(1),
        "chart-3" | "chart_3" => t.chart(2),
        "chart-4" | "chart_4" => t.chart(3),
        "chart-5" | "chart_5" => t.chart(4),
        "accent" | "primary" | "wp-accent" => t.accent(),
        "danger" | "destructive" => t.danger(),
        "warning" => t.warning(),
        "success" => t.success(),
        "info" => t.info(),
        _ => t.named_color(name).unwrap_or_else(|| t.chart(fallback_index)),
    }
}

struct CartesianModel {
    kind: &'static str,
    labels: Vec<SharedString>,
    series: Vec<(SharedString, Vec<f64>)>,
    extra: Vec<(SharedString, Vec<f64>)>,
    a11y_label: Option<SharedString>,
    height: f32,
    grid: bool,
    x_axis: bool,
    y_axis: bool,
    legend: Option<bool>,
    interactive: bool,
    y_domain: Option<[f64; 2]>,
    format: Option<Rc<dyn Fn(f64) -> SharedString>>,
}

impl CartesianModel {
    fn new(kind: &'static str, data: Vec<ChartPoint>) -> Self {
        let (labels, values): (Vec<SharedString>, Vec<f64>) =
            data.into_iter().map(|p| (p.label, p.value)).unzip();
        Self {
            kind,
            labels,
            series: vec![("Value".into(), values)],
            extra: Vec::new(),
            a11y_label: None,
            height: 200.0,
            grid: true,
            x_axis: true,
            y_axis: true,
            legend: None,
            interactive: true,
            y_domain: None,
            format: None,
        }
    }

    fn rows(&self) -> Rows {
        let cols = self
            .series
            .iter()
            .enumerate()
            .map(|(i, (_, vals))| (series_key(i), vals.clone()));
        Rows::from_columns(self.labels.len(), cols.chain(self.extra.iter().cloned()))
    }

    fn fmt_fn(&self) -> Rc<dyn Fn(f64) -> SharedString> {
        self.format
            .clone()
            .unwrap_or_else(|| Rc::new(default_format))
    }

    fn values(&self) -> impl Iterator<Item = f64> + '_ {
        self.series
            .iter()
            .flat_map(|(_, v)| v.iter().copied())
            .filter(|v| v.is_finite())
    }

    fn summary(&self) -> SharedString {
        if let Some(lbl) = &self.a11y_label {
            return lbl.clone();
        }
        let fmt = self.fmt_fn();
        let names: Vec<&str> = self.series.iter().map(|(n, _)| n.as_ref()).collect();
        let (lo, hi) = self
            .values()
            .fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), v| {
                (lo.min(v), hi.max(v))
            });
        let range = if lo.is_finite() {
            format!(", from {} to {}", fmt(lo), fmt(hi))
        } else {
            String::new()
        };
        format!(
            "{} of {}, {} points{range}",
            self.kind,
            names.join(" and "),
            self.labels.len()
        )
        .into()
    }

    fn row_text(&self, index: usize) -> String {
        let fmt = self.fmt_fn();
        let label = self.labels.get(index).cloned().unwrap_or_default();
        let vals: Vec<String> = self
            .series
            .iter()
            .map(|(name, values)| {
                let v = values.get(index).copied().unwrap_or(f64::NAN);
                format!("{name} {}", fmt(v))
            })
            .collect();
        format!("{label}: {}", vals.join(", "))
    }

    fn render(self, t: WpThemeHandle, x_scale: Scale, band: bool, marks: Vec<AnyElement>) -> View {
        let hovered = signal(None::<u32>);
        let inspected = signal(None::<u32>);
        let plot_w = signal(240.0_f32);
        let active_idx = computed(move || hovered.get().or_else(|| inspected.get()));
        let this = Rc::new(self);
        let len = this.labels.len();
        let y_scale = this.y_domain.map(|domain| Scale::Linear {
            domain: Some(domain),
            reverse: false,
        });
        let read = this.clone();
        let mut p = plot()
            .data(this.rows())
            .x_scale(Some(x_scale))
            .y_scale(y_scale)
            .interactive(this.interactive)
            .motion(Some(plot_motion()))
            .appear_generation(Some(0_u32.into()))
            .accessibility_label(Some(this.summary()))
            .accessibility_value(move || {
                active_idx.get().map(|i| PlotAccessibilityValue {
                    text: Some(read.row_text(i as usize).into()),
                    ..PlotAccessibilityValue::default()
                })
            })
            .h(px(this.height))
            .on_hover_change(move |idx: &Option<u32>| hovered.set(*idx));

        if this.interactive {
            let fmt = this.fmt_fn();
            let labels = this.labels.clone();
            let rows: Vec<AnyElement> = this
                .series
                .iter()
                .enumerate()
                .map(|(i, (name, vals))| {
                    let vals = vals.clone();
                    let fmt = fmt.clone();
                    view()
                        .flex_row()
                        .items_center()
                        .gap(px(tokens::SPACE_2))
                        .child(swatch(t, i))
                        .child(
                            typography::caption(text(name.clone()))
                                .flex_1()
                                .text_color(move || t.subtle()),
                        )
                        .child(
                            typography::caption(text(move || {
                                hovered
                                    .get()
                                    .and_then(|r| vals.get(r as usize).copied())
                                    .map(|v| fmt(v))
                                    .unwrap_or_default()
                            }))
                            .font_family(tokens::font_mono())
                            .tabular_nums()
                            .text_color(move || t.foreground()),
                        )
                        .into_element()
                })
                .collect();
            let tip = tooltip_box(t)
                .min_w(px(120.0))
                .child(
                    typography::caption(text(move || {
                        hovered
                            .get()
                            .and_then(|i| labels.get(i as usize).cloned())
                            .unwrap_or_default()
                    }))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(move || t.foreground()),
                )
                .children(rows);

            p = p
                .cross_line_style(move |s| {
                    if band {
                        s.w_full().bg(move || t.foreground().opacity(0.08))
                    } else {
                        s.w(px(1.0)).bg(move || t.control_border())
                    }
                })
                .tooltip_placement(TooltipPlacement::Pointer)
                .tooltip_offset(Points(tokens::SPACE_2))
                .tooltip_content(tip);
        }

        if this.grid {
            p = p.child(
                grid()
                    .ticks(Some(4))
                    .stroke_color(move || t.border())
                    .stroke_width(px(1.0)),
            );
        }
        p = p.children(marks);
        if this.x_axis && len > 0 {
            let labels = this.labels.clone();
            p = p.child(
                plot_axis()
                    .placement(AxisPlacement::Bottom)
                    .ticks(Some(len.min(MAX_X_TICKS) as u32))
                    .format(Some(TickFormat::from_fn(move |value, _| {
                        let i = value.round();
                        if i >= 0.0 {
                            labels.get(i as usize).cloned().unwrap_or_default()
                        } else {
                            "".into()
                        }
                    })))
                    .label_style(axis_label_style(t, false)),
            );
        }
        if this.y_axis {
            let mut axis = plot_axis()
                .placement(AxisPlacement::Left)
                .ticks(Some(4))
                .label_style(axis_label_style(t, true));
            if let Some(fmt) = this.format.clone() {
                axis = axis.format(Some(TickFormat::from_fn(move |v, _| fmt(v))));
            }
            p = p.child(axis);
        }

        let show_legend = this.legend.unwrap_or(this.series.len() > 1);
        let legend_names: Vec<SharedString> = this
            .series
            .iter()
            .map(|(name, _)| name.clone())
            .collect();
        let interactive = this.interactive;
        let readout_this = this.clone();
        let pad_left = if this.y_axis { Y_AXIS_ROOM } else { 0.0 };

        let plot_host = view()
            .focusable(move || interactive && len > 0)
            .focus_visible(move |s| {
                s.outline(px(tokens::BORDER))
                    .outline_color(move || t.accent())
            })
            .pl(px(pad_left))
            .pb(px(if this.x_axis { X_AXIS_ROOM } else { 0.0 }))
            .pt(px(tokens::SPACE_1))
            .pr(px(tokens::SPACE_1))
            .on_layout(move |b: &Bounds<Points>| {
                let inner_w = (b.size.width.0 - pad_left - tokens::SPACE_1).max(1.0);
                plot_w.set(inner_w);
            })
            .on_touch(move |e: &TouchEvent| {
                if !interactive || len == 0 {
                    return;
                }
                match e.phase {
                    TouchPhase::Start | TouchPhase::Move => {
                        let Some(pt) = e.points.first() else { return };
                        let w = plot_w.get_untracked().max(1.0);
                        let rel_x = (pt.location.x.0 - pad_left).clamp(0.0, w);
                        let idx = if len == 1 {
                            0
                        } else {
                            ((rel_x / w) * (len - 1) as f32).round() as u32
                        };
                        let clamped = idx.min((len - 1) as u32);
                        if inspected.get_untracked() != Some(clamped) {
                            inspected.set(Some(clamped));
                            trigger_haptic(WpHaptic::Selection);
                        }
                    }
                    TouchPhase::End | TouchPhase::Cancel => {}
                }
            })
            .on_key_down(move |e: &KeyEvent| {
                if !interactive || len == 0 {
                    return;
                }
                let max_i = (len - 1) as u32;
                match e.key.as_str() {
                    "ArrowLeft" => {
                        let next = match inspected.get_untracked() {
                            Some(i) => i.saturating_sub(1),
                            None => max_i,
                        };
                        inspected.set(Some(next));
                        trigger_haptic(WpHaptic::Selection);
                    }
                    "ArrowRight" => {
                        let next = match inspected.get_untracked() {
                            Some(i) => (i + 1).min(max_i),
                            None => 0,
                        };
                        inspected.set(Some(next));
                        trigger_haptic(WpHaptic::Selection);
                    }
                    "Home" => {
                        inspected.set(Some(0));
                        trigger_haptic(WpHaptic::Selection);
                    }
                    "End" => {
                        inspected.set(Some(max_i));
                        trigger_haptic(WpHaptic::Selection);
                    }
                    "Escape" => {
                        if inspected.get_untracked().is_some() {
                            inspected.set(None);
                        }
                    }
                    _ => {}
                }
            })
            .child(p);

        view()
            .w_full()
            .flex_col()
            .gap(px(tokens::SPACE_2))
            .child(plot_host)
            .child(when(
                move || interactive && inspected.get().is_some() && hovered.get().is_none(),
                move || {
                    let read = readout_this.clone();
                    view()
                        .w_full()
                        .px(px(tokens::SPACE_2))
                        .py(px(tokens::SPACE_1))
                        .bg(move || t.chrome())
                        .border_1()
                        .border_color(move || t.accent())
                        .flex_row()
                        .items_center()
                        .justify_between()
                        .gap(px(tokens::SPACE_2))
                        .child(
                            typography::caption(text(move || {
                                inspected
                                    .get()
                                    .map(|i| SharedString::from(read.row_text(i as usize)))
                                    .unwrap_or_default()
                            }))
                            .tabular_nums()
                            .text_color(move || t.foreground()),
                        )
                        .child(
                            view()
                                .role(AccessibilityRole::Button)
                                .label("Clear chart selection")
                                .hit_slop(touch_hit_slop(20.0, 20.0))
                                .cursor_pointer()
                                .on_press(move || inspected.set(None))
                                .child(
                                    typography::caption(text("×"))
                                        .text_color(move || t.subtle()),
                                ),
                        )
                },
            ))
            .child(when(
                move || show_legend,
                move || {
                    view()
                        .flex_row()
                        .flex_wrap()
                        .gap(px(tokens::SPACE_3))
                        .children(
                            legend_names
                                .iter()
                                .enumerate()
                                .map(|(i, name)| {
                                    view()
                                        .flex_row()
                                        .items_center()
                                        .gap(px(tokens::SPACE_2))
                                        .child(swatch(t, i))
                                        .child(
                                            typography::caption(text(name.clone()))
                                                .text_color(move || t.subtle()),
                                        )
                                        .into_element()
                                })
                                .collect::<Vec<_>>(),
                        )
                },
            ))
    }
}

fn from_zero(values: impl Iterator<Item = f64>) -> [f64; 2] {
    values
        .filter(|v| v.is_finite())
        .fold([0.0, 0.0], |[lo, hi], v| [lo.min(v), hi.max(v)])
}

fn to_curve(c: ChartCurve) -> Curve {
    match c {
        ChartCurve::Linear => Curve::Linear,
        ChartCurve::Natural => Curve::Natural,
        ChartCurve::StepAfter => Curve::StepAfter,
    }
}

// ============================================================================
// LineChart, AreaChart, BarChart, PieChart
// ============================================================================

/// Props of [`LineChart`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct LineChartProps {
    /// Ordered `(label, value)` points along the x-axis.
    pub data: Prop<Vec<ChartPoint>>,
    /// Display name of the primary series (defaults to `"Value"`).
    pub name: Prop<Option<SharedString>>,
    /// Additional data series aligned with `data`.
    #[prop(default)]
    pub series: Prop<Vec<SeriesData>>,
    /// Accessible summary for screen readers.
    pub accessibility_label: Prop<Option<SharedString>>,
    /// Plot height in points (default `200pt`).
    #[prop(default = 200.0)]
    pub height: Prop<f32>,
    /// Displays horizontal grid hairlines (default `true`).
    #[prop(default = true)]
    pub grid: Prop<bool>,
    /// Displays x-axis category labels (default `true`).
    #[prop(default = true)]
    pub x_axis: Prop<bool>,
    /// Displays y-axis tick labels (default `true`).
    #[prop(default = true)]
    pub y_axis: Prop<bool>,
    /// Controls legend visibility (defaults to shown when 2+ series).
    pub legend: Prop<Option<bool>>,
    /// Enables pointer/keyboard tooltip interaction (default `true`).
    #[prop(default = true)]
    pub interactive: Prop<bool>,
    /// Explicit minimum y-axis value (paired with `yMax`).
    pub y_min: Prop<Option<f64>>,
    /// Explicit maximum y-axis value (paired with `yMin`).
    pub y_max: Prop<Option<f64>>,
    /// Decimal places in formatted axis/tooltip values.
    pub decimals: Prop<Option<u32>>,
    /// Unit suffix appended to formatted values (e.g. `"%"`, `" ms"`).
    pub unit: Prop<Option<SharedString>>,
    /// Line interpolation curve (`"linear"`, `"natural"`, `"step-after"`).
    #[prop(default)]
    pub curve: Prop<ChartCurve>,
    /// Draws square Metro markers on each data point (default `false`).
    #[prop(default)]
    pub dots: Prop<bool>,
}

/// Multi-series Metro line chart drawn with the active Windows Phone 5-color series palette.
#[component]
pub fn LineChart(props: LineChartProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let t = scoped_theme();
    view().w_full().child(dynamic(move || {
        let mut model = CartesianModel::new("Line chart", props.data.get());
        if let Some(name) = props.name.get()
            && let Some(first) = model.series.first_mut()
        {
            first.0 = name;
        }
        for s in props.series.get() {
            model.series.push((s.name, s.values));
        }
        model.a11y_label = props.accessibility_label.get();
        model.height = props.height.get();
        model.grid = props.grid.get();
        model.x_axis = props.x_axis.get();
        model.y_axis = props.y_axis.get();
        model.legend = props.legend.get();
        model.interactive = props.interactive.get();
        if let (Some(lo), Some(hi)) = (props.y_min.get(), props.y_max.get()) {
            model.y_domain = Some([lo, hi]);
        }
        model.format = formatter(props.decimals.get(), props.unit.get());

        let curve = to_curve(props.curve.get());
        let dots = props.dots.get();
        let marks: Vec<AnyElement> = (0..model.series.len())
            .map(|i| {
                line()
                    .y(Some(RowAccessor::key(series_key(i))))
                    .curve(curve)
                    .dot(dots)
                    .dot_style(point_style(t, i, false))
                    .hover_dot_style(point_style(t, i, true))
                    .stroke_color(move || t.chart(i))
                    .stroke_width(px(2.0))
                    .into_element()
            })
            .collect();
        model
            .render(t, Scale::Point { reverse: false }, false, marks)
            .into_element()
    }))
}

/// Props of [`AreaChart`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct AreaChartProps {
    /// Ordered `(label, value)` points along the x-axis.
    pub data: Prop<Vec<ChartPoint>>,
    /// Display name of the primary series (defaults to `"Value"`).
    pub name: Prop<Option<SharedString>>,
    /// Additional data series aligned with `data`.
    #[prop(default)]
    pub series: Prop<Vec<SeriesData>>,
    /// Accessible summary for screen readers.
    pub accessibility_label: Prop<Option<SharedString>>,
    /// Plot height in points (default `200pt`).
    #[prop(default = 200.0)]
    pub height: Prop<f32>,
    /// Displays horizontal grid hairlines (default `true`).
    #[prop(default = true)]
    pub grid: Prop<bool>,
    /// Displays x-axis category labels (default `true`).
    #[prop(default = true)]
    pub x_axis: Prop<bool>,
    /// Displays y-axis tick labels (default `true`).
    #[prop(default = true)]
    pub y_axis: Prop<bool>,
    /// Controls legend visibility.
    pub legend: Prop<Option<bool>>,
    /// Enables pointer/keyboard tooltip interaction (default `true`).
    #[prop(default = true)]
    pub interactive: Prop<bool>,
    /// Explicit minimum y-axis value.
    pub y_min: Prop<Option<f64>>,
    /// Explicit maximum y-axis value.
    pub y_max: Prop<Option<f64>>,
    /// Decimal places in formatted axis/tooltip values.
    pub decimals: Prop<Option<u32>>,
    /// Unit suffix appended to formatted values.
    pub unit: Prop<Option<SharedString>>,
    /// Area edge curve (`"linear"`, `"natural"`, `"step-after"`).
    #[prop(default)]
    pub curve: Prop<ChartCurve>,
    /// Stacks series cumulatively when `true`.
    #[prop(default)]
    pub stacked: Prop<bool>,
}

/// Multi-series Metro area chart with tinted fills under crisp 1.5px lines.
#[component]
pub fn AreaChart(props: AreaChartProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let t = scoped_theme();
    view().w_full().child(dynamic(move || {
        let mut model = CartesianModel::new("Area chart", props.data.get());
        if let Some(name) = props.name.get()
            && let Some(first) = model.series.first_mut()
        {
            first.0 = name;
        }
        for s in props.series.get() {
            model.series.push((s.name, s.values));
        }
        model.a11y_label = props.accessibility_label.get();
        model.height = props.height.get();
        model.grid = props.grid.get();
        model.x_axis = props.x_axis.get();
        model.y_axis = props.y_axis.get();
        model.legend = props.legend.get();
        model.interactive = props.interactive.get();
        if let (Some(lo), Some(hi)) = (props.y_min.get(), props.y_max.get()) {
            model.y_domain = Some([lo, hi]);
        }
        model.format = formatter(props.decimals.get(), props.unit.get());

        let len = model.labels.len();
        let stacked = props.stacked.get();
        let top = |i: usize| -> SharedString { format!("t{i}").into() };
        let base = |i: usize| -> SharedString { format!("b{i}").into() };
        let mut under = vec![0.0; len];
        for (i, (_, vals)) in model.series.iter().enumerate() {
            let tops: Vec<f64> = (0..len)
                .map(|r| under[r] + vals.get(r).copied().unwrap_or(f64::NAN))
                .collect();
            model.extra.push((base(i), under.clone()));
            model.extra.push((top(i), tops.clone()));
            if stacked {
                under = tops
                    .iter()
                    .zip(&under)
                    .map(|(tv, uv)| if tv.is_finite() { *tv } else { *uv })
                    .collect();
            }
        }
        if model.y_domain.is_none() {
            let drawn = model.extra.iter().flat_map(|(_, v)| v.iter().copied());
            model.y_domain = Some(from_zero(drawn));
        }
        let curve = to_curve(props.curve.get());
        let marks: Vec<AnyElement> = (0..model.series.len())
            .flat_map(|i| {
                let fill = area()
                    .y1(Some(RowAccessor::key(top(i))))
                    .y0(Some(AreaY0::Row(RowAccessor::key(base(i)))))
                    .curve(curve)
                    .hover_dot_style(point_style(t, i, true))
                    .fill_color(move || t.chart(i).opacity(0.22))
                    .stroke_none()
                    .into_element();
                let edge = line()
                    .y(Some(RowAccessor::key(top(i))))
                    .curve(curve)
                    .hover_dot_style(|s| s.w(px(0.0)).h(px(0.0)))
                    .stroke_color(move || t.chart(i))
                    .stroke_width(px(1.5))
                    .into_element();
                [fill, edge]
            })
            .collect();
        model
            .render(t, Scale::Point { reverse: false }, false, marks)
            .into_element()
    }))
}

/// Props of [`BarChart`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct BarChartProps {
    /// Ordered `(label, value)` bars along the x-axis.
    pub data: Prop<Vec<ChartPoint>>,
    /// Display name of the primary series (defaults to `"Value"`).
    pub name: Prop<Option<SharedString>>,
    /// Additional data series aligned with `data`.
    #[prop(default)]
    pub series: Prop<Vec<SeriesData>>,
    /// Accessible summary for screen readers.
    pub accessibility_label: Prop<Option<SharedString>>,
    /// Plot height in points (default `200pt`).
    #[prop(default = 200.0)]
    pub height: Prop<f32>,
    /// Displays horizontal grid hairlines (default `true`).
    #[prop(default = true)]
    pub grid: Prop<bool>,
    /// Displays x-axis category labels (default `true`).
    #[prop(default = true)]
    pub x_axis: Prop<bool>,
    /// Displays y-axis tick labels (default `true`).
    #[prop(default = true)]
    pub y_axis: Prop<bool>,
    /// Controls legend visibility.
    pub legend: Prop<Option<bool>>,
    /// Enables pointer/keyboard tooltip interaction (default `true`).
    #[prop(default = true)]
    pub interactive: Prop<bool>,
    /// Explicit minimum y-axis value.
    pub y_min: Prop<Option<f64>>,
    /// Explicit maximum y-axis value.
    pub y_max: Prop<Option<f64>>,
    /// Decimal places in formatted axis/tooltip values.
    pub decimals: Prop<Option<u32>>,
    /// Unit suffix appended to formatted values.
    pub unit: Prop<Option<SharedString>>,
    /// Stacks series into one column per category when `true`.
    #[prop(default)]
    pub stacked: Prop<bool>,
}

/// Sharp `0px` Metro bar chart supporting grouped and stacked series.
#[component]
pub fn BarChart(props: BarChartProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let t = scoped_theme();
    view().w_full().child(dynamic(move || {
        let mut model = CartesianModel::new("Bar chart", props.data.get());
        if let Some(name) = props.name.get()
            && let Some(first) = model.series.first_mut()
        {
            first.0 = name;
        }
        for s in props.series.get() {
            model.series.push((s.name, s.values));
        }
        model.a11y_label = props.accessibility_label.get();
        model.height = props.height.get();
        model.grid = props.grid.get();
        model.x_axis = props.x_axis.get();
        model.y_axis = props.y_axis.get();
        model.legend = props.legend.get();
        model.interactive = props.interactive.get();
        if let (Some(lo), Some(hi)) = (props.y_min.get(), props.y_max.get()) {
            model.y_domain = Some([lo, hi]);
        }
        model.format = formatter(props.decimals.get(), props.unit.get());

        let stacked = props.stacked.get();
        if model.y_domain.is_none() {
            let len = model.labels.len();
            model.y_domain = Some(if stacked {
                let sums = (0..len).map(|r| {
                    model
                        .series
                        .iter()
                        .filter_map(|(_, vals)| vals.get(r).copied())
                        .filter(|v| v.is_finite())
                        .sum()
                });
                from_zero(sums)
            } else {
                from_zero(model.values())
            });
        }
        let mut band = BandScale::default();
        band.padding_inner = Percentage(0.3);
        band.padding_outer = Percentage(0.15);
        band.group_padding = Percentage(0.1);
        let marks: Vec<AnyElement> = (0..model.series.len())
            .map(|i| {
                bar()
                    .value(Some(RowAccessor::key(series_key(i))))
                    .stack(stacked.then(|| SharedString::from("stack")))
                    .stagger(Percentage(0.3))
                    .inactive_opacity(Some(Percentage(INACTIVE_OPACITY)))
                    .fill_color(move || t.chart(i))
                    .into_element()
            })
            .collect();
        model.render(t, Scale::Band(band), true, marks).into_element()
    }))
}

/// Props of [`PieChart`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct PieChartProps {
    /// Slices (`{ label, value }`).
    pub data: Prop<Vec<ChartPoint>>,
    /// Accessible summary for screen readers.
    pub accessibility_label: Prop<Option<SharedString>>,
    /// Pie diameter in points (default `180pt`).
    #[prop(default = 180.0)]
    pub size: Prop<f32>,
    /// Inner cutout ratio `0.0..=0.95` for donut charts (default `0.0`).
    #[prop(default)]
    pub donut: Prop<f32>,
    /// Displays the share legend beside the pie (default `true`).
    #[prop(default = true)]
    pub legend: Prop<bool>,
    /// Enables pointer/keyboard slice tooltip interaction (default `true`).
    #[prop(default = true)]
    pub interactive: Prop<bool>,
    /// Decimal places in formatted tooltip values.
    pub decimals: Prop<Option<u32>>,
    /// Unit suffix appended to formatted values.
    pub unit: Prop<Option<SharedString>>,
}

/// Metro pie / donut chart drawn with the active 5-color series palette.
#[component]
pub fn PieChart(props: PieChartProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let t = scoped_theme();
    view().child(dynamic(move || {
        let hovered = signal(None::<u32>);
        let inspected = signal(None::<u32>);
        let active_slice = computed(move || hovered.get().or_else(|| inspected.get()));
        let slices = props.data.get();
        let len = slices.len();
        let val_at = |idx: usize| -> f64 {
            match slices.get(idx) {
                Some(p) if p.value.is_finite() && p.value > 0.0 => p.value,
                _ => 0.0,
            }
        };
        let total: f64 = (0..len).map(val_at).sum();
        let share_at = |idx: usize| -> f64 {
            if total > 0.0 {
                val_at(idx) / total
            } else {
                0.0
            }
        };
        let fmt = formatter(props.decimals.get(), props.unit.get())
            .unwrap_or_else(|| Rc::new(default_format));

        let rows = Rows::from_columns(
            len,
            [("value".into(), (0..len).map(val_at).collect())],
        );
        let inner = relative(props.donut.get().clamp(0.0, 0.95));
        let mut start = 0.0_f32;
        let mut slice_angles: Vec<(f32, f32)> = Vec::with_capacity(len);
        let mut arcs: Vec<AnyElement> = Vec::with_capacity(len);
        for i in 0..len {
            let end = start + (share_at(i) as f32) * TAU;
            slice_angles.push((start, end));
            arcs.push(
                arc()
                    .start_angle(Radians(start))
                    .end_angle(Radians(end))
                    .inner_radius(inner)
                    .fill_color(move || t.chart(i))
                    .stroke_color(move || t.background())
                    .stroke_width(px(1.5))
                    .opacity(move || match active_slice.get() {
                        Some(h) if h as usize != i => INACTIVE_OPACITY,
                        _ => 1.0,
                    })
                    .transition_opacity()
                    .duration(duration_fast)
                    .into_element(),
            );
            start = end;
        }

        let summary: SharedString = props.accessibility_label.get().unwrap_or_else(|| {
            let parts: Vec<String> = (0..len)
                .map(|i| format!("{} {:.0}%", slices[i].label, share_at(i) * 100.0))
                .collect();
            format!("Pie chart: {}", parts.join(", ")).into()
        });
        let slice_texts: Arc<[String]> = (0..len)
            .map(|i| {
                format!(
                    "{}: {} ({:.0}%)",
                    slices[i].label,
                    fmt(slices[i].value),
                    share_at(i) * 100.0
                )
            })
            .collect();
        let read_texts = slice_texts.clone();

        let sz = props.size.get();
        let interactive = props.interactive.get();
        let mut p = plot()
            .data(rows)
            .interactive(interactive)
            .motion(Some(plot_motion()))
            .accessibility_label(Some(summary))
            .accessibility_value(move || {
                active_slice.get().and_then(|i| {
                    read_texts.get(i as usize).map(|txt| PlotAccessibilityValue {
                        text: Some(txt.clone().into()),
                        ..PlotAccessibilityValue::default()
                    })
                })
            })
            .w(px(sz))
            .h(px(sz))
            .on_hover_change(move |idx: &Option<u32>| hovered.set(*idx))
            .children(arcs)
            .child(
                pie()
                    .value(Some(RowAccessor::key("value")))
                    .inner_radius(inner)
                    .fill_color(move || AdaptiveColor::TRANSPARENT)
                    .stroke_none(),
            );

        if interactive {
            let tip_texts = slice_texts.clone();
            p = p
                .tooltip_placement(TooltipPlacement::Pointer)
                .tooltip_offset(Points(tokens::SPACE_2))
                .tooltip_content(
                    tooltip_box(t)
                        .flex_row()
                        .items_center()
                        .gap(px(tokens::SPACE_2))
                        .child(
                            view()
                                .w(px(SWATCH))
                                .h(px(SWATCH))
                                .bg(move || t.chart(active_slice.get().unwrap_or(0) as usize)),
                        )
                        .child(
                            typography::caption(text(move || {
                                active_slice
                                    .get()
                                    .and_then(|i| tip_texts.get(i as usize).cloned())
                                    .unwrap_or_default()
                            }))
                            .tabular_nums()
                            .text_color(move || t.foreground()),
                        ),
                );
        }

        let legend_entries: Vec<(SharedString, SharedString)> = (0..len)
            .map(|i| {
                let pct: SharedString = format!("{:.0}%", share_at(i) * 100.0).into();
                (slices[i].label.clone(), pct)
            })
            .collect();
        let angles_touch = Rc::new(slice_angles);
        let readout_texts = slice_texts.clone();

        let pie_host = view()
            .focusable(move || interactive && len > 0)
            .focus_visible(move |s| {
                s.outline(px(tokens::BORDER))
                    .outline_color(move || t.accent())
            })
            .on_touch(move |e: &TouchEvent| {
                if !interactive || len == 0 {
                    return;
                }
                if matches!(e.phase, TouchPhase::Start | TouchPhase::Move)
                    && let Some(pt) = e.points.first()
                {
                    let half = (sz * 0.5).max(1.0);
                    let dx = pt.location.x.0 - half;
                    let dy = pt.location.y.0 - half;
                    let mut angle = dx.atan2(-dy);
                    if angle < 0.0 {
                        angle += TAU;
                    }
                    if let Some((idx, _)) = angles_touch
                        .iter()
                        .enumerate()
                        .find(|(_, (s, end))| angle >= *s && angle <= *end)
                    {
                        let idx_u32 = idx as u32;
                        if inspected.get_untracked() != Some(idx_u32) {
                            inspected.set(Some(idx_u32));
                            trigger_haptic(WpHaptic::Selection);
                        }
                    }
                }
            })
            .on_key_down(move |e: &KeyEvent| {
                if !interactive || len == 0 {
                    return;
                }
                let max_i = (len - 1) as u32;
                match e.key.as_str() {
                    "ArrowLeft" | "ArrowUp" => {
                        let next = match inspected.get_untracked() {
                            Some(0) | None => max_i,
                            Some(i) => i - 1,
                        };
                        inspected.set(Some(next));
                        trigger_haptic(WpHaptic::Selection);
                    }
                    "ArrowRight" | "ArrowDown" => {
                        let next = match inspected.get_untracked() {
                            Some(i) if i < max_i => i + 1,
                            _ => 0,
                        };
                        inspected.set(Some(next));
                        trigger_haptic(WpHaptic::Selection);
                    }
                    "Home" => {
                        inspected.set(Some(0));
                        trigger_haptic(WpHaptic::Selection);
                    }
                    "End" => {
                        inspected.set(Some(max_i));
                        trigger_haptic(WpHaptic::Selection);
                    }
                    "Escape" => {
                        if inspected.get_untracked().is_some() {
                            inspected.set(None);
                        }
                    }
                    _ => {}
                }
            })
            .child(p);

        view()
            .flex_col()
            .gap(px(tokens::SPACE_2))
            .child(
                view()
                    .flex_row()
                    .items_center()
                    .gap(px(tokens::SPACE_6))
                    .child(pie_host)
                    .child(when(
                        move || props.legend.get(),
                        move || {
                            view()
                                .flex_col()
                                .gap(px(tokens::SPACE_1))
                                .children(
                                    legend_entries
                                        .iter()
                                        .enumerate()
                                        .map(|(i, (label, pct))| {
                                            view()
                                                .role(move || {
                                                    if interactive {
                                                        AccessibilityRole::Button
                                                    } else {
                                                        AccessibilityRole::None
                                                    }
                                                })
                                                .cursor(move || {
                                                    if interactive {
                                                        Cursor::Pointer
                                                    } else {
                                                        Cursor::Default
                                                    }
                                                })
                                                .px(px(tokens::SPACE_1))
                                                .py(px(2.0))
                                                .bg(move || {
                                                    if active_slice.get() == Some(i as u32) {
                                                        t.foreground().opacity(0.10)
                                                    } else {
                                                        AdaptiveColor::TRANSPARENT
                                                    }
                                                })
                                                .on_press(move || {
                                                    if !interactive {
                                                        return;
                                                    }
                                                    let next = if inspected.get_untracked()
                                                        == Some(i as u32)
                                                    {
                                                        None
                                                    } else {
                                                        Some(i as u32)
                                                    };
                                                    inspected.set(next);
                                                    trigger_haptic(WpHaptic::Selection);
                                                })
                                                .flex_row()
                                                .items_center()
                                                .gap(px(tokens::SPACE_2))
                                                .child(swatch(t, i))
                                                .child(
                                                    typography::caption(text(label.clone()))
                                                        .min_w(px(80.0))
                                                        .text_color(move || t.subtle()),
                                                )
                                                .child(
                                                    typography::caption(text(pct.clone()))
                                                        .font_family(tokens::font_mono())
                                                        .tabular_nums()
                                                        .text_color(move || t.foreground()),
                                                )
                                                .into_element()
                                        })
                                        .collect::<Vec<_>>(),
                                )
                        },
                    )),
            )
            .child(when(
                move || interactive && inspected.get().is_some() && hovered.get().is_none(),
                move || {
                    let texts = readout_texts.clone();
                    view()
                        .px(px(tokens::SPACE_2))
                        .py(px(tokens::SPACE_1))
                        .bg(move || t.chrome())
                        .border_1()
                        .border_color(move || t.accent())
                        .flex_row()
                        .items_center()
                        .gap(px(tokens::SPACE_2))
                        .child(
                            view()
                                .size(px(SWATCH))
                                .bg(move || t.chart(inspected.get().unwrap_or(0) as usize)),
                        )
                        .child(
                            typography::caption(text(move || {
                                inspected
                                    .get()
                                    .and_then(|i| texts.get(i as usize).cloned())
                                    .map(SharedString::from)
                                    .unwrap_or_default()
                            }))
                            .tabular_nums()
                            .text_color(move || t.foreground()),
                        )
                },
            ))
            .into_element()
    }))
}

// ============================================================================
// ChartContainer, ChartTooltipContent, ChartLegendContent
// ============================================================================

/// Series configuration entry for [`ChartContainer`] and [`ChartLegendContent`].
#[derive(Debug, Clone, Default, PartialEq, JsObject)]
#[non_exhaustive]
pub struct ChartConfigItem {
    /// Column key in `Rows`.
    pub key: SharedString,
    /// Display label in legend and tooltip.
    pub label: SharedString,
    /// Semantic token name (`"chart-1"`..`"chart-5"`, `"accent"`, `"danger"`, etc.).
    pub color: SharedString,
}

impl ChartConfigItem {
    /// Creates a new [`ChartConfigItem`].
    pub fn new(
        key: impl Into<SharedString>,
        label: impl Into<SharedString>,
        color: impl Into<SharedString>,
    ) -> Self {
        Self {
            key: key.into(),
            label: label.into(),
            color: color.into(),
        }
    }
}

/// Tooltip payload row for [`ChartTooltipContent`].
#[derive(Debug, Clone, Default, PartialEq, JsObject)]
#[non_exhaustive]
pub struct ChartTooltipItem {
    /// Series display name.
    pub name: SharedString,
    /// Numeric value.
    pub value: f64,
    /// Semantic color name (`"chart-1"`..`"chart-5"`, `"accent"`, ...).
    pub color: SharedString,
}

impl ChartTooltipItem {
    /// Creates a new [`ChartTooltipItem`].
    pub fn new(name: impl Into<SharedString>, value: f64, color: impl Into<SharedString>) -> Self {
        Self {
            name: name.into(),
            value,
            color: color.into(),
        }
    }
}

/// Swatch indicator style inside [`ChartTooltipContent`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
#[non_exhaustive]
pub enum ChartTooltipIndicator {
    /// Sharp `0px` square swatch (default).
    #[default]
    Dot,
    /// Vertical bar indicator.
    Line,
    /// Dashed vertical indicator.
    Dashed,
}

/// Legend placement relative to the chart plot.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
#[non_exhaustive]
pub enum ChartLegendAlign {
    /// Above the chart.
    Top,
    /// Below the chart (default).
    #[default]
    Bottom,
}

#[derive(Clone, Copy)]
struct ChartContext {
    config: Prop<Vec<ChartConfigItem>>,
}

/// Props of [`ChartTooltipContent`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ChartTooltipContentProps {
    /// Category label at the top of the tooltip.
    pub label: Prop<Option<SharedString>>,
    /// Series rows inside the tooltip.
    #[prop(default)]
    pub items: Prop<Vec<ChartTooltipItem>>,
    /// Indicator swatch style (`"dot"`, `"line"`, `"dashed"`).
    #[prop(default)]
    pub indicator: Prop<ChartTooltipIndicator>,
    /// Hides the category label when `true`.
    #[prop(default)]
    pub hide_label: Prop<bool>,
    /// Hides series color indicators when `true`.
    #[prop(default)]
    pub hide_indicator: Prop<bool>,
}

/// Sharp `0px` `2px`-bordered Metro tooltip box for [`ChartContainer`] and custom plots.
#[component]
pub fn ChartTooltipContent(
    props: ChartTooltipContentProps,
    _cx: Scope<NoEvent>,
) -> impl IntoElement {
    let t = scoped_theme();
    tooltip_box(t)
        .min_w(px(128.0))
        .flex_col()
        .child(when(
            move || !props.hide_label.get() && props.label.get().is_some(),
            move || {
                typography::caption(text(move || props.label.get().unwrap_or_default()))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(move || t.foreground())
            },
        ))
        .child(dynamic(move || {
            let items = props.items.get();
            let indicator = props.indicator.get();
            let hide_ind = props.hide_indicator.get();
            view()
                .flex_col()
                .gap(px(tokens::SPACE_1))
                .children(
                    items
                        .into_iter()
                        .enumerate()
                        .map(|(idx, item)| {
                            let color_key = item.color.clone();
                            view()
                                .flex_row()
                                .items_center()
                                .gap(px(tokens::SPACE_2))
                                .child(when(
                                    move || !hide_ind,
                                    move || {
                                        let ck = color_key.clone();
                                        match indicator {
                                            ChartTooltipIndicator::Dot => {
                                                view().size(px(8.0)).bg(move || {
                                                    resolve_series_color(t, &ck, idx)
                                                })
                                            }
                                            ChartTooltipIndicator::Line => view()
                                                .w(px(3.0))
                                                .h(px(12.0))
                                                .bg(move || resolve_series_color(t, &ck, idx)),
                                            ChartTooltipIndicator::Dashed => view()
                                                .w(px(2.0))
                                                .h(px(12.0))
                                                .border_1()
                                                .border_color(move || {
                                                    resolve_series_color(t, &ck, idx)
                                                }),
                                        }
                                    },
                                ))
                                .child(
                                    typography::caption(text(item.name))
                                        .flex_1()
                                        .text_color(move || t.subtle()),
                                )
                                .child(
                                    typography::caption(text(default_format(item.value)))
                                        .font_family(tokens::font_mono())
                                        .tabular_nums()
                                        .text_color(move || t.foreground()),
                                )
                                .into_element()
                        })
                        .collect::<Vec<_>>(),
                )
                .into_element()
        }))
}

/// Props of [`ChartLegendContent`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ChartLegendContentProps {
    /// Explicit legend items (inherits enclosing [`ChartContainer::config`] when empty).
    #[prop(default)]
    pub items: Prop<Vec<ChartConfigItem>>,
    /// Padding alignment (`"top"` or `"bottom"`).
    #[prop(default)]
    pub vertical_align: Prop<ChartLegendAlign>,
}

/// Sharp `0px` Metro legend strip rendering color swatches and series labels.
#[component]
pub fn ChartLegendContent(
    props: ChartLegendContentProps,
    _cx: Scope<NoEvent>,
) -> impl IntoElement {
    let t = scoped_theme();
    let chart = use_context::<ChartContext>();
    view()
        .w_full()
        .flex_row()
        .flex_wrap()
        .items_center()
        .justify_center()
        .gap(px(tokens::SPACE_4))
        .style_with(move |s| match props.vertical_align.get() {
            ChartLegendAlign::Top => s.pb(px(tokens::SPACE_3)),
            ChartLegendAlign::Bottom => s.pt(px(tokens::SPACE_3)),
        })
        .child(dynamic(move || {
            let mut items = props.items.get();
            if items.is_empty()
                && let Some(c) = chart
            {
                items = c.config.get();
            }
            items
                .into_iter()
                .enumerate()
                .map(|(idx, item)| {
                    let color_key = item.color.clone();
                    view()
                        .flex_row()
                        .items_center()
                        .gap(px(tokens::SPACE_2))
                        .child(
                            view()
                                .size(px(8.0))
                                .bg(move || resolve_series_color(t, &color_key, idx)),
                        )
                        .child(
                            typography::caption(text(item.label))
                                .text_color(move || t.foreground()),
                        )
                        .into_element()
                })
                .collect::<Vec<_>>()
        }))
}

/// Props of [`ChartContainer`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ChartContainerProps {
    /// Series definitions (`key`, `label`, `color`).
    #[prop(default)]
    pub config: Prop<Vec<ChartConfigItem>>,
    /// Tabular [`Rows`] data passed to `nsh_base::plot`.
    #[prop(default)]
    pub data: Prop<Rows>,
    /// Row labels shown in tooltip headers.
    #[prop(default)]
    pub labels: Prop<Vec<SharedString>>,
    /// Optional x-axis tick labels.
    pub x_axis_labels: Prop<Option<Vec<SharedString>>>,
    /// Optional x-axis scale.
    pub x_scale: Prop<Option<Scale>>,
    /// Optional y-axis scale.
    pub y_scale: Prop<Option<Scale>>,
    /// Explicit y-axis grid line values.
    #[prop(default)]
    pub grid: Prop<Vec<f64>>,
    /// Enables pointer tooltip (default `true`).
    #[prop(default = true)]
    pub tooltip: Prop<bool>,
    /// Tooltip swatch indicator variant.
    #[prop(default)]
    pub tooltip_indicator: Prop<ChartTooltipIndicator>,
    /// Hides the category label inside the tooltip.
    #[prop(default)]
    pub tooltip_hide_label: Prop<bool>,
    /// Shows a crosshair cursor line on hover (default `true`).
    #[prop(default = true)]
    pub cursor: Prop<bool>,
    /// Renders [`ChartLegendContent`] below the plot (default `false`).
    #[prop(default)]
    pub legend: Prop<bool>,
    /// Horizontal plot margin in points (default `5pt`).
    #[prop(default = px(5.0))]
    pub margin_x: Prop<Points>,
    /// Accessible chart description.
    pub accessibility_label: Prop<Option<SharedString>>,
    /// Plot marks (`line()`, `area()`, `bar()` from `nsh_base::plot` or helpers).
    pub children: Prop<Children>,
}

/// Events emitted by [`ChartContainer`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ChartContainerEvent {
    /// Hovered row index changed.
    #[args(index)]
    HoverChange(Option<u32>),
}

/// Composable Metro chart host providing `config`, gridlines, axis ticks, sharp
/// tooltip chrome, and legend around custom `nsh_base::plot` marks.
#[component]
pub fn ChartContainer(
    props: ChartContainerProps,
    cx: Scope<ChartContainerEvent>,
) -> impl IntoElement {
    let t = scoped_theme();
    provide_context(ChartContext {
        config: props.config,
    });
    let hovered = signal(None::<u32>);
    let band = move || matches!(props.x_scale.get(), Some(Scale::Band(_)));

    let tooltip_items = move || {
        let idx = hovered.get()? as usize;
        let data = props.data.get();
        let items = props
            .config
            .get()
            .into_iter()
            .filter_map(|item| {
                let value = *data.column(&item.key)?.get(idx)?;
                Some(ChartTooltipItem::new(item.label, value, item.color))
            })
            .collect::<Vec<_>>();
        Some((props.labels.get().get(idx).cloned(), items))
    };

    let tooltip = chart_tooltip_content()
        .indicator(props.tooltip_indicator)
        .hide_label(props.tooltip_hide_label)
        .label(move || tooltip_items().and_then(|(lbl, _)| lbl))
        .items(move || tooltip_items().map(|(_, items)| items).unwrap_or_default())
        .style_when(move || !props.tooltip.get(), |s| s.hidden());

    let has_axis = move || props.x_axis_labels.get().is_some();

    let p = plot()
        .data(props.data)
        .x_scale(props.x_scale)
        .y_scale(props.y_scale)
        .accessibility_label(props.accessibility_label)
        .motion(Some(plot_motion()))
        .cross_line_style(move |s| {
            if !props.cursor.get() {
                s.hidden()
            } else if band() {
                s.w_full().bg(move || t.foreground().opacity(0.08))
            } else {
                s.w(px(1.0)).bg(move || t.control_border())
            }
        })
        .tooltip_placement(TooltipPlacement::Pointer)
        .tooltip_offset(px(10.0))
        .tooltip_content(tooltip)
        .on_hover_change(move |idx: &Option<u32>| {
            hovered.set(*idx);
            cx.emit(ChartContainerEvent::HoverChange(*idx));
        })
        .flex_1()
        .mt(px(5.0))
        .mx(move || Length::from(props.margin_x.get()))
        .mb(move || px(if has_axis() { 28.0 } else { 5.0 }))
        .child(dynamic(move || {
            let lines = props.grid.get();
            (!lines.is_empty()).then(|| {
                grid()
                    .y(Some(lines))
                    .stroke_color(move || t.border())
                    .stroke_width(px(1.0))
                    .into_element()
            })
        }))
        .child(props.children)
        .child(dynamic(move || {
            props.x_axis_labels.get().map(|labels| {
                let labels: Arc<[SharedString]> = labels.into();
                plot_axis()
                    .placement(AxisPlacement::Bottom)
                    .format(Some(TickFormat::from_fn(move |v, _| {
                        labels.get(v as usize).cloned().unwrap_or_default()
                    })))
                    .label_style(axis_label_style(t, false))
                    .into_element()
            })
        }));

    view()
        .w_full()
        .min_h(px(180.0))
        .flex_col()
        .child(p)
        .child(when(
            move || props.legend.get(),
            move || chart_legend_content(),
        ))
}

/// Returns a standard Metro band scale for categorical bar charts inside [`ChartContainer`].
pub fn chart_band_scale() -> Scale {
    let mut band = BandScale::default();
    band.padding_inner = Percentage(0.15);
    band.padding_outer = Percentage(0.08);
    band.group_padding = Percentage(0.05);
    Scale::Band(band)
}

/// Returns a linear scale over `[low, high]` for [`ChartContainer`].
pub fn chart_linear_scale(low: f64, high: f64) -> Scale {
    Scale::Linear {
        domain: Some([low, high]),
        reverse: false,
    }
}

/// Builds a Metro sharp-cornered bar mark for `key` using series color `series_index` (`0..5`).
pub fn chart_bar(key: impl Into<SharedString>, series_index: usize) -> nsh_base::plot::BarElement {
    let t = scoped_theme();
    bar()
        .value(Some(RowAccessor::key(key)))
        .fill_color(move || t.chart(series_index))
}

/// Builds a Metro area mark for `key` using series color `series_index` (`0..5`).
pub fn chart_area(key: impl Into<SharedString>, series_index: usize) -> nsh_base::plot::AreaElement {
    let t = scoped_theme();
    area()
        .y1(Some(RowAccessor::key(key)))
        .curve(Curve::Linear)
        .fill_color(move || t.chart(series_index).opacity(0.22))
        .stroke_color(move || t.chart(series_index))
        .stroke_width(px(1.5))
}

/// Builds a Metro line mark for `key` using series color `series_index` (`0..5`).
pub fn chart_line(key: impl Into<SharedString>, series_index: usize) -> nsh_base::plot::LineElement {
    let t = scoped_theme();
    line()
        .y(Some(RowAccessor::key(key)))
        .curve(Curve::Linear)
        .stroke_color(move || t.chart(series_index))
        .stroke_width(px(2.0))
}

pub(crate) fn register(registry: &mut Registry) {
    registry
        .register::<LineChart>()
        .register::<AreaChart>()
        .register::<BarChart>()
        .register::<PieChart>()
        .register::<ChartContainer>()
        .register::<ChartTooltipContent>()
        .register::<ChartLegendContent>();
}
