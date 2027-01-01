//! Windows Phone 8.1 instrumentation, sensor, and micro-visualization gadgets:
//! - [`CompassDial`]: interactive 360° Metro compass rose with continuous shortest-arc
//!   rotation, quadrant haptics, and optional bubble spirit level
//! - [`RulerPicker`]: horizontal sliding vernier/tuner scale (FM Radio / measurement)
//!   with global-coordinate drag, mouse wheel, keyboard, and step buttons
//! - [`BatteryGauge`]: horizontal WP8.1 Battery Saver gauge with positive terminal cap,
//!   low-charge danger state, motion-gated charging shimmer, and Battery Saver indicator
//! - [`SegmentedBar`]: Storage Sense style multi-category stacked proportional bar and
//!   compact Metro legend
//! - [`Sparkline`]: ultra-lightweight vector inline sparkline for finance/telemetry rows
//! - [`RangeIndicatorBar`]: Weather style domain-relative min/max range track with
//!   optional current-value square marker

use std::f32::consts::PI;

use nsh_core::{
    KeyEvent, PointerEvents, PressEvent, TouchEvent, TouchPhase,
    element::{ImageSrc, JsObject},
    prelude::*,
};

use crate::{
    foundation::{
        drag_scroll::{claim_pointer, release_pointer},
        feedback::{WpHaptic, trigger_haptic},
        icons::{IconName, icon},
        interaction::attach_wheel_step,
        motion::{loops_paused, press_tilt, transition_colors},
        typography::{body, caption},
    },
    theme::{WpThemeHandle, scoped_theme},
    tokens,
};

// ===========================================================================
// Shared Internal Helpers
// ===========================================================================

fn optional_class(class: Prop<SharedString>) -> impl Fn() -> Option<SharedString> + 'static {
    move || {
        let c = class.get();
        if c.is_empty() { None } else { Some(c) }
    }
}

/// Normalizes an arbitrary degree angle into `[0.0, 360.0)` with non-finite fallback to `0.0`.
fn normalize_heading(deg: f32) -> f32 {
    if !deg.is_finite() {
        return 0.0;
    }
    let wrapped = deg.rem_euclid(360.0);
    if wrapped >= 359.9999 || wrapped.abs() < 1e-4 {
        0.0
    } else {
        wrapped
    }
}

/// Shortest signed angular delta in `(-180.0, 180.0]` from `from_deg` to `to_deg`.
fn shortest_angle_delta(from_deg: f32, to_deg: f32) -> f32 {
    if !from_deg.is_finite() || !to_deg.is_finite() {
        return 0.0;
    }
    let diff = (to_deg - from_deg + 540.0).rem_euclid(360.0) - 180.0;
    if (diff + 180.0).abs() < 1e-4 {
        180.0
    } else {
        diff
    }
}

/// Maps a heading in `[0, 360)` to its 8-point cardinal abbreviation.
fn cardinal_direction(heading: f32) -> &'static str {
    const DIRS: [&str; 8] = ["N", "NE", "E", "SE", "S", "SW", "W", "NW"];
    let h = normalize_heading(heading);
    let idx = (((h + 22.5) / 45.0).floor() as usize) % 8;
    DIRS[idx]
}

/// Returns the 90° quadrant index (`0..4`) used to trigger haptic ticks across N/E/S/W.
fn cardinal_quadrant(heading: f32) -> u8 {
    let h = normalize_heading(heading);
    (((h / 90.0).floor() as u32) % 4) as u8
}

/// Quantizes `raw` to `[lo, hi]` aligned to `step` from `lo`.
fn snap_ruler_value(raw: f32, min: f32, max: f32, step: f32) -> f32 {
    let lo = if min.is_finite() { min } else { 0.0 };
    let hi = if max.is_finite() { max } else { lo };
    let (lo, hi) = if lo <= hi { (lo, hi) } else { (hi, lo) };
    if (hi - lo).abs() < f32::EPSILON {
        return lo;
    }
    let st = if step.is_finite() && step > 1e-6 {
        step
    } else {
        0.1
    };
    let clamped = if raw.is_finite() {
        raw.clamp(lo, hi)
    } else {
        lo
    };
    let idx = ((clamped - lo) / st).round();
    let snapped = (lo + idx * st).clamp(lo, hi);
    if snapped.abs() < 1e-6 { 0.0 } else { snapped }
}

fn format_ruler_value(val: f32, precision: u32) -> String {
    let p = precision.min(6) as usize;
    let clean = if val.is_finite() { val } else { 0.0 };
    let clean = if clean.abs() < 1e-6 { 0.0 } else { clean };
    format!("{clean:.p$}")
}

/// Computes `(start_frac, width_frac, current_frac)` inside `[0, 1]` safely.
fn compute_range_fractions(
    min: f32,
    max: f32,
    domain_min: f32,
    domain_max: f32,
    current: Option<f32>,
) -> (f32, f32, Option<f32>) {
    if !min.is_finite()
        || !max.is_finite()
        || !domain_min.is_finite()
        || !domain_max.is_finite()
        || domain_max <= domain_min
    {
        return (0.0, 0.0, None);
    }
    let span = domain_max - domain_min;
    let lo = min.min(max);
    let hi = min.max(max);
    let start = ((lo - domain_min) / span).clamp(0.0, 1.0);
    let end = ((hi - domain_min) / span).clamp(start, 1.0);
    let width = (end - start).max(0.0);
    let cur = current
        .filter(|v| v.is_finite())
        .map(|v| ((v - domain_min) / span).clamp(0.0, 1.0));
    (start, width, cur)
}

/// Builds the three color-layered static SVG markups for the [`CompassDial`] rose.
/// All shapes use `currentColor` so theme semantics control every stroke and fill.
fn compass_rose_svgs() -> (String, String, String) {
    let mut fg_body = String::with_capacity(2048);
    let mut subtle_body = String::with_capacity(1024);
    let mut accent_body = String::with_capacity(1024);

    // Outer circular dial ring
    subtle_body.push_str(
        r#"<circle cx="100" cy="100" r="92" fill="none" stroke="currentColor" stroke-width="1.5" stroke-opacity="0.45"/>"#,
    );

    // 24 ticks: 30° major ticks + 15° minor ticks (0° is highlighted in Accent)
    for step in 0..24 {
        let deg = step as f32 * 15.0;
        let rad = (deg - 90.0) * PI / 180.0;
        let is_major = step % 2 == 0;
        let r_outer = 92.0_f32;
        let r_inner = if step == 0 {
            76.0
        } else if is_major {
            80.0
        } else {
            85.0
        };
        let x1 = 100.0 + r_inner * rad.cos();
        let y1 = 100.0 + r_inner * rad.sin();
        let x2 = 100.0 + r_outer * rad.cos();
        let y2 = 100.0 + r_outer * rad.sin();
        if step == 0 {
            accent_body.push_str(&format!(
                r#"<line x1="{x1:.2}" y1="{y1:.2}" x2="{x2:.2}" y2="{y2:.2}" stroke="currentColor" stroke-width="3.5" stroke-linecap="butt"/>"#
            ));
        } else if is_major {
            fg_body.push_str(&format!(
                r#"<line x1="{x1:.2}" y1="{y1:.2}" x2="{x2:.2}" y2="{y2:.2}" stroke="currentColor" stroke-width="2" stroke-linecap="butt"/>"#
            ));
        } else {
            subtle_body.push_str(&format!(
                r#"<line x1="{x1:.2}" y1="{y1:.2}" x2="{x2:.2}" y2="{y2:.2}" stroke="currentColor" stroke-width="1.2" stroke-opacity="0.7" stroke-linecap="butt"/>"#
            ));
        }
    }

    // Flat Metro 4-point compass star:
    // North needle (Accent), South needle (Subtle), East/West wings (Foreground / Subtle)
    accent_body.push_str(
        r#"<polygon points="100,40 110,100 100,92" fill="currentColor"/>"#,
    );
    accent_body.push_str(
        r#"<polygon points="100,40 90,100 100,92" fill="currentColor" fill-opacity="0.65"/>"#,
    );
    subtle_body.push_str(
        r#"<polygon points="100,160 110,100 100,108" fill="currentColor" fill-opacity="0.85"/>"#,
    );
    subtle_body.push_str(
        r#"<polygon points="100,160 90,100 100,108" fill="currentColor" fill-opacity="0.45"/>"#,
    );
    fg_body.push_str(
        r#"<polygon points="142,100 100,92 108,100" fill="currentColor" fill-opacity="0.85"/>"#,
    );
    subtle_body.push_str(
        r#"<polygon points="142,100 100,108 108,100" fill="currentColor" fill-opacity="0.5"/>"#,
    );
    fg_body.push_str(
        r#"<polygon points="58,100 100,92 92,100" fill="currentColor" fill-opacity="0.85"/>"#,
    );
    subtle_body.push_str(
        r#"<polygon points="58,100 100,108 92,100" fill="currentColor" fill-opacity="0.5"/>"#,
    );

    // Center hub ring
    fg_body.push_str(
        r#"<circle cx="100" cy="100" r="6" fill="none" stroke="currentColor" stroke-width="2"/>"#,
    );

    let wrap = |body: &str| {
        format!(
            r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 200 200">{body}</svg>"#
        )
    };
    (wrap(&fg_body), wrap(&subtle_body), wrap(&accent_body))
}

fn lubber_triangle_svg() -> String {
    r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 18 12"><polygon points="0,0 18,0 9,12" fill="currentColor"/></svg>"#
        .to_string()
}

fn sparkline_svg_markup(
    values: &[f32],
    width: f32,
    height: f32,
    filled: bool,
    show_end_dot: bool,
) -> String {
    let w = width.max(12.0);
    let h = height.max(8.0);
    let pad_x = 3.0_f32.min(w * 0.15);
    let pad_y = 3.5_f32.min(h * 0.2);

    let clean: Vec<f32> = values.iter().copied().filter(|v| v.is_finite()).collect();
    let mut body = String::with_capacity(512);

    match clean.len() {
        0 => {
            let mid_y = h * 0.5;
            body.push_str(&format!(
                r#"<line x1="{pad_x:.2}" y1="{mid_y:.2}" x2="{:.2}" y2="{mid_y:.2}" stroke="currentColor" stroke-width="1.5" stroke-opacity="0.28"/>"#,
                w - pad_x
            ));
        }
        1 => {
            let mid_y = h * 0.5;
            let x_end = w - pad_x;
            body.push_str(&format!(
                r#"<line x1="{pad_x:.2}" y1="{mid_y:.2}" x2="{x_end:.2}" y2="{mid_y:.2}" stroke="currentColor" stroke-width="1.75"/>"#
            ));
            if show_end_dot {
                body.push_str(&format!(
                    r#"<circle cx="{x_end:.2}" cy="{mid_y:.2}" r="2.5" fill="currentColor"/>"#
                ));
            }
        }
        n => {
            let min_v = clean.iter().copied().fold(f32::INFINITY, f32::min);
            let max_v = clean.iter().copied().fold(f32::NEG_INFINITY, f32::max);
            let range = max_v - min_v;
            let usable_w = (w - 2.0 * pad_x).max(1.0);
            let usable_h = (h - 2.0 * pad_y).max(1.0);
            let step_x = usable_w / (n - 1) as f32;

            let mut pts_str = String::with_capacity(n * 14);
            let mut first_x = pad_x;
            let mut last_x = pad_x;
            let mut last_y = h * 0.5;

            for (i, v) in clean.iter().enumerate() {
                let x = pad_x + i as f32 * step_x;
                let y = if range.abs() < 1e-6 {
                    h * 0.5
                } else {
                    pad_y + (1.0 - (*v - min_v) / range) * usable_h
                };
                if i == 0 {
                    first_x = x;
                } else {
                    pts_str.push(' ');
                }
                pts_str.push_str(&format!("{x:.2},{y:.2}"));
                last_x = x;
                last_y = y;
            }

            if filled {
                let base_y = h - pad_y * 0.35;
                body.push_str(&format!(
                    r#"<polygon points="{first_x:.2},{base_y:.2} {pts_str} {last_x:.2},{base_y:.2}" fill="currentColor" fill-opacity="0.18" stroke="none"/>"#
                ));
            }
            body.push_str(&format!(
                r#"<polyline points="{pts_str}" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linejoin="round" stroke-linecap="round"/>"#
            ));
            if show_end_dot {
                body.push_str(&format!(
                    r#"<circle cx="{last_x:.2}" cy="{last_y:.2}" r="2.5" fill="currentColor"/>"#
                ));
            }
        }
    }

    format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {w:.2} {h:.2}">{body}</svg>"#
    )
}

// ===========================================================================
// 1. CompassDial
// ===========================================================================

/// Props for [`CompassDial`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct CompassDialProps {
    /// Controlled compass heading in degrees (`0..360`, normalized automatically).
    #[prop(default)]
    pub heading: Prop<Option<f32>>,
    /// Initial uncontrolled heading in degrees (`0..360`, default `0.0`).
    #[prop(default)]
    pub default_heading: Prop<f32>,
    /// Outer diameter of the circular compass dial in points (default `220.0`).
    #[prop(default = 220.0)]
    pub size: Prop<f32>,
    /// Enables drag-to-rotate calibration and keyboard rotation when `true` (default `true`).
    #[prop(default = true)]
    pub interactive: Prop<bool>,
    /// Overlays a centered crosshair and tilt-responsive spirit level bubble (default `false`).
    #[prop(default)]
    pub show_level: Prop<bool>,
    /// Horizontal spirit-level tilt in `-1.0..=1.0` (default `0.0`).
    #[prop(default)]
    pub tilt_x: Prop<f32>,
    /// Vertical spirit-level tilt in `-1.0..=1.0` (default `0.0`).
    #[prop(default)]
    pub tilt_y: Prop<f32>,
    /// Displays the Metro Light numeric heading and cardinal readout below the dial (default `true`).
    #[prop(default = true)]
    pub show_readout: Prop<bool>,
    /// Optional Tailwind class string applied to the root container.
    #[prop(default)]
    pub class: Prop<SharedString>,
}

/// Events emitted by [`CompassDial`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CompassDialEvent {
    /// Emitted when the user rotates the compass dial interactively with normalized degrees (`0..360`).
    #[args(heading)]
    HeadingChange(f32),
}

/// Windows Phone 8.1 Metro compass dial featuring 30° major / 15° minor tick rings,
/// N/E/S/W cardinal markers, a fixed top Accent lubber triangle, flat two-tone four-point
/// star needle, shortest-arc `359° <-> 0°` wrap-free continuous rotation, quadrant haptic
/// feedback, and an optional centered bubble spirit level.
#[component]
pub fn CompassDial(props: CompassDialProps, cx: Scope<CompassDialEvent>) -> impl IntoElement {
    let t = scoped_theme();
    let initial = normalize_heading(
        props
            .heading
            .get_untracked()
            .unwrap_or_else(|| props.default_heading.get_untracked()),
    );
    let own_heading = signal(initial);
    let last_quadrant = stored(cardinal_quadrant(initial));

    let active_heading = computed(move || {
        normalize_heading(props.heading.get().unwrap_or_else(|| own_heading.get()))
    });

    // Continuous accumulated rotation angle (-heading) to avoid 359° <-> 0° wrap jumps.
    let continuous_rot = signal(-initial);
    effect(move || {
        let h = active_heading.get();
        let target = -h;
        let current = continuous_rot.get_untracked();
        let delta = shortest_angle_delta(current, target);
        if delta.abs() > 1e-4 {
            continuous_rot.set(current + delta);
        }
    });

    let set_heading = move |next_raw: f32| {
        let next = normalize_heading(next_raw);
        let next_q = cardinal_quadrant(next);
        if next_q != last_quadrant.get() {
            last_quadrant.replace(next_q);
            trigger_haptic(WpHaptic::Selection);
        }
        if props.heading.get_untracked().is_none() {
            own_heading.set(next);
        }
        cx.emit(CompassDialEvent::HeadingChange(next));
    };

    let mouse_drag = stored(None::<(f32, f32)>);
    let touch_drag = stored(None::<(f32, f32)>);
    let claimed_touch_id = stored(None::<u32>);
    cleanup(move || {
        if let Some(id) = claimed_touch_id.replace(None) {
            release_pointer(id);
        }
    });

    let (fg_svg, subtle_svg, accent_svg) = compass_rose_svgs();
    let lubber_svg = lubber_triangle_svg();

    let dial_size = move || props.size.get().max(120.0);
    let cardinal_radius = move || dial_size() * 0.34;

    let cardinal_label = move |label_txt: &'static str, deg_pos: f32, is_north: bool| {
        let rad = (deg_pos - 90.0) * PI / 180.0;
        let cos_a = rad.cos();
        let sin_a = rad.sin();
        view()
            .absolute()
            .left(move || px(dial_size() * 0.5 + cardinal_radius() * cos_a - 14.0))
            .top(move || px(dial_size() * 0.5 + cardinal_radius() * sin_a - 14.0))
            .w(px(28.0))
            .h(px(28.0))
            .items_center()
            .justify_center()
            .pointer_events(PointerEvents::None)
            .child(
                text(label_txt)
                    .font_family(tokens::font_display())
                    .font_weight(if is_north {
                        FontWeight::SEMIBOLD
                    } else {
                        FontWeight::LIGHT
                    })
                    .text_size(move || px((dial_size() * 0.105).clamp(13.0, 24.0)))
                    .text_color(move || if is_north { t.accent() } else { t.foreground() }),
            )
    };

    let level_overlay = when(props.show_level, move || {
        let level_d = move || (dial_size() * 0.38).clamp(52.0, 96.0);
        let bubble_d = 16.0_f32;
        let tx = move || {
            let v = props.tilt_x.get();
            if v.is_finite() { v.clamp(-1.0, 1.0) } else { 0.0 }
        };
        let ty = move || {
            let v = props.tilt_y.get();
            if v.is_finite() { v.clamp(-1.0, 1.0) } else { 0.0 }
        };
        let is_level = move || tx().hypot(ty()) < 0.08;

        view()
            .absolute()
            .left(move || px((dial_size() - level_d()) * 0.5))
            .top(move || px((dial_size() - level_d()) * 0.5))
            .w(move || px(level_d()))
            .h(move || px(level_d()))
            .rounded_full()
            .border(px(tokens::HAIRLINE))
            .border_color(move || t.border())
            .pointer_events(PointerEvents::None)
            // Horizontal crosshair
            .child(
                view()
                    .absolute()
                    .left(px(6.0))
                    .right(px(6.0))
                    .top(move || px(level_d() * 0.5 - 0.5))
                    .h(px(tokens::HAIRLINE))
                    .bg(move || t.border()),
            )
            // Vertical crosshair
            .child(
                view()
                    .absolute()
                    .top(px(6.0))
                    .bottom(px(6.0))
                    .left(move || px(level_d() * 0.5 - 0.5))
                    .w(px(tokens::HAIRLINE))
                    .bg(move || t.border()),
            )
            // Spirit level bubble dot
            .child(
                view()
                    .absolute()
                    .w(px(bubble_d))
                    .h(px(bubble_d))
                    .rounded_full()
                    .border(px(tokens::BORDER))
                    .border_color(move || if is_level() { t.success() } else { t.accent() })
                    .bg(move || {
                        if is_level() {
                            t.success()
                        } else {
                            t.accent().opacity(0.28)
                        }
                    })
                    .left(move || {
                        let d = level_d();
                        let travel = (d - bubble_d) * 0.42;
                        px((d - bubble_d) * 0.5 + tx() * travel)
                    })
                    .top(move || {
                        let d = level_d();
                        let travel = (d - bubble_d) * 0.42;
                        px((d - bubble_d) * 0.5 + ty() * travel)
                    }),
            )
    });

    let dial_area = view()
        .relative()
        .role(AccessibilityRole::Adjustable)
        .label("Compass dial")
        .focusable(move || props.interactive.get())
        .cursor(move || {
            if props.interactive.get() {
                Cursor::Pointer
            } else {
                Cursor::Default
            }
        })
        .w(move || px(dial_size()))
        .h(move || px(dial_size()))
        .on_press_down(move |ev: &PressEvent| {
            if !props.interactive.get_untracked() {
                return;
            }
            mouse_drag.replace(Some((ev.page_position.x.0, active_heading.get_untracked())));
        })
        .on_mouse_move(move |ev: &MouseEvent| {
            if !props.interactive.get_untracked() {
                return;
            }
            if let Some((start_x, start_h)) = mouse_drag.get() {
                let dx = ev.page_position.x.0 - start_x;
                let deg_per_px = 180.0 / dial_size().max(120.0);
                set_heading(start_h + dx * deg_per_px);
            }
        })
        .on_mouse_up(move |_: &MouseEvent| {
            mouse_drag.replace(None);
        })
        .on_mouse_leave(move |_: &MouseEvent| {
            mouse_drag.replace(None);
        })
        .on_touch(move |ev: &TouchEvent| {
            let Some(pt) = ev.points.first() else {
                if matches!(ev.phase, TouchPhase::End | TouchPhase::Cancel) {
                    touch_drag.replace(None);
                    if let Some(id) = claimed_touch_id.replace(None) {
                        release_pointer(id);
                    }
                }
                return;
            };
            match ev.phase {
                TouchPhase::End | TouchPhase::Cancel => {
                    touch_drag.replace(None);
                    if let Some(id) = claimed_touch_id.replace(None) {
                        release_pointer(id);
                    }
                    release_pointer(pt.id);
                }
                TouchPhase::Start => {
                    if !props.interactive.get_untracked() {
                        return;
                    }
                    if let Some(prev_id) = claimed_touch_id.replace(Some(pt.id)) {
                        release_pointer(prev_id);
                    }
                    claim_pointer(pt.id);
                    touch_drag.replace(Some((pt.page.x.0, active_heading.get_untracked())));
                }
                TouchPhase::Move => {
                    if !props.interactive.get_untracked() {
                        touch_drag.replace(None);
                        if let Some(id) = claimed_touch_id.replace(None) {
                            release_pointer(id);
                        }
                        return;
                    }
                    if let Some((start_x, start_h)) = touch_drag.get() {
                        let dx = pt.page.x.0 - start_x;
                        let deg_per_px = 180.0 / dial_size().max(120.0);
                        set_heading(start_h + dx * deg_per_px);
                    }
                }
            }
        })
        .on_key_down(move |ev: &KeyEvent| {
            if !props.interactive.get_untracked() {
                return;
            }
            let cur = active_heading.get_untracked();
            match ev.key.as_str() {
                "ArrowRight" | "ArrowUp" => set_heading(cur + 5.0),
                "ArrowLeft" | "ArrowDown" => set_heading(cur - 5.0),
                "Home" => set_heading(0.0),
                _ => {}
            }
        })
        // Rotating rose layer (ticks + two-tone flat compass star + N/E/S/W labels)
        .child(
            view()
                .absolute()
                .inset_0()
                .pointer_events(PointerEvents::None)
                .rotate(move || deg(continuous_rot.get()))
                .child(
                    svg(ImageSrc::svg_markup(&subtle_svg))
                        .absolute()
                        .inset_0()
                        .size_full()
                        .text_color(move || t.subtle()),
                )
                .child(
                    svg(ImageSrc::svg_markup(&fg_svg))
                        .absolute()
                        .inset_0()
                        .size_full()
                        .text_color(move || t.foreground()),
                )
                .child(
                    svg(ImageSrc::svg_markup(&accent_svg))
                        .absolute()
                        .inset_0()
                        .size_full()
                        .text_color(move || t.accent()),
                )
                .child(cardinal_label("N", 0.0, true))
                .child(cardinal_label("E", 90.0, false))
                .child(cardinal_label("S", 180.0, false))
                .child(cardinal_label("W", 270.0, false)),
        )
        // Optional fixed bubble spirit level
        .child(level_overlay);

    view()
        .flex_col()
        .items_center()
        .gap(px(tokens::SPACE_2))
        .app_class(optional_class(props.class))
        // Fixed top Accent lubber triangle
        .child(
            svg(ImageSrc::svg_markup(&lubber_svg))
                .w(px(16.0))
                .h(px(10.0))
                .text_color(move || t.accent())
                .accessibility_elements_hidden(true),
        )
        .child(dial_area)
        // Optional large Metro Light angle + cardinal readout
        .child(when(props.show_readout, move || {
            view()
                .flex_row()
                .items_baseline()
                .justify_center()
                .gap(px(tokens::SPACE_3))
                .child(
                    text(move || format!("{}°", active_heading.get().round() as i32 % 360))
                        .font_family(tokens::font_display())
                        .font_weight(FontWeight::LIGHT)
                        .text_size(px(48.0))
                        .line_height(px(52.0))
                        .tabular_nums()
                        .text_color(move || t.foreground()),
                )
                .child(
                    text(move || cardinal_direction(active_heading.get()))
                        .font_family(tokens::font_display())
                        .font_weight(FontWeight::LIGHT)
                        .text_size(px(28.0))
                        .line_height(px(32.0))
                        .text_color(move || t.accent()),
                )
        }))
}

// ===========================================================================
// 2. RulerPicker
// ===========================================================================

/// Props for [`RulerPicker`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct RulerPickerProps {
    /// Controlled numeric value.
    #[prop(default)]
    pub value: Prop<Option<f32>>,
    /// Initial uncontrolled numeric value (default `98.5`).
    #[prop(default = 98.5)]
    pub default_value: Prop<f32>,
    /// Minimum selectable value (default `87.5`).
    #[prop(default = 87.5)]
    pub min: Prop<f32>,
    /// Maximum selectable value (default `108.0`).
    #[prop(default = 108.0)]
    pub max: Prop<f32>,
    /// Smallest discrete step increment (default `0.1`).
    #[prop(default = 0.1)]
    pub step: Prop<f32>,
    /// Interval between labeled major ticks (default `1.0`).
    #[prop(default = 1.0)]
    pub major_step: Prop<f32>,
    /// Optional unit suffix displayed next to the readout (e.g. `"MHz"`, `"mm"`).
    #[prop(default)]
    pub unit: Prop<SharedString>,
    /// Optional heading label displayed above the readout.
    #[prop(default)]
    pub label: Prop<SharedString>,
    /// Decimal places rendered for the value readout (default `1`).
    #[prop(default = 1)]
    pub precision: Prop<u32>,
    /// Disables drag, wheel, keyboard, and step button interactions when `true`.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Optional Tailwind class string applied to the root container.
    #[prop(default)]
    pub class: Prop<SharedString>,
}

/// Events emitted by [`RulerPicker`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum RulerPickerEvent {
    /// Emitted whenever the quantized ruler value changes by at least one step.
    #[args(value)]
    Change(f32),
}

/// Windows Phone 8.1 horizontal sliding ruler / FM tuner scale featuring a large
/// Metro Light readout, fixed center `2pt` Accent needle, dynamic major/medium/minor
/// tick tape, global-coordinate horizontal drag (drag left increases, drag right
/// decreases), mouse wheel stepping, and accessible left/right step buttons.
#[component]
pub fn RulerPicker(props: RulerPickerProps, cx: Scope<RulerPickerEvent>) -> impl IntoElement {
    let t = scoped_theme();
    let initial = snap_ruler_value(
        props
            .value
            .get_untracked()
            .unwrap_or_else(|| props.default_value.get_untracked()),
        props.min.get_untracked(),
        props.max.get_untracked(),
        props.step.get_untracked(),
    );
    let own_value = signal(initial);
    let track_width = signal(320.0_f32);

    let active_value = computed(move || {
        let raw = props.value.get().unwrap_or_else(|| own_value.get());
        snap_ruler_value(raw, props.min.get(), props.max.get(), props.step.get())
    });

    let safe_step = move || {
        let s = props.step.get();
        if s.is_finite() && s > 1e-6 { s } else { 0.1 }
    };
    let safe_major = move || {
        let m = props.major_step.get();
        let s = safe_step();
        if m.is_finite() && m >= s { m } else { s * 10.0 }
    };
    let px_per_unit = move || {
        let major = safe_major();
        72.0 / major.max(1e-6)
    };

    let commit_value = move |candidate: f32| {
        if props.disabled.get_untracked() {
            return;
        }
        let next = snap_ruler_value(
            candidate,
            props.min.get_untracked(),
            props.max.get_untracked(),
            props.step.get_untracked(),
        );
        let prev = active_value.get_untracked();
        if (next - prev).abs() > 1e-5 {
            if props.value.get_untracked().is_none() {
                own_value.set(next);
            }
            trigger_haptic(WpHaptic::Selection);
            cx.emit(RulerPickerEvent::Change(next));
        }
    };

    let step_by = move |steps: i32| {
        let st = {
            let s = props.step.get_untracked();
            if s.is_finite() && s > 1e-6 { s } else { 0.1 }
        };
        commit_value(active_value.get_untracked() + steps as f32 * st);
    };

    let mouse_drag = stored(None::<(f32, f32)>);
    let touch_drag = stored(None::<(f32, f32)>);
    let claimed_touch_id = stored(None::<u32>);
    cleanup(move || {
        if let Some(id) = claimed_touch_id.replace(None) {
            release_pointer(id);
        }
    });
    let is_disabled = move || props.disabled.get();
    let pointer_svg = lubber_triangle_svg();

    let step_btn = move |btn_label: &'static str, ic: IconName, delta: i32| {
        transition_colors(view())
            .role(AccessibilityRole::Button)
            .label(btn_label)
            .focusable(move || !is_disabled())
            .disabled(is_disabled)
            .cursor(move || {
                if is_disabled() {
                    Cursor::Default
                } else {
                    Cursor::Pointer
                }
            })
            .w(px(tokens::TOUCH_TARGET))
            .h(px(tokens::TOUCH_TARGET))
            .items_center()
            .justify_center()
            .border(px(tokens::BORDER))
            .border_color(move || {
                if is_disabled() {
                    t.border()
                } else {
                    t.control_border()
                }
            })
            .bg(AdaptiveColor::TRANSPARENT)
            .text_color(move || {
                if is_disabled() {
                    t.disabled()
                } else {
                    t.foreground()
                }
            })
            .hover(move |s| {
                s.border_color(move || if is_disabled() { t.border() } else { t.accent() })
                    .bg(move || {
                        if is_disabled() {
                            AdaptiveColor::TRANSPARENT
                        } else {
                            t.foreground().opacity(0.08)
                        }
                    })
            })
            .active(move |s| {
                press_tilt(s, is_disabled)
                    .bg(move || t.accent())
                    .border_color(move || t.accent())
                    .text_color(move || t.on_accent())
            })
            .on_press(move || step_by(delta))
            .child(icon(ic).size(px(18.0)))
    };

    let track_base = view()
        .relative()
        .w_full()
        .h(px(76.0))
        .role(AccessibilityRole::Adjustable)
        .label(move || {
            let l = props.label.get();
            if l.is_empty() {
                SharedString::from("Ruler scale")
            } else {
                l
            }
        })
        .focusable(move || !is_disabled())
        .disabled(is_disabled)
        .cursor(move || {
            if is_disabled() {
                Cursor::Default
            } else {
                Cursor::Pointer
            }
        })
        .overflow_hidden()
        .bg(move || t.surface())
        .border_y(px(tokens::HAIRLINE))
        .border_color(move || t.border())
        .on_layout(move |b: &Bounds<Points>| {
            if b.size.width.0 > 1.0 {
                track_width.set(b.size.width.0);
            }
        })
        .on_press_down(move |ev: &PressEvent| {
            if is_disabled() {
                return;
            }
            mouse_drag.replace(Some((ev.page_position.x.0, active_value.get_untracked())));
        })
        .on_mouse_move(move |ev: &MouseEvent| {
            if is_disabled() {
                return;
            }
            if let Some((start_x, start_val)) = mouse_drag.get() {
                let dx = ev.page_position.x.0 - start_x;
                let ppu = {
                    let s = props.step.get_untracked();
                    let s = if s.is_finite() && s > 1e-6 { s } else { 0.1 };
                    let m = props.major_step.get_untracked();
                    let m = if m.is_finite() && m >= s { m } else { s * 10.0 };
                    72.0 / m.max(1e-6)
                };
                // Dragging ruler left increases value; dragging right decreases value.
                commit_value(start_val - dx / ppu);
            }
        })
        .on_mouse_up(move |_: &MouseEvent| {
            mouse_drag.replace(None);
        })
        .on_mouse_leave(move |_: &MouseEvent| {
            mouse_drag.replace(None);
        })
        .on_touch(move |ev: &TouchEvent| {
            let Some(pt) = ev.points.first() else {
                if matches!(ev.phase, TouchPhase::End | TouchPhase::Cancel) {
                    touch_drag.replace(None);
                    if let Some(id) = claimed_touch_id.replace(None) {
                        release_pointer(id);
                    }
                }
                return;
            };
            match ev.phase {
                TouchPhase::End | TouchPhase::Cancel => {
                    touch_drag.replace(None);
                    if let Some(id) = claimed_touch_id.replace(None) {
                        release_pointer(id);
                    }
                    release_pointer(pt.id);
                }
                TouchPhase::Start => {
                    if is_disabled() {
                        return;
                    }
                    if let Some(prev_id) = claimed_touch_id.replace(Some(pt.id)) {
                        release_pointer(prev_id);
                    }
                    claim_pointer(pt.id);
                    touch_drag.replace(Some((pt.page.x.0, active_value.get_untracked())));
                }
                TouchPhase::Move => {
                    if is_disabled() {
                        touch_drag.replace(None);
                        if let Some(id) = claimed_touch_id.replace(None) {
                            release_pointer(id);
                        }
                        return;
                    }
                    if let Some((start_x, start_val)) = touch_drag.get() {
                        let dx = pt.page.x.0 - start_x;
                        let ppu = {
                            let s = props.step.get_untracked();
                            let s = if s.is_finite() && s > 1e-6 { s } else { 0.1 };
                            let m = props.major_step.get_untracked();
                            let m = if m.is_finite() && m >= s { m } else { s * 10.0 };
                            72.0 / m.max(1e-6)
                        };
                        commit_value(start_val - dx / ppu);
                    }
                }
            }
        })
        .on_key_down(move |ev: &KeyEvent| {
            if is_disabled() {
                return;
            }
            let major_steps = (safe_major() / safe_step()).round().max(1.0) as i32;
            match ev.key.as_str() {
                "ArrowRight" | "ArrowUp" => step_by(1),
                "ArrowLeft" | "ArrowDown" => step_by(-1),
                "PageUp" => step_by(major_steps),
                "PageDown" => step_by(-major_steps),
                "Home" => commit_value(props.min.get_untracked()),
                "End" => commit_value(props.max.get_untracked()),
                _ => {}
            }
        })
        // Dynamic visible ticks and major labels
        .child(dynamic(move || {
            let cur = active_value.get();
            let raw_min = props.min.get();
            let raw_max = props.max.get();
            let lo_raw = if raw_min.is_finite() { raw_min } else { 0.0 };
            let hi_raw = if raw_max.is_finite() { raw_max } else { lo_raw };
            let (lo, hi) = if lo_raw <= hi_raw {
                (lo_raw, hi_raw)
            } else {
                (hi_raw, lo_raw)
            };
            let st = safe_step();
            let major = safe_major();
            let ppu = px_per_unit();
            let w = track_width.get().max(120.0);
            let center_x = w * 0.5;
            let prec = props.precision.get();

            // Choose a stride if step density is extremely high so we render <= 120 ticks.
            let half_units = (w * 0.55) / ppu;
            let vis_lo = (cur - half_units).max(lo);
            let vis_hi = (cur + half_units).min(hi);
            let approx_ticks = if vis_hi.is_finite() && vis_lo.is_finite() {
                ((vis_hi - vis_lo) / st).max(0.0)
            } else {
                0.0
            };
            let stride = if approx_ticks.is_finite() && approx_ticks > 120.0 {
                ((approx_ticks / 120.0).ceil().min((i64::MAX / 2) as f32) as i64).max(1)
            } else {
                1
            };

            let start_idx = ((vis_lo - lo) / st)
                .floor()
                .clamp(0.0, (i64::MAX / 2) as f32) as i64;
            let end_idx = ((vis_hi - lo) / st)
                .ceil()
                .clamp(0.0, (i64::MAX / 2) as f32) as i64;
            let max_idx = ((hi - lo) / st)
                .round()
                .clamp(0.0, (i64::MAX / 2) as f32) as i64;
            let end_idx = end_idx.min(max_idx);

            let mut ticks = Vec::new();
            let mut idx = start_idx - (start_idx % stride);
            while idx <= end_idx {
                if idx >= 0 {
                    let tick_val = (lo + idx as f32 * st).clamp(lo, hi);
                    let x = center_x + (tick_val - cur) * ppu;
                    if x >= -24.0 && x <= w + 24.0 {
                        let major_rem = (tick_val / major - (tick_val / major).round()).abs();
                        let half_rem =
                            (tick_val / (major * 0.5) - (tick_val / (major * 0.5)).round()).abs();
                        let is_major = major_rem < (st / major) * 0.35 + 1e-4;
                        let is_half = !is_major && half_rem < (st / (major * 0.5)) * 0.35 + 1e-4;
                        let is_active = (tick_val - cur).abs() <= st * 0.45;

                        let tick_h = if is_major {
                            28.0
                        } else if is_half {
                            18.0
                        } else {
                            11.0
                        };
                        let tick_w = if is_active {
                            2.5
                        } else if is_major {
                            2.0
                        } else {
                            1.0
                        };

                        ticks.push(
                            view()
                                .absolute()
                                .left(px(x - tick_w * 0.5))
                                .bottom_0()
                                .w(px(tick_w))
                                .h(px(tick_h))
                                .bg(move || {
                                    if is_active {
                                        t.accent()
                                    } else if is_major {
                                        t.foreground()
                                    } else if is_half {
                                        t.subtle()
                                    } else {
                                        t.border()
                                    }
                                })
                                .pointer_events(PointerEvents::None)
                                .into_element(),
                        );

                        if is_major {
                            let lbl = format_ruler_value(tick_val, prec.min(2));
                            ticks.push(
                                view()
                                    .absolute()
                                    .left(px(x - 26.0))
                                    .top(px(14.0))
                                    .w(px(52.0))
                                    .items_center()
                                    .pointer_events(PointerEvents::None)
                                    .child(
                                        caption(text(lbl))
                                            .tabular_nums()
                                            .font_weight(if is_active {
                                                FontWeight::SEMIBOLD
                                            } else {
                                                FontWeight::NORMAL
                                            })
                                            .text_color(move || {
                                                if is_active {
                                                    t.accent()
                                                } else {
                                                    t.subtle()
                                                }
                                            }),
                                    )
                                    .into_element(),
                            );
                        }
                    }
                }
                if idx == i64::MAX {
                    break;
                }
                idx = idx.saturating_add(stride);
            }

            view()
                .absolute()
                .inset_0()
                .pointer_events(PointerEvents::None)
                .children(ticks)
                .into_element()
        }))
        // Fixed centered 2pt Accent vertical needle
        .child(
            view()
                .absolute()
                .top_0()
                .bottom_0()
                .left(relative(0.5))
                .ml(px(-1.0))
                .w(px(2.0))
                .bg(move || if is_disabled() { t.disabled() } else { t.accent() })
                .pointer_events(PointerEvents::None),
        )
        // Top small Accent triangle indicator
        .child(
            svg(ImageSrc::svg_markup(&pointer_svg))
                .absolute()
                .top_0()
                .left(relative(0.5))
                .ml(px(-6.0))
                .w(px(12.0))
                .h(px(8.0))
                .text_color(move || if is_disabled() { t.disabled() } else { t.accent() })
                .pointer_events(PointerEvents::None)
                .accessibility_elements_hidden(true),
        );

    let track = attach_wheel_step(track_base, true, move |dir| {
        if !is_disabled() {
            step_by(dir);
        }
    });

    view()
        .w_full()
        .flex_col()
        .gap(px(tokens::SPACE_2))
        .app_class(optional_class(props.class))
        .child(dynamic(move || {
            let l = props.label.get();
            if l.is_empty() {
                None
            } else {
                Some(
                    caption(text(l))
                        .uppercase()
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(move || t.subtle())
                        .into_element(),
                )
            }
        }))
        // Readout + left/right fine-adjust buttons
        .child(
            view()
                .w_full()
                .flex_row()
                .items_center()
                .justify_between()
                .gap(px(tokens::SPACE_2))
                .child(step_btn("Decrease", IconName::ChevronLeft, -1))
                .child(
                    view()
                        .flex_1()
                        .min_w(px(0.0))
                        .flex_row()
                        .items_baseline()
                        .justify_center()
                        .gap(px(tokens::SPACE_1))
                        .child(
                            text(move || {
                                format_ruler_value(active_value.get(), props.precision.get())
                            })
                            .font_family(tokens::font_display())
                            .font_weight(FontWeight::LIGHT)
                            .text_size(px(46.0))
                            .line_height(px(50.0))
                            .tabular_nums()
                            .text_color(move || {
                                if is_disabled() {
                                    t.disabled()
                                } else {
                                    t.foreground()
                                }
                            }),
                        )
                        .child(dynamic(move || {
                            let u = props.unit.get();
                            if u.is_empty() {
                                None
                            } else {
                                Some(
                                    body(text(u))
                                        .text_color(move || t.subtle())
                                        .into_element(),
                                )
                            }
                        })),
                )
                .child(step_btn("Increase", IconName::ChevronRight, 1)),
        )
        .child(track)
}

// ===========================================================================
// 3. BatteryGauge
// ===========================================================================

/// Props for [`BatteryGauge`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct BatteryGaugeProps {
    /// Battery charge percentage in `0.0..=100.0` (automatically clamped).
    #[prop(default = 50.0)]
    pub level: Prop<f32>,
    /// Shows charging lightning icon and motion-gated charge shimmer when `true`.
    #[prop(default)]
    pub charging: Prop<bool>,
    /// Displays Battery Saver indicator and semantic status when `true`.
    #[prop(default)]
    pub battery_saver: Prop<bool>,
    /// Percentage at or below which an uncharged battery enters low-battery danger state (default `20.0`).
    #[prop(default = 20.0)]
    pub low_threshold: Prop<f32>,
    /// Displays the large Metro Light percentage readout beside the gauge (default `true`).
    #[prop(default = true)]
    pub show_percentage: Prop<bool>,
    /// Optional estimated time remaining string (e.g. `"14h 20m remaining"`).
    #[prop(default)]
    pub estimated_time: Prop<SharedString>,
    /// Battery shell width in points (default `140.0`).
    #[prop(default = 140.0)]
    pub width: Prop<f32>,
    /// Battery shell height in points (default `56.0`).
    #[prop(default = 56.0)]
    pub height: Prop<f32>,
    /// Optional Tailwind class string applied to the root container.
    #[prop(default)]
    pub class: Prop<SharedString>,
}

/// Windows Phone 8.1 horizontal Battery Saver gauge with `2pt` square border,
/// positive terminal cap, low-battery danger fill, motion-gated charging shimmer
/// with lightning icon, Battery Saver indicator, and Metro Light percentage readout.
#[component]
pub fn BatteryGauge(props: BatteryGaugeProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let t = scoped_theme();

    let clamped_level = computed(move || {
        let raw = props.level.get();
        if raw.is_finite() {
            raw.clamp(0.0, 100.0)
        } else {
            0.0
        }
    });

    let is_low = computed(move || {
        let thresh = props.low_threshold.get();
        let thresh = if thresh.is_finite() {
            thresh.clamp(0.0, 100.0)
        } else {
            20.0
        };
        !props.charging.get() && clamped_level.get() <= thresh
    });

    let shell_w = move || props.width.get().max(48.0);
    let shell_h = move || props.height.get().max(24.0);

    // Motion-gated charging sweep shimmer
    let shimmer_x = animated_value(-48.0);
    let shimmer_runs =
        computed(move || props.charging.get() && !loops_paused() && !reduce_motion());

    effect(move || {
        let w = shell_w();
        if shimmer_runs.get() {
            let _ = shimmer_x.keyframes(
                [Keyframe::at(0.0, -48.0), Keyframe::at(1.0, w + 48.0)],
                KeyframeTiming::new(1800.0).easing(Easing::Linear).infinite(),
            );
        } else {
            shimmer_x.stop();
            shimmer_x.set(-48.0);
        }
    });

    cleanup(move || {
        shimmer_x.stop();
    });

    let status_text = computed(move || {
        if props.charging.get() {
            SharedString::from("charging")
        } else if props.battery_saver.get() {
            SharedString::from("battery saver")
        } else if is_low.get() {
            SharedString::from("low battery")
        } else {
            SharedString::default()
        }
    });

    let gauge_body = view()
        .flex_row()
        .items_center()
        .flex_shrink_0()
        // Outer 2pt rectangular battery shell
        .child(
            view()
                .relative()
                .w(move || px(shell_w()))
                .h(move || px(shell_h()))
                .border(px(tokens::BORDER))
                .border_color(move || t.control_border())
                .rounded(px(tokens::RADIUS))
                .p(px(4.0))
                .bg(move || t.background())
                // Inner fill well
                .child(
                    view()
                        .relative()
                        .size_full()
                        .overflow_hidden()
                        .bg(move || t.inset())
                        // Charge level bar
                        .child(
                            view()
                                .relative()
                                .h_full()
                                .w(move || relative(clamped_level.get() / 100.0))
                                .overflow_hidden()
                                .bg(move || {
                                    if is_low.get() {
                                        t.danger()
                                    } else {
                                        t.accent()
                                    }
                                })
                                // Motion-gated charging pulse sweep
                                .child(when(
                                    move || shimmer_runs.get(),
                                    move || {
                                        view()
                                            .absolute()
                                            .top_0()
                                            .bottom_0()
                                            .w(px(36.0))
                                            .bg(move || t.on_accent().opacity(0.24))
                                            .bind_translate_x(&shimmer_x)
                                            .pointer_events(PointerEvents::None)
                                    },
                                )),
                        )
                        // Charging lightning glyph overlay
                        .child(when(props.charging, move || {
                            view()
                                .absolute()
                                .inset_0()
                                .items_center()
                                .justify_center()
                                .pointer_events(PointerEvents::None)
                                .child(
                                    icon(IconName::Lightning)
                                        .size(move || px((shell_h() * 0.48).clamp(14.0, 28.0)))
                                        .text_color(move || {
                                            if clamped_level.get() >= 45.0 {
                                                t.on_accent()
                                            } else {
                                                t.foreground()
                                            }
                                        }),
                                )
                        })),
                ),
        )
        // Positive battery terminal cap on the right
        .child(
            view()
                .w(px(7.0))
                .h(move || px((shell_h() * 0.36).clamp(10.0, 24.0)))
                .bg(move || t.control_border())
                .rounded(px(tokens::RADIUS)),
        );

    view()
        .accessible(true)
        .role(AccessibilityRole::Progressbar)
        .label(move || {
            let pct = clamped_level.get().round() as i32;
            let st = status_text.get();
            if st.is_empty() {
                SharedString::from(format!("Battery {pct}%"))
            } else {
                SharedString::from(format!("Battery {pct}%, {st}"))
            }
        })
        .flex_row()
        .items_center()
        .gap(px(tokens::SPACE_4))
        .app_class(optional_class(props.class))
        .child(gauge_body)
        .child(
            view()
                .flex_col()
                .justify_center()
                .gap(px(2.0))
                .child(when(props.show_percentage, move || {
                    text(move || format!("{}%", clamped_level.get().round() as i32))
                        .font_family(tokens::font_display())
                        .font_weight(FontWeight::LIGHT)
                        .text_size(px(46.0))
                        .line_height(px(48.0))
                        .tabular_nums()
                        .text_color(move || {
                            if is_low.get() {
                                t.danger()
                            } else {
                                t.foreground()
                            }
                        })
                }))
                .child(dynamic(move || {
                    let st = status_text.get();
                    let saver = props.battery_saver.get();
                    if st.is_empty() && !saver {
                        return None;
                    }
                    Some(
                        view()
                            .flex_row()
                            .items_center()
                            .gap(px(tokens::SPACE_1))
                            .child(when(
                                move || saver,
                                move || {
                                    icon(IconName::TreeLeaf)
                                        .size(px(14.0))
                                        .text_color(move || t.warning())
                                },
                            ))
                            .child(caption(text(st)).text_color(move || {
                                if is_low.get() {
                                    t.danger()
                                } else if saver {
                                    t.warning()
                                } else {
                                    t.accent()
                                }
                            }))
                            .into_element(),
                    )
                }))
                .child(dynamic(move || {
                    let est = props.estimated_time.get();
                    if est.is_empty() {
                        None
                    } else {
                        Some(
                            caption(text(est))
                                .text_color(move || t.subtle())
                                .into_element(),
                        )
                    }
                })),
        )
}

// ===========================================================================
// 4. SegmentedBar
// ===========================================================================

/// Semantic color tone for a [`SegmentedBarItem`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, PropEnum)]
pub enum SegmentedBarTone {
    /// Active theme accent brush (`PhoneAccentBrush`).
    #[default]
    Accent,
    /// Semantic success brush.
    Success,
    /// Semantic warning brush.
    Warning,
    /// Semantic danger / destructive brush.
    Destructive,
    /// Semantic informational brush.
    Info,
    /// Subtle neutral brush.
    Muted,
}

impl SegmentedBarTone {
    fn color(self, t: WpThemeHandle) -> AdaptiveColor {
        match self {
            Self::Accent => t.accent(),
            Self::Success => t.success(),
            Self::Warning => t.warning(),
            Self::Destructive => t.danger(),
            Self::Info => t.info(),
            Self::Muted => t.subtle(),
        }
    }
}

/// A single proportional category segment in [`SegmentedBar`].
#[derive(Clone, Debug, PartialEq, Default, JsObject)]
pub struct SegmentedBarItem {
    /// Category label displayed in the legend (e.g. `"Apps + games"`).
    pub label: SharedString,
    /// Non-negative numeric value contributing to the stacked bar.
    pub value: f32,
    /// Optional formatted quantity displayed alongside the label (e.g. `"4.2 GB"`).
    #[prop(default)]
    pub detail: SharedString,
    /// Semantic theme tone used for the segment fill and legend swatch.
    #[prop(default)]
    pub tone: SegmentedBarTone,
}

impl SegmentedBarItem {
    /// Creates a [`SegmentedBarItem`] with `label`, `value`, empty `detail`, and [`SegmentedBarTone::Accent`].
    pub fn new(label: impl Into<SharedString>, value: f32) -> Self {
        Self {
            label: label.into(),
            value,
            detail: SharedString::default(),
            tone: SegmentedBarTone::Accent,
        }
    }

    /// Sets the formatted detail text (e.g. `"4.2 GB"`).
    pub fn detail(mut self, detail: impl Into<SharedString>) -> Self {
        self.detail = detail.into();
        self
    }

    /// Sets the semantic color tone for this segment.
    pub fn tone(mut self, tone: SegmentedBarTone) -> Self {
        self.tone = tone;
        self
    }
}

/// Props for [`SegmentedBar`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SegmentedBarProps {
    /// Ordered category segments displayed in the stacked horizontal bar.
    #[prop(default)]
    pub items: Prop<Vec<SegmentedBarItem>>,
    /// Optional explicit total denominator; defaults to the sum of positive item values.
    #[prop(default)]
    pub total: Prop<Option<f32>>,
    /// Height of the stacked bar track in points (default `14.0`).
    #[prop(default = 14.0)]
    pub height: Prop<f32>,
    /// Displays the compact WP swatch legend below the bar when `true` (default `true`).
    #[prop(default = true)]
    pub show_legend: Prop<bool>,
    /// Optional title displayed above the bar (left-aligned).
    #[prop(default)]
    pub title: Prop<SharedString>,
    /// Optional summary text displayed above the bar (right-aligned).
    #[prop(default)]
    pub summary: Prop<SharedString>,
    /// Optional Tailwind class string applied to the root container.
    #[prop(default)]
    pub class: Prop<SharedString>,
}

/// Computes `(clean_values, denominator)` safely with zero-division protection.
fn compute_segment_fractions(items: &[SegmentedBarItem], total: Option<f32>) -> (Vec<f32>, f32) {
    let clean: Vec<f32> = items
        .iter()
        .map(|it| {
            if it.value.is_finite() && it.value > 0.0 {
                it.value
            } else {
                0.0
            }
        })
        .collect();
    let sum: f32 = clean.iter().sum();
    let denom = match total {
        Some(t) if t.is_finite() && t > 0.0 => t.max(sum),
        _ => sum,
    };
    if denom <= 0.0 {
        return (vec![0.0; clean.len()], 0.0);
    }
    let fracs = clean.into_iter().map(|v| (v / denom).clamp(0.0, 1.0)).collect();
    (fracs, denom)
}

/// Windows Phone 8.1 Storage Sense style multi-category stacked proportional bar
/// with `1.5pt` background separators and a compact semantic swatch legend.
#[component]
pub fn SegmentedBar(props: SegmentedBarProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let t = scoped_theme();

    view()
        .w_full()
        .flex_col()
        .gap(px(tokens::SPACE_2))
        .app_class(optional_class(props.class))
        // Optional title + summary header row
        .child(dynamic(move || {
            let title_s = props.title.get();
            let summary_s = props.summary.get();
            if title_s.is_empty() && summary_s.is_empty() {
                return None;
            }
            Some(
                view()
                    .w_full()
                    .flex_row()
                    .items_baseline()
                    .justify_between()
                    .gap(px(tokens::SPACE_2))
                    .child(
                        body(text(title_s))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(move || t.foreground()),
                    )
                    .child(
                        caption(text(summary_s))
                            .tabular_nums()
                            .text_color(move || t.subtle()),
                    )
                    .into_element(),
            )
        }))
        // Stacked horizontal bar track
        .child(
            view()
                .w_full()
                .h(move || px(props.height.get().max(4.0)))
                .flex_row()
                .overflow_hidden()
                .rounded(px(tokens::RADIUS))
                .bg(move || t.inset())
                .child(dynamic(move || {
                    let items = props.items.get();
                    let (fracs, denom) = compute_segment_fractions(&items, props.total.get());
                    if denom <= 0.0 || items.is_empty() {
                        return view().size_full().into_element();
                    }
                    let positive_count = fracs.iter().filter(|&&f| f > 0.0).count();
                    let mut rendered_idx = 0usize;
                    let segs: Vec<AnyElement> = items
                        .into_iter()
                        .zip(fracs)
                        .filter(|(_, frac)| *frac > 0.0)
                        .map(|(item, frac)| {
                            rendered_idx += 1;
                            let is_last = rendered_idx == positive_count;
                            let tone = item.tone;
                            view()
                                .relative()
                                .h_full()
                                .w(relative(frac))
                                .bg(move || tone.color(t))
                                .child(if is_last {
                                    None
                                } else {
                                    Some(
                                        view()
                                            .absolute()
                                            .top_0()
                                            .bottom_0()
                                            .right_0()
                                            .w(px(1.5))
                                            .bg(move || t.background()),
                                    )
                                })
                                .into_element()
                        })
                        .collect();
                    view().size_full().flex_row().children(segs).into_element()
                })),
        )
        // Optional compact WP legend list
        .child(when(props.show_legend, move || {
            dynamic(move || {
                let items = props.items.get();
                if items.is_empty() {
                    return view().into_element();
                }
                let (fracs, _) = compute_segment_fractions(&items, props.total.get());
                view()
                    .w_full()
                    .flex_col()
                    .gap(px(tokens::SPACE_1))
                    .children(items.into_iter().zip(fracs).map(move |(item, frac)| {
                        let tone = item.tone;
                        let right_text = if !item.detail.is_empty() {
                            item.detail
                        } else {
                            SharedString::from(format!("{}%", (frac * 100.0).round() as i32))
                        };
                        view()
                            .w_full()
                            .flex_row()
                            .items_center()
                            .justify_between()
                            .gap(px(tokens::SPACE_2))
                            .child(
                                view()
                                    .flex_1()
                                    .min_w(px(0.0))
                                    .flex_row()
                                    .items_center()
                                    .gap(px(tokens::SPACE_2))
                                    .child(
                                        view()
                                            .w(px(12.0))
                                            .h(px(12.0))
                                            .flex_shrink_0()
                                            .rounded(px(tokens::RADIUS))
                                            .bg(move || tone.color(t)),
                                    )
                                    .child(
                                        caption(text(item.label))
                                            .text_color(move || t.foreground())
                                            .number_of_lines(1),
                                    ),
                            )
                            .child(
                                caption(text(right_text))
                                    .tabular_nums()
                                    .text_color(move || t.subtle()),
                            )
                    }))
                    .into_element()
            })
        }))
}

// ===========================================================================
// 5. Sparkline
// ===========================================================================

/// Trend color resolution mode for [`Sparkline`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, PropEnum)]
pub enum SparklineTrend {
    /// Always draws with the active theme accent brush.
    Accent,
    /// Draws with the semantic positive/success brush.
    Positive,
    /// Draws with the semantic negative/danger brush.
    Negative,
    /// Automatically selects success when last > first, danger when last < first, and accent otherwise.
    #[default]
    Auto,
}

impl SparklineTrend {
    fn resolve(self, values: &[f32], t: WpThemeHandle) -> AdaptiveColor {
        match self {
            Self::Accent => t.accent(),
            Self::Positive => t.success(),
            Self::Negative => t.danger(),
            Self::Auto => {
                let mut iter = values.iter().copied().filter(|v| v.is_finite());
                let Some(first) = iter.next() else {
                    return t.accent();
                };
                let last = iter.last().unwrap_or(first);
                if last > first + 1e-6 {
                    t.success()
                } else if last < first - 1e-6 {
                    t.danger()
                } else {
                    t.accent()
                }
            }
        }
    }
}

/// Props for [`Sparkline`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SparklineProps {
    /// Ordered series of data points rendered as an inline vector polyline.
    #[prop(default)]
    pub values: Prop<Vec<f32>>,
    /// Width of the sparkline in points (default `72.0`).
    #[prop(default = 72.0)]
    pub width: Prop<f32>,
    /// Height of the sparkline in points (default `30.0`).
    #[prop(default = 30.0)]
    pub height: Prop<f32>,
    /// Trend color strategy (default [`SparklineTrend::Auto`]).
    #[prop(default)]
    pub trend: Prop<SparklineTrend>,
    /// Draws a terminal marker dot on the final point when `true` (default `true`).
    #[prop(default = true)]
    pub show_end_dot: Prop<bool>,
    /// Draws a translucent area fill under the polyline when `true` (default `true`).
    #[prop(default = true)]
    pub filled: Prop<bool>,
    /// Optional Tailwind class string applied to the root container.
    #[prop(default)]
    pub class: Prop<SharedString>,
}

/// Lightweight inline vector sparkline for WP Money / telemetry list rows with
/// automatic positive/negative/neutral trend coloring, optional translucent area
/// fill, terminal dot marker, and safe empty/single-point/flat-series handling.
#[component]
pub fn Sparkline(props: SparklineProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let t = scoped_theme();
    let w = move || props.width.get().max(12.0);
    let h = move || props.height.get().max(8.0);

    view()
        .accessible(true)
        .role(AccessibilityRole::Image)
        .label(move || {
            let vals = props.values.get();
            let clean: Vec<f32> = vals.into_iter().filter(|v| v.is_finite()).collect();
            if clean.is_empty() {
                SharedString::from("Sparkline empty")
            } else {
                let first = clean[0];
                let last = *clean.last().unwrap_or(&first);
                let dir = if last > first + 1e-6 {
                    "up"
                } else if last < first - 1e-6 {
                    "down"
                } else {
                    "flat"
                };
                SharedString::from(format!("Sparkline {} points, {dir}", clean.len()))
            }
        })
        .flex_shrink_0()
        .w(move || px(w()))
        .h(move || px(h()))
        .app_class(optional_class(props.class))
        .child(
            svg(move || {
                let vals = props.values.get();
                let markup = sparkline_svg_markup(
                    &vals,
                    w(),
                    h(),
                    props.filled.get(),
                    props.show_end_dot.get(),
                );
                ImageSrc::svg_markup(&markup)
            })
            .size_full()
            .text_color(move || {
                let vals = props.values.get();
                props.trend.get().resolve(&vals, t)
            })
            .accessibility_elements_hidden(true),
        )
}

// ===========================================================================
// 6. RangeIndicatorBar
// ===========================================================================

/// Props for [`RangeIndicatorBar`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct RangeIndicatorBarProps {
    /// Lower bound of the highlighted sub-range.
    #[prop(default)]
    pub min: Prop<f32>,
    /// Upper bound of the highlighted sub-range (default `100.0`).
    #[prop(default = 100.0)]
    pub max: Prop<f32>,
    /// Lower bound of the full domain track.
    #[prop(default)]
    pub domain_min: Prop<f32>,
    /// Upper bound of the full domain track (default `100.0`).
    #[prop(default = 100.0)]
    pub domain_max: Prop<f32>,
    /// Optional current value rendered as a high-contrast square marker along the track.
    #[prop(default)]
    pub current: Prop<Option<f32>>,
    /// Optional low-end label displayed to the left of the track (e.g. `"14°"`).
    #[prop(default)]
    pub min_label: Prop<SharedString>,
    /// Optional high-end label displayed to the right of the track (e.g. `"26°"`).
    #[prop(default)]
    pub max_label: Prop<SharedString>,
    /// Track bar height in points (default `6.0`).
    #[prop(default = 6.0)]
    pub track_height: Prop<f32>,
    /// Optional Tailwind class string applied to the root container.
    #[prop(default)]
    pub class: Prop<SharedString>,
}

/// Windows Phone Weather style domain-relative range indicator bar showing a
/// low label, full-width subtle track with an Accent `(min..max)` span bar,
/// an optional high-contrast square `current` marker, and a high label.
#[component]
pub fn RangeIndicatorBar(props: RangeIndicatorBarProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let t = scoped_theme();
    let geometry = computed(move || {
        compute_range_fractions(
            props.min.get(),
            props.max.get(),
            props.domain_min.get(),
            props.domain_max.get(),
            props.current.get(),
        )
    });

    let bar_h = move || props.track_height.get().max(2.0);
    let marker_size = move || (bar_h() + 4.0).clamp(8.0, 14.0);
    let slot_h = move || marker_size().max(bar_h() + 2.0);

    view()
        .w_full()
        .flex_row()
        .items_center()
        .gap(px(tokens::SPACE_2))
        .app_class(optional_class(props.class))
        // Left low-value label
        .child(dynamic(move || {
            let lbl = props.min_label.get();
            if lbl.is_empty() {
                None
            } else {
                Some(
                    caption(text(lbl))
                        .tabular_nums()
                        .text_color(move || t.subtle())
                        .flex_shrink_0()
                        .into_element(),
                )
            }
        }))
        // Center domain track + Accent sub-range + optional current marker
        .child(
            view()
                .relative()
                .flex_1()
                .min_w(px(32.0))
                .h(move || px(slot_h()))
                .justify_center()
                // Full-width faint domain track
                .child(
                    view()
                        .relative()
                        .w_full()
                        .h(move || px(bar_h()))
                        .rounded(px(tokens::RADIUS))
                        .bg(move || t.inset())
                        // Highlighted Accent range span
                        .child(dynamic(move || {
                            let (start_f, width_f, _) = geometry.get();
                            if width_f <= 0.0 {
                                return view().into_element();
                            }
                            view()
                                .absolute()
                                .top_0()
                                .bottom_0()
                                .left(relative(start_f))
                                .w(relative(width_f))
                                .min_w(px(2.0))
                                .rounded(px(tokens::RADIUS))
                                .bg(move || t.accent())
                                .into_element()
                        })),
                )
                // Optional current-value square marker
                .child(dynamic(move || {
                    let (_, _, cur_f) = geometry.get();
                    cur_f.map(|cf| {
                        let ms = marker_size();
                        view()
                            .absolute()
                            .top(px((slot_h() - ms) * 0.5))
                            .left(relative(cf))
                            .ml(px(-ms * 0.5))
                            .w(px(ms))
                            .h(px(ms))
                            .rounded(px(tokens::RADIUS))
                            .bg(move || t.contrast_bg())
                            .border(px(1.5))
                            .border_color(move || t.accent())
                            .pointer_events(PointerEvents::None)
                            .into_element()
                    })
                })),
        )
        // Right high-value label
        .child(dynamic(move || {
            let lbl = props.max_label.get();
            if lbl.is_empty() {
                None
            } else {
                Some(
                    caption(text(lbl))
                        .tabular_nums()
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(move || t.foreground())
                        .flex_shrink_0()
                        .into_element(),
                )
            }
        }))
}

// ===========================================================================
// TSX Registration
// ===========================================================================

/// Registers all Windows Phone instrumentation, sensor, and micro-visualization gadgets for TSX.
pub(crate) fn register(registry: &mut Registry) {
    registry
        .register::<CompassDial>()
        .register::<RulerPicker>()
        .register::<BatteryGauge>()
        .register::<SegmentedBar>()
        .register::<Sparkline>()
        .register::<RangeIndicatorBar>();
}

// ===========================================================================
// Headless & Unit Tests
// ===========================================================================

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::*;
    use nsh_core::{Size as Viewport, geometry::point};
    use nsh_engine::EngineConfig;
    use nsh_testing::{DragOptions, Headless};

    fn start_harness<C: Component<Props = (), Event = NoEvent>>() -> Headless {
        let mut config = EngineConfig {
            viewport: Viewport::new(px(440.0), px(820.0)),
            clock: nsh_engine::Clock::manual(std::time::SystemTime::now()),
            ..EngineConfig::new(nsh_testing::windowed_root::<C>())
        };
        config.environment.os = nsh_core::platform::Os::Linux;
        let mut app = Headless::start(config).unwrap();
        app.first_render().unwrap();
        app.pause_clock().unwrap();
        app
    }

    // -----------------------------------------------------------------------
    // 1. CompassDial tests: 359° -> 0° normalization, shortest-arc, drag
    // -----------------------------------------------------------------------

    #[component]
    fn CompassDialHarness() -> impl IntoElement {
        crate::init();
        let last_heading = signal(355_i32);
        view()
            .size_full()
            .p(px(tokens::SPACE_4))
            .flex_col()
            .gap(px(tokens::SPACE_3))
            .child(text(move || format!("heading={}", last_heading.get())))
            .child(
                compass_dial()
                    .default_heading(355.0)
                    .size(200.0)
                    .show_level(true)
                    .tilt_x(0.02)
                    .tilt_y(-0.01)
                    .on_heading_change(move |deg: &f32| {
                        last_heading.set(deg.round() as i32 % 360);
                    }),
            )
    }

    #[test]
    fn compass_dial_normalizes_wrap_and_drags_smoothly() {
        // Pure math invariants for 359° <-> 0° shortest arc
        assert_eq!(normalize_heading(360.0), 0.0);
        assert_eq!(normalize_heading(-5.0), 355.0);
        assert_eq!(normalize_heading(f32::NAN), 0.0);
        assert!((shortest_angle_delta(-359.0, -1.0) - (-2.0)).abs() < 1e-3);
        assert!((shortest_angle_delta(-1.0, -359.0) - 2.0).abs() < 1e-3);
        assert_eq!(cardinal_direction(0.0), "N");
        assert_eq!(cardinal_direction(45.0), "NE");
        assert_eq!(cardinal_direction(225.0), "SW");
        assert_eq!(cardinal_direction(359.0), "N");

        let mut app = start_harness::<CompassDialHarness>();
        app.wait_for("text:355°").unwrap();
        app.wait_for("text:N").unwrap();

        // Drag right by +20pt on 200pt dial (~18°): 355° + ~18° wraps cleanly across 0° into ~13°
        app.drag(
            "label:Compass dial",
            point(px(20.0), px(0.0)),
            DragOptions::default(),
        )
        .unwrap();
        app.run_for(Duration::from_millis(32)).unwrap();

        let h: i32 = app
            .screen()
            .texts()
            .into_iter()
            .find_map(|s| s.strip_prefix("heading=")?.parse().ok())
            .expect("heading text missing");
        assert!(
            (5..=30).contains(&h),
            "expected heading to wrap past 0° into 5..=30, got {h}"
        );
    }

    // -----------------------------------------------------------------------
    // 2. RulerPicker tests: drag, step buttons, boundary clamp
    // -----------------------------------------------------------------------

    #[component]
    fn RulerPickerHarness() -> impl IntoElement {
        crate::init();
        let val = signal(SharedString::from("107.9"));
        view()
            .size_full()
            .p(px(tokens::SPACE_4))
            .flex_col()
            .gap(px(tokens::SPACE_3))
            .child(text(move || format!("ruler={}", val.get())))
            .child(
                ruler_picker()
                    .label("FM Frequency")
                    .unit("MHz")
                    .min(87.5)
                    .max(108.0)
                    .step(0.1)
                    .major_step(1.0)
                    .default_value(107.9)
                    .on_change(move |v: &f32| {
                        val.set(format!("{v:.1}").into());
                    }),
            )
    }

    #[test]
    fn ruler_picker_steps_drags_and_clamps_to_bounds() {
        let mut app = start_harness::<RulerPickerHarness>();
        app.wait_for("text:107.9").unwrap();
        app.wait_for("text:MHz").unwrap();

        // Step up once -> 108.0 (max)
        app.press("role:button[Increase]").unwrap();
        app.wait_for("text:ruler=108.0").unwrap();

        // Step up again -> stays clamped at 108.0
        app.press("role:button[Increase]").unwrap();
        app.run_for(Duration::from_millis(32)).unwrap();
        assert!(app.shows("ruler=108.0"));

        // Drag right by +72pt (one major_step right => decreases value by ~1.0 to ~107.0)
        app.drag(
            "label:FM Frequency",
            point(px(72.0), px(0.0)),
            DragOptions::default(),
        )
        .unwrap();
        app.run_for(Duration::from_millis(32)).unwrap();

        let current: f32 = app
            .screen()
            .texts()
            .into_iter()
            .find_map(|s| s.strip_prefix("ruler=")?.parse().ok())
            .expect("ruler text missing");
        assert!(
            (106.5..=107.4).contains(&current),
            "expected drag right to decrease frequency near 107.0, got {current}"
        );
    }

    // -----------------------------------------------------------------------
    // 3. BatteryGauge tests: low, charging, battery saver, out-of-range clamp
    // -----------------------------------------------------------------------

    #[component]
    fn BatteryGaugeHarness() -> impl IntoElement {
        crate::init();
        view()
            .size_full()
            .p(px(tokens::SPACE_4))
            .flex_col()
            .gap(px(tokens::SPACE_4))
            .child(
                battery_gauge()
                    .level(12.0)
                    .low_threshold(20.0)
                    .estimated_time("1h 10m remaining"),
            )
            .child(
                battery_gauge()
                    .level(145.0)
                    .charging(true)
                    .estimated_time("Fully charged"),
            )
            .child(
                battery_gauge()
                    .level(-25.0)
                    .battery_saver(true),
            )
    }

    #[test]
    fn battery_gauge_clamps_extremes_and_shows_semantic_states() {
        let mut app = start_harness::<BatteryGaugeHarness>();
        app.wait_for("text:12%").unwrap();
        app.wait_for("text:low battery").unwrap();
        app.wait_for("text:1h 10m remaining").unwrap();
        // >100 clamped to 100% with charging state
        app.wait_for("text:100%").unwrap();
        app.wait_for("text:charging").unwrap();
        // <0 clamped to 0% with battery saver state
        app.wait_for("text:0%").unwrap();
        app.wait_for("text:battery saver").unwrap();
    }

    // -----------------------------------------------------------------------
    // 4. SegmentedBar tests: empty data safety & proportional calculation
    // -----------------------------------------------------------------------

    #[component]
    fn SegmentedBarHarness() -> impl IntoElement {
        crate::init();
        view()
            .size_full()
            .p(px(tokens::SPACE_4))
            .flex_col()
            .gap(px(tokens::SPACE_4))
            .child(
                segmented_bar()
                    .title("Phone storage")
                    .summary("12.0 GB of 32.0 GB")
                    .total(Some(32.0))
                    .items(vec![
                        SegmentedBarItem::new("Apps + games", 6.0)
                            .detail("6.0 GB")
                            .tone(SegmentedBarTone::Accent),
                        SegmentedBarItem::new("Photos", 4.0)
                            .detail("4.0 GB")
                            .tone(SegmentedBarTone::Success),
                        SegmentedBarItem::new("System", 2.0)
                            .tone(SegmentedBarTone::Muted),
                    ]),
            )
            .child(
                segmented_bar()
                    .title("Empty drive")
                    .total(Some(0.0))
                    .items(Vec::new()),
            )
    }

    #[test]
    fn segmented_bar_renders_proportions_and_handles_empty_safely() {
        let (fracs_empty, denom_empty) = compute_segment_fractions(&[], Some(0.0));
        assert!(fracs_empty.is_empty());
        assert_eq!(denom_empty, 0.0);

        let items = vec![
            SegmentedBarItem::new("A", 8.0),
            SegmentedBarItem::new("B", -5.0),
            SegmentedBarItem::new("C", 2.0),
        ];
        let (fracs, denom) = compute_segment_fractions(&items, None);
        assert!((denom - 10.0).abs() < 1e-4);
        assert!((fracs[0] - 0.8).abs() < 1e-4);
        assert_eq!(fracs[1], 0.0);
        assert!((fracs[2] - 0.2).abs() < 1e-4);

        let mut app = start_harness::<SegmentedBarHarness>();
        app.wait_for("text:Phone storage").unwrap();
        app.wait_for("text:Apps + games").unwrap();
        app.wait_for("text:6.0 GB").unwrap();
        app.wait_for("text:System").unwrap();
        // System has empty detail -> percentage (2 / 32 = 6.25% -> 6%)
        app.wait_for("text:6%").unwrap();
        app.wait_for("text:Empty drive").unwrap();
    }

    // -----------------------------------------------------------------------
    // 5. Sparkline tests: empty, single point, flat, rising, falling
    // -----------------------------------------------------------------------

    #[component]
    fn SparklineHarness() -> impl IntoElement {
        crate::init();
        view()
            .size_full()
            .p(px(tokens::SPACE_4))
            .flex_col()
            .gap(px(tokens::SPACE_3))
            .child(sparkline().values(Vec::new()))
            .child(sparkline().values(vec![42.0]))
            .child(sparkline().values(vec![10.0, 10.0, 10.0]))
            .child(sparkline().values(vec![10.0, 12.0, 11.0, 18.0]))
            .child(sparkline().values(vec![20.0, 15.0, 12.0]))
    }

    #[test]
    fn sparkline_handles_empty_single_flat_and_trends_without_panic() {
        let empty_svg = sparkline_svg_markup(&[], 72.0, 30.0, true, true);
        assert!(empty_svg.contains("<line"));
        let single_svg = sparkline_svg_markup(&[42.0], 72.0, 30.0, true, true);
        assert!(single_svg.contains("<circle"));
        let flat_svg = sparkline_svg_markup(&[5.0, 5.0, 5.0], 72.0, 30.0, true, true);
        assert!(flat_svg.contains("<polyline") && !flat_svg.contains("NaN"));
        let rise_svg = sparkline_svg_markup(&[1.0, 4.0, 9.0], 72.0, 30.0, true, true);
        assert!(rise_svg.contains("<polygon") && rise_svg.contains("<polyline"));

        let mut app = start_harness::<SparklineHarness>();
        app.wait_for("role:image[Sparkline empty]").unwrap();
        app.wait_for("role:image[Sparkline 1 points, flat]").unwrap();
        app.wait_for("role:image[Sparkline 3 points, flat]").unwrap();
        app.wait_for("role:image[Sparkline 4 points, up]").unwrap();
        app.wait_for("role:image[Sparkline 3 points, down]").unwrap();
    }

    // -----------------------------------------------------------------------
    // 6. RangeIndicatorBar tests: normal & degenerate domain bounds
    // -----------------------------------------------------------------------

    #[component]
    fn RangeIndicatorBarHarness() -> impl IntoElement {
        crate::init();
        view()
            .size_full()
            .p(px(tokens::SPACE_4))
            .flex_col()
            .gap(px(tokens::SPACE_3))
            .child(
                range_indicator_bar()
                    .domain_min(0.0)
                    .domain_max(40.0)
                    .min(12.0)
                    .max(28.0)
                    .current(Some(22.0))
                    .min_label("12°")
                    .max_label("28°"),
            )
            .child(
                range_indicator_bar()
                    .domain_min(20.0)
                    .domain_max(20.0)
                    .min(15.0)
                    .max(25.0)
                    .min_label("DegLow")
                    .max_label("DegHigh"),
            )
    }

    #[test]
    fn range_indicator_bar_computes_normal_and_degenerate_domains() {
        let (s, w, c) = compute_range_fractions(12.0, 28.0, 0.0, 40.0, Some(22.0));
        assert!((s - 0.30).abs() < 1e-4);
        assert!((w - 0.40).abs() < 1e-4);
        assert!((c.unwrap() - 0.55).abs() < 1e-4);

        // Degenerate domain (domain_max <= domain_min) safely returns zeros
        assert_eq!(
            compute_range_fractions(10.0, 20.0, 30.0, 10.0, Some(15.0)),
            (0.0, 0.0, None)
        );
        assert_eq!(
            compute_range_fractions(10.0, 20.0, 20.0, 20.0, Some(20.0)),
            (0.0, 0.0, None)
        );

        let mut app = start_harness::<RangeIndicatorBarHarness>();
        app.wait_for("text:12°").unwrap();
        app.wait_for("text:28°").unwrap();
        app.wait_for("text:DegLow").unwrap();
        app.wait_for("text:DegHigh").unwrap();
    }

    #[component]
    fn NonFiniteRulerHarness() -> impl IntoElement {
        crate::init();
        view()
            .size_full()
            .p(px(tokens::SPACE_4))
            .child(
                ruler_picker()
                    .label("NonFiniteScale")
                    .min(f32::NEG_INFINITY)
                    .max(f32::INFINITY)
                    .default_value(f32::NAN)
                    .unit("u"),
            )
    }

    #[test]
    fn ruler_picker_handles_non_finite_bounds_without_overflow() {
        let mut app = start_harness::<NonFiniteRulerHarness>();
        app.wait_for("text:NONFINITESCALE").unwrap();
        app.wait_for("text:0.0").unwrap();
    }
}
