//! Iconic Windows Phone 8.1 full-screen system experience curtains, camera vision
//! reticles, voice memo instrumentation, and messaging presence indicators:
//! - [`AlarmRingCurtain`]: High-priority full-screen Accent alarm curtain with
//!   top-hinged `Swivel` entrance/exit, shaking alarm bell, WP snooze duration
//!   cycler, and equal-width `2pt` snooze/dismiss buttons
//! - [`ResetGearOverlay`]: Classic WP8 system update / reset overlay with dual
//!   physically meshed counter-rotating vector gears, completion/error states,
//!   and determinate or indeterminate `4pt` Accent progress track
//! - [`BarcodeScannerViewfinder`]: Bing Vision style barcode/QR viewfinder with
//!   four `3pt` corner brackets, Accent scanning laser, torch toggle, and
//!   slide-up detected result card
//! - [`AudioWaveform`]: Symmetric horizontal Metro bar waveform with automatic
//!   safe resampling and playback progress highlighting
//! - [`VoiceRecorderHud`]: WP Voice Memo HUD combining live blinking `REC` badge,
//!   oversized Metro Light `tabular_nums` timer, embedded [`AudioWaveform`], and
//!   circular outlined transport controls
//! - [`TypingIndicator`]: Staggered 3-dot Metro typing pulse (`0ms` / `180ms` /
//!   `360ms`) suitable for embedding inside chat bubbles

use std::{f32::consts::PI, rc::Rc};

use nsh_core::{
    AccessibilityState, Checked, KeyEvent, PointerEvents,
    element::{ImageSrc, overlay},
    prelude::*,
};

use crate::{
    foundation::{
        feedback::{WpHaptic, WpSound, play_sound, trigger_haptic},
        icons::{IconName, icon},
        interaction::{bind_system_back, safe_bottom, safe_left, safe_right, safe_top},
        motion::{
            SlideDirection, WpPresence, loops_paused, play_motion, press_tilt, slide_in, slide_out,
            swivel_in, swivel_out, transition_colors, wp_perspective_stage,
        },
        typography::{FONT_DISPLAY, body, caption, reset_inherited, subtitle},
    },
    theme::scoped_theme,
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

fn default_snooze_options() -> Vec<u32> {
    vec![5, 10, 15, 30]
}

/// Sanitizes snooze duration options, discarding zero values and falling back to
/// `[5, 10, 15, 30]` (or `[fallback]` when non-zero) so cycling never panics.
fn sanitize_snooze_options(raw: &[u32], fallback: u32) -> Vec<u32> {
    let mut opts: Vec<u32> = raw.iter().copied().filter(|&m| m > 0).collect();
    if opts.is_empty() {
        if fallback > 0 {
            opts.push(fallback);
        } else {
            opts.extend_from_slice(&[5, 10, 15, 30]);
        }
    }
    opts
}

fn format_snooze_phrase(minutes: u32) -> String {
    let m = minutes.max(1);
    if m == 1 {
        "snooze for 1 minute".to_string()
    } else {
        format!("snooze for {m} minutes")
    }
}

/// Generates a crisp spur gear SVG path (`viewBox="0 0 100 100"`) using `currentColor`
/// and an even-odd center axle cutout for [`ResetGearOverlay`].
fn spur_gear_svg(teeth: u32, outer_r: f32, root_r: f32, hole_r: f32) -> String {
    let n = teeth.max(4) as usize;
    let cx = 50.0_f32;
    let cy = 50.0_f32;
    let step = (2.0 * PI) / n as f32;
    let mut d = String::with_capacity(n * 96 + 128);

    for i in 0..n {
        let base = i as f32 * step;
        let a0 = base;
        let a1 = base + step * 0.16;
        let a2 = base + step * 0.50;
        let a3 = base + step * 0.66;

        let pts = [
            (cx + root_r * a0.cos(), cy + root_r * a0.sin()),
            (cx + outer_r * a1.cos(), cy + outer_r * a1.sin()),
            (cx + outer_r * a2.cos(), cy + outer_r * a2.sin()),
            (cx + root_r * a3.cos(), cy + root_r * a3.sin()),
        ];

        for (j, (x, y)) in pts.into_iter().enumerate() {
            if i == 0 && j == 0 {
                d.push_str(&format!("M {x:.2} {y:.2} "));
            } else {
                d.push_str(&format!("L {x:.2} {y:.2} "));
            }
        }
    }
    d.push('Z');

    // Center axle hole via two semicircular arcs (even-odd fill rule).
    let hr = hole_r.clamp(4.0, root_r - 4.0);
    d.push_str(&format!(
        " M {:.2} {:.2} A {hr:.2} {hr:.2} 0 1 0 {:.2} {:.2} A {hr:.2} {hr:.2} 0 1 0 {:.2} {:.2} Z",
        cx + hr,
        cy,
        cx - hr,
        cy,
        cx + hr,
        cy
    ));

    format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 100 100"><path d="{d}" fill="currentColor" fill-rule="evenodd"/></svg>"#
    )
}

/// Safely resamples arbitrary amplitude `levels` into exactly `bar_count` bars
/// clamped to `[0.08, 1.0]`. Empty or non-finite inputs produce a smooth floor
/// without panicking.
fn resample_waveform_levels(levels: &[f32], bar_count: u32) -> Vec<f32> {
    let count = bar_count.clamp(1, 128) as usize;
    if levels.is_empty() {
        return (0..count)
            .map(|i| {
                let phase = (i as f32 / count.max(1) as f32) * PI * 3.0;
                0.14 + 0.06 * phase.sin().abs()
            })
            .collect();
    }

    let clean: Vec<f32> = levels
        .iter()
        .map(|&v| if v.is_finite() { v.clamp(0.0, 1.0) } else { 0.0 })
        .collect();

    if clean.len() == 1 {
        return vec![clean[0].max(0.08); count];
    }

    if clean.len() == count {
        return clean.into_iter().map(|v| v.max(0.08)).collect();
    }

    if clean.len() > count {
        // Downsample by bucket averaging to preserve transient peaks smoothly.
        let mut out = Vec::with_capacity(count);
        for i in 0..count {
            let start = (i * clean.len()) / count;
            let end = (((i + 1) * clean.len()) / count).max(start + 1).min(clean.len());
            let sum: f32 = clean[start..end].iter().sum();
            let avg = sum / (end - start) as f32;
            out.push(avg.clamp(0.08, 1.0));
        }
        out
    } else {
        // Upsample with linear interpolation.
        let last_idx = (clean.len() - 1) as f32;
        let denom = (count - 1).max(1) as f32;
        (0..count)
            .map(|i| {
                let pos = (i as f32 / denom) * last_idx;
                let lo = pos.floor() as usize;
                let hi = (lo + 1).min(clean.len() - 1);
                let frac = pos - lo as f32;
                let interp = clean[lo] * (1.0 - frac) + clean[hi] * frac;
                interp.clamp(0.08, 1.0)
            })
            .collect()
    }
}

/// Formats elapsed milliseconds into `(MM:SS, .d)` strings for [`VoiceRecorderHud`].
fn format_recorder_time(elapsed_ms: u32) -> (String, String) {
    let total_secs = elapsed_ms / 1000;
    let mins = total_secs / 60;
    let secs = total_secs % 60;
    let tenths = (elapsed_ms % 1000) / 100;
    (format!("{mins:02}:{secs:02}"), format!(".{tenths}"))
}

// ===========================================================================
// 1. AlarmRingCurtain
// ===========================================================================

/// Props of [`AlarmRingCurtain`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct AlarmRingCurtainProps {
    /// Controlled visibility state of the alarm curtain; write back in `onOpenChange`.
    #[prop(default)]
    pub open: Prop<Option<bool>>,
    /// Initial visibility state when uncontrolled (default `false`).
    #[prop(default)]
    pub default_open: Prop<bool>,
    /// Large Metro Light alarm clock readout (e.g. `"07:00"`).
    #[prop(default = "07:00".into())]
    pub time: Prop<SharedString>,
    /// Descriptive alarm label displayed beneath the time (e.g. `"Wake up"`).
    #[prop(default = "Wake up".into())]
    pub label: Prop<SharedString>,
    /// Optional synthesized Windows Phone ringtone played once when the curtain opens (default `None`).
    #[prop(default)]
    pub ringtone: Prop<Option<WpSound>>,
    /// Selectable snooze intervals in minutes (default `[5, 10, 15, 30]`).
    #[prop(default = default_snooze_options())]
    pub snooze_options: Prop<Vec<u32>>,
    /// Default selected snooze duration in minutes (default `10`).
    #[prop(default = 10)]
    pub default_snooze_minutes: Prop<u32>,
    /// Button text for dismissing the ringing alarm (default `"dismiss"`).
    #[prop(default = "dismiss".into())]
    pub dismiss_label: Prop<SharedString>,
    /// Button text for snoozing the ringing alarm (default `"snooze"`).
    #[prop(default = "snooze".into())]
    pub snooze_label: Prop<SharedString>,
    /// Optional Tailwind class string applied to the full-screen curtain container.
    #[prop(default)]
    pub class: Prop<SharedString>,
}

/// Events emitted by [`AlarmRingCurtain`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum AlarmRingCurtainEvent {
    /// Emitted whenever the alarm curtain requests opening or closing.
    #[args(open)]
    OpenChange(bool),
    /// Emitted when the user dismisses the alarm via the dismiss button or `Escape`.
    Dismiss,
    /// Emitted when the user snoozes the alarm, carrying the selected snooze duration in minutes.
    #[args(minutes)]
    Snooze(u32),
    /// Emitted when the user cycles to a different snooze interval in minutes.
    #[args(minutes)]
    SnoozeMinutesChange(u32),
}

/// Full-screen Windows Phone 8.1 ringing alarm curtain layered above the lock
/// screen with top-hinged [`swivel_in`] / [`swivel_out`] transitions, an animated
/// shaking bell glyph, an interactive WP snooze duration cycler, and equal-width
/// `2pt` snooze/dismiss action buttons.
#[component]
pub fn AlarmRingCurtain(
    props: AlarmRingCurtainProps,
    cx: Scope<AlarmRingCurtainEvent>,
) -> impl IntoElement {
    let t = scoped_theme();
    let own_open = signal(props.default_open.get_untracked());
    let is_open = computed(move || props.open.get().unwrap_or_else(|| own_open.get()));

    let initial_opts = sanitize_snooze_options(
        &props.snooze_options.get_untracked(),
        props.default_snooze_minutes.get_untracked(),
    );
    let initial_mins = {
        let def = props.default_snooze_minutes.get_untracked();
        if initial_opts.contains(&def) {
            def
        } else {
            initial_opts[0]
        }
    };
    let snooze_minutes = signal(initial_mins);

    let presence = WpPresence::new(move || is_open.get(), 350.0, tokens::DURATION_NORMAL);

    // Optionally play ringtone once per open edge.
    let was_open = stored(false);
    effect(move || {
        let now_open = is_open.get();
        let prev = was_open.replace(now_open);
        if now_open && !prev
            && let Some(tone) = props.ringtone.get_untracked()
        {
            play_sound(tone);
        }
    });

    let close_curtain = Rc::new(move || {
        if props.open.get_untracked().is_none() {
            own_open.set(false);
        }
        cx.emit(AlarmRingCurtainEvent::OpenChange(false));
    });

    let do_dismiss = {
        let close = close_curtain.clone();
        Rc::new(move || {
            if presence.closing.get_untracked() {
                return;
            }
            play_sound(WpSound::Tap);
            trigger_haptic(WpHaptic::Medium);
            cx.emit(AlarmRingCurtainEvent::Dismiss);
            close();
        })
    };

    let do_snooze = {
        let close = close_curtain.clone();
        Rc::new(move || {
            if presence.closing.get_untracked() {
                return;
            }
            let mins = snooze_minutes.get_untracked().max(1);
            play_sound(WpSound::Tap);
            trigger_haptic(WpHaptic::Selection);
            cx.emit(AlarmRingCurtainEvent::Snooze(mins));
            close();
        })
    };

    let cycle_snooze = Rc::new(move |delta: isize| {
        if presence.closing.get_untracked() {
            return;
        }
        let raw_opts = props.snooze_options.get_untracked();
        let opts = sanitize_snooze_options(&raw_opts, props.default_snooze_minutes.get_untracked());
        let cur = snooze_minutes.get_untracked();
        let cur_idx = opts.iter().position(|&m| m == cur).unwrap_or(0) as isize;
        let next_idx = (cur_idx + delta).rem_euclid(opts.len() as isize) as usize;
        let next_mins = opts[next_idx];
        snooze_minutes.set(next_mins);
        play_sound(WpSound::Tap);
        trigger_haptic(WpHaptic::Selection);
        cx.emit(AlarmRingCurtainEvent::SnoozeMinutesChange(next_mins));
    });

    let dismiss_back = do_dismiss.clone();
    bind_system_back(
        move || is_open.get_untracked() && !presence.closing.get_untracked(),
        move || dismiss_back(),
    );

    when(
        move || presence.mounted.get(),
        move || {
            // Per-mount Motion handles so closing & reopening never stalls at Opacity=0.
            let curtain_motion = motion();
            play_motion(&curtain_motion, swivel_in());
            let was_closing = stored(false);
            effect(move || {
                let closing = presence.closing.get();
                let prev = was_closing.replace(closing);
                if closing && !prev {
                    play_motion(&curtain_motion, swivel_out());
                } else if !closing && prev {
                    curtain_motion.reset();
                    play_motion(&curtain_motion, swivel_in());
                }
            });

            let shake_motion = motion();
            let should_shake = computed(move || {
                !presence.closing.get() && !loops_paused() && !reduce_motion()
            });
            effect(move || {
                if should_shake.get() {
                    let _ = shake_motion.play(
                        MotionSpec::new(
                            KeyframeTiming::new(1100.0)
                                .easing(Easing::EaseInOut)
                                .infinite(),
                        )
                        .values(
                            MotionChannel::Rotate,
                            [0.0, -14.0, 14.0, -14.0, 14.0, 0.0, 0.0, 0.0, 0.0, 0.0],
                        ),
                    );
                } else {
                    shake_motion.reset();
                }
            });

            let dismiss_cancel = do_dismiss.clone();
            let dismiss_key = do_dismiss.clone();
            let dismiss_btn_cb = do_dismiss.clone();
            let snooze_btn_cb = do_snooze.clone();
            let cycle_prev = cycle_snooze.clone();
            let cycle_next_bar = cycle_snooze.clone();
            let cycle_next_btn = cycle_snooze.clone();

            overlay()
                .absolute()
                .inset_0()
                .z_index(90)
                .pointer_events(move || presence.pointer_events())
                .on_cancel(move || dismiss_cancel())
                .child(
                    wp_perspective_stage(reset_inherited(view()))
                        .size_full()
                        .pointer_events(move || presence.pointer_events())
                        .bind_opacity(&presence.progress)
                        .child(
                            view()
                                .role(AccessibilityRole::AlertDialog)
                                .label(move || format!("Alarm ringing: {}", props.label.get()))
                                .focusable(true)
                                .size_full()
                                .pointer_events(move || presence.pointer_events())
                                .bind_motion(&curtain_motion)
                                .bg(move || t.accent())
                                .text_color(move || t.on_accent())
                                .pt(move || safe_top(28.0))
                                .pb(move || safe_bottom(24.0))
                                .pl(move || safe_left(tokens::SPACE_6))
                                .pr(move || safe_right(tokens::SPACE_6))
                                .flex_col()
                                .app_class(optional_class(props.class))
                                .on_key_down(move |ev: &KeyEvent| {
                                    if ev.key.as_str() == "Escape" {
                                        dismiss_key();
                                    }
                                })
                                // Top WP alarm header + oversized Light clock + label
                                .child(
                                    view()
                                        .flex_col()
                                        .gap(px(4.0))
                                        .child(
                                            caption(text("ALARM"))
                                                .font_weight(FontWeight::SEMIBOLD)
                                                .text_color(move || t.on_accent().opacity(0.9)),
                                        )
                                        .child(
                                            text(props.time)
                                                .font_family(FONT_DISPLAY)
                                                .font_weight(FontWeight::LIGHT)
                                                .text_size(px(76.0))
                                                .line_height(px(80.0))
                                                .tabular_nums()
                                                .text_color(move || t.on_accent()),
                                        )
                                        .child(
                                            text(props.label)
                                                .font_family(FONT_DISPLAY)
                                                .font_weight(FontWeight::LIGHT)
                                                .text_size(px(28.0))
                                                .line_height(px(34.0))
                                                .text_color(move || t.on_accent().opacity(0.95)),
                                        ),
                                )
                                // Centered shaking alarm bell
                                .child(
                                    view()
                                        .flex_1()
                                        .min_h(px(84.0))
                                        .items_center()
                                        .justify_center()
                                        .child(
                                            view()
                                                .w(px(96.0))
                                                .h(px(96.0))
                                                .rounded_full()
                                                .border(px(tokens::BORDER))
                                                .border_color(move || t.on_accent().opacity(0.35))
                                                .items_center()
                                                .justify_center()
                                                .bind_motion(&shake_motion)
                                                .child(
                                                    icon(IconName::Bell)
                                                        .size(px(52.0))
                                                        .text_color(move || t.on_accent()),
                                                ),
                                        ),
                                )
                                // WP snooze duration cycler bar
                                .child(
                                    view()
                                        .mb(px(14.0))
                                        .border(px(tokens::BORDER))
                                        .border_color(move || t.on_accent().opacity(0.75))
                                        .flex_row()
                                        .items_center()
                                        .justify_between()
                                        .min_h(px(46.0))
                                        .child(
                                            transition_colors(view())
                                                .role(AccessibilityRole::Button)
                                                .label("Previous snooze duration")
                                                .focusable(true)
                                                .cursor_pointer()
                                                .w(px(44.0))
                                                .h(px(44.0))
                                                .items_center()
                                                .justify_center()
                                                .hover(move |s| {
                                                    s.bg(move || t.on_accent().opacity(0.16))
                                                })
                                                .on_press(move || cycle_prev(-1))
                                                .child(
                                                    icon(IconName::ChevronLeft)
                                                        .size(px(18.0))
                                                        .text_color(move || t.on_accent()),
                                                ),
                                        )
                                        .child(
                                            transition_colors(view())
                                                .role(AccessibilityRole::Button)
                                                .label(move || {
                                                    format_snooze_phrase(snooze_minutes.get())
                                                })
                                                .focusable(true)
                                                .cursor_pointer()
                                                .flex_1()
                                                .min_h(px(44.0))
                                                .px(px(tokens::SPACE_2))
                                                .items_center()
                                                .justify_center()
                                                .hover(move |s| {
                                                    s.bg(move || t.on_accent().opacity(0.12))
                                                })
                                                .on_press(move || cycle_next_bar(1))
                                                .child(
                                                    subtitle(text(move || {
                                                        format_snooze_phrase(snooze_minutes.get())
                                                    }))
                                                    .tabular_nums()
                                                    .text_color(move || t.on_accent()),
                                                ),
                                        )
                                        .child(
                                            transition_colors(view())
                                                .role(AccessibilityRole::Button)
                                                .label("Next snooze duration")
                                                .focusable(true)
                                                .cursor_pointer()
                                                .w(px(44.0))
                                                .h(px(44.0))
                                                .items_center()
                                                .justify_center()
                                                .hover(move |s| {
                                                    s.bg(move || t.on_accent().opacity(0.16))
                                                })
                                                .on_press(move || cycle_next_btn(1))
                                                .child(
                                                    icon(IconName::ChevronRight)
                                                        .size(px(18.0))
                                                        .text_color(move || t.on_accent()),
                                                ),
                                        ),
                                )
                                // Bottom equal-width 2pt WP buttons: snooze & dismiss
                                .child(
                                    view()
                                        .flex_row()
                                        .gap(px(12.0))
                                        .child(
                                            transition_colors(view())
                                                .role(AccessibilityRole::Button)
                                                .label(props.snooze_label)
                                                .focusable(true)
                                                .cursor_pointer()
                                                .flex_1()
                                                .min_h(px(56.0))
                                                .px(px(tokens::SPACE_3))
                                                .border(px(tokens::BORDER))
                                                .border_color(move || t.on_accent())
                                                .items_center()
                                                .justify_center()
                                                .hover(move |s| {
                                                    s.bg(move || t.on_accent().opacity(0.16))
                                                })
                                                .active(|s| press_tilt(s, || false))
                                                .on_press(move || snooze_btn_cb())
                                                .child(
                                                    text(props.snooze_label)
                                                        .font_family(FONT_DISPLAY)
                                                        .font_weight(FontWeight::LIGHT)
                                                        .text_size(px(22.0))
                                                        .text_color(move || t.on_accent()),
                                                ),
                                        )
                                        .child(
                                            transition_colors(view())
                                                .role(AccessibilityRole::Button)
                                                .label(props.dismiss_label)
                                                .focusable(true)
                                                .cursor_pointer()
                                                .flex_1()
                                                .min_h(px(56.0))
                                                .px(px(tokens::SPACE_3))
                                                .border(px(tokens::BORDER))
                                                .border_color(move || t.on_accent())
                                                .bg(move || t.on_accent())
                                                .items_center()
                                                .justify_center()
                                                .hover(move |s| {
                                                    s.bg(move || t.on_accent().opacity(0.88))
                                                })
                                                .active(|s| press_tilt(s, || false))
                                                .on_press(move || dismiss_btn_cb())
                                                .child(
                                                    text(props.dismiss_label)
                                                        .font_family(FONT_DISPLAY)
                                                        .font_weight(FontWeight::SEMIBOLD)
                                                        .text_size(px(20.0))
                                                        .text_color(move || t.accent()),
                                                ),
                                        ),
                                ),
                        ),
                )
        },
    )
}

// ===========================================================================
// 2. ResetGearOverlay
// ===========================================================================

/// Operational status displayed by [`ResetGearOverlay`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, PropEnum)]
#[non_exhaustive]
pub enum ResetGearState {
    /// System update or reset in progress with dual counter-rotating gears (default).
    #[default]
    Spinning,
    /// Update or reset completed successfully, showing a confirmation checkmark.
    Completed,
    /// Update or reset encountered a failure, showing a high-contrast danger alert glyph.
    Error,
}

/// Props of [`ResetGearOverlay`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ResetGearOverlayProps {
    /// Controlled open state of the overlay; write back in `onOpenChange`.
    #[prop(default)]
    pub open: Prop<Option<bool>>,
    /// Initial open state when uncontrolled (default `false`).
    #[prop(default)]
    pub default_open: Prop<bool>,
    /// Current lifecycle state of the system update/reset animation (default [`ResetGearState::Spinning`]).
    #[prop(default)]
    pub state: Prop<ResetGearState>,
    /// Optional completion percentage (`0.0..=100.0`); `None` renders an indeterminate WP pulse bar.
    #[prop(default)]
    pub progress: Prop<Option<f32>>,
    /// Optional Metro Light heading displayed beneath the gear emblem.
    #[prop(default)]
    pub title: Prop<SharedString>,
    /// Optional status subtitle displayed below the progress bar (e.g. `"Migrating your data..."`).
    #[prop(default)]
    pub subtitle: Prop<SharedString>,
    /// Allows tapping or pressing Escape to dismiss the overlay for interactive demos (default `false`).
    #[prop(default)]
    pub dismissible: Prop<bool>,
    /// Optional Tailwind class string applied to the full-screen overlay surface.
    #[prop(default)]
    pub class: Prop<SharedString>,
}

/// Events emitted by [`ResetGearOverlay`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ResetGearOverlayEvent {
    /// Emitted when a dismissible overlay requests changing its `open` state.
    #[args(open)]
    OpenChange(bool),
}

/// Classic Windows Phone 8 system update / factory reset full-screen overlay
/// featuring dual physically meshed counter-rotating vector gears, `Completed`
/// and `Error` status emblems, and a `4pt` WP Accent progress bar.
#[component]
pub fn ResetGearOverlay(
    props: ResetGearOverlayProps,
    cx: Scope<ResetGearOverlayEvent>,
) -> impl IntoElement {
    let t = scoped_theme();
    let own_open = signal(props.default_open.get_untracked());
    let is_open = computed(move || props.open.get().unwrap_or_else(|| own_open.get()));

    let presence = WpPresence::with_default(move || is_open.get());

    let try_dismiss = Rc::new(move || {
        if presence.closing.get_untracked() || !props.dismissible.get_untracked() {
            return;
        }
        play_sound(WpSound::Tap);
        if props.open.get_untracked().is_none() {
            own_open.set(false);
        }
        cx.emit(ResetGearOverlayEvent::OpenChange(false));
    });

    let dismiss_back = try_dismiss.clone();
    bind_system_back(
        move || {
            is_open.get_untracked()
                && !presence.closing.get_untracked()
                && props.dismissible.get_untracked()
        },
        move || dismiss_back(),
    );

    let big_gear_svg = spur_gear_svg(12, 46.0, 35.0, 14.0);
    let small_gear_svg = spur_gear_svg(8, 46.0, 33.0, 14.0);

    when(
        move || presence.mounted.get(),
        move || {
            // Per-mount Motion handles so reopening never locks at Opacity=0.
            let overlay_motion = motion();
            let was_closing = stored(false);
            effect(move || {
                let closing = presence.closing.get();
                let prev = was_closing.replace(closing);
                if closing && !prev {
                    play_motion(
                        &overlay_motion,
                        MotionSpec::new(
                            KeyframeTiming::new(tokens::DURATION_FAST)
                                .easing(crate::foundation::motion::wp_ease_in()),
                        )
                        .values(MotionChannel::Opacity, [1.0, 0.0])
                        .values(MotionChannel::Scale, [1.0, 0.97]),
                    );
                } else if !closing && prev {
                    overlay_motion.reset();
                }
            });

            let big_gear_motion = motion();
            let small_gear_motion = motion();
            let gears_running = computed(move || {
                props.state.get() == ResetGearState::Spinning
                    && !presence.closing.get()
                    && !loops_paused()
                    && !reduce_motion()
            });
            effect(move || {
                if gears_running.get() {
                    let _ = big_gear_motion.play(
                        MotionSpec::new(
                            KeyframeTiming::new(3600.0)
                                .easing(Easing::Linear)
                                .infinite(),
                        )
                        .values(MotionChannel::Rotate, [0.0, 360.0]),
                    );
                    let _ = small_gear_motion.play(
                        MotionSpec::new(
                            KeyframeTiming::new(2400.0)
                                .easing(Easing::Linear)
                                .infinite(),
                        )
                        .values(MotionChannel::Rotate, [0.0, -360.0]),
                    );
                } else {
                    big_gear_motion.reset();
                    small_gear_motion.reset();
                }
            });

            let finite_progress =
                computed(move || props.progress.get().filter(|v| v.is_finite()));

            let pulse_motion = motion();
            let pulse_running = computed(move || {
                props.state.get() == ResetGearState::Spinning
                    && finite_progress.get().is_none()
                    && !presence.closing.get()
                    && !loops_paused()
                    && !reduce_motion()
            });
            effect(move || {
                if pulse_running.get() {
                    let _ = pulse_motion.play(
                        MotionSpec::new(
                            KeyframeTiming::new(1500.0)
                                .easing(Easing::EaseInOut)
                                .infinite(),
                        )
                        .values(MotionChannel::TranslateX, [-64.0, 240.0])
                        .values(MotionChannel::Opacity, [0.35, 1.0, 0.35]),
                    );
                } else {
                    pulse_motion.reset();
                }
            });

            let big_svg = big_gear_svg.clone();
            let small_svg = small_gear_svg.clone();
            let dismiss_press = try_dismiss.clone();
            let dismiss_cancel = try_dismiss.clone();
            let dismiss_key = try_dismiss.clone();

            overlay()
                .absolute()
                .inset_0()
                .z_index(100)
                .pointer_events(move || presence.pointer_events())
                .on_cancel(move || dismiss_cancel())
                .child(
                    reset_inherited(view())
                        .size_full()
                        .pointer_events(move || presence.pointer_events())
                        .bind_opacity(&presence.progress)
                        .child(
                            view()
                                .role(AccessibilityRole::Region)
                                .label(move || match props.state.get() {
                                    ResetGearState::Spinning => "System update in progress",
                                    ResetGearState::Completed => "System update completed",
                                    ResetGearState::Error => "System update failed",
                                })
                                .focusable(move || props.dismissible.get())
                                .style_when(move || props.dismissible.get(), |s| s.cursor_pointer())
                                .size_full()
                                .pointer_events(move || presence.pointer_events())
                                .bind_motion(&overlay_motion)
                                .bg(move || t.background())
                                .text_color(move || t.foreground())
                                .px(px(tokens::SPACE_6))
                                .pt(move || safe_top(tokens::SPACE_6))
                                .pb(move || safe_bottom(tokens::SPACE_6))
                                .flex_col()
                                .items_center()
                                .justify_center()
                                .gap(px(tokens::SPACE_6))
                                .app_class(optional_class(props.class))
                                .on_press(move || dismiss_press())
                                .on_key_down(move |ev: &KeyEvent| {
                                    if matches!(ev.key.as_str(), "Escape" | "Enter" | " ") {
                                        dismiss_key();
                                    }
                                })
                        // Center emblem: Spinning dual gears / Completed check / Error warning
                        .child(
                            view()
                                .relative()
                                .w(px(136.0))
                                .h(px(120.0))
                                .items_center()
                                .justify_center()
                                // Dual meshing gears visible in Spinning state
                                .child(
                                    view()
                                        .absolute()
                                        .inset_0()
                                        .style_when(
                                            move || props.state.get() != ResetGearState::Spinning,
                                            |s| s.hidden(),
                                        )
                                        .child(
                                            view()
                                                .absolute()
                                                .left(px(4.0))
                                                .top(px(4.0))
                                                .w(px(86.0))
                                                .h(px(86.0))
                                                .bind_motion(&big_gear_motion)
                                                .child(
                                                    svg(ImageSrc::svg_markup(&big_svg))
                                                        .size_full()
                                                        .text_color(move || t.foreground())
                                                        .accessibility_elements_hidden(true),
                                                ),
                                        )
                                        .child(
                                            view()
                                                .absolute()
                                                .left(px(64.5))
                                                .top(px(52.0))
                                                .w(px(58.0))
                                                .h(px(58.0))
                                                .bind_motion(&small_gear_motion)
                                                .child(
                                                    svg(ImageSrc::svg_markup(&small_svg))
                                                        .size_full()
                                                        .text_color(move || {
                                                            t.foreground().opacity(0.85)
                                                        })
                                                        .accessibility_elements_hidden(true),
                                                ),
                                        ),
                                )
                                // Completed emblem
                                .child(when(
                                    move || props.state.get() == ResetGearState::Completed,
                                    move || {
                                        view()
                                            .w(px(84.0))
                                            .h(px(84.0))
                                            .rounded_full()
                                            .border(px(3.0))
                                            .border_color(move || t.accent())
                                            .items_center()
                                            .justify_center()
                                            .child(
                                                icon(IconName::Check)
                                                    .size(px(42.0))
                                                    .text_color(move || t.accent()),
                                            )
                                    },
                                ))
                                // Error emblem
                                .child(when(
                                    move || props.state.get() == ResetGearState::Error,
                                    move || {
                                        view()
                                            .w(px(84.0))
                                            .h(px(84.0))
                                            .rounded_full()
                                            .border(px(3.0))
                                            .border_color(move || t.danger())
                                            .items_center()
                                            .justify_center()
                                            .child(
                                                icon(IconName::WarningCircle)
                                                    .size(px(44.0))
                                                    .text_color(move || t.danger()),
                                            )
                                    },
                                )),
                        )
                        // Optional Metro Light title
                        .child(dynamic(move || {
                            let ttl = props.title.get();
                            if ttl.is_empty() {
                                None
                            } else {
                                Some(
                                    text(ttl)
                                        .font_family(FONT_DISPLAY)
                                        .font_weight(FontWeight::LIGHT)
                                        .text_size(px(28.0))
                                        .line_height(px(34.0))
                                        .text_color(move || t.foreground())
                                        .into_element(),
                                )
                            }
                        }))
                        // Classic 4pt WP Accent progress track
                        .child(
                            view()
                                .accessible(true)
                                .role(AccessibilityRole::Progressbar)
                                .label(move || match finite_progress.get() {
                                    Some(p) => {
                                        format!("{}%", p.clamp(0.0, 100.0).round() as u32)
                                    }
                                    None => "Working".to_string(),
                                })
                                .relative()
                                .w(px(240.0))
                                .h(px(4.0))
                                .overflow_hidden()
                                .bg(move || t.foreground().opacity(0.20))
                                // Determinate bar or completed/error full bar
                                .child(dynamic(move || {
                                    let st = props.state.get();
                                    let pct_opt = finite_progress.get();
                                    if let Some(p) = pct_opt {
                                        let frac = (p / 100.0).clamp(0.0, 1.0);
                                        Some(
                                            view()
                                                .absolute()
                                                .top_0()
                                                .bottom_0()
                                                .left_0()
                                                .w(relative(frac))
                                                .bg(move || {
                                                    if st == ResetGearState::Error {
                                                        t.danger()
                                                    } else {
                                                        t.accent()
                                                    }
                                                })
                                                .into_element(),
                                        )
                                    } else if st == ResetGearState::Completed {
                                        Some(
                                            view()
                                                .absolute()
                                                .inset_0()
                                                .bg(move || t.accent())
                                                .into_element(),
                                        )
                                    } else if st == ResetGearState::Error {
                                        Some(
                                            view()
                                                .absolute()
                                                .inset_0()
                                                .bg(move || t.danger())
                                                .into_element(),
                                        )
                                    } else {
                                        None
                                    }
                                }))
                                // Indeterminate pulse bar when Spinning with progress == None
                                .child(
                                    view()
                                        .absolute()
                                        .top_0()
                                        .bottom_0()
                                        .left_0()
                                        .w(px(64.0))
                                        .bg(move || t.accent())
                                        .style_when(
                                            move || {
                                                props.state.get() != ResetGearState::Spinning
                                                    || finite_progress.get().is_some()
                                            },
                                            |s| s.hidden(),
                                        )
                                        .bind_motion(&pulse_motion),
                                ),
                        )
                        // Optional status subtitle
                        .child(dynamic(move || {
                            let sub = props.subtitle.get();
                            if sub.is_empty() {
                                None
                            } else {
                                Some(
                                    subtitle(text(sub))
                                        .text_color(move || t.subtle())
                                        .into_element(),
                                )
                            }
                        })),
                        ),
                )
        },
    )
}

// ===========================================================================
// 3. BarcodeScannerViewfinder
// ===========================================================================

/// Scanning lifecycle state of [`BarcodeScannerViewfinder`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, PropEnum)]
#[non_exhaustive]
pub enum BarcodeScanStatus {
    /// Active barcode/QR scanning with animated Accent laser line (default).
    #[default]
    Scanning,
    /// A barcode or QR payload has been detected and the result card is displayed.
    Detected,
    /// Scanning is paused and the laser sweep is halted.
    Paused,
    /// Camera or decoding encountered an error state.
    Error,
}

/// Props of [`BarcodeScannerViewfinder`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct BarcodeScannerViewfinderProps {
    /// Current barcode scanning status (default [`BarcodeScanStatus::Scanning`]).
    #[prop(default)]
    pub status: Prop<BarcodeScanStatus>,
    /// Top viewfinder header title (default `"bing vision"`).
    #[prop(default = "bing vision".into())]
    pub title: Prop<SharedString>,
    /// Bottom alignment or status hint text (default `"align code inside the frame"`).
    #[prop(default = "align code inside the frame".into())]
    pub hint: Prop<SharedString>,
    /// Heading shown on the detected result card (e.g. `"web link"`, `"QR code"`).
    #[prop(default)]
    pub result_title: Prop<SharedString>,
    /// Decoded barcode or QR value displayed inside the slide-up result card.
    #[prop(default)]
    pub result_value: Prop<SharedString>,
    /// Primary action button text on the detected result card (default `"open"`).
    #[prop(default = "open".into())]
    pub result_action_label: Prop<SharedString>,
    /// Viewfinder height in points (default `340.0`).
    #[prop(default = 340.0)]
    pub height: Prop<f32>,
    /// Displays the top-right flashlight/torch toggle button when `true` (default `true`).
    #[prop(default = true)]
    pub show_torch: Prop<bool>,
    /// Controlled flashlight state (`None` manages toggle state internally).
    #[prop(default)]
    pub torch_on: Prop<Option<bool>>,
    /// Optional Tailwind class string applied to the viewfinder root container.
    #[prop(default)]
    pub class: Prop<SharedString>,
}

/// Events emitted by [`BarcodeScannerViewfinder`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum BarcodeScannerEvent {
    /// Emitted when the user toggles the viewfinder flashlight/torch.
    #[args(on)]
    TorchChange(bool),
    /// Emitted when the user triggers the primary action on a detected code result.
    #[args(value)]
    ResultAction(SharedString),
    /// Emitted when the user dismisses the detected result card.
    DismissResult,
    /// Emitted when the user requests scanning again from the result card.
    Rescan,
}

/// Bing Vision style Windows Phone 8.1 barcode and QR scanner viewfinder with
/// four `3pt` L-shaped corner brackets, a motion-gated Accent scanning laser,
/// an optional flashlight toggle, and a slide-up high-contrast result card.
#[component]
pub fn BarcodeScannerViewfinder(
    props: BarcodeScannerViewfinderProps,
    cx: Scope<BarcodeScannerEvent>,
) -> impl IntoElement {
    let t = scoped_theme();
    let own_torch = signal(false);
    let is_torch_on = computed(move || props.torch_on.get().unwrap_or_else(|| own_torch.get()));

    let has_result = computed(move || {
        props.status.get() == BarcodeScanStatus::Detected || !props.result_value.get().is_empty()
    });
    let result_presence = WpPresence::with_default(move || has_result.get());

    let viewfinder_h = move || props.height.get().max(220.0);
    let reticle_size = move || (viewfinder_h() * 0.50).clamp(112.0, 216.0);

    let laser_motion = motion();
    let laser_running = computed(move || {
        props.status.get() == BarcodeScanStatus::Scanning
            && !has_result.get()
            && !loops_paused()
            && !reduce_motion()
    });
    effect(move || {
        if laser_running.get() {
            let travel = (reticle_size() - 28.0).max(40.0);
            let _ = laser_motion.play(
                MotionSpec::new(
                    KeyframeTiming::new(2200.0)
                        .easing(Easing::EaseInOut)
                        .infinite(),
                )
                .values(MotionChannel::TranslateY, [0.0, travel, 0.0]),
            );
        } else {
            laser_motion.reset();
        }
    });

    let bracket_color = move || match props.status.get() {
        BarcodeScanStatus::Error => t.danger(),
        BarcodeScanStatus::Detected => t.accent(),
        _ => t.foreground(),
    };

    view()
        .relative()
        .w_full()
        .h(move || px(viewfinder_h()))
        .overflow_hidden()
        .bg(move || t.background())
        .text_color(move || t.foreground())
        .border(px(tokens::HAIRLINE))
        .border_color(move || t.border())
        .flex_col()
        .justify_between()
        .app_class(optional_class(props.class))
        // Subtle ambient camera framing wash
        .child(
            view()
                .absolute()
                .inset_0()
                .bg(move || t.chrome().opacity(0.45))
                .pointer_events(PointerEvents::None),
        )
        // Top header bar: title + optional torch button
        .child(
            view()
                .relative()
                .w_full()
                .px(px(tokens::SPACE_4))
                .pt(px(tokens::SPACE_3))
                .pb(px(tokens::SPACE_2))
                .flex_row()
                .items_center()
                .justify_between()
                .child(
                    text(props.title)
                        .font_family(FONT_DISPLAY)
                        .font_weight(FontWeight::LIGHT)
                        .text_size(px(22.0))
                        .line_height(px(26.0))
                        .text_color(move || t.foreground()),
                )
                .child(when(props.show_torch, move || {
                    transition_colors(view())
                        .role(AccessibilityRole::Button)
                        .label("Toggle flashlight")
                        .focusable(true)
                        .cursor_pointer()
                        .w(px(38.0))
                        .h(px(38.0))
                        .rounded_full()
                        .border(px(tokens::BORDER))
                        .border_color(move || {
                            if is_torch_on.get() {
                                t.accent()
                            } else {
                                t.foreground().opacity(0.85)
                            }
                        })
                        .bg(move || {
                            if is_torch_on.get() {
                                t.accent()
                            } else {
                                AdaptiveColor::TRANSPARENT
                            }
                        })
                        .items_center()
                        .justify_center()
                        .accessibility_state(move || AccessibilityState {
                            checked: Some(if is_torch_on.get() {
                                Checked::True
                            } else {
                                Checked::False
                            }),
                            ..AccessibilityState::default()
                        })
                        .hover(move |s| {
                            s.bg(move || {
                                if is_torch_on.get() {
                                    t.accent_light()
                                } else {
                                    t.foreground().opacity(0.14)
                                }
                            })
                        })
                        .active(|s| press_tilt(s, || false))
                        .on_press(move || {
                            let next = !is_torch_on.get_untracked();
                            if props.torch_on.get_untracked().is_none() {
                                own_torch.set(next);
                            }
                            play_sound(WpSound::Tap);
                            trigger_haptic(WpHaptic::Selection);
                            cx.emit(BarcodeScannerEvent::TorchChange(next));
                        })
                        .child(dynamic(move || {
                            let ic = if is_torch_on.get() {
                                IconName::CameraFlash
                            } else {
                                IconName::CameraFlashOff
                            };
                            icon(ic)
                                .size(px(18.0))
                                .text_color(move || {
                                    if is_torch_on.get() {
                                        t.on_accent()
                                    } else {
                                        t.foreground()
                                    }
                                })
                                .into_element()
                        }))
                })),
        )
        // Center viewfinder reticle with 4 x 3pt L-shaped corner brackets + Accent laser
        .child(
            view()
                .relative()
                .flex_1()
                .items_center()
                .justify_center()
                .pointer_events(PointerEvents::None)
                .opacity(move || if has_result.get() { 0.30_f32 } else { 1.0_f32 })
                .child(
                    view()
                        .relative()
                        .w(move || px(reticle_size()))
                        .h(move || px(reticle_size()))
                        // Top-left L bracket
                        .child(
                            view()
                                .absolute()
                                .left_0()
                                .top_0()
                                .w(px(28.0))
                                .h(px(28.0))
                                .border_l(px(3.0))
                                .border_t(px(3.0))
                                .border_color(bracket_color),
                        )
                        // Top-right L bracket
                        .child(
                            view()
                                .absolute()
                                .right_0()
                                .top_0()
                                .w(px(28.0))
                                .h(px(28.0))
                                .border_r(px(3.0))
                                .border_t(px(3.0))
                                .border_color(bracket_color),
                        )
                        // Bottom-left L bracket
                        .child(
                            view()
                                .absolute()
                                .left_0()
                                .bottom_0()
                                .w(px(28.0))
                                .h(px(28.0))
                                .border_l(px(3.0))
                                .border_b(px(3.0))
                                .border_color(bracket_color),
                        )
                        // Bottom-right L bracket
                        .child(
                            view()
                                .absolute()
                                .right_0()
                                .bottom_0()
                                .w(px(28.0))
                                .h(px(28.0))
                                .border_r(px(3.0))
                                .border_b(px(3.0))
                                .border_color(bracket_color),
                        )
                        // Accent scanning laser line
                        .child(
                            view()
                                .absolute()
                                .left(px(12.0))
                                .right(px(12.0))
                                .top(px(14.0))
                                .h(px(2.0))
                                .bg(move || t.accent())
                                .style_when(
                                    move || {
                                        props.status.get() != BarcodeScanStatus::Scanning
                                            || has_result.get()
                                    },
                                    |s| s.hidden(),
                                )
                                .bind_motion(&laser_motion),
                        ),
                ),
        )
        // Bottom hint strip (hidden while result card is shown)
        .child(
            view()
                .relative()
                .w_full()
                .px(px(tokens::SPACE_4))
                .pb(px(tokens::SPACE_3))
                .style_when(move || has_result.get(), |s| s.hidden())
                .child(
                    view()
                        .w_full()
                        .px(px(tokens::SPACE_3))
                        .py(px(tokens::SPACE_2))
                        .items_center()
                        .justify_center()
                        .style_when(
                            move || props.status.get() == BarcodeScanStatus::Error,
                            move |s| {
                                s.bg(move || t.surface())
                                    .border_l(px(4.0))
                                    .border_color(move || t.danger())
                                    .items_start()
                            },
                        )
                        .child(
                            caption(text(props.hint)).text_color(move || {
                                if props.status.get() == BarcodeScanStatus::Error {
                                    t.danger()
                                } else {
                                    t.subtle()
                                }
                            }),
                        ),
                ),
        )
        // Bottom slide-up result card (Motion created per mount inside `when`)
        .child(when(
            move || result_presence.mounted.get(),
            move || {
                let card_motion = motion();
                play_motion(&card_motion, slide_in(SlideDirection::Bottom, 48.0));
                let was_closing = stored(false);
                effect(move || {
                    let closing = result_presence.closing.get();
                    let prev = was_closing.replace(closing);
                    if closing && !prev {
                        play_motion(&card_motion, slide_out(SlideDirection::Bottom, 48.0));
                    } else if !closing && prev {
                        card_motion.reset();
                        play_motion(&card_motion, slide_in(SlideDirection::Bottom, 48.0));
                    }
                });

                view()
                    .absolute()
                    .left_0()
                    .right_0()
                    .bottom_0()
                    .pointer_events(move || result_presence.pointer_events())
                    .bind_opacity(&result_presence.progress)
                    .child(
                        view()
                            .w_full()
                            .pointer_events(move || result_presence.pointer_events())
                            .bind_motion(&card_motion)
                            .bg(move || t.surface())
                            .text_color(move || t.foreground())
                            .border_t(px(tokens::BORDER))
                            .border_color(move || t.accent())
                            .px(px(tokens::SPACE_4))
                            .py(px(tokens::SPACE_3))
                            .flex_col()
                            .gap(px(tokens::SPACE_3))
                    .child(
                        view()
                            .flex_row()
                            .items_center()
                            .gap(px(tokens::SPACE_3))
                            .child(
                                view()
                                    .w(px(40.0))
                                    .h(px(40.0))
                                    .flex_shrink_0()
                                    .bg(move || t.accent())
                                    .items_center()
                                    .justify_center()
                                    .child(
                                        icon(IconName::Qr)
                                            .size(px(22.0))
                                            .text_color(move || t.on_accent()),
                                    ),
                            )
                            .child(
                                view()
                                    .flex_1()
                                    .min_w(px(0.0))
                                    .flex_col()
                                    .gap(px(2.0))
                                    .child(
                                        subtitle(text(move || {
                                            let rt = props.result_title.get();
                                            if rt.is_empty() {
                                                SharedString::from("detected code")
                                            } else {
                                                rt
                                            }
                                        }))
                                        .text_color(move || t.foreground())
                                        .number_of_lines(1),
                                    )
                                    .child(
                                        body(text(props.result_value))
                                            .text_color(move || t.subtle())
                                            .number_of_lines(2),
                                    ),
                            ),
                    )
                    .child(
                        view()
                            .flex_row()
                            .items_center()
                            .gap(px(tokens::SPACE_2))
                            .child(
                                transition_colors(view())
                                    .role(AccessibilityRole::Button)
                                    .label(props.result_action_label)
                                    .focusable(true)
                                    .cursor_pointer()
                                    .flex_1()
                                    .min_h(px(38.0))
                                    .px(px(tokens::SPACE_3))
                                    .bg(move || t.accent())
                                    .items_center()
                                    .justify_center()
                                    .hover(move |s| s.bg(move || t.accent_light()))
                                    .active(|s| press_tilt(s, || false))
                                    .on_press(move || {
                                        if result_presence.closing.get_untracked() {
                                            return;
                                        }
                                        play_sound(WpSound::Tap);
                                        trigger_haptic(WpHaptic::Selection);
                                        cx.emit(BarcodeScannerEvent::ResultAction(
                                            props.result_value.get_untracked(),
                                        ));
                                    })
                                    .child(
                                        body(text(props.result_action_label))
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .text_color(move || t.on_accent()),
                                    ),
                            )
                            .child(
                                transition_colors(view())
                                    .role(AccessibilityRole::Button)
                                    .label("rescan")
                                    .focusable(true)
                                    .cursor_pointer()
                                    .min_h(px(38.0))
                                    .px(px(tokens::SPACE_3))
                                    .border(px(tokens::BORDER))
                                    .border_color(move || t.control_border())
                                    .items_center()
                                    .justify_center()
                                    .hover(move |s| s.bg(move || t.foreground().opacity(0.10)))
                                    .active(|s| press_tilt(s, || false))
                                    .on_press(move || {
                                        if result_presence.closing.get_untracked() {
                                            return;
                                        }
                                        play_sound(WpSound::Tap);
                                        cx.emit(BarcodeScannerEvent::Rescan);
                                    })
                                    .child(
                                        body(text("rescan")).text_color(move || t.foreground()),
                                    ),
                            )
                            .child(
                                transition_colors(view())
                                    .role(AccessibilityRole::Button)
                                    .label("dismiss")
                                    .focusable(true)
                                    .cursor_pointer()
                                    .w(px(38.0))
                                    .h(px(38.0))
                                    .border(px(tokens::BORDER))
                                    .border_color(move || t.control_border())
                                    .items_center()
                                    .justify_center()
                                    .hover(move |s| s.bg(move || t.foreground().opacity(0.10)))
                                    .active(|s| press_tilt(s, || false))
                                    .on_press(move || {
                                        if result_presence.closing.get_untracked() {
                                            return;
                                        }
                                        play_sound(WpSound::Tap);
                                        cx.emit(BarcodeScannerEvent::DismissResult);
                                    })
                                    .child(
                                        icon(IconName::Close)
                                            .size(px(16.0))
                                            .text_color(move || t.foreground()),
                                    ),
                            ),
                    ),
                    )
            },
        ))
}

// ===========================================================================
// 4. AudioWaveform
// ===========================================================================

/// Props of [`AudioWaveform`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct AudioWaveformProps {
    /// Amplitude level samples in `0.0..=1.0` (automatically resampled and safely padded when empty).
    #[prop(default)]
    pub levels: Prop<Vec<f32>>,
    /// Number of vertical Metro bars to render (default `28`, clamped safely to `1..=128`).
    #[prop(default = 28)]
    pub bar_count: Prop<u32>,
    /// Optional playback progress fraction in `0.0..=1.0`; bars ahead of progress render muted.
    #[prop(default)]
    pub progress: Prop<Option<f32>>,
    /// Enables a subtle live amplitude pulse when `true` (default `false`).
    #[prop(default)]
    pub active: Prop<bool>,
    /// Total waveform track height in points (default `56.0`).
    #[prop(default = 56.0)]
    pub height: Prop<f32>,
    /// Optional Tailwind class string applied to the root container.
    #[prop(default)]
    pub class: Prop<SharedString>,
}

/// Symmetric horizontal Metro bar audio waveform supporting arbitrary sample
/// lengths via automatic smooth resampling, playback progress Accent highlighting,
/// and motion-gated live activity pulsing.
#[component]
pub fn AudioWaveform(props: AudioWaveformProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let t = scoped_theme();
    let pulse_motion = motion();
    let pulsing = computed(move || props.active.get() && !loops_paused() && !reduce_motion());
    effect(move || {
        if pulsing.get() {
            let _ = pulse_motion.play(
                MotionSpec::new(
                    KeyframeTiming::new(900.0)
                        .easing(Easing::EaseInOut)
                        .infinite(),
                )
                .values(MotionChannel::Opacity, [0.82, 1.0, 0.82]),
            );
        } else {
            pulse_motion.reset();
        }
    });

    let bars = computed(move || {
        let raw = props.levels.get();
        resample_waveform_levels(&raw, props.bar_count.get())
    });

    let track_h = move || props.height.get().max(16.0);

    view()
        .accessible(true)
        .role(AccessibilityRole::Image)
        .label(move || {
            let count = props.bar_count.get().clamp(1, 128);
            if props.active.get() {
                SharedString::from(format!("Audio waveform active, {count} bars"))
            } else {
                SharedString::from(format!("Audio waveform, {count} bars"))
            }
        })
        .w_full()
        .h(move || px(track_h()))
        .flex_row()
        .items_center()
        .gap(px(2.0))
        .bind_motion(&pulse_motion)
        .app_class(optional_class(props.class))
        .child(dynamic(move || {
            let samples = bars.get();
            let count = samples.len().max(1);
            let h = track_h();
            let prog = props
                .progress
                .get()
                .filter(|v| v.is_finite())
                .map(|v| v.clamp(0.0, 1.0));
            let is_active = props.active.get();

            view()
                .size_full()
                .flex_row()
                .items_center()
                .gap(px(2.0))
                .children(samples.into_iter().enumerate().map(move |(idx, lvl)| {
                    let bar_h = (lvl * h).max(4.0);
                    let frac = (idx as f32 + 0.5) / count as f32;
                    let fill = match prog {
                        Some(p) if frac <= p => t.accent(),
                        Some(_) => t.subtle().opacity(0.38),
                        None if is_active => t.accent(),
                        None => t.foreground().opacity(0.55),
                    };
                    view()
                        .flex_1()
                        .min_w(px(2.0))
                        .h(px(bar_h))
                        .rounded(px(tokens::RADIUS))
                        .bg(fill)
                        .into_element()
                }))
                .into_element()
        }))
}

// ===========================================================================
// 5. VoiceRecorderHud
// ===========================================================================

/// Recording and playback lifecycle state for [`VoiceRecorderHud`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, PropEnum)]
#[non_exhaustive]
pub enum RecordingState {
    /// Ready to start a new recording (default).
    #[default]
    Idle,
    /// Actively capturing audio with blinking danger indicator.
    Recording,
    /// Capture temporarily suspended; can resume or stop.
    Paused,
    /// Playing back a captured voice memo with progress overlay.
    Playback,
}

/// Props of [`VoiceRecorderHud`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct VoiceRecorderHudProps {
    /// Controlled recording/playback state; write back in `onStateChange`.
    #[prop(default)]
    pub state: Prop<Option<RecordingState>>,
    /// Initial state when uncontrolled (default [`RecordingState::Idle`]).
    #[prop(default)]
    pub default_state: Prop<RecordingState>,
    /// Elapsed recording or playback duration in milliseconds (default `0`).
    #[prop(default)]
    pub elapsed_ms: Prop<u32>,
    /// Optional total duration in milliseconds used to compute playback progress.
    #[prop(default)]
    pub duration_ms: Prop<Option<u32>>,
    /// Top Metro header label (default `"voice memo"`).
    #[prop(default = "voice memo".into())]
    pub title: Prop<SharedString>,
    /// Live or pre-recorded audio amplitude levels forwarded to [`AudioWaveform`].
    #[prop(default)]
    pub levels: Prop<Vec<f32>>,
    /// Optional Tailwind class string applied to the HUD container.
    #[prop(default)]
    pub class: Prop<SharedString>,
}

/// Events emitted by [`VoiceRecorderHud`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum VoiceRecorderEvent {
    /// Emitted whenever the recorder transitions to a new [`RecordingState`].
    #[args(state)]
    StateChange(RecordingState),
    /// Emitted when the user starts recording from `Idle`.
    Record,
    /// Emitted when the user pauses an active recording.
    Pause,
    /// Emitted when the user resumes a paused recording.
    Resume,
    /// Emitted when the user stops recording or playback.
    Stop,
    /// Emitted when the user toggles playback between playing (`true`) and paused (`false`).
    #[args(playing)]
    PlayToggle(bool),
}

/// Windows Phone 8.1 Voice Memo HUD combining a blinking `REC` status indicator,
/// oversized Metro Light `tabular_nums` timer, live embedded [`AudioWaveform`],
/// and circular `2pt` outlined WP transport controls.
#[component]
pub fn VoiceRecorderHud(
    props: VoiceRecorderHudProps,
    cx: Scope<VoiceRecorderEvent>,
) -> impl IntoElement {
    let t = scoped_theme();
    let own_state = signal(props.default_state.get_untracked());
    let current_state = computed(move || props.state.get().unwrap_or_else(|| own_state.get()));
    let playback_playing = signal(true);

    // Reset playback sub-state to playing whenever entering Playback.
    let prev_state = stored(current_state.get_untracked());
    effect(move || {
        let st = current_state.get();
        let prev = prev_state.replace(st);
        if st == RecordingState::Playback && prev != RecordingState::Playback {
            playback_playing.set(true);
        }
    });

    let rec_blink_motion = motion();
    let rec_blinking = computed(move || {
        current_state.get() == RecordingState::Recording && !loops_paused() && !reduce_motion()
    });
    effect(move || {
        if rec_blinking.get() {
            let _ = rec_blink_motion.play(
                MotionSpec::new(
                    KeyframeTiming::new(1000.0)
                        .easing(Easing::EaseInOut)
                        .infinite(),
                )
                .values(MotionChannel::Opacity, [1.0, 0.25, 1.0]),
            );
        } else {
            rec_blink_motion.reset();
        }
    });

    let transition_to = Rc::new(move |next: RecordingState| {
        if props.state.get_untracked().is_none() {
            own_state.set(next);
        }
        cx.emit(VoiceRecorderEvent::StateChange(next));
    });

    let waveform_progress = computed(move || {
        if current_state.get() != RecordingState::Playback {
            return None;
        }
        props.duration_ms.get().filter(|&d| d > 0).map(|dur| {
            (props.elapsed_ms.get() as f32 / dur as f32).clamp(0.0, 1.0)
        })
    });

    let waveform_active = computed(move || match current_state.get() {
        RecordingState::Recording => true,
        RecordingState::Playback => playback_playing.get(),
        RecordingState::Idle | RecordingState::Paused => false,
    });

    let circle_btn = move |a11y: &'static str,
                           ic: IconName,
                           accent_fill: bool,
                           danger_ring: bool,
                           on_click: Rc<dyn Fn()>| {
        transition_colors(view())
            .role(AccessibilityRole::Button)
            .label(a11y)
            .focusable(true)
            .cursor_pointer()
            .w(px(56.0))
            .h(px(56.0))
            .rounded_full()
            .border(px(tokens::BORDER))
            .border_color(move || {
                if danger_ring {
                    t.danger()
                } else if accent_fill {
                    t.accent()
                } else {
                    t.foreground()
                }
            })
            .bg(move || {
                if accent_fill {
                    t.accent()
                } else {
                    AdaptiveColor::TRANSPARENT
                }
            })
            .items_center()
            .justify_center()
            .hover(move |s| {
                s.bg(move || {
                    if accent_fill {
                        t.accent_light()
                    } else if danger_ring {
                        t.danger().opacity(0.18)
                    } else {
                        t.foreground().opacity(0.12)
                    }
                })
            })
            .active(|s| press_tilt(s, || false))
            .on_press(move || on_click())
            .child(
                icon(ic).size(px(24.0)).text_color(move || {
                    if accent_fill {
                        t.on_accent()
                    } else if danger_ring {
                        t.danger()
                    } else {
                        t.foreground()
                    }
                }),
            )
    };

    let on_record = {
        let tr = transition_to.clone();
        Rc::new(move || {
            play_sound(WpSound::Tap);
            trigger_haptic(WpHaptic::Medium);
            cx.emit(VoiceRecorderEvent::Record);
            tr(RecordingState::Recording);
        })
    };
    let on_pause = {
        let tr = transition_to.clone();
        Rc::new(move || {
            play_sound(WpSound::Tap);
            trigger_haptic(WpHaptic::Selection);
            cx.emit(VoiceRecorderEvent::Pause);
            tr(RecordingState::Paused);
        })
    };
    let on_resume = {
        let tr = transition_to.clone();
        Rc::new(move || {
            play_sound(WpSound::Tap);
            trigger_haptic(WpHaptic::Selection);
            cx.emit(VoiceRecorderEvent::Resume);
            tr(RecordingState::Recording);
        })
    };
    let on_stop = {
        let tr = transition_to.clone();
        Rc::new(move || {
            play_sound(WpSound::Tap);
            trigger_haptic(WpHaptic::Light);
            cx.emit(VoiceRecorderEvent::Stop);
            tr(RecordingState::Idle);
        })
    };
    let on_play_toggle = Rc::new(move || {
        let next = !playback_playing.get_untracked();
        playback_playing.set(next);
        play_sound(WpSound::Tap);
        trigger_haptic(WpHaptic::Selection);
        cx.emit(VoiceRecorderEvent::PlayToggle(next));
    });

    view()
        .w_full()
        .bg(move || t.background())
        .text_color(move || t.foreground())
        .border(px(tokens::HAIRLINE))
        .border_color(move || t.border())
        .p(px(tokens::SPACE_4))
        .flex_col()
        .gap(px(tokens::SPACE_4))
        .app_class(optional_class(props.class))
        // Top title + status indicator row
        .child(
            view()
                .w_full()
                .flex_row()
                .items_center()
                .justify_between()
                .child(
                    body(text(props.title))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(move || t.subtle()),
                )
                .child(
                    view()
                        .flex_row()
                        .items_center()
                        .gap(px(tokens::SPACE_2))
                        .child(
                            view()
                                .w(px(12.0))
                                .h(px(12.0))
                                .rounded_full()
                                .bg(move || match current_state.get() {
                                    RecordingState::Recording => t.danger(),
                                    RecordingState::Paused => t.warning(),
                                    RecordingState::Playback => t.accent(),
                                    RecordingState::Idle => t.disabled(),
                                })
                                .bind_motion(&rec_blink_motion),
                        )
                        .child(
                            caption(text(move || match current_state.get() {
                                RecordingState::Recording => "REC",
                                RecordingState::Paused => "PAUSED",
                                RecordingState::Playback => {
                                    if playback_playing.get() {
                                        "PLAYING"
                                    } else {
                                        "PAUSED"
                                    }
                                }
                                RecordingState::Idle => "READY",
                            }))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(move || match current_state.get() {
                                RecordingState::Recording => t.danger(),
                                RecordingState::Playback => t.accent(),
                                RecordingState::Paused | RecordingState::Idle => t.subtle(),
                            }),
                        ),
                ),
        )
        // Oversized Metro Light tabular_nums timer
        .child(
            view()
                .w_full()
                .flex_row()
                .items_baseline()
                .justify_center()
                .child(
                    text(move || format_recorder_time(props.elapsed_ms.get()).0)
                        .font_family(FONT_DISPLAY)
                        .font_weight(FontWeight::LIGHT)
                        .text_size(px(64.0))
                        .line_height(px(68.0))
                        .tabular_nums()
                        .text_color(move || t.foreground()),
                )
                .child(
                    text(move || format_recorder_time(props.elapsed_ms.get()).1)
                        .font_family(FONT_DISPLAY)
                        .font_weight(FontWeight::LIGHT)
                        .text_size(px(28.0))
                        .line_height(px(32.0))
                        .tabular_nums()
                        .text_color(move || t.subtle()),
                ),
        )
        // Embedded live/playback AudioWaveform
        .child(
            audio_waveform()
                .levels(props.levels)
                .progress(move || waveform_progress.get())
                .active(move || waveform_active.get())
                .height(68.0),
        )
        // Bottom WP circular outlined transport control bar
        .child(dynamic(move || {
            let st = current_state.get();
            let row = view()
                .w_full()
                .pt(px(tokens::SPACE_2))
                .flex_row()
                .items_center()
                .justify_center()
                .gap(px(tokens::SPACE_6));

            match st {
                RecordingState::Idle => row
                    .child(circle_btn("Record", IconName::Mic, false, true, on_record.clone()))
                    .into_element(),
                RecordingState::Recording => row
                    .child(circle_btn("Pause", IconName::Pause, false, false, on_pause.clone()))
                    .child(circle_btn("Stop", IconName::Stop, false, true, on_stop.clone()))
                    .into_element(),
                RecordingState::Paused => row
                    .child(circle_btn("Resume", IconName::Play, true, false, on_resume.clone()))
                    .child(circle_btn("Stop", IconName::Stop, false, false, on_stop.clone()))
                    .into_element(),
                RecordingState::Playback => {
                    let playing = playback_playing.get();
                    row.child(circle_btn(
                        if playing { "Pause playback" } else { "Play" },
                        if playing {
                            IconName::Pause
                        } else {
                            IconName::Play
                        },
                        true,
                        false,
                        on_play_toggle.clone(),
                    ))
                    .child(circle_btn("Stop", IconName::Stop, false, false, on_stop.clone()))
                    .into_element()
                }
            }
        }))
}

// ===========================================================================
// 6. TypingIndicator
// ===========================================================================

/// Props of [`TypingIndicator`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct TypingIndicatorProps {
    /// Animates the staggered 3-dot typing pulse when `true` (default `true`).
    #[prop(default = true)]
    pub active: Prop<bool>,
    /// Optional muted status label rendered beside the dots (e.g. `"typing"`).
    #[prop(default)]
    pub label: Prop<SharedString>,
    /// Diameter of each indicator dot in points (default `6.0`).
    #[prop(default = 6.0)]
    pub dot_size: Prop<f32>,
    /// Optional Tailwind class string applied to the indicator container.
    #[prop(default)]
    pub class: Prop<SharedString>,
}

/// Compact Windows Phone Messaging 3-dot staggered typing indicator (`0ms` /
/// `180ms` / `360ms` phase offsets) with optional muted label, designed to nest
/// cleanly inside chat bubbles or thread headers.
#[component]
pub fn TypingIndicator(props: TypingIndicatorProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let t = scoped_theme();
    let dots_motion: [Motion; 3] = std::array::from_fn(|_| motion());
    let running = computed(move || props.active.get() && !loops_paused() && !reduce_motion());

    effect(move || {
        if running.get() {
            for (i, handle) in dots_motion.iter().enumerate() {
                let delay = i as f32 * 180.0;
                let _ = handle.play(
                    MotionSpec::new(
                        KeyframeTiming::new(1080.0)
                            .delay(delay)
                            .easing(Easing::EaseInOut)
                            .infinite(),
                    )
                    .values(MotionChannel::Opacity, [0.25, 1.0, 0.25, 0.25])
                    .values(MotionChannel::Scale, [0.85, 1.15, 0.85, 0.85]),
                );
            }
        } else {
            for handle in &dots_motion {
                handle.reset();
            }
        }
    });

    let sz = move || {
        let v = props.dot_size.get();
        if v.is_finite() {
            v.clamp(3.0, 16.0)
        } else {
            6.0
        }
    };

    view()
        .accessible(true)
        .role(AccessibilityRole::Text)
        .label(move || {
            let lbl = props.label.get();
            if !props.active.get() {
                SharedString::from("Idle")
            } else if lbl.is_empty() {
                SharedString::from("Typing")
            } else {
                lbl
            }
        })
        .flex_row()
        .items_center()
        .gap(px(tokens::SPACE_2))
        .app_class(optional_class(props.class))
        .child(
            view()
                .flex_row()
                .items_center()
                .gap(px(5.0))
                .opacity(move || if props.active.get() { 1.0_f32 } else { 0.35_f32 })
                .children(dots_motion.into_iter().map(move |handle| {
                    view()
                        .w(move || px(sz()))
                        .h(move || px(sz()))
                        .rounded_full()
                        .bg(move || t.foreground())
                        .bind_motion(&handle)
                        .into_element()
                })),
        )
        .child(dynamic(move || {
            let lbl = props.label.get();
            if lbl.is_empty() {
                None
            } else {
                Some(
                    caption(text(lbl))
                        .text_color(move || t.subtle())
                        .into_element(),
                )
            }
        }))
}

// ===========================================================================
// TSX Registration
// ===========================================================================

/// Registers all Windows Phone system experience, scanner, voice recorder, and
/// messaging indicator components for TSX.
pub(crate) fn register(registry: &mut Registry) {
    registry
        .register::<AlarmRingCurtain>()
        .register::<ResetGearOverlay>()
        .register::<BarcodeScannerViewfinder>()
        .register::<AudioWaveform>()
        .register::<VoiceRecorderHud>()
        .register::<TypingIndicator>();
}

// ===========================================================================
// Headless & Unit Tests
// ===========================================================================

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::*;
    use nsh_core::Size as Viewport;
    use nsh_engine::EngineConfig;
    use nsh_testing::Headless;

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
    // 1. AlarmRingCurtain: snooze cycling, dismiss, full reopen + second action
    // -----------------------------------------------------------------------

    #[component]
    fn AlarmCurtainHarness() -> impl IntoElement {
        crate::init();
        let open = signal(true);
        let dismissed = signal(0_u32);
        let snoozed_mins = signal(0_u32);
        let changed_mins = signal(0_u32);

        view()
            .size_full()
            .p(px(tokens::SPACE_4))
            .flex_col()
            .gap(px(tokens::SPACE_3))
            .child(text(move || {
                format!(
                    "open={} dismissed={} snoozed={} changed={}",
                    open.get(),
                    dismissed.get(),
                    snoozed_mins.get(),
                    changed_mins.get()
                )
            }))
            .child(crate::button("ReopenAlarm").on_press(move || {
                open.set(true);
            }))
            .child(
                alarm_ring_curtain()
                    .open(move || Some(open.get()))
                    .time("06:45")
                    .label("Morning run")
                    .snooze_options(vec![5, 10, 15])
                    .default_snooze_minutes(10)
                    .on_open_change(move |v: &bool| open.set(*v))
                    .on_snooze_minutes_change(move |m: &u32| changed_mins.set(*m))
                    .on_snooze(move |m: &u32| snoozed_mins.set(*m))
                    .on_dismiss(move || dismissed.set(dismissed.get_untracked() + 1)),
            )
    }

    #[test]
    fn alarm_ring_curtain_cycles_snooze_dismisses_and_reopens_cleanly() {
        let mut app = start_harness::<AlarmCurtainHarness>();
        app.wait_for("text:06:45").unwrap();
        app.wait_for("text:Morning run").unwrap();
        app.wait_for("text:snooze for 10 minutes").unwrap();

        // Cycle snooze duration 10 -> 15 -> 5
        app.press("role:button[Next snooze duration]").unwrap();
        app.wait_for("text:snooze for 15 minutes").unwrap();
        app.wait_for("text:open=true dismissed=0 snoozed=0 changed=15")
            .unwrap();

        // Dismiss first time and wait past exit animation to fully unmount
        app.press("role:button[dismiss]").unwrap();
        app.wait_for("text:open=false dismissed=1 snoozed=0 changed=15")
            .unwrap();
        app.run_for(Duration::from_millis(320)).unwrap();
        assert!(!app.shows("Morning run"));

        // Reopen second time -> must mount visibly and accept snooze interaction!
        app.press("role:button[ReopenAlarm]").unwrap();
        app.run_for(Duration::from_millis(400)).unwrap();
        app.wait_for("text:Morning run").unwrap();
        app.wait_for("text:snooze for 15 minutes").unwrap();

        // Snooze on second open -> emits Snooze(15) and closes cleanly
        app.press("role:button[snooze]").unwrap();
        app.wait_for("text:open=false dismissed=1 snoozed=15 changed=15")
            .unwrap();
        app.run_for(Duration::from_millis(320)).unwrap();
        assert!(!app.shows("Morning run"));
    }

    // -----------------------------------------------------------------------
    // 2. ResetGearOverlay: Spinning/Completed/Error states, progress, reopen
    // -----------------------------------------------------------------------

    #[component]
    fn ResetGearHarness() -> impl IntoElement {
        crate::init();
        let open = signal(true);
        let state = signal(ResetGearState::Spinning);
        let progress = signal(None::<f32>);

        view()
            .size_full()
            .p(px(tokens::SPACE_4))
            .flex_col()
            .gap(px(tokens::SPACE_3))
            .child(text(move || format!("gear_open={}", open.get())))
            .child(crate::button("OpenGear").on_press(move || {
                open.set(true);
            }))
            .child(crate::button("SetCompleted").on_press(move || {
                state.set(ResetGearState::Completed);
                progress.set(Some(100.0));
                open.set(true);
            }))
            .child(crate::button("SetError").on_press(move || {
                state.set(ResetGearState::Error);
                progress.set(Some(42.0));
                open.set(true);
            }))
            .child(
                reset_gear_overlay()
                    .open(move || Some(open.get()))
                    .state(move || state.get())
                    .progress(move || progress.get())
                    .title("Installing update")
                    .subtitle("Migrating your data...")
                    .dismissible(true)
                    .on_open_change(move |v: &bool| open.set(*v)),
            )
    }

    #[test]
    fn reset_gear_overlay_renders_states_progress_and_reopens_cleanly() {
        let gear_svg = spur_gear_svg(12, 46.0, 35.0, 14.0);
        assert!(gear_svg.contains("currentColor") && gear_svg.contains("evenodd"));

        let mut app = start_harness::<ResetGearHarness>();
        app.wait_for("text:Installing update").unwrap();
        app.wait_for("text:Migrating your data...").unwrap();
        app.wait_for("role:progressbar[Working]").unwrap();

        // Dismiss first time and wait for unmount
        app.press("label:System update in progress").unwrap();
        app.wait_for("text:gear_open=false").unwrap();
        app.run_for(Duration::from_millis(260)).unwrap();
        assert!(!app.shows("Installing update"));

        // Reopen into Completed state with 100% progress
        app.press("role:button[SetCompleted]").unwrap();
        app.run_for(Duration::from_millis(300)).unwrap();
        app.wait_for("text:Installing update").unwrap();
        app.wait_for("role:progressbar[100%]").unwrap();

        // Dismiss again and reopen into Error state with 42% progress
        app.press("label:System update completed").unwrap();
        app.wait_for("text:gear_open=false").unwrap();
        app.run_for(Duration::from_millis(260)).unwrap();

        app.press("role:button[SetError]").unwrap();
        app.run_for(Duration::from_millis(300)).unwrap();
        app.wait_for("label:System update failed").unwrap();
        app.wait_for("role:progressbar[42%]").unwrap();
    }

    // -----------------------------------------------------------------------
    // 3. BarcodeScannerViewfinder: torch toggle, detected result card actions
    // -----------------------------------------------------------------------

    #[component]
    fn BarcodeScannerHarness() -> impl IntoElement {
        crate::init();
        let status = signal(BarcodeScanStatus::Scanning);
        let result_val = signal(SharedString::default());
        let torch_log = signal(false);
        let opened_val = signal(SharedString::default());
        let rescan_count = signal(0_u32);
        let dismiss_count = signal(0_u32);

        view()
            .size_full()
            .p(px(tokens::SPACE_4))
            .flex_col()
            .gap(px(tokens::SPACE_3))
            .child(text(move || {
                format!(
                    "torch={} opened={} rescan={} dismiss={}",
                    torch_log.get(),
                    opened_val.get(),
                    rescan_count.get(),
                    dismiss_count.get()
                )
            }))
            .child(crate::button("SimulateDetect").on_press(move || {
                status.set(BarcodeScanStatus::Detected);
                result_val.set("https://windowsphone.example/app".into());
            }))
            .child(
                barcode_scanner_viewfinder()
                    .status(move || status.get())
                    .result_title("QR code")
                    .result_value(move || result_val.get())
                    .result_action_label("open link")
                    .on_torch_change(move |on: &bool| torch_log.set(*on))
                    .on_result_action(move |v: &SharedString| opened_val.set(v.clone()))
                    .on_rescan(move || {
                        rescan_count.set(rescan_count.get_untracked() + 1);
                        status.set(BarcodeScanStatus::Scanning);
                        result_val.set(SharedString::default());
                    })
                    .on_dismiss_result(move || {
                        dismiss_count.set(dismiss_count.get_untracked() + 1);
                        status.set(BarcodeScanStatus::Scanning);
                        result_val.set(SharedString::default());
                    }),
            )
    }

    #[test]
    fn barcode_scanner_viewfinder_toggles_torch_and_emits_result_action() {
        let mut app = start_harness::<BarcodeScannerHarness>();
        app.wait_for("text:bing vision").unwrap();
        app.wait_for("text:align code inside the frame").unwrap();

        // Toggle flashlight on then off
        app.press("role:button[Toggle flashlight]").unwrap();
        app.wait_for("text:torch=true opened= rescan=0 dismiss=0")
            .unwrap();
        app.press("role:button[Toggle flashlight]").unwrap();
        app.wait_for("text:torch=false opened= rescan=0 dismiss=0")
            .unwrap();

        // Simulate QR code detection -> result card appears
        app.press("role:button[SimulateDetect]").unwrap();
        app.run_for(Duration::from_millis(280)).unwrap();
        app.wait_for("text:QR code").unwrap();
        app.wait_for("text:https://windowsphone.example/app")
            .unwrap();

        // Trigger primary action -> emits ResultAction with payload
        app.press("role:button[open link]").unwrap();
        app.wait_for("text:torch=false opened=https://windowsphone.example/app rescan=0 dismiss=0")
            .unwrap();

        // Trigger rescan -> emits Rescan and hides card
        app.press("role:button[rescan]").unwrap();
        app.run_for(Duration::from_millis(240)).unwrap();
        app.wait_for("text:torch=false opened=https://windowsphone.example/app rescan=1 dismiss=0")
            .unwrap();
        assert!(!app.shows("https://windowsphone.example/app"));
    }

    // -----------------------------------------------------------------------
    // 4. AudioWaveform: empty levels, NaN/Inf, upsampling & downsampling safety
    // -----------------------------------------------------------------------

    #[component]
    fn AudioWaveformHarness() -> impl IntoElement {
        crate::init();
        view()
            .size_full()
            .p(px(tokens::SPACE_4))
            .flex_col()
            .gap(px(tokens::SPACE_3))
            .child(audio_waveform().levels(Vec::new()).bar_count(20))
            .child(
                audio_waveform()
                    .levels(vec![0.1, 0.9, 0.4, f32::NAN, 1.5])
                    .bar_count(28)
                    .progress(Some(0.5))
                    .active(true),
            )
    }

    #[test]
    fn audio_waveform_handles_empty_and_resampling_safely() {
        let empty = resample_waveform_levels(&[], 24);
        assert_eq!(empty.len(), 24);
        assert!(empty.iter().all(|v| v.is_finite() && *v >= 0.08 && *v <= 1.0));

        let upsampled = resample_waveform_levels(&[0.0, 1.0], 5);
        assert_eq!(upsampled.len(), 5);
        assert!((upsampled[2] - 0.5).abs() < 1e-3);
        assert!((upsampled[4] - 1.0).abs() < 1e-3);

        let downsampled = resample_waveform_levels(&[0.2, 0.4, 0.6, 0.8, f32::NAN, 2.0], 3);
        assert_eq!(downsampled.len(), 3);
        assert!(downsampled.iter().all(|v| v.is_finite() && *v >= 0.08 && *v <= 1.0));

        let zero_bars = resample_waveform_levels(&[0.5], 0);
        assert_eq!(zero_bars.len(), 1);

        let mut app = start_harness::<AudioWaveformHarness>();
        app.wait_for("role:image[Audio waveform, 20 bars]").unwrap();
        app.wait_for("role:image[Audio waveform active, 28 bars]")
            .unwrap();
    }

    // -----------------------------------------------------------------------
    // 5. VoiceRecorderHud: Idle -> Recording -> Paused -> Recording -> Idle
    // -----------------------------------------------------------------------

    #[component]
    fn VoiceRecorderHarness() -> impl IntoElement {
        crate::init();
        let events_log = signal(SharedString::default());
        let append = move |tag: &'static str| {
            let mut s = events_log.get_untracked().to_string();
            if !s.is_empty() {
                s.push(',');
            }
            s.push_str(tag);
            events_log.set(s.into());
        };

        view()
            .size_full()
            .p(px(tokens::SPACE_4))
            .flex_col()
            .gap(px(tokens::SPACE_3))
            .child(text(move || format!("log={}", events_log.get())))
            .child(
                voice_recorder_hud()
                    .title("meeting note")
                    .elapsed_ms(65_400)
                    .levels(vec![0.2, 0.6, 0.9, 0.5, 0.3])
                    .on_record(move || append("rec"))
                    .on_pause(move || append("pause"))
                    .on_resume(move || append("resume"))
                    .on_stop(move || append("stop")),
            )
    }

    #[test]
    fn voice_recorder_hud_transitions_record_pause_stop_states() {
        assert_eq!(format_recorder_time(0), ("00:00".into(), ".0".into()));
        assert_eq!(format_recorder_time(65_400), ("01:05".into(), ".4".into()));

        let mut app = start_harness::<VoiceRecorderHarness>();
        app.wait_for("text:meeting note").unwrap();
        app.wait_for("text:01:05").unwrap();
        app.wait_for("text:.4").unwrap();
        app.wait_for("text:READY").unwrap();

        // Idle -> Recording
        app.press("role:button[Record]").unwrap();
        app.wait_for("text:REC").unwrap();
        app.wait_for("text:log=rec").unwrap();

        // Recording -> Paused
        app.press("role:button[Pause]").unwrap();
        app.wait_for("text:PAUSED").unwrap();
        app.wait_for("text:log=rec,pause").unwrap();

        // Paused -> Recording (Resume)
        app.press("role:button[Resume]").unwrap();
        app.wait_for("text:REC").unwrap();
        app.wait_for("text:log=rec,pause,resume").unwrap();

        // Recording -> Idle (Stop)
        app.press("role:button[Stop]").unwrap();
        app.wait_for("text:READY").unwrap();
        app.wait_for("text:log=rec,pause,resume,stop").unwrap();
    }

    // -----------------------------------------------------------------------
    // 6. TypingIndicator: label rendering & active flag toggling
    // -----------------------------------------------------------------------

    #[component]
    fn TypingIndicatorHarness() -> impl IntoElement {
        crate::init();
        let active = signal(true);
        view()
            .size_full()
            .p(px(tokens::SPACE_4))
            .flex_col()
            .gap(px(tokens::SPACE_3))
            .child(crate::button("ToggleTyping").on_press(move || {
                active.set(!active.get_untracked());
            }))
            .child(
                typing_indicator()
                    .active(move || active.get())
                    .label("Alex is typing")
                    .dot_size(7.0),
            )
    }

    #[test]
    fn typing_indicator_renders_label_and_respects_active_flag() {
        let mut app = start_harness::<TypingIndicatorHarness>();
        app.wait_for("text:Alex is typing").unwrap();
        app.wait_for("role:text[Alex is typing]").unwrap();

        // Toggle active off -> accessibility label switches to Idle cleanly
        app.press("role:button[ToggleTyping]").unwrap();
        app.wait_for("role:text[Idle]").unwrap();

        // Toggle active back on
        app.press("role:button[ToggleTyping]").unwrap();
        app.wait_for("role:text[Alex is typing]").unwrap();
    }

    #[component]
    fn NonFiniteExperienceHarness() -> impl IntoElement {
        crate::init();
        view()
            .size_full()
            .relative()
            .child(
                typing_indicator()
                    .active(true)
                    .label("NaN safe typing")
                    .dot_size(f32::NAN),
            )
            .child(
                reset_gear_overlay()
                    .default_open(true)
                    .state(ResetGearState::Spinning)
                    .progress(Some(f32::NAN))
                    .subtitle("NaN progress fallback"),
            )
    }

    #[test]
    fn reset_gear_and_typing_indicator_handle_nan_props_safely() {
        let mut app = start_harness::<NonFiniteExperienceHarness>();
        app.wait_for("text:NaN progress fallback").unwrap();
        app.wait_for("role:progressbar[Working]").unwrap();
    }
}
