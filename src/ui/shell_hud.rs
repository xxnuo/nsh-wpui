//! Global Windows Phone HUD & system overlays:
//! - [`VolumeOverlay`]: Universal Volume Control (`0..=30` dual-channel Ringer +
//!   Notifications & Media + Apps, Vibrate/Ring toggle, inline media transport,
//!   and auto-hide timer)
//! - [`OobeWizard`]: `"hi there"` 4-step Turnstile first-boot wizard
//! - [`PowerOffCurtain`]: `"slide down to power off"` drag curtain with `"Goodbye"` state
//! - [`CortanaOverlay`]: Global Cortana & Search layer with breathing dual-ring pulse orb,
//!   card stream, notebook trigger, voice toggle, and local intent resolver
//! - [`IncomingCallBanner`] & [`PhoneCallScreen`]: Windows Phone incoming call curtain and
//!   6-button full-screen call UI with inline DTMF [`PhoneDialerPad`](super::soft_input::PhoneDialerPad).

use std::{rc::Rc, time::Duration};

use nsh_core::{
    AccessibilityState, Checked, KeyEvent, TouchEvent, TouchPhase,
    element::{input, overlay},
    prelude::*,
};

use crate::{
    foundation::{
        drag_scroll::{claim_pointer, release_pointer, wp_scroll},
        feedback::{WpHaptic, WpSound, play_dtmf, play_sound, trigger_haptic},
        icons::{IconName, icon},
        interaction::{
            attach_wheel_step, bind_system_back, ime_bottom_inset, safe_left, safe_right,
            touch_hit_slop,
        },
        motion::{
            VelocityTracker, WpPresence, loops_paused, play_motion, press_tilt,
            transition_colors, turnstile_back_in, turnstile_forward_in, wp_ease_out,
            wp_perspective_stage, wp_spring_gesture, wp_spring_snappy,
        },
        shorthand::ButtonVariant,
        typography::{FONT_DISPLAY, body, caption, header, kicker, subtitle, title},
    },
    kernel::AppKernel,
    theme::{Theme, ThemeMode, WpAccent, scoped_theme, set_accent, set_mode},
    tokens,
    ui::{
        overlays::wp_action_button,
        shells::windows_logo,
        soft_input::phone_dialer_pad,
    },
};

// ===========================================================================
// 1. VolumeOverlay (Universal Volume Control - UVC)
// ===========================================================================

/// Props of [`VolumeOverlay`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct VolumeOverlayProps {
    /// Controlled open state of the UVC overlay.
    pub open: Prop<Option<bool>>,
    /// Initial open state when uncontrolled (default `false`).
    #[prop(default)]
    pub default_open: Prop<bool>,
    /// Controlled `Ringer + Notifications` volume (`0..=30`).
    pub ringer_volume: Prop<Option<u32>>,
    /// Initial `Ringer + Notifications` volume when uncontrolled (default `18`).
    #[prop(default = 18)]
    pub default_ringer_volume: Prop<u32>,
    /// Controlled `Media + Apps` volume (`0..=30`).
    pub media_volume: Prop<Option<u32>>,
    /// Initial `Media + Apps` volume when uncontrolled (default `20`).
    #[prop(default = 20)]
    pub default_media_volume: Prop<u32>,
    /// Controlled expanded dual-channel state.
    pub expanded: Prop<Option<bool>>,
    /// Initial expanded state when uncontrolled (default `false`).
    #[prop(default)]
    pub default_expanded: Prop<bool>,
    /// Controlled vibrate preference.
    pub vibrate: Prop<Option<bool>>,
    /// Initial vibrate preference when uncontrolled (default `true`).
    #[prop(default = true)]
    pub default_vibrate: Prop<bool>,
    /// Displays `"silent"` state when ringer is muted.
    #[prop(default)]
    pub silent: Prop<bool>,
    /// Optional currently playing track title for inline Zune transport controls.
    pub media_title: Prop<Option<SharedString>>,
    /// Optional currently playing artist name.
    pub media_artist: Prop<Option<SharedString>>,
    /// Whether inline media playback is currently active.
    #[prop(default)]
    pub media_playing: Prop<bool>,
    /// Auto-dismiss delay in milliseconds (`0` disables auto-hide, default `3000`).
    #[prop(default = 3000)]
    pub auto_hide_ms: Prop<u32>,
}

/// Events emitted by [`VolumeOverlay`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum VolumeOverlayEvent {
    /// Emitted when the UVC overlay opens or closes.
    #[args(open)]
    OpenChange(bool),
    /// Emitted when `Ringer + Notifications` volume changes (`0..=30`).
    #[args(volume)]
    RingerChange(u32),
    /// Emitted when `Media + Apps` volume changes (`0..=30`).
    #[args(volume)]
    MediaChange(u32),
    /// Emitted when the vibrate toggle changes.
    #[args(vibrate)]
    VibrateChange(bool),
    /// Emitted when the UVC chevron expands or collapses dual-channel controls.
    #[args(expanded)]
    ExpandedChange(bool),
    /// Emitted when inline play/pause is pressed.
    MediaToggle,
    /// Emitted when inline previous track is pressed.
    MediaPrev,
    /// Emitted when inline next track is pressed.
    MediaNext,
}

/// Top-docked Windows Phone Universal Volume Control (`0..=30` dual-channel
/// `Ringer + Notifications` & `Media + Apps`, Vibrate/Ring toggle, inline Zune
/// media transport, and auto-hide timer).
#[component]
pub fn VolumeOverlay(
    props: VolumeOverlayProps,
    cx: Scope<VolumeOverlayEvent>,
) -> impl IntoElement {
    let t = scoped_theme();
    let own_open = signal(props.default_open.get_untracked());
    let own_ringer = signal(props.default_ringer_volume.get_untracked().min(30));
    let own_media = signal(props.default_media_volume.get_untracked().min(30));
    let own_expanded = signal(props.default_expanded.get_untracked());
    let own_vibrate = signal(props.default_vibrate.get_untracked());
    let interaction_seq = signal(0_u64);
    let hide_gen = signal(0_u64);

    let is_open = computed(move || props.open.get().unwrap_or_else(|| own_open.get()));
    let ringer_val = computed(move || {
        props
            .ringer_volume
            .get()
            .unwrap_or_else(|| own_ringer.get())
            .min(30)
    });
    let media_val = computed(move || {
        props
            .media_volume
            .get()
            .unwrap_or_else(|| own_media.get())
            .min(30)
    });
    let is_expanded = computed(move || props.expanded.get().unwrap_or_else(|| own_expanded.get()));
    let is_vibrate = computed(move || props.vibrate.get().unwrap_or_else(|| own_vibrate.get()));

    let set_open = Rc::new(move |next: bool| {
        if props.open.get_untracked().is_none() {
            own_open.set(next);
        }
        cx.emit(VolumeOverlayEvent::OpenChange(next));
    });

    let bump = move || {
        interaction_seq.update(|n| *n = n.wrapping_add(1));
    };

    let set_open_timer = set_open.clone();
    effect(move || {
        let open = is_open.get();
        let _seq = interaction_seq.get();
        let ms = props.auto_hide_ms.get();
        let generation = hide_gen.with_untracked(|g| g.wrapping_add(1));
        hide_gen.set(generation);
        if open && ms > 0 && try_os().is_some() {
            let close_it = set_open_timer.clone();
            set_timeout(Duration::from_millis(u64::from(ms)), move || {
                if hide_gen.try_get() == Some(generation) && is_open.get_untracked() {
                    close_it(false);
                }
            });
        }
    });

    let presence = WpPresence::with_default(move || is_open.get());
    let slide_y = presence.progress.interpolate(&[0.0, 1.0], &[-48.0, 0.0]);

    let set_ringer = Rc::new(move |next: u32| {
        let clamped = next.min(30);
        bump();
        play_sound(WpSound::Tap);
        trigger_haptic(WpHaptic::Selection);
        if props.ringer_volume.get_untracked().is_none() {
            own_ringer.set(clamped);
        }
        cx.emit(VolumeOverlayEvent::RingerChange(clamped));
    });

    let set_media = Rc::new(move |next: u32| {
        let clamped = next.min(30);
        bump();
        play_sound(WpSound::Tap);
        trigger_haptic(WpHaptic::Selection);
        if props.media_volume.get_untracked().is_none() {
            own_media.set(clamped);
        }
        cx.emit(VolumeOverlayEvent::MediaChange(clamped));
    });

    let toggle_vibrate = Rc::new(move || {
        bump();
        let next = !is_vibrate.get_untracked();
        if next {
            trigger_haptic(WpHaptic::Selection);
        }
        if props.vibrate.get_untracked().is_none() {
            own_vibrate.set(next);
        }
        cx.emit(VolumeOverlayEvent::VibrateChange(next));
    });

    let toggle_expanded = Rc::new(move || {
        bump();
        let next = !is_expanded.get_untracked();
        if props.expanded.get_untracked().is_none() {
            own_expanded.set(next);
        }
        cx.emit(VolumeOverlayEvent::ExpandedChange(next));
    });

    let render_channel = move |label_str: &'static str,
                                 value_sig: Memo<u32>,
                                 on_set: Rc<dyn Fn(u32)>| {
        let dec = on_set.clone();
        let inc = on_set.clone();
        let bar_touch = on_set.clone();
        let bar_wheel = on_set.clone();
        let bar_key = on_set;
        let bar_bounds = signal((0.0_f32, 220.0_f32));
        let bar_dragging = stored(false);
        let slider_bar = attach_wheel_step(
            view()
                .flex_1()
                .h(px(28.0))
                .role(AccessibilityRole::Adjustable)
                .label(label_str)
                .focusable(true)
                .justify_center()
                .cursor_pointer()
                .hit_slop(touch_hit_slop(44.0, 28.0))
                .on_layout(move |b: &Bounds<Points>| {
                    bar_bounds.set((b.origin.x.0, b.size.width.0.max(1.0)));
                })
                .on_touch(move |ev: &TouchEvent| {
                    let Some(pt) = ev.points.first() else {
                        return;
                    };
                    let (ox, w) = bar_bounds.get_untracked();
                    let update = |page_x: f32| {
                        let ratio = ((page_x - ox) / w.max(1.0)).clamp(0.0, 1.0);
                        let target = (ratio * 30.0).round() as u32;
                        if target != value_sig.get_untracked() {
                            bar_touch(target);
                        }
                    };
                    match ev.phase {
                        TouchPhase::Start => {
                            claim_pointer(pt.id);
                            bar_dragging.replace(true);
                            update(f32::from(pt.page.x));
                        }
                        TouchPhase::Move => {
                            if bar_dragging.get() {
                                update(f32::from(pt.page.x));
                            }
                        }
                        TouchPhase::End | TouchPhase::Cancel => {
                            release_pointer(pt.id);
                            bar_dragging.replace(false);
                        }
                    }
                })
                .on_key_down(move |ev: &KeyEvent| {
                    let cur = value_sig.get_untracked();
                    match ev.key.as_str() {
                        "ArrowLeft" | "ArrowDown" => bar_key(cur.saturating_sub(1)),
                        "ArrowRight" | "ArrowUp" => bar_key((cur + 1).min(30)),
                        "Home" => bar_key(0),
                        "End" => bar_key(30),
                        _ => {}
                    }
                }),
            false,
            move |dir| {
                let cur = value_sig.get_untracked();
                if dir < 0 {
                    bar_wheel((cur + 1).min(30));
                } else {
                    bar_wheel(cur.saturating_sub(1));
                }
            },
        );
        view()
            .w_full()
            .flex_col()
            .gap(px(tokens::SPACE_1))
            .child(
                view()
                    .w_full()
                    .flex_row()
                    .items_center()
                    .justify_between()
                    .child(kicker(text(label_str)).text_color(move || t.subtle()))
                    .child(
                        caption(text(move || format!("{}/30", value_sig.get())))
                            .tabular_nums()
                            .font_weight(FontWeight::BOLD)
                            .text_color(move || t.foreground()),
                    ),
            )
            .child(
                view()
                    .w_full()
                    .flex_row()
                    .items_center()
                    .gap(px(tokens::SPACE_1))
                    .child(
                        view()
                            .role(AccessibilityRole::Button)
                            .label(format!("Decrease {label_str}"))
                            .focusable(true)
                            .cursor_pointer()
                            .size(px(24.0))
                            .hit_slop(touch_hit_slop(24.0, 24.0))
                            .bg(AdaptiveColor::TRANSPARENT)
                            .text_color(move || t.subtle())
                            .items_center()
                            .justify_center()
                            .on_press(move || dec(value_sig.get_untracked().saturating_sub(1)))
                            .child(icon(IconName::Minus).size(px(12.0))),
                    )
                    .child(
                        slider_bar.child(
                            view()
                                .w_full()
                                .h(px(4.0))
                                .bg(move || t.inset())
                                .child(
                                    view()
                                        .h_full()
                                        .w(move || relative((value_sig.get() as f32) / 30.0))
                                        .bg(move || t.accent()),
                                ),
                        ),
                    )
                    .child(
                        view()
                            .role(AccessibilityRole::Button)
                            .label(format!("Increase {label_str}"))
                            .focusable(true)
                            .cursor_pointer()
                            .size(px(24.0))
                            .hit_slop(touch_hit_slop(24.0, 24.0))
                            .bg(AdaptiveColor::TRANSPARENT)
                            .text_color(move || t.subtle())
                            .items_center()
                            .justify_center()
                            .on_press(move || inc((value_sig.get_untracked() + 1).min(30)))
                            .child(icon(IconName::Plus).size(px(12.0))),
                    ),
            )
    };

    when(
        move || presence.mounted.get(),
        move || {
            let close_btn = set_open.clone();
            let close_esc = set_open.clone();
            let close_swipe = set_open.clone();
            let toggle_vib = toggle_vibrate.clone();
            let toggle_exp = toggle_expanded.clone();
            let r_row = render_channel("ringer + notifications", ringer_val, set_ringer.clone());
            let set_media_exp = set_media.clone();
            let swipe_start_y = stored(None::<f32>);

            overlay()
                .absolute()
                .top_0()
                .left_0()
                .right_0()
                .pointer_events(move || presence.pointer_events())
                .on_cancel(move || {
                    if !presence.closing.get_untracked() {
                        close_esc(false);
                    }
                })
                .child(
                    view()
                        .w_full()
                        .pointer_events(move || presence.pointer_events())
                        .bind_opacity(&presence.progress)
                        .bind_translate_y(&slide_y)
                        .bg(move || t.chrome())
                        .text_color(move || t.foreground())
                        .py(px(tokens::SPACE_3))
                        .pt(move || px(tokens::SPACE_3 + safe_area().top.0))
                        .pl(move || safe_left(tokens::SPACE_6))
                        .pr(move || safe_right(tokens::SPACE_6))
                        .on_touch(move |ev: &TouchEvent| {
                            let Some(pt) = ev.points.first() else {
                                return;
                            };
                            let y = f32::from(pt.page.y);
                            match ev.phase {
                                TouchPhase::Start => {
                                    swipe_start_y.replace(Some(y));
                                }
                                TouchPhase::End => {
                                    if let Some(sy) = swipe_start_y.replace(None)
                                        && y - sy < -36.0
                                        && !presence.closing.get_untracked()
                                    {
                                        close_swipe(false);
                                    }
                                }
                                TouchPhase::Cancel => {
                                    swipe_start_y.replace(None);
                                }
                                TouchPhase::Move => {}
                            }
                        })
                        .flex_col()
                        .gap(px(tokens::SPACE_3))
                .child(
                    view()
                        .w_full()
                        .flex_row()
                        .items_center()
                        .justify_between()
                        .gap(px(tokens::SPACE_2))
                        .child(
                            view()
                                .flex_row()
                                .items_center()
                                .gap(px(tokens::SPACE_2))
                                .child(
                                    view()
                                        .role(AccessibilityRole::Button)
                                        .label("Toggle vibrate")
                                        .focusable(true)
                                        .cursor_pointer()
                                        .px(px(tokens::SPACE_3))
                                        .py(px(tokens::SPACE_1))
                                        .bg(move || {
                                            if is_vibrate.get() {
                                                t.accent()
                                            } else {
                                                t.inset()
                                            }
                                        })
                                        .text_color(move || {
                                            if is_vibrate.get() {
                                                t.on_accent()
                                            } else {
                                                t.foreground()
                                            }
                                        })
                                        .on_press(move || toggle_vib())
                                        .child(caption(text(move || {
                                            if props.silent.get() {
                                                if is_vibrate.get() {
                                                    "vibrate"
                                                } else {
                                                    "silent"
                                                }
                                            } else if is_vibrate.get() {
                                                "ring + vibrate"
                                            } else {
                                                "ring only"
                                            }
                                        }))),
                                ),
                        )
                        .child(
                            view()
                                .flex_row()
                                .items_center()
                                .gap(px(tokens::SPACE_2))
                                .child(
                                    view()
                                        .role(AccessibilityRole::Button)
                                        .label("Expand volume controls")
                                        .focusable(true)
                                        .cursor_pointer()
                                        .size(px(32.0))
                                        .hit_slop(touch_hit_slop(32.0, 32.0))
                                        .items_center()
                                        .justify_center()
                                        .on_press(move || toggle_exp())
                                        .child(dynamic(move || {
                                            icon(if is_expanded.get() {
                                                IconName::ChevronUp
                                            } else {
                                                IconName::ChevronDown
                                            })
                                            .size(px(16.0))
                                        })),
                                )
                                .child(
                                    view()
                                        .role(AccessibilityRole::Button)
                                        .label("Dismiss volume overlay")
                                        .focusable(true)
                                        .cursor_pointer()
                                        .size(px(28.0))
                                        .hit_slop(touch_hit_slop(28.0, 28.0))
                                        .bg(AdaptiveColor::TRANSPARENT)
                                        .items_center()
                                        .justify_center()
                                        .on_press(move || close_btn(false)),
                                ),
                        ),
                )
                .child(r_row)
                .child(when(
                    move || is_expanded.get(),
                    move || {
                        let m_row = render_channel("media + apps", media_val, set_media_exp.clone());
                        view()
                            .flex_col()
                            .gap(px(tokens::SPACE_3))
                            .child(m_row)
                            .child(dynamic(move || {
                                props.media_title.get().map(|track| {
                                    view()
                                        .w_full()
                                        .pt(px(tokens::SPACE_2))
                                        .border_t(px(tokens::HAIRLINE))
                                        .border_color(move || t.border())
                                        .flex_row()
                                        .items_center()
                                        .justify_between()
                                        .gap(px(tokens::SPACE_2))
                                        .child(
                                            view()
                                                .flex_1()
                                                .min_w(px(0.0))
                                                .flex_col()
                                                .child(
                                                    body(text(track))
                                                        .font_weight(FontWeight::SEMIBOLD)
                                                        .number_of_lines(1),
                                                )
                                                .child(dynamic(move || {
                                                    props.media_artist.get().map(|art| {
                                                        caption(text(art))
                                                            .text_color(move || t.subtle())
                                                            .number_of_lines(1)
                                                    })
                                                })),
                                        )
                                        .child(
                                            view()
                                                .flex_row()
                                                .items_center()
                                                .gap(px(tokens::SPACE_2))
                                                .child(
                                                    view()
                                                        .role(AccessibilityRole::Button)
                                                        .label("Previous track")
                                                        .cursor_pointer()
                                                        .size(px(36.0))
                                                        .hit_slop(touch_hit_slop(36.0, 36.0))
                                                        .rounded_full()
                                                        .border_2()
                                                        .border_color(move || t.control_border())
                                                        .items_center()
                                                        .justify_center()
                                                        .on_press(move || {
                                                            bump();
                                                            cx.emit(VolumeOverlayEvent::MediaPrev);
                                                        })
                                                        .child(icon(IconName::SkipPrev).size(px(14.0))),
                                                )
                                                .child(
                                                    view()
                                                        .role(AccessibilityRole::Button)
                                                        .label("Play or pause")
                                                        .cursor_pointer()
                                                        .size(px(40.0))
                                                        .rounded_full()
                                                        .border_2()
                                                        .border_color(move || t.accent())
                                                        .items_center()
                                                        .justify_center()
                                                        .on_press(move || {
                                                            bump();
                                                            cx.emit(VolumeOverlayEvent::MediaToggle);
                                                        })
                                                        .child(dynamic(move || {
                                                            icon(if props.media_playing.get() {
                                                                IconName::Pause
                                                            } else {
                                                                IconName::Play
                                                            })
                                                            .size(px(16.0))
                                                        })),
                                                )
                                                .child(
                                                    view()
                                                        .role(AccessibilityRole::Button)
                                                        .label("Next track")
                                                        .cursor_pointer()
                                                        .size(px(36.0))
                                                        .hit_slop(touch_hit_slop(36.0, 36.0))
                                                        .rounded_full()
                                                        .border_2()
                                                        .border_color(move || t.control_border())
                                                        .items_center()
                                                        .justify_center()
                                                        .on_press(move || {
                                                            bump();
                                                            cx.emit(VolumeOverlayEvent::MediaNext);
                                                        })
                                                        .child(icon(IconName::SkipNext).size(px(14.0))),
                                                ),
                                        )
                                        .into_element()
                                })
                            }))
                    },
                )),
                )
        },
    )
}

// ===========================================================================
// 2. OobeWizard ("hi there" 4-Step Turnstile First-Boot Wizard)
// ===========================================================================

/// Props of [`OobeWizard`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct OobeWizardProps {
    /// Controlled open state of the OOBE setup wizard.
    pub open: Prop<Option<bool>>,
    /// Initial open state when uncontrolled (default `false`).
    #[prop(default)]
    pub default_open: Prop<bool>,
    /// Initial device owner name (default `"Lumia owner"`).
    #[prop(default = "Lumia owner".into())]
    pub initial_name: Prop<SharedString>,
    /// Initial WP8 accent preset (default `WpAccent::Cyan`).
    #[prop(default)]
    pub initial_accent: Prop<WpAccent>,
    /// Initial theme mode (default `ThemeMode::Dark`).
    #[prop(default)]
    pub initial_mode: Prop<ThemeMode>,
}

/// Events emitted by [`OobeWizard`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum OobeWizardEvent {
    /// Emitted when the wizard advances or navigates back (`0..=3`).
    #[args(step)]
    StepChange(u32),
    /// Emitted when the user finishes the 4-step OOBE setup.
    Complete {
        /// Configured owner display name.
        owner_name: SharedString,
        /// Selected theme polarity (`dark` or `light`).
        mode: ThemeMode,
        /// Selected WP8 accent preset.
        accent: WpAccent,
        /// Location services preference.
        location: bool,
        /// Cortana assistant preference.
        cortana: bool,
        /// System sounds preference.
        sounds: bool,
    },
    /// Emitted if the user cancels/skips OOBE setup.
    Cancel,
}

/// Windows Phone `"hi there"` 4-step Turnstile first-boot wizard:
/// greeting, owner name, 20 accents + Dark/Light polarity, and privacy toggles.
#[component]
pub fn OobeWizard(props: OobeWizardProps, cx: Scope<OobeWizardEvent>) -> impl IntoElement {
    let t = scoped_theme();
    let own_open = signal(props.default_open.get_untracked());
    let step = signal(0_u32);
    let owner_name = signal(props.initial_name.get_untracked());
    let picked_accent = signal(props.initial_accent.get_untracked());
    let picked_mode = signal(props.initial_mode.get_untracked());
    let loc_on = signal(true);
    let cortana_on = signal(true);
    let sounds_on = signal(true);

    let is_open = computed(move || props.open.get().unwrap_or_else(|| own_open.get()));
    let presence = WpPresence::with_default(move || is_open.get());

    let step_motion = motion();
    let prev_step = stored(0_u32);
    let was_open = stored(false);
    effect(move || {
        let open = is_open.get();
        let s = step.get();
        let opened_now = open && !was_open.replace(open);
        let prev = prev_step.replace(s);
        if open {
            if opened_now || s >= prev {
                play_motion(&step_motion, turnstile_forward_in());
            } else {
                play_motion(&step_motion, turnstile_back_in());
            }
        }
    });

    let go_step = Rc::new(move |next: u32| {
        let s = next.min(3);
        step.set(s);
        play_sound(WpSound::Tap);
        cx.emit(OobeWizardEvent::StepChange(s));
    });

    let close_wizard = Rc::new(move || {
        if props.open.get_untracked().is_none() {
            own_open.set(false);
        }
    });

    let go_step_back = go_step.clone();
    let close_sys_back = close_wizard.clone();
    bind_system_back(
        move || is_open.get_untracked() && !presence.closing.get_untracked(),
        move || {
            let cur = step.get_untracked();
            if cur > 0 {
                go_step_back(cur - 1);
            } else {
                close_sys_back();
                cx.emit(OobeWizardEvent::Cancel);
            }
        },
    );

    let toggle_switch_row = move |label_str: &'static str, sig: Signal<bool>| {
        view()
            .role(AccessibilityRole::Switch)
            .label(label_str)
            .focusable(true)
            .cursor_pointer()
            .w_full()
            .min_h(px(tokens::TOUCH_TARGET))
            .py(px(tokens::SPACE_2))
            .flex_row()
            .items_center()
            .justify_between()
            .accessibility_state(move || AccessibilityState {
                checked: Some(if sig.get() {
                    Checked::True
                } else {
                    Checked::False
                }),
                ..AccessibilityState::default()
            })
            .on_press(move || sig.update(|v| *v = !*v))
            .child(subtitle(text(label_str)).text_color(move || t.foreground()))
            .child(
                view()
                    .w(px(64.0))
                    .h(px(26.0))
                    .border_2()
                    .border_color(move || t.control_border())
                    .bg(move || t.background())
                    .flex_row()
                    .items_center()
                    .p(px(2.0))
                    .style_when(move || sig.get(), |s| s.justify_end())
                    .style_when(move || !sig.get(), |s| s.justify_start())
                    .child(
                        view()
                            .w(px(18.0))
                            .h_full()
                            .bg(move || t.contrast_bg()),
                    ),
            )
    };

    when(
        move || presence.mounted.get(),
        move || {
            let go_step_next = go_step.clone();
            let go_step_prev = go_step.clone();
            let go_step_submit = go_step.clone();
            let close_cancel = close_wizard.clone();
            let close_esc = close_wizard.clone();
            let close_finish = close_wizard.clone();

            overlay()
                .absolute()
                .inset_0()
                .pointer_events(move || presence.pointer_events())
                .on_cancel(move || {
                    if !presence.closing.get_untracked() {
                        close_esc();
                        cx.emit(OobeWizardEvent::Cancel);
                    }
                })
                .child(
                    view()
                        .size_full()
                        .pointer_events(move || presence.pointer_events())
                        .bind_opacity(&presence.progress)
                        .bg(move || t.background())
                        .text_color(move || t.foreground())
                        .pt(move || px(tokens::SPACE_6 + safe_area().top.0))
                        .pb(move || ime_bottom_inset(tokens::SPACE_6))
                        .pl(move || safe_left(tokens::SPACE_6))
                        .pr(move || safe_right(tokens::SPACE_6))
                        .flex_col()
                        .justify_between()
                .child(
                    view()
                        .w_full()
                        .flex_row()
                        .items_center()
                        .justify_between()
                        .child(
                            caption(text(move || format!("{} / 4", step.get() + 1)))
                                .tabular_nums()
                                .text_color(move || t.subtle()),
                        )
                        .child(
                            view()
                                .role(AccessibilityRole::Button)
                                .label("Skip setup")
                                .cursor_pointer()
                                .px(px(tokens::SPACE_2))
                                .py(px(tokens::SPACE_1))
                                .hit_slop(touch_hit_slop(36.0, 28.0))
                                .on_press(move || {
                                    close_cancel();
                                    cx.emit(OobeWizardEvent::Cancel);
                                })
                                .child(caption(text("skip")).text_color(move || t.subtle())),
                        ),
                )
                .child(
                    wp_perspective_stage(
                        view()
                            .flex_1()
                            .min_h(px(0.0))
                            .w_full()
                            .justify_center(),
                    )
                    .child(
                        view()
                            .w_full()
                            .origin_left()
                            .bind_motion(&step_motion)
                            .child(dynamic(move || match step.get() {
                            0 => view()
                                .flex_col()
                                .gap(px(tokens::SPACE_6))
                                .child(
                                    windows_logo()
                                        .size(56.0)
                                        .text_color(move || t.accent()),
                                )
                                .child(
                                    text("hi there")
                                        .font_family(FONT_DISPLAY)
                                        .font_weight(FontWeight::LIGHT)
                                        .text_size(px(tokens::TYPE_PANORAMA))
                                        .line_height(px(102.0))
                                        .text_color(move || t.foreground()),
                                )
                                .child(
                                    subtitle(text("let's get your Windows Phone ready."))
                                        .text_color(move || t.subtle()),
                                )
                                .into_element(),
                            1 => view()
                                .flex_col()
                                .gap(px(tokens::SPACE_4))
                                .child(header(text("who are you?")).text_color(move || t.foreground()))
                                .child(
                                    body(text("This personalizes your lock screen and Cortana greetings."))
                                        .text_color(move || t.subtle()),
                                )
                                .child(
                                    view()
                                        .w_full()
                                        .h(px(44.0))
                                        .px(px(tokens::SPACE_3))
                                        .bg(move || t.input_idle())
                                        .border(px(tokens::BORDER))
                                        .border_color(move || t.control_border())
                                        .justify_center()
                                        .child(
                                            input()
                                                .w_full()
                                                .value(move || owner_name.get().to_string())
                                                .placeholder("Your name")
                                                .return_key_type(ReturnKeyType::Next)
                                                .text_color(move || t.input_fg())
                                                .on_change(move |v: &str| {
                                                    owner_name.set(v.to_owned().into());
                                                })
                                                .on_submit({
                                                    let next_step = go_step_submit.clone();
                                                    move |_: &str| {
                                                        next_step(2);
                                                    }
                                                }),
                                        ),
                                )
                                .into_element(),
                            2 => {
                                view()
                                    .flex_col()
                                    .gap(px(tokens::SPACE_4))
                                    .child(
                                        header(text("pick a color"))
                                            .text_color(move || t.foreground()),
                                    )
                                    .child(
                                        view()
                                            .grid()
                                            .grid_cols(5)
                                            .gap(px(tokens::SPACE_2))
                                            .children(WpAccent::ALL.iter().copied().map(|ac| {
                                                let selected = move || picked_accent.get() == ac;
                                                let swatch_hex = Theme::dark(ac).accent;
                                                let swatch = AdaptiveColor::new(swatch_hex, swatch_hex);
                                                view()
                                                    .role(AccessibilityRole::Button)
                                                    .label(ac.name())
                                                    .focusable(true)
                                                    .cursor_pointer()
                                                    .h(px(40.0))
                                                    .bg(swatch)
                                                    .border_2()
                                                    .border_color(move || {
                                                        if selected() {
                                                            t.contrast_bg()
                                                        } else {
                                                            AdaptiveColor::TRANSPARENT
                                                        }
                                                    })
                                                    .on_press(move || {
                                                        picked_accent.set(ac);
                                                        set_accent(ac);
                                                    })
                                            })),
                                    )
                                    .child(
                                        view()
                                            .role(AccessibilityRole::Switch)
                                            .label("Dark OLED background")
                                            .cursor_pointer()
                                            .min_h(px(tokens::TOUCH_TARGET))
                                            .flex_row()
                                            .items_center()
                                            .justify_between()
                                            .on_press(move || {
                                                let next = if picked_mode.get_untracked()
                                                    == ThemeMode::Dark
                                                {
                                                    ThemeMode::Light
                                                } else {
                                                    ThemeMode::Dark
                                                };
                                                picked_mode.set(next);
                                                set_mode(next);
                                            })
                                            .child(subtitle(text(move || {
                                                if picked_mode.get() == ThemeMode::Dark {
                                                    "background: dark"
                                                } else {
                                                    "background: light"
                                                }
                                            })))
                                            .child(caption(text("tap to toggle")).text_color(move || t.accent())),
                                    )
                                    .into_element()
                            }
                            _ => view()
                                .flex_col()
                                .gap(px(tokens::SPACE_3))
                                .child(
                                    header(text("a few settings"))
                                        .text_color(move || t.foreground()),
                                )
                                .child(toggle_switch_row("Location services", loc_on))
                                .child(toggle_switch_row("Cortana & search", cortana_on))
                                .child(toggle_switch_row("Metro UI sounds", sounds_on))
                                .into_element(),
                        })),
                    ),
                )
                .child(
                    view()
                        .w_full()
                        .flex_row()
                        .items_center()
                        .justify_between()
                        .gap(px(tokens::SPACE_3))
                        .child(when(
                            move || step.get() > 0,
                            move || {
                                let prev = go_step_prev.clone();
                                wp_action_button(
                                    t,
                                    || "back".into(),
                                    || ButtonVariant::Default,
                                    || false,
                                    move || prev(step.get_untracked().saturating_sub(1)),
                                )
                            },
                        ))
                        .child(dynamic(move || {
                            let is_last = step.get() >= 3;
                            let next_fn = go_step_next.clone();
                            let fin_fn = close_finish.clone();
                            wp_action_button(
                                t,
                                move || if is_last { "finish".into() } else { "next".into() },
                                || ButtonVariant::Primary,
                                || false,
                                move || {
                                    if step.get_untracked() >= 3 {
                                        play_sound(WpSound::Unlock);
                                        trigger_haptic(WpHaptic::Success);
                                        let name = owner_name.get_untracked();
                                        let clean_name: SharedString = if name.trim().is_empty() {
                                            "Lumia owner".into()
                                        } else {
                                            name
                                        };
                                        fin_fn();
                                        cx.emit(OobeWizardEvent::Complete {
                                            owner_name: clean_name,
                                            mode: picked_mode.get_untracked(),
                                            accent: picked_accent.get_untracked(),
                                            location: loc_on.get_untracked(),
                                            cortana: cortana_on.get_untracked(),
                                            sounds: sounds_on.get_untracked(),
                                        });
                                    } else {
                                        next_fn(step.get_untracked() + 1);
                                    }
                                },
                            )
                            .flex_1()
                        })),
                ),
                )
        },
    )
}

// ===========================================================================
// 3. PowerOffCurtain ("Slide down to power off" Curtain)
// ===========================================================================

/// Props of [`PowerOffCurtain`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct PowerOffCurtainProps {
    /// Controlled open state of the power-off curtain.
    pub open: Prop<Option<bool>>,
    /// Initial open state when uncontrolled (default `false`).
    #[prop(default)]
    pub default_open: Prop<bool>,
    /// Vertical drag distance threshold in points to trigger shutdown (default `140.0`).
    #[prop(default = 140.0)]
    pub threshold: Prop<f32>,
}

/// Events emitted by [`PowerOffCurtain`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum PowerOffCurtainEvent {
    /// Emitted when the curtain opens or closes.
    #[args(open)]
    OpenChange(bool),
    /// Emitted when the user drags past `threshold` to power off.
    PowerOff,
    /// Emitted when the user cancels power-off.
    Cancel,
}

/// Full-screen `"slide down to power off"` drag curtain (`z_index = 70`) that tracks
/// pointer/touch drag and transitions to `"Goodbye"` past `threshold`.
#[component]
pub fn PowerOffCurtain(
    props: PowerOffCurtainProps,
    cx: Scope<PowerOffCurtainEvent>,
) -> impl IntoElement {
    let t = scoped_theme();
    let own_open = signal(props.default_open.get_untracked());
    let is_open = computed(move || props.open.get().unwrap_or_else(|| own_open.get()));
    let presence = WpPresence::with_default(move || is_open.get());
    let curtain_y = animated_value(0.0);
    let drag_y_val = stored(0.0_f32);
    let viewport_h = signal(640.0_f32);
    let tracker = VelocityTracker::new();
    let touch_start_y = stored(None::<f32>);
    let goodbye = signal(false);
    let prev_open = stored(false);

    let reset_tracker = tracker.clone();
    effect(move || {
        let open = is_open.get();
        let was_open = prev_open.replace(open);
        if open && !was_open {
            drag_y_val.replace(0.0);
            goodbye.set(false);
            touch_start_y.replace(None);
            reset_tracker.reset();
            if reduce_motion() {
                curtain_y.set(0.0);
            } else {
                curtain_y.set(-48.0);
                let _ = curtain_y.spring(0.0, wp_spring_snappy());
            }
        } else if !open && was_open {
            touch_start_y.replace(None);
            reset_tracker.reset();
            if !reduce_motion() && !goodbye.get_untracked() {
                let _ = curtain_y.spring(-48.0, wp_spring_snappy());
            }
        }
    });

    let set_open = Rc::new(move |next: bool| {
        if !next {
            drag_y_val.replace(0.0);
            goodbye.set(false);
        }
        if props.open.get_untracked().is_none() {
            own_open.set(next);
        }
        cx.emit(PowerOffCurtainEvent::OpenChange(next));
    });

    let finish_tracker = tracker.clone();
    let finish_drag = Rc::new(move || {
        let dy = drag_y_val.get();
        let (_, vy) = finish_tracker.velocity();
        let thresh = props.threshold.get_untracked().max(40.0);
        if dy >= thresh || (dy >= 48.0 && vy > 420.0) {
            let rest_y = 220.0_f32.min((viewport_h.get_untracked() * 0.45).max(160.0));
            drag_y_val.replace(rest_y);
            if reduce_motion() {
                curtain_y.set(rest_y);
            } else {
                let _ = curtain_y.spring(rest_y, wp_spring_gesture(vy));
            }
            goodbye.set(true);
            play_sound(WpSound::Lock);
            trigger_haptic(WpHaptic::Heavy);
            cx.emit(PowerOffCurtainEvent::PowerOff);
        } else {
            drag_y_val.replace(0.0);
            if reduce_motion() {
                curtain_y.set(0.0);
            } else {
                let _ = curtain_y.spring(0.0, wp_spring_gesture(vy));
            }
        }
    });

    when(
        move || presence.mounted.get(),
        move || {
            let cancel_esc = set_open.clone();
            let cancel_key = set_open.clone();
            let finish_touch = finish_drag.clone();
            let finish_wheel = finish_drag.clone();
            let finish_key = finish_drag.clone();
            let t_touch = tracker.clone();

            let curtain_card = attach_wheel_step(
                view()
                    .w_full()
                    .flex_1()
                    .focusable(true)
                    .bg(move || t.background())
                    .text_color(move || t.foreground())
                    .pt(move || px(96.0 + safe_area().top.0))
                    .pb(move || px(tokens::SPACE_6 + safe_area().bottom.0))
                    .pl(move || safe_left(tokens::SPACE_6))
                    .pr(move || safe_right(tokens::SPACE_6))
                    .bind_translate_y(&curtain_y)
                    .flex_col()
                    .items_center()
                    .gap(px(tokens::SPACE_4))
                    .on_key_down(move |ev: &KeyEvent| {
                        if presence.closing.get_untracked() || goodbye.get_untracked() {
                            return;
                        }
                        match ev.key.as_str() {
                            "ArrowDown" | "Enter" => {
                                let thresh = props.threshold.get_untracked().max(40.0);
                                drag_y_val.replace(thresh);
                                finish_key();
                            }
                            "Escape" => {
                                cancel_key(false);
                                cx.emit(PowerOffCurtainEvent::Cancel);
                            }
                            _ => {}
                        }
                    })
                    .on_touch(move |ev: &TouchEvent| {
                        let Some(pt) = ev.points.first() else {
                            return;
                        };
                        let y = f32::from(pt.page.y);
                        match ev.phase {
                            TouchPhase::Start => {
                                if presence.closing.get_untracked()
                                    || goodbye.get_untracked()
                                {
                                    return;
                                }
                                claim_pointer(pt.id);
                                touch_start_y.replace(Some(y));
                                t_touch.reset();
                                t_touch.push(0.0, y, ev.timestamp);
                            }
                            TouchPhase::Move => {
                                if let Some(sy) = touch_start_y.get() {
                                    let max_drag =
                                        (viewport_h.get_untracked() * 0.65).max(260.0);
                                    let dy = (y - sy).clamp(0.0, max_drag);
                                    drag_y_val.replace(dy);
                                    curtain_y.set(dy);
                                    t_touch.push(0.0, y, ev.timestamp);
                                }
                            }
                            TouchPhase::End | TouchPhase::Cancel => {
                                release_pointer(pt.id);
                                if touch_start_y.replace(None).is_some() {
                                    finish_touch();
                                }
                            }
                        }
                    }),
                false,
                move |dir| {
                    if presence.closing.get_untracked() || goodbye.get_untracked() {
                        return;
                    }
                    if dir > 0 {
                        let thresh = props.threshold.get_untracked().max(40.0);
                        let next = (drag_y_val.get() + 48.0).min(thresh);
                        drag_y_val.replace(next);
                        curtain_y.set(next);
                        if next >= thresh {
                            finish_wheel();
                        }
                    } else if drag_y_val.get() > 0.0 {
                        let next = (drag_y_val.get() - 48.0).max(0.0);
                        drag_y_val.replace(next);
                        curtain_y.set(next);
                    }
                },
            );

            overlay()
                .absolute()
                .inset_0()
                .pointer_events(move || presence.pointer_events())
                .on_cancel(move || {
                    if !presence.closing.get_untracked() {
                        cancel_esc(false);
                        cx.emit(PowerOffCurtainEvent::Cancel);
                    }
                })
                .child(
                    view()
                        .size_full()
                        .pointer_events(move || presence.pointer_events())
                        .bind_opacity(&presence.progress)
                        .on_layout(move |b: &Bounds<Points>| {
                            viewport_h.set(b.size.height.0.max(1.0));
                        })
                        .bg(move || t.scrim())
                        .flex_col()
                        .child(
                            curtain_card.child(dynamic(move || {
                                if goodbye.get() {
                                    header(text("Goodbye"))
                                        .text_color(move || t.accent())
                                        .into_element()
                                } else {
                                    view()
                                        .flex_col()
                                        .items_center()
                                        .gap(px(tokens::SPACE_3))
                                        .child(
                                            title(text("slide down to power off"))
                                                .text_color(move || t.foreground()),
                                        )
                                        .child(
                                            icon(IconName::ChevronDown)
                                                .size(px(28.0))
                                                .text_color(move || t.accent()),
                                        )
                                        .child(
                                            icon(IconName::ChevronDown)
                                                .size(px(20.0))
                                                .text_color(move || t.subtle()),
                                        )
                                        .into_element()
                                }
                            })),
                        ),
                )
        },
    )
}

// ===========================================================================
// 4. CortanaOverlay (Global Cortana & Search Layer)
// ===========================================================================

/// Active conversational/voice state of [`CortanaOverlay`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, PropEnum)]
#[non_exhaustive]
pub enum CortanaState {
    /// Resting pulse state awaiting user query.
    #[default]
    Idle,
    /// Active microphone listening ring animation.
    Listening,
    /// Processing/resolving query.
    Thinking,
    /// Speaking response card aloud.
    Speaking,
}

/// Briefing or intent result card rendered inside [`CortanaOverlay`].
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
pub struct CortanaCard {
    /// Unique card identifier.
    pub id: SharedString,
    /// Uppercase category kicker (`"WEATHER"`, `"UPCOMING"`, `"ANSWER"`, ...).
    pub category: SharedString,
    /// Primary card headline.
    pub title: SharedString,
    /// Optional card body details.
    #[prop(skip_none)]
    pub body: Option<SharedString>,
    /// Optional button label for actionable cards.
    #[prop(skip_none)]
    pub action_label: Option<SharedString>,
    /// Optional target app id launched when the card action is pressed.
    #[prop(skip_none)]
    pub action_app: Option<SharedString>,
}

impl CortanaCard {
    /// Creates a new [`CortanaCard`].
    pub fn new(
        id: impl Into<SharedString>,
        category: impl Into<SharedString>,
        title: impl Into<SharedString>,
    ) -> Self {
        Self {
            id: id.into(),
            category: category.into(),
            title: title.into(),
            body: None,
            action_label: None,
            action_app: None,
        }
    }

    /// Sets the card body text.
    pub fn body(mut self, body: impl Into<SharedString>) -> Self {
        self.body = Some(body.into());
        self
    }

    /// Sets the card action label and optional target app id.
    pub fn action(
        mut self,
        label: impl Into<SharedString>,
        app_id: Option<SharedString>,
    ) -> Self {
        self.action_label = Some(label.into());
        self.action_app = app_id;
        self
    }
}

/// Built-in local Cortana intent resolver for time, math expressions, weather,
/// settings toggles, and app launches.
pub fn resolve_cortana_intent(query: &str, kernel: Option<&AppKernel>) -> CortanaCard {
    let trimmed = query.trim();
    let lower = trimmed.to_ascii_lowercase();

    if lower.contains("time") || lower.contains("clock") {
        #[cfg(not(target_arch = "wasm32"))]
        let now_str = chrono::Local::now().format("%H:%M · %A, %B %-d").to_string();
        #[cfg(target_arch = "wasm32")]
        let now_str = "10:25 · Tuesday, December 16".to_owned();
        return CortanaCard::new("intent-time", "TIME", now_str)
            .body("Local system clock")
            .action("open alarms", Some("alarms".into()));
    }

    if lower.contains("weather") || lower.contains("forecast") {
        return CortanaCard::new("intent-weather", "WEATHER", "72°F · Partly Sunny")
            .body("Seattle, WA — High 74°F / Low 58°F")
            .action("open weather", Some("weather".into()));
    }

    if let Some(expr_val) = eval_simple_math(&lower) {
        return CortanaCard::new("intent-calc", "CALCULATOR", format!("= {expr_val}"))
            .body(format!("Evaluated `{trimmed}`"))
            .action("open calculator", Some("calculator".into()));
    }

    if let Some(rest) = lower.strip_prefix("open ").or_else(|| lower.strip_prefix("launch ")) {
        let needle = rest.trim();
        if let Some(k) = kernel {
            let installed = k.lifecycle().installed();
            if let Some(m) = installed.into_iter().find(|m| {
                m.id.eq_ignore_ascii_case(needle)
                    || m.name.to_ascii_lowercase().contains(needle)
            }) {
                let id = m.id.clone();
                let name = m.name.clone();
                if k.lifecycle().is_installed(&id) {
                    match k.launch(&id, None) {
                        Ok(_) => {
                            return CortanaCard::new(
                                "intent-launch",
                                "APP LAUNCH",
                                format!("Opening {name}"),
                            )
                            .body(format!("Launched `{id}`"))
                            .action(format!("open {name}"), Some(id));
                        }
                        Err(reason) => {
                            return CortanaCard::new(
                                "intent-launch",
                                "APP LAUNCH",
                                format!("{name} could not be launched"),
                            )
                            .body(reason)
                            .action("open store", Some("store".into()));
                        }
                    }
                }
            }
            if let Some(m) = k.manifests().into_iter().find(|m| {
                m.id.eq_ignore_ascii_case(needle)
                    || m.name.to_ascii_lowercase().contains(needle)
            }) {
                return CortanaCard::new(
                    "intent-launch",
                    "APP LAUNCH",
                    format!("{} is not installed", m.name),
                )
                .body(format!("Install `{}` from Store first", m.id))
                .action("open store", Some("store".into()));
            }
            return CortanaCard::new(
                "intent-launch",
                "APP LAUNCH",
                format!("{needle} is not installed"),
            )
            .body("No matching installed app was found")
            .action("open store", Some("store".into()));
        }
        return CortanaCard::new("intent-launch", "APP LAUNCH", format!("Open {needle}"))
            .action(format!("open {needle}"), Some(needle.to_owned().into()));
    }

    if lower.contains("wifi") || lower.contains("wi-fi") {
        let turn_on = !lower.contains("off");
        if let Some(k) = kernel {
            k.settings().update(|s| s.wifi = turn_on);
        }
        return CortanaCard::new(
            "intent-wifi",
            "SETTINGS",
            if turn_on { "Wi-Fi turned on" } else { "Wi-Fi turned off" },
        )
        .action("wi-fi settings", Some("settings".into()));
    }

    if lower.contains("bluetooth") {
        let turn_on = !lower.contains("off");
        if let Some(k) = kernel {
            k.settings().update(|s| s.bluetooth = turn_on);
        }
        return CortanaCard::new(
            "intent-bt",
            "SETTINGS",
            if turn_on {
                "Bluetooth turned on"
            } else {
                "Bluetooth turned off"
            },
        )
        .action("bluetooth settings", Some("settings".into()));
    }

    CortanaCard::new(
        "intent-search",
        "BING & PHONE SEARCH",
        if trimmed.is_empty() {
            "How can I help?".to_owned()
        } else {
            format!("Results for \"{trimmed}\"")
        },
    )
    .body("Try asking: \"what time is it\", \"weather\", \"42 * 3\", or \"open settings\".")
}

fn eval_simple_math(raw: &str) -> Option<f64> {
    let cleaned = raw.trim().trim_start_matches("calculate ").trim();
    for (op, func) in [
        ('+', (|a: f64, b: f64| Some(a + b)) as fn(f64, f64) -> Option<f64>),
        ('-', |a, b| Some(a - b)),
        ('*', |a, b| Some(a * b)),
        ('/', |a, b| (b != 0.0).then_some(a / b)),
    ] {
        if let Some((lhs, rhs)) = cleaned.split_once(op)
            && let (Ok(a), Ok(b)) = (lhs.trim().parse::<f64>(), rhs.trim().parse::<f64>())
        {
            return func(a, b);
        }
    }
    None
}

/// Props of [`CortanaOverlay`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct CortanaOverlayProps {
    /// Controlled open state of the Cortana overlay.
    pub open: Prop<Option<bool>>,
    /// Initial open state when uncontrolled (default `false`).
    #[prop(default)]
    pub default_open: Prop<bool>,
    /// Owner display name used in Cortana greeting.
    pub owner_name: Prop<Option<SharedString>>,
    /// Controlled Cortana listening/thinking state.
    pub state: Prop<Option<CortanaState>>,
    /// Controlled search/prompt query string.
    pub query: Prop<Option<SharedString>>,
    /// Briefing or answer cards shown in the stream.
    #[prop(default)]
    pub cards: Prop<Vec<CortanaCard>>,
    /// Shows the Notebook button in the header (default `true`).
    #[prop(default = true)]
    pub show_notebook: Prop<bool>,
}

/// Events emitted by [`CortanaOverlay`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CortanaOverlayEvent {
    /// Emitted when the Cortana overlay opens or closes.
    #[args(open)]
    OpenChange(bool),
    /// Emitted when a text query or quick suggestion chip is submitted.
    #[args(query)]
    Submit(SharedString),
    /// Emitted when the microphone / pulse orb is toggled.
    VoiceToggle,
    /// Emitted when an action button on a [`CortanaCard`] is pressed.
    #[args(id)]
    CardAction(SharedString),
    /// Emitted when Cortana's Notebook icon is pressed.
    OpenNotebook,
}

fn default_cortana_cards(owner: Option<&str>) -> Vec<CortanaCard> {
    let who = owner.unwrap_or("there");
    vec![
        CortanaCard::new("greet", "DAILY BRIEFING", format!("Hi {who}, ready when you are"))
            .body("Here's your quick snapshot for today."),
        CortanaCard::new("weather", "WEATHER", "72°F · Partly Sunny in Seattle")
            .body("No rain expected until late tonight.")
            .action("open weather", Some("weather".into())),
        CortanaCard::new("upcoming", "UPCOMING", "Team Sync · 2:00 PM")
            .body("Studio B · Redmond Campus")
            .action("open calendar", Some("calendar".into())),
    ]
}

/// Full-screen Windows Phone Cortana & Global Search layer featuring a
/// breathing dual-ring pulse orb, Notebook trigger, local intent answer cards,
/// suggestion chips, and bottom input + Mic bar.
#[component]
pub fn CortanaOverlay(
    props: CortanaOverlayProps,
    cx: Scope<CortanaOverlayEvent>,
) -> impl IntoElement {
    let t = scoped_theme();
    let own_open = signal(props.default_open.get_untracked());
    let own_state = signal(CortanaState::Idle);
    let own_query = signal(SharedString::default());
    let local_answer = signal(None::<CortanaCard>);

    let is_open = computed(move || props.open.get().unwrap_or_else(|| own_open.get()));
    let presence = WpPresence::with_default(move || is_open.get());
    let slide_y = presence.progress.interpolate(&[0.0, 1.0], &[24.0, 0.0]);
    let active_state = computed(move || props.state.get().unwrap_or_else(|| own_state.get()));
    let active_query = computed(move || props.query.get().unwrap_or_else(|| own_query.get()));

    let set_open = Rc::new(move |next: bool| {
        if props.open.get_untracked().is_none() {
            own_open.set(next);
        }
        cx.emit(CortanaOverlayEvent::OpenChange(next));
    });

    let submit_query = Rc::new(move |q: SharedString| {
        let trimmed = q.trim();
        if trimmed.is_empty() {
            return;
        }
        play_sound(WpSound::Tap);
        let kernel = crate::kernel::use_app_kernel();
        let card = resolve_cortana_intent(trimmed, kernel.as_ref());
        local_answer.set(Some(card));
        cx.emit(CortanaOverlayEvent::Submit(trimmed.to_owned().into()));
    });

    when(
        move || presence.mounted.get(),
        move || {
            let close_btn = set_open.clone();
            let close_esc = set_open.clone();
            let submit_input = submit_query.clone();
            let submit_btn = submit_query.clone();
            let submit_chip = submit_query.clone();

            let outer_motion = motion();
            let inner_motion = motion();
            let ripple_motion = motion();
            let band_motion = motion();
            let anim_active =
                computed(move || is_open.get() && !loops_paused() && !reduce_motion());

            effect(move || {
                outer_motion.reset();
                inner_motion.reset();
                ripple_motion.reset();
                band_motion.reset();
                if !anim_active.get() {
                    return;
                }
                match active_state.get() {
                    CortanaState::Idle => {
                        let _ = outer_motion.play_ignoring_reduce_motion(
                            MotionSpec::new(
                                KeyframeTiming::new(2200.0)
                                    .easing(wp_ease_out())
                                    .infinite(),
                            )
                            .values(MotionChannel::Scale, [1.0, 1.08, 1.0]),
                        );
                        let _ = inner_motion.play_ignoring_reduce_motion(
                            MotionSpec::new(
                                KeyframeTiming::new(2200.0)
                                    .easing(wp_ease_out())
                                    .infinite(),
                            )
                            .values(MotionChannel::Scale, [1.0, 0.88, 1.0]),
                        );
                    }
                    CortanaState::Listening => {
                        let _ = outer_motion.play_ignoring_reduce_motion(
                            MotionSpec::new(
                                KeyframeTiming::new(900.0)
                                    .easing(wp_ease_out())
                                    .infinite(),
                            )
                            .values(MotionChannel::Scale, [1.0, 1.12, 1.0]),
                        );
                        let _ = inner_motion.play_ignoring_reduce_motion(
                            MotionSpec::new(
                                KeyframeTiming::new(900.0)
                                    .easing(wp_ease_out())
                                    .infinite(),
                            )
                            .values(MotionChannel::Scale, [1.0, 0.82, 1.0]),
                        );
                        let _ = ripple_motion.play_ignoring_reduce_motion(
                            MotionSpec::new(
                                KeyframeTiming::new(1300.0)
                                    .easing(wp_ease_out())
                                    .infinite(),
                            )
                            .values(MotionChannel::Scale, [1.0, 1.65])
                            .values(MotionChannel::Opacity, [0.55, 0.0]),
                        );
                        let _ = band_motion.play_ignoring_reduce_motion(
                            MotionSpec::new(
                                KeyframeTiming::new(900.0)
                                    .easing(wp_ease_out())
                                    .infinite(),
                            )
                            .values(MotionChannel::Opacity, [0.45, 1.0, 0.45]),
                        );
                    }
                    CortanaState::Thinking => {
                        let _ = outer_motion.play_ignoring_reduce_motion(
                            MotionSpec::new(
                                KeyframeTiming::new(1100.0)
                                    .easing(Easing::Linear)
                                    .infinite(),
                            )
                            .values(MotionChannel::Rotate, [0.0, 360.0]),
                        );
                        let _ = inner_motion.play_ignoring_reduce_motion(
                            MotionSpec::new(
                                KeyframeTiming::new(1100.0)
                                    .easing(wp_ease_out())
                                    .infinite(),
                            )
                            .values(MotionChannel::Scale, [0.92, 1.06, 0.92]),
                        );
                        let _ = band_motion.play_ignoring_reduce_motion(
                            MotionSpec::new(
                                KeyframeTiming::new(1100.0)
                                    .easing(Easing::Linear)
                                    .infinite(),
                            )
                            .values(MotionChannel::Opacity, [0.35, 1.0, 0.35]),
                        );
                    }
                    CortanaState::Speaking => {
                        let _ = outer_motion.play_ignoring_reduce_motion(
                            MotionSpec::new(
                                KeyframeTiming::new(600.0)
                                    .easing(wp_ease_out())
                                    .infinite(),
                            )
                            .values(MotionChannel::Scale, [0.96, 1.08, 0.96]),
                        );
                        let _ = inner_motion.play_ignoring_reduce_motion(
                            MotionSpec::new(
                                KeyframeTiming::new(750.0)
                                    .easing(wp_ease_out())
                                    .infinite(),
                            )
                            .values(MotionChannel::Scale, [0.86, 1.12, 0.86]),
                        );
                    }
                }
            });

            overlay()
                .absolute()
                .inset_0()
                .pointer_events(move || presence.pointer_events())
                .on_cancel(move || {
                    if !presence.closing.get_untracked() {
                        close_esc(false);
                    }
                })
                .child(
                    view()
                        .relative()
                        .size_full()
                        .pointer_events(move || presence.pointer_events())
                        .bind_opacity(&presence.progress)
                        .bind_translate_y(&slide_y)
                        .bg(move || t.background())
                        .text_color(move || t.foreground())
                        .pt(move || px(tokens::SPACE_6 + safe_area().top.0))
                        .pb(move || ime_bottom_inset(tokens::SPACE_6))
                        .pl(move || safe_left(tokens::SPACE_6))
                        .pr(move || safe_right(tokens::SPACE_6))
                        .flex_col()
                        .gap(px(tokens::SPACE_4))
                // Signature WP8.1 full-width 3pt top Accent band (pulses in Listening/Thinking)
                .child(
                    view()
                        .absolute()
                        .top_0()
                        .left_0()
                        .right_0()
                        .h(px(3.0))
                        .pointer_events(PointerEvents::None)
                        .bg(move || t.accent().opacity(0.35))
                        .child(
                            view()
                                .size_full()
                                .bg(move || match active_state.get() {
                                    CortanaState::Listening | CortanaState::Thinking => {
                                        t.accent_light()
                                    }
                                    _ => t.accent(),
                                })
                                .bind_motion(&band_motion),
                        ),
                )
                // Top minimal header + right Notebook / Close buttons
                .child(
                    view()
                        .w_full()
                        .min_h(px(56.0))
                        .flex_row()
                        .items_center()
                        .justify_between()
                        .child(
                            caption(text("cortana"))
                                .text_color(move || t.subtle()),
                        )
                        .child(
                            view()
                                .flex_row()
                                .items_center()
                                .gap(px(tokens::SPACE_2))
                                .child(when(
                                    move || props.show_notebook.get(),
                                    move || {
                                        view()
                                            .role(AccessibilityRole::Button)
                                            .label("Cortana Notebook")
                                            .focusable(true)
                                            .cursor_pointer()
                                            .size(px(36.0))
                                            .hit_slop(touch_hit_slop(36.0, 36.0))
                                            .items_center()
                                            .justify_center()
                                            .on_press(move || {
                                                cx.emit(CortanaOverlayEvent::OpenNotebook);
                                            })
                                            .child(icon(IconName::Settings).size(px(18.0)))
                                    },
                                ))
                                .child(
                                    view()
                                        .role(AccessibilityRole::Button)
                                        .label("Close Cortana")
                                        .focusable(true)
                                        .cursor_pointer()
                                        .size(px(36.0))
                                        .hit_slop(touch_hit_slop(36.0, 36.0))
                                        .items_center()
                                        .justify_center()
                                        .on_press(move || close_btn(false))
                                        .child(icon(IconName::Close).size(px(18.0))),
                                ),
                        ),
                )
                // Signature centered glowing Cortana concentric ring + prompt
                .child(
                    view()
                        .w_full()
                        .py(px(tokens::SPACE_2))
                        .flex_col()
                        .items_center()
                        .gap(px(tokens::SPACE_3))
                        .child(
                            view()
                                .role(AccessibilityRole::Button)
                                .label("Cortana voice")
                                .focusable(true)
                                .cursor_pointer()
                                .size(px(96.0))
                                .items_center()
                                .justify_center()
                                .on_press(move || {
                                    if props.state.get_untracked().is_none() {
                                        let next = match own_state.get_untracked() {
                                            CortanaState::Listening => CortanaState::Idle,
                                            _ => CortanaState::Listening,
                                        };
                                        own_state.set(next);
                                    }
                                    cx.emit(CortanaOverlayEvent::VoiceToggle);
                                })
                                .child(
                                    view()
                                        .relative()
                                        .size(px(88.0))
                                        .items_center()
                                        .justify_center()
                                        // Expanding ripple ring (Listening state)
                                        .child(when(
                                            move || active_state.get() == CortanaState::Listening,
                                            move || {
                                                view()
                                                    .absolute()
                                                    .inset_0()
                                                    .rounded_full()
                                                    .border(px(2.0))
                                                    .border_color(move || t.accent_light())
                                                    .pointer_events(PointerEvents::None)
                                                    .bind_motion(&ripple_motion)
                                            },
                                        ))
                                        // Faint guide halo visible during Thinking gapped spin
                                        .child(when(
                                            move || active_state.get() == CortanaState::Thinking,
                                            move || {
                                                view()
                                                    .absolute()
                                                    .inset_0()
                                                    .rounded_full()
                                                    .border(px(5.0))
                                                    .border_color(move || t.accent().opacity(0.22))
                                                    .pointer_events(PointerEvents::None)
                                            },
                                        ))
                                        // Independent outer ring (gapped dual-arc when Thinking)
                                        .child(
                                            view()
                                                .absolute()
                                                .inset_0()
                                                .rounded_full()
                                                .style_with(move |s| {
                                                    if active_state.get() == CortanaState::Thinking {
                                                        s.border_t(px(5.0))
                                                            .border_b(px(5.0))
                                                            .border_l(px(0.0))
                                                            .border_r(px(0.0))
                                                            .border_color(move || t.accent())
                                                    } else {
                                                        s.border(px(5.0))
                                                            .border_color(move || t.accent())
                                                    }
                                                })
                                                .pointer_events(PointerEvents::None)
                                                .bind_motion(&outer_motion),
                                        )
                                        // Independent inner ring (counter-phase pulse / speech cadence)
                                        .child(
                                            view()
                                                .size(px(60.0))
                                                .rounded_full()
                                                .border(px(5.0))
                                                .border_color(move || t.accent_light())
                                                .bg(move || t.accent().opacity(0.18))
                                                .pointer_events(PointerEvents::None)
                                                .bind_motion(&inner_motion),
                                        ),
                                ),
                        )
                        .child(
                            crate::foundation::subheader(text(move || match active_state.get() {
                                CortanaState::Idle => "what can i help with?",
                                CortanaState::Listening => "listening...",
                                CortanaState::Thinking => "thinking...",
                                CortanaState::Speaking => "speaking...",
                            }))
                            .text_color(move || t.foreground()),
                        ),
                )
                // Borderless Metro digest cards + "try asking me"
                .child(
                    wp_scroll()
                        .flex_1()
                        .min_h(px(0.0))
                        .scrollbar(false)
                        .child(
                            view()
                                .flex_col()
                                .gap(px(tokens::SPACE_4))
                                .child(dynamic(move || {
                                    local_answer.get().map(|card| {
                                        let cid = card.id.clone();
                                        view()
                                            .w_full()
                                            .pl(px(tokens::SPACE_3))
                                            .border_l(px(tokens::ACCENT_BAR))
                                            .border_color(move || t.accent())
                                            .flex_col()
                                            .gap(px(tokens::SPACE_1))
                                            .child(
                                                caption(text(card.category.to_lowercase()))
                                                    .text_color(move || t.accent()),
                                            )
                                            .child(title(text(card.title)))
                                            .child(card.body.map(|b| {
                                                body(text(b)).text_color(move || t.subtle())
                                            }))
                                            .child(card.action_label.map(|lbl| {
                                                let cid_act = cid.clone();
                                                let lbl_s = stored(lbl);
                                                view()
                                                    .pt(px(tokens::SPACE_2))
                                                    .child(wp_action_button(
                                                        t,
                                                        move || lbl_s.get(),
                                                        || ButtonVariant::Primary,
                                                        || false,
                                                        move || {
                                                            cx.emit(
                                                                CortanaOverlayEvent::CardAction(
                                                                    cid_act.clone(),
                                                                ),
                                                            );
                                                        },
                                                    ))
                                            }))
                                            .into_element()
                                    })
                                }))
                                .child(dynamic(move || {
                                    let caller_cards = props.cards.get();
                                    let list = if caller_cards.is_empty() {
                                        let owner = props.owner_name.get();
                                        default_cortana_cards(owner.as_deref())
                                    } else {
                                        caller_cards
                                    };
                                    view()
                                        .flex_col()
                                        .gap(px(tokens::SPACE_4))
                                        .children(list.into_iter().map(|card| {
                                            let cid = card.id.clone();
                                            view()
                                                .w_full()
                                                .flex_col()
                                                .gap(px(tokens::SPACE_1))
                                                .child(
                                                    caption(text(card.category.to_lowercase()))
                                                        .text_color(move || t.accent()),
                                                )
                                                .child(subtitle(text(card.title)))
                                                .child(card.body.map(|b| {
                                                    body(text(b)).text_color(move || t.subtle())
                                                }))
                                                .child(card.action_label.map(|lbl| {
                                                    let cid_act = cid.clone();
                                                    view()
                                                        .role(AccessibilityRole::Button)
                                                        .cursor_pointer()
                                                        .pt(px(tokens::SPACE_1))
                                                        .on_press(move || {
                                                            cx.emit(
                                                                CortanaOverlayEvent::CardAction(
                                                                    cid_act.clone(),
                                                                ),
                                                            );
                                                        })
                                                        .child(
                                                            caption(text(lbl.to_lowercase()))
                                                                .text_color(move || t.accent()),
                                                        )
                                                }))
                                        }))
                                        .into_element()
                                }))
                                .child(
                                    view()
                                        .flex_col()
                                        .gap(px(tokens::SPACE_2))
                                        .child(
                                            caption(text("try asking me"))
                                                .text_color(move || t.subtle()),
                                        )
                                        .child(
                                            view()
                                                .flex_row()
                                                .flex_wrap()
                                                .gap(px(tokens::SPACE_2))
                                                .children(
                                                    [
                                                        "what time is it",
                                                        "weather",
                                                        "42 * 3",
                                                        "open settings",
                                                    ]
                                                    .into_iter()
                                                    .map(move |prompt| {
                                                        let sub = submit_chip.clone();
                                                        view()
                                                            .role(AccessibilityRole::Button)
                                                            .cursor_pointer()
                                                            .px(px(tokens::SPACE_3))
                                                            .py(px(tokens::SPACE_2))
                                                            .bg(move || t.inset())
                                                            .on_press(move || sub(prompt.into()))
                                                            .child(body(text(prompt)))
                                                    }),
                                                ),
                                        ),
                                ),
                        ),
                )
                // Bottom query input + Mic button
                .child(
                    view()
                        .w_full()
                        .flex_row()
                        .items_center()
                        .gap(px(tokens::SPACE_2))
                        .child(
                            view()
                                .flex_1()
                                .h(px(44.0))
                                .px(px(tokens::SPACE_3))
                                .bg(move || t.input_idle())
                                .border(px(tokens::BORDER))
                                .border_color(move || t.control_border())
                                .flex_row()
                                .items_center()
                                .child(
                                    input()
                                        .flex_1()
                                        .value(move || active_query.get().to_string())
                                        .placeholder("ask Cortana or search...")
                                        .return_key_type(ReturnKeyType::Search)
                                        .text_color(move || t.input_fg())
                                        .on_change(move |v: &str| {
                                            if props.query.get_untracked().is_none() {
                                                own_query.set(v.to_owned().into());
                                            }
                                        })
                                        .on_submit(move |v: &str| {
                                            submit_input(v.to_owned().into());
                                        }),
                                ),
                        )
                        .child(
                            view()
                                .role(AccessibilityRole::Button)
                                .label("Ask Cortana")
                                .focusable(true)
                                .cursor_pointer()
                                .size(px(44.0))
                                .bg(move || t.accent())
                                .items_center()
                                .justify_center()
                                .on_press(move || submit_btn(active_query.get_untracked()))
                                .child(
                                    icon(IconName::Search)
                                        .size(px(18.0))
                                        .text_color(move || t.on_accent()),
                                ),
                        )
                        .child(
                            view()
                                .role(AccessibilityRole::Button)
                                .label("Voice input")
                                .focusable(true)
                                .cursor_pointer()
                                .size(px(44.0))
                                .rounded_full()
                                .border_2()
                                .border_color(move || t.control_border())
                                .items_center()
                                .justify_center()
                                .on_press(move || cx.emit(CortanaOverlayEvent::VoiceToggle))
                                .child(
                                    icon(IconName::Mic)
                                        .size(px(18.0))
                                        .text_color(move || t.foreground()),
                                ),
                        ),
                ),
                )
        },
    )
}

// ===========================================================================
// 5. IncomingCallBanner & PhoneCallScreen
// ===========================================================================

/// Props of [`IncomingCallBanner`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct IncomingCallBannerProps {
    /// Controlled open state of the incoming call banner.
    pub open: Prop<Option<bool>>,
    /// Initial open state when uncontrolled (default `false`).
    #[prop(default)]
    pub default_open: Prop<bool>,
    /// Caller display name.
    pub caller_name: Prop<SharedString>,
    /// Caller phone number.
    pub caller_number: Prop<SharedString>,
    /// Optional line label (e.g. `"mobile"` or `"work"`).
    pub caller_label: Prop<Option<SharedString>>,
}

/// Events emitted by [`IncomingCallBanner`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum IncomingCallBannerEvent {
    /// Emitted when the incoming call banner opens or closes.
    #[args(open)]
    OpenChange(bool),
    /// Emitted when the user presses `"answer"`.
    Answer,
    /// Emitted when the user presses `"ignore"`.
    Ignore,
    /// Emitted when the user presses `"text reply"`.
    TextReply,
}

/// Top-docked Windows Phone incoming call curtain (`answer`, `ignore`, `text reply`).
#[component]
pub fn IncomingCallBanner(
    props: IncomingCallBannerProps,
    cx: Scope<IncomingCallBannerEvent>,
) -> impl IntoElement {
    let t = scoped_theme();
    let own_open = signal(props.default_open.get_untracked());
    let is_open = computed(move || props.open.get().unwrap_or_else(|| own_open.get()));

    let close_it = Rc::new(move || {
        if props.open.get_untracked().is_none() {
            own_open.set(false);
        }
        cx.emit(IncomingCallBannerEvent::OpenChange(false));
    });

    let presence = WpPresence::with_default(move || is_open.get());
    let slide_y = presence.progress.interpolate(&[0.0, 1.0], &[-56.0, 0.0]);

    when(
        move || presence.mounted.get(),
        move || {
            let close_ans = close_it.clone();
            let close_ign = close_it.clone();
            let close_txt = close_it.clone();
            let close_esc = close_it.clone();
            let close_swipe = close_it.clone();
            let close_key = close_it.clone();
            let swipe_start_y = stored(None::<f32>);
            overlay()
                .absolute()
                .top_0()
                .left_0()
                .right_0()
                .pointer_events(move || presence.pointer_events())
                .on_cancel(move || {
                    if !presence.closing.get_untracked() {
                        close_esc();
                        cx.emit(IncomingCallBannerEvent::Ignore);
                    }
                })
                .child(
                    view()
                        .w_full()
                        .focusable(true)
                        .pointer_events(move || presence.pointer_events())
                        .bind_opacity(&presence.progress)
                        .bind_translate_y(&slide_y)
                        .bg(move || t.chrome())
                        .text_color(move || t.foreground())
                        .py(px(tokens::SPACE_6))
                        .pt(move || px(tokens::SPACE_6 + safe_area().top.0))
                        .pl(move || safe_left(tokens::SPACE_6))
                        .pr(move || safe_right(tokens::SPACE_6))
                        .on_touch(move |ev: &TouchEvent| {
                            let Some(pt) = ev.points.first() else {
                                return;
                            };
                            let y = f32::from(pt.page.y);
                            match ev.phase {
                                TouchPhase::Start => {
                                    swipe_start_y.replace(Some(y));
                                }
                                TouchPhase::End => {
                                    if let Some(sy) = swipe_start_y.replace(None)
                                        && !presence.closing.get_untracked()
                                    {
                                        let dy = y - sy;
                                        if dy < -36.0 {
                                            close_swipe();
                                            cx.emit(IncomingCallBannerEvent::Ignore);
                                        } else if dy > 48.0 {
                                            play_sound(WpSound::Tap);
                                            close_swipe();
                                            cx.emit(IncomingCallBannerEvent::Answer);
                                        }
                                    }
                                }
                                TouchPhase::Cancel => {
                                    swipe_start_y.replace(None);
                                }
                                TouchPhase::Move => {}
                            }
                        })
                        .on_key_down(move |ev: &KeyEvent| {
                            if presence.closing.get_untracked() {
                                return;
                            }
                            match ev.key.as_str() {
                                "Enter" => {
                                    play_sound(WpSound::Tap);
                                    close_key();
                                    cx.emit(IncomingCallBannerEvent::Answer);
                                }
                                "Escape" => {
                                    close_key();
                                    cx.emit(IncomingCallBannerEvent::Ignore);
                                }
                                _ => {}
                            }
                        })
                        .flex_col()
                        .gap(px(tokens::SPACE_3))
                .child(
                    view()
                        .flex_col()
                        .gap(px(tokens::SPACE_1))
                        .child(
                            caption(text("incoming call"))
                                .text_color(move || t.accent()),
                        )
                        .child(title(text(move || props.caller_name.get())))
                        .child(
                            view()
                                .flex_row()
                                .items_center()
                                .gap(px(tokens::SPACE_2))
                                .child(
                                    body(text(move || props.caller_number.get()))
                                        .tabular_nums()
                                        .text_color(move || t.subtle()),
                                )
                                .child(dynamic(move || {
                                    props.caller_label.get().map(|lbl| {
                                        caption(text(lbl)).text_color(move || t.dim())
                                    })
                                })),
                        ),
                )
                .child(
                    view()
                        .w_full()
                        .flex_row()
                        .gap(px(tokens::SPACE_2))
                        .child(
                            wp_action_button(
                                t,
                                || "answer".into(),
                                || ButtonVariant::Primary,
                                || false,
                                move || {
                                    play_sound(WpSound::Tap);
                                    close_ans();
                                    cx.emit(IncomingCallBannerEvent::Answer);
                                },
                            )
                            .flex_1(),
                        )
                        .child(
                            wp_action_button(
                                t,
                                || "ignore".into(),
                                || ButtonVariant::Danger,
                                || false,
                                move || {
                                    close_ign();
                                    cx.emit(IncomingCallBannerEvent::Ignore);
                                },
                            )
                            .flex_1(),
                        )
                        .child(wp_action_button(
                            t,
                            || "text reply".into(),
                            || ButtonVariant::Default,
                            || false,
                            move || {
                                close_txt();
                                cx.emit(IncomingCallBannerEvent::TextReply);
                            },
                        )),
                ),
                )
        },
    )
}

/// Execution state of an active call displayed in [`PhoneCallScreen`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, PropEnum)]
#[non_exhaustive]
pub enum PhoneCallState {
    /// Outgoing call dialing.
    Dialing,
    /// Incoming or remote ringing.
    Ringing,
    /// Call connected and active.
    #[default]
    Connected,
    /// Call placed on hold.
    OnHold,
    /// Call terminated.
    Ended,
}

impl PhoneCallState {
    fn label(self) -> &'static str {
        match self {
            Self::Dialing => "dialing...",
            Self::Ringing => "ringing...",
            Self::Connected => "connected",
            Self::OnHold => "on hold",
            Self::Ended => "call ended",
        }
    }
}

/// Props of [`PhoneCallScreen`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct PhoneCallScreenProps {
    /// Controlled open state of the full-screen Phone Call UI.
    pub open: Prop<Option<bool>>,
    /// Remote party display name.
    pub caller_name: Prop<SharedString>,
    /// Remote party phone number.
    pub caller_number: Prop<SharedString>,
    /// Call state (`dialing`, `ringing`, `connected`, `on-hold`, `ended`).
    #[prop(default)]
    pub call_state: Prop<PhoneCallState>,
    /// Elapsed call duration in seconds (rendered with `tabular_nums`).
    #[prop(default)]
    pub duration_seconds: Prop<u32>,
    /// Microphone mute state.
    #[prop(default)]
    pub muted: Prop<bool>,
    /// Speakerphone state.
    #[prop(default)]
    pub speaker: Prop<bool>,
    /// Hold state.
    #[prop(default)]
    pub on_hold: Prop<bool>,
    /// Bluetooth audio routing state.
    #[prop(default)]
    pub bluetooth: Prop<bool>,
    /// Shows the inline DTMF [`PhoneDialerPad`](super::soft_input::PhoneDialerPad) when `true`.
    #[prop(default)]
    pub keypad_open: Prop<bool>,
}

/// Events emitted by [`PhoneCallScreen`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum PhoneCallScreenEvent {
    /// Emitted when `"end call"` is pressed.
    EndCall,
    /// Emitted when `"mute"` is toggled.
    #[args(muted)]
    MuteToggle(bool),
    /// Emitted when `"speaker"` is toggled.
    #[args(speaker)]
    SpeakerToggle(bool),
    /// Emitted when `"hold"` is toggled.
    #[args(on_hold)]
    HoldToggle(bool),
    /// Emitted when `"bluetooth"` is toggled.
    #[args(bluetooth)]
    BluetoothToggle(bool),
    /// Emitted when `"add call"` is pressed.
    AddCall,
    /// Emitted when a DTMF digit is pressed on the inline keypad.
    #[args(digit)]
    Dtmf(SharedString),
}

fn format_call_duration(secs: u32) -> String {
    let mins = secs / 60;
    let rem = secs % 60;
    format!("{mins:02}:{rem:02}")
}

/// Full-screen Windows Phone Phone Call UI featuring caller identity,
/// `tabular_nums` duration counter, authentic 6-button call control grid
/// (`speaker`, `mute`, `hold`, `add call`, `keypad`, `bluetooth`), inline DTMF
/// [`PhoneDialerPad`](super::soft_input::PhoneDialerPad), and full-width `danger` `"end call"` button.
#[component]
pub fn PhoneCallScreen(
    props: PhoneCallScreenProps,
    cx: Scope<PhoneCallScreenEvent>,
) -> impl IntoElement {
    let t = scoped_theme();
    let own_keypad = signal(false);
    let show_keypad = computed(move || props.keypad_open.get() || own_keypad.get());
    let is_open = computed(move || props.open.get().unwrap_or(false));
    let presence = WpPresence::with_default(move || is_open.get());
    let slide_y = presence.progress.interpolate(&[0.0, 1.0], &[24.0, 0.0]);

    when(
        move || presence.mounted.get(),
        move || {
            let call_btn = |lbl: &'static str,
                            ic: IconName,
                            active_fn: Rc<dyn Fn() -> bool>,
                            on_tap: Rc<dyn Fn()>| {
                let a_bg = active_fn.clone();
                let a_fg = active_fn;
                transition_colors(
                    view()
                        .role(AccessibilityRole::Button)
                        .label(lbl)
                        .focusable(true)
                        .cursor_pointer()
                        .w_full()
                        .h(px(72.0))
                        .p(px(tokens::SPACE_2))
                        .bg(move || {
                            if a_bg() {
                                t.accent()
                            } else {
                                t.inset()
                            }
                        })
                        .text_color(move || {
                            if a_fg() {
                                t.on_accent()
                            } else {
                                t.foreground()
                            }
                        })
                        .flex_col()
                        .items_center()
                        .justify_center()
                        .gap(px(tokens::SPACE_1))
                        .active(|s| press_tilt(s, || false))
                        .on_press(move || on_tap()),
                )
                .child(icon(ic).size(px(20.0)))
                .child(caption(text(lbl)))
            };

            overlay()
                .absolute()
                .inset_0()
                .pointer_events(move || presence.pointer_events())
                .child(
                    view()
                        .size_full()
                        .pointer_events(move || presence.pointer_events())
                        .bind_opacity(&presence.progress)
                        .bind_translate_y(&slide_y)
                        .bg(move || t.background())
                        .text_color(move || t.foreground())
                        .pt(move || px(tokens::SPACE_6 + safe_area().top.0))
                        .pb(move || px(tokens::SPACE_6 + safe_area().bottom.0))
                        .pl(move || safe_left(tokens::SPACE_6))
                        .pr(move || safe_right(tokens::SPACE_6))
                        .flex_col()
                        .justify_between()
                        .gap(px(tokens::SPACE_4))
                // Caller header
                .child(
                    view()
                        .flex_col()
                        .gap(px(tokens::SPACE_1))
                        .child(
                            kicker(text(move || props.call_state.get().label().to_uppercase()))
                                .text_color(move || t.accent()),
                        )
                        .child(
                            header(text(move || props.caller_name.get()))
                                .text_color(move || t.foreground()),
                        )
                        .child(
                            view()
                                .flex_row()
                                .items_center()
                                .justify_between()
                                .child(
                                    subtitle(text(move || props.caller_number.get()))
                                        .tabular_nums()
                                        .text_color(move || t.subtle()),
                                )
                                .child(
                                    subtitle(text(move || {
                                        format_call_duration(props.duration_seconds.get())
                                    }))
                                    .tabular_nums()
                                    .text_color(move || t.foreground()),
                                ),
                        ),
                )
                // Inline DTMF Keypad or center spacer
                .child(dynamic(move || {
                    if show_keypad.get() {
                        view()
                            .flex_1()
                            .w_full()
                            .items_center()
                            .justify_center()
                            .child(
                                phone_dialer_pad()
                                    .show_call_button(false)
                                    .on_digit(move |d: &SharedString| {
                                        if let Some(ch) = d.chars().next() {
                                            play_dtmf(ch);
                                        }
                                        cx.emit(PhoneCallScreenEvent::Dtmf(d.clone()));
                                    }),
                            )
                            .into_element()
                    } else {
                        view()
                            .flex_1()
                            .items_center()
                            .justify_center()
                            .child(
                                view()
                                    .size(px(96.0))
                                    .rounded_full()
                                    .border(px(tokens::BORDER))
                                    .border_color(move || t.accent())
                                    .items_center()
                                    .justify_center()
                                    .child(
                                        icon(IconName::Phone)
                                            .size(px(40.0))
                                            .text_color(move || t.accent()),
                                    ),
                            )
                            .into_element()
                    }
                }))
                // Authentic 6-button grid + full-width danger end call
                .child(
                    view()
                        .w_full()
                        .flex_col()
                        .gap(px(tokens::SPACE_3))
                        .child(
                            view()
                                .grid()
                                .grid_cols(3)
                                .w_full()
                                .gap(px(tokens::SPACE_2))
                                .child(call_btn(
                                    "speaker",
                                    IconName::Volume,
                                    Rc::new(move || props.speaker.get()),
                                    Rc::new(move || {
                                        cx.emit(PhoneCallScreenEvent::SpeakerToggle(
                                            !props.speaker.get_untracked(),
                                        ));
                                    }),
                                ))
                                .child(call_btn(
                                    "mute",
                                    IconName::Mic,
                                    Rc::new(move || props.muted.get()),
                                    Rc::new(move || {
                                        cx.emit(PhoneCallScreenEvent::MuteToggle(
                                            !props.muted.get_untracked(),
                                        ));
                                    }),
                                ))
                                .child(call_btn(
                                    "hold",
                                    IconName::Pause,
                                    Rc::new(move || props.on_hold.get()),
                                    Rc::new(move || {
                                        cx.emit(PhoneCallScreenEvent::HoldToggle(
                                            !props.on_hold.get_untracked(),
                                        ));
                                    }),
                                ))
                                .child(call_btn(
                                    "add call",
                                    IconName::Add,
                                    Rc::new(|| false),
                                    Rc::new(move || {
                                        cx.emit(PhoneCallScreenEvent::AddCall);
                                    }),
                                ))
                                .child(call_btn(
                                    "keypad",
                                    IconName::Grid,
                                    Rc::new(move || show_keypad.get()),
                                    Rc::new(move || {
                                        own_keypad.update(|k| *k = !*k);
                                    }),
                                ))
                                .child(call_btn(
                                    "bluetooth",
                                    IconName::Bluetooth,
                                    Rc::new(move || props.bluetooth.get()),
                                    Rc::new(move || {
                                        cx.emit(PhoneCallScreenEvent::BluetoothToggle(
                                            !props.bluetooth.get_untracked(),
                                        ));
                                    }),
                                )),
                        )
                        .child(
                            wp_action_button(
                                t,
                                || "end call".into(),
                                || ButtonVariant::Danger,
                                || false,
                                move || {
                                    play_sound(WpSound::Tap);
                                    cx.emit(PhoneCallScreenEvent::EndCall);
                                },
                            )
                            .w_full()
                            .child(icon(IconName::PhoneHangup).size(px(16.0))),
                        ),
                ),
                )
        },
    )
}

pub(crate) fn register(registry: &mut Registry) {
    registry
        .register::<VolumeOverlay>()
        .register::<OobeWizard>()
        .register::<PowerOffCurtain>()
        .register::<CortanaOverlay>()
        .register::<IncomingCallBanner>()
        .register::<PhoneCallScreen>();
}

#[cfg(test)]
mod tests {
    use super::*;
    use nsh_core::Size as Viewport;
    use nsh_engine::EngineConfig;
    use nsh_testing::{DragOptions, Headless};

    #[component]
    fn ShellHudMotionHarness() -> impl IntoElement {
        crate::init();
        let vol_open = signal(false);
        let pwr_open = signal(false);
        let oobe_open = signal(false);
        let call_open = signal(false);
        let pwr_count = signal(0_u32);

        view()
            .size_full()
            .child(text(move || format!("pwr={}", pwr_count.get())))
            .child(crate::button("OpenVol").on_press(move || vol_open.set(true)))
            .child(crate::button("OpenPwr").on_press(move || pwr_open.set(true)))
            .child(crate::button("OpenOobe").on_press(move || oobe_open.set(true)))
            .child(crate::button("OpenCall").on_press(move || call_open.set(true)))
            .child(
                volume_overlay()
                    .open(move || Some(vol_open.get()))
                    .on_open_change(move |v: &bool| vol_open.set(*v))
                    .auto_hide_ms(0),
            )
            .child(
                power_off_curtain()
                    .open(move || Some(pwr_open.get()))
                    .on_open_change(move |v: &bool| pwr_open.set(*v))
                    .on_power_off(move || pwr_count.update(|n| *n += 1)),
            )
            .child(
                oobe_wizard()
                    .open(move || Some(oobe_open.get()))
                    .on_cancel(move || oobe_open.set(false)),
            )
            .child(
                phone_call_screen()
                    .open(move || Some(call_open.get()))
                    .caller_name("Alex Mercer")
                    .caller_number("+1 206 555 0142")
                    .on_end_call(move || call_open.set(false)),
            )
    }

    fn start_hud_app() -> Headless {
        let mut config = EngineConfig {
            viewport: Viewport::new(px(360.0), px(720.0)),
            clock: nsh_engine::Clock::manual(std::time::SystemTime::now()),
            ..EngineConfig::new(nsh_testing::windowed_root::<ShellHudMotionHarness>())
        };
        config.environment.os = nsh_core::platform::Os::Linux;
        let mut app = Headless::start(config).unwrap();
        app.first_render().unwrap();
        app.pause_clock().unwrap();
        app
    }

    #[test]
    fn hud_presence_oobe_turnstile_power_drag_and_call_grid() {
        let mut app = start_hud_app();

        // VolumeOverlay plays smooth enter & exit before unmounting
        app.press("role:button[OpenVol]").unwrap();
        app.run_for(Duration::from_millis(260)).unwrap();
        app.wait_for("text:RINGER + NOTIFICATIONS").unwrap();
        app.press("label:Dismiss volume overlay").unwrap();
        assert!(app.shows("RINGER + NOTIFICATIONS"));
        app.run_for(Duration::from_millis(220)).unwrap();
        app.wait_for_gone("text:RINGER + NOTIFICATIONS", Duration::from_millis(500))
            .unwrap();

        // OobeWizard forward & back Turnstile
        app.press("role:button[OpenOobe]").unwrap();
        app.wait_for("text:hi there").unwrap();
        app.press("role:button[next]").unwrap();
        app.wait_for("text:who are you?").unwrap();
        app.press("role:button[back]").unwrap();
        app.wait_for("text:hi there").unwrap();
        app.press("label:Skip setup").unwrap();
        app.run_for(Duration::from_millis(220)).unwrap();
        app.wait_for_gone("text:hi there", Duration::from_millis(500))
            .unwrap();

        // PhoneCallScreen 6-button grid + smooth exit
        app.press("role:button[OpenCall]").unwrap();
        for lbl in ["speaker", "mute", "hold", "add call", "keypad", "bluetooth"] {
            app.wait_for(&format!("role:button[{lbl}]")).unwrap();
        }
        app.press("role:button[end call]").unwrap();
        app.run_for(Duration::from_millis(220)).unwrap();
        app.wait_for_gone("text:Alex Mercer", Duration::from_millis(500))
            .unwrap();

        // PowerOffCurtain velocity drag -> Goodbye
        app.press("role:button[OpenPwr]").unwrap();
        app.wait_for("text:slide down to power off").unwrap();
        app.drag(
            "text:slide down to power off",
            Point::new(px(0.0), px(160.0)),
            DragOptions::default(),
        )
        .unwrap();
        app.run_for(Duration::from_millis(250)).unwrap();
        app.wait_for("text:goodbye").unwrap();
        app.wait_for("text:pwr=1").unwrap();
    }

    #[component]
    fn ConstrainedHudBoundsHarness() -> impl IntoElement {
        crate::init();
        let vol_open = signal(false);
        let cortana_open = signal(false);

        view()
            .size_full()
            .child(crate::button("OpenHudVol").on_press(move || vol_open.set(true)))
            .child(crate::button("OpenHudCortana").on_press(move || cortana_open.set(true)))
            .child(
                view()
                    .w(px(240.0))
                    .h(px(160.0))
                    .overflow_hidden()
                    .child(
                        volume_overlay()
                            .open(move || Some(vol_open.get()))
                            .on_open_change(move |v: &bool| vol_open.set(*v))
                            .auto_hide_ms(0),
                    )
                    .child(
                        cortana_overlay()
                            .open(move || Some(cortana_open.get()))
                            .on_open_change(move |v: &bool| cortana_open.set(*v)),
                    ),
            )
    }

    #[test]
    fn hud_overlays_span_full_viewport_even_when_mounted_inside_small_box() {
        let mut config = EngineConfig {
            viewport: Viewport::new(px(420.0), px(820.0)),
            clock: nsh_engine::Clock::manual(std::time::SystemTime::now()),
            ..EngineConfig::new(nsh_testing::windowed_root::<ConstrainedHudBoundsHarness>())
        };
        config.environment.os = nsh_core::platform::Os::Linux;
        let mut app = Headless::start(config).unwrap();
        app.first_render().unwrap();
        app.pause_clock().unwrap();

        fn overlay_root_bounds(app: &Headless, marker: &str) -> Bounds<Points> {
            let leaf = app.screen().layout(marker).unwrap().unwrap();
            assert!(!leaf.clipped, "{marker} should not be clipped");
            let nodes = app.screen().layout_nodes();
            let by_id: std::collections::HashMap<_, _> = nodes.iter().map(|n| (n.id, n)).collect();
            let mut cur = nodes
                .iter()
                .find(|n| {
                    (n.bounds.origin.x.0 - leaf.bounds.origin.x.0).abs() < 0.5
                        && (n.bounds.origin.y.0 - leaf.bounds.origin.y.0).abs() < 0.5
                        && (n.bounds.size.width.0 - leaf.bounds.size.width.0).abs() < 0.5
                        && (n.bounds.size.height.0 - leaf.bounds.size.height.0).abs() < 0.5
                })
                .expect("expected leaf layout node");
            let mut top = cur;
            while let Some(&p) = by_id.get(&cur.parent) {
                assert!(
                    !p.clips || (p.bounds.size.width.0 - 240.0).abs() > 1.0,
                    "HUD overlay trapped in 240x160 container: {:?}",
                    p.bounds
                );
                top = cur;
                cur = p;
            }
            top.bounds
        }

        // VolumeOverlay spans full 420px width at y=0 and closes on Escape
        app.press("role:button[OpenHudVol]").unwrap();
        app.wait_for("text:RINGER + NOTIFICATIONS").unwrap();
        app.run_for(Duration::from_millis(220)).unwrap();
        let b = overlay_root_bounds(&app, "text:RINGER + NOTIFICATIONS");
        assert!(
            b.origin.x.0.abs() < 0.5
                && b.origin.y.0.abs() < 0.5
                && (b.size.width.0 - 420.0).abs() < 0.5,
            "VolumeOverlay expected full 420px width at (0,0), got {:?}",
            b
        );
        app.press_key("Escape").unwrap();
        app.run_for(Duration::from_millis(220)).unwrap();
        assert!(!app.shows("RINGER + NOTIFICATIONS"));

        // CortanaOverlay fills full 420x820 viewport and closes on Escape
        app.press("role:button[OpenHudCortana]").unwrap();
        app.wait_for("text:cortana").unwrap();
        app.run_for(Duration::from_millis(220)).unwrap();
        let b = overlay_root_bounds(&app, "text:cortana");
        assert!(
            b.origin.x.0.abs() < 0.5
                && b.origin.y.0.abs() < 0.5
                && (b.size.width.0 - 420.0).abs() < 0.5
                && (b.size.height.0 - 820.0).abs() < 0.5,
            "CortanaOverlay expected full 420x820, got {:?}",
            b
        );
        app.press_key("Escape").unwrap();
        app.run_for(Duration::from_millis(220)).unwrap();
        assert!(!app.shows("cortana"));
    }

    #[component]
    fn CortanaFourStatesHarness() -> impl IntoElement {
        crate::init();
        let open = signal(true);
        let state = signal(CortanaState::Idle);
        view()
            .size_full()
            .flex_col()
            .child(crate::button("OpenCortana").on_press(move || open.set(true)))
            .child(crate::button("StateIdle").on_press(move || state.set(CortanaState::Idle)))
            .child(
                crate::button("StateListen")
                    .on_press(move || state.set(CortanaState::Listening)),
            )
            .child(
                crate::button("StateThink")
                    .on_press(move || state.set(CortanaState::Thinking)),
            )
            .child(
                crate::button("StateSpeak")
                    .on_press(move || state.set(CortanaState::Speaking)),
            )
            .child(
                cortana_overlay()
                    .open(move || Some(open.get()))
                    .state(move || Some(state.get()))
                    .on_open_change(move |v: &bool| open.set(*v)),
            )
    }

    #[test]
    fn cortana_overlay_cycles_four_ring_states_and_reopens_cleanly() {
        let mut config = EngineConfig {
            viewport: Viewport::new(px(390.0), px(800.0)),
            clock: nsh_engine::Clock::manual(std::time::SystemTime::now()),
            ..EngineConfig::new(nsh_testing::windowed_root::<CortanaFourStatesHarness>())
        };
        config.environment.os = nsh_core::platform::Os::Linux;
        let mut app = Headless::start(config).unwrap();
        app.first_render().unwrap();
        app.pause_clock().unwrap();

        app.wait_for("text:what can i help with?").unwrap();
        app.run_for(Duration::from_millis(120)).unwrap();

        // Close and reopen twice (including mid-exit) without locking invisible
        app.press_key("Escape").unwrap();
        app.run_for(Duration::from_millis(220)).unwrap();
        assert!(!app.shows("what can i help with?"));

        app.press("role:button[StateListen]").unwrap();
        app.press("role:button[OpenCortana]").unwrap();
        app.wait_for("text:listening...").unwrap();
        app.run_for(Duration::from_millis(150)).unwrap();

        app.press_key("Escape").unwrap();
        app.run_for(Duration::from_millis(220)).unwrap();
        app.press("role:button[StateThink]").unwrap();
        app.press("role:button[OpenCortana]").unwrap();
        app.wait_for("text:thinking...").unwrap();
        app.run_for(Duration::from_millis(150)).unwrap();

        app.press_key("Escape").unwrap();
        app.run_for(Duration::from_millis(220)).unwrap();
        app.press("role:button[StateSpeak]").unwrap();
        app.press("role:button[OpenCortana]").unwrap();
        app.wait_for("text:speaking...").unwrap();
        app.run_for(Duration::from_millis(150)).unwrap();
    }
}
