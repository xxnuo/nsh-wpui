//! Iconic Windows 8 & Windows Phone 8 Metro system shell components:
//! - [`CharmsBar`]: Windows 8 right-docked vertical Charms bar (Search, Share,
//!   Start, Devices, Settings) paired with the bottom-left floating clock/status card
//! - [`GlanceScreen`]: Nokia Lumia / WP8 low-power OLED Glance standby screen with
//!   night-mode semantic tinting, OLED burn-in shift steps, and notification row
//! - [`SplashScreen`]: Full-screen Windows Phone / Windows 8 launch & extended splash
//!   screen with [`splash_out`] exit motion and optional [`PerformanceProgressBar`]
//! - [`SnapView`]: Windows 8 Metro side-docked / 50-50 split container with classic
//!   `22pt` vertical divider, 3-dot grab handle, drag-to-snap, and quick mode controls
//! - [`LiveFolder`]: Reusable WP8.1 Start Screen live tile folder with 2x2 / 3x3
//!   thumbnail preview, full-width in-place expansion drawer, and inline renaming.

use std::rc::Rc;

use nsh_core::{
    AccessibilityState, KeyEvent, TouchEvent, TouchPhase,
    element::{input, overlay},
    prelude::*,
};

use crate::{
    foundation::{
        drag_scroll::{claim_pointer, release_pointer},
        feedback::{WpHaptic, WpSound, play_sound, trigger_haptic},
        icons::{IconName, icon},
        interaction::{
            bind_system_back, safe_bottom, safe_left, safe_right, safe_top, touch_hit_slop,
        },
        motion::{
            WpPresence, escalator_in, play_motion, press_tilt, splash_out, transition_colors,
            trigger_wp_layout_spring,
        },
        typography::{FONT_DISPLAY, body, caption, reset_inherited, subtitle},
    },
    theme::{Theme, WpAccent, WpThemeHandle, scoped_theme},
    tokens,
    ui::{
        feedback::performance_progress_bar,
        shells::windows_logo,
        tiles_data::TileSize,
    },
};

fn accent_pair(
    t: WpThemeHandle,
    override_accent: Option<WpAccent>,
) -> (AdaptiveColor, AdaptiveColor) {
    if t.is_high_contrast() {
        return (t.accent(), t.on_accent());
    }
    match override_accent {
        Some(preset) => {
            let themed = Theme::dark(preset);
            (
                AdaptiveColor::new(themed.accent, themed.accent),
                AdaptiveColor::new(themed.on_accent, themed.on_accent),
            )
        }
        None => (t.accent(), t.on_accent()),
    }
}

// ===========================================================================
// 1. CharmsBar (Windows 8 Metro Charms Bar + Floating Clock Card)
// ===========================================================================

/// Built-in Windows 8 Metro Charm actions displayed inside [`CharmsBar`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, PropEnum)]
#[non_exhaustive]
pub enum CharmKind {
    /// Search charm (magnifying glass).
    #[default]
    Search,
    /// Share charm.
    Share,
    /// Start charm (tilted 4-pane Windows logo).
    Start,
    /// Devices charm (connected displays and peripherals).
    Devices,
    /// Settings charm (system and app settings).
    Settings,
}

impl CharmKind {
    /// All five Windows 8 Charms in canonical top-to-bottom order.
    pub const ALL: [CharmKind; 5] = [
        Self::Search,
        Self::Share,
        Self::Start,
        Self::Devices,
        Self::Settings,
    ];

    /// Canonical Windows 8 display label for this charm.
    pub const fn label(self) -> &'static str {
        match self {
            Self::Search => "Search",
            Self::Share => "Share",
            Self::Start => "Start",
            Self::Devices => "Devices",
            Self::Settings => "Settings",
        }
    }
}

/// Props of [`CharmsBar`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct CharmsBarProps {
    /// Whether the Windows 8 Charms bar overlay is currently open (default `false`).
    #[prop(default)]
    pub open: Prop<bool>,
    /// Currently highlighted active charm, if any.
    pub active_charm: Prop<Option<CharmKind>>,
    /// Clock readout displayed on the bottom-left Win8 status card (default `"10:42"`).
    #[prop(default = "10:42".into())]
    pub time_text: Prop<SharedString>,
    /// Date readout displayed beside the clock on the status card (default `"Friday, January 1"`).
    #[prop(default = "Friday, January 1".into())]
    pub date_text: Prop<SharedString>,
    /// Optional network label shown alongside the Wi-Fi glyph (e.g. `"Wi-Fi"`).
    pub network_label: Prop<Option<SharedString>>,
    /// Optional battery percentage shown on the status card (default `Some(85)`).
    #[prop(default = Some(85))]
    pub battery_percent: Prop<Option<u32>>,
    /// Shows the signature Windows 8 bottom-left floating clock and status card (default `true`).
    #[prop(default = true)]
    pub show_clock_card: Prop<bool>,
    /// Dismisses the Charms bar when tapping outside the bar or clock card (default `true`).
    #[prop(default = true)]
    pub light_dismiss: Prop<bool>,
}

/// Events emitted by [`CharmsBar`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CharmsBarEvent {
    /// Emitted when one of the five Windows 8 Charms is clicked.
    #[args(charm)]
    CharmClick(CharmKind),
    /// Emitted when the Charms bar requests opening or closing.
    #[args(open)]
    OpenChange(bool),
    /// Emitted when the Charms bar is dismissed via light-dismiss or Escape.
    Close,
}

/// Windows 8 Metro right-docked `88pt` vertical Charms bar (Search, Share, Start,
/// Devices, Settings) paired with the iconic bottom-left floating clock/date/status card.
#[component]
pub fn CharmsBar(props: CharmsBarProps, cx: Scope<CharmsBarEvent>) -> impl IntoElement {
    let t = scoped_theme();
    let presence = WpPresence::with_default(move || props.open.get());
    let bar_slide_x = presence.progress.interpolate(&[0.0, 1.0], &[88.0, 0.0]);
    let card_slide_x = presence.progress.interpolate(&[0.0, 1.0], &[-36.0, 0.0]);

    let dismiss = Rc::new(move || {
        if presence.closing.get_untracked() {
            return;
        }
        play_sound(WpSound::Tap);
        cx.emit(CharmsBarEvent::OpenChange(false));
        cx.emit(CharmsBarEvent::Close);
    });

    let dismiss_back = dismiss.clone();
    bind_system_back(
        move || props.open.get_untracked() && !presence.closing.get_untracked(),
        move || dismiss_back(),
    );

    when(
        move || presence.mounted.get(),
        move || {
            let dismiss_esc = dismiss.clone();
            let dismiss_scrim = dismiss.clone();

            overlay()
                .absolute()
                .inset_0()
                .pointer_events(move || {
                    if presence.closing.get() {
                        PointerEvents::None
                    } else if props.light_dismiss.get() {
                        PointerEvents::Auto
                    } else {
                        PointerEvents::BoxNone
                    }
                })
                .on_cancel(move || dismiss_esc())
                .child(
                    reset_inherited(view())
                        .size_full()
                        .relative()
                        .pointer_events(move || {
                            if presence.closing.get() {
                                PointerEvents::None
                            } else if props.light_dismiss.get() {
                                PointerEvents::Auto
                            } else {
                                PointerEvents::BoxNone
                            }
                        })
                        .child(
                            view()
                                .absolute()
                                .inset_0()
                                .bg(move || {
                                    if props.light_dismiss.get() {
                                        t.scrim().opacity(0.35)
                                    } else {
                                        AdaptiveColor::TRANSPARENT
                                    }
                                })
                                .bind_opacity(&presence.progress)
                                .pointer_events(move || {
                                    if !presence.closing.get() && props.light_dismiss.get() {
                                        PointerEvents::Auto
                                    } else {
                                        PointerEvents::None
                                    }
                                })
                                .focusable(false)
                                .on_press(move || {
                                    if props.light_dismiss.get_untracked() {
                                        dismiss_scrim();
                                    }
                                }),
                        )
                        .child(when(
                            move || props.show_clock_card.get(),
                            move || {
                                view()
                                    .absolute()
                                    .left(move || safe_left(tokens::SPACE_6))
                                    .bottom(move || safe_bottom(tokens::SPACE_6))
                                    .pointer_events(move || presence.pointer_events())
                                    .bind_opacity(&presence.progress)
                                    .bind_translate_x(&card_slide_x)
                                    .bg(move || t.chrome())
                                    .text_color(move || t.foreground())
                                    .border(px(tokens::BORDER))
                                    .border_color(move || t.border())
                                    .px(px(tokens::SPACE_6))
                                    .py(px(tokens::SPACE_4))
                                    .flex_row()
                                    .items_center()
                                    .gap(px(tokens::SPACE_4))
                                    .child(
                                        view()
                                            .flex_col()
                                            .items_center()
                                            .justify_center()
                                            .gap(px(tokens::SPACE_2))
                                            .child(
                                                view()
                                                    .flex_row()
                                                    .items_center()
                                                    .gap(px(tokens::SPACE_1))
                                                    .child(
                                                        icon(IconName::Wifi)
                                                            .size(px(18.0))
                                                            .text_color(move || t.foreground()),
                                                    )
                                                    .child(dynamic(move || {
                                                        props.network_label.get().map(|net| {
                                                            caption(text(net))
                                                                .text_color(move || t.subtle())
                                                                .into_element()
                                                        })
                                                    })),
                                            )
                                            .child(dynamic(move || {
                                                props.battery_percent.get().map(|pct| {
                                                    let clamped = pct.min(100);
                                                    view()
                                                        .flex_row()
                                                        .items_center()
                                                        .gap(px(tokens::SPACE_1))
                                                        .child(
                                                            icon(IconName::Battery)
                                                                .size(px(18.0))
                                                                .text_color(move || t.foreground()),
                                                        )
                                                        .child(
                                                            caption(text(format!("{clamped}%")))
                                                                .tabular_nums()
                                                                .text_color(move || t.subtle()),
                                                        )
                                                        .into_element()
                                                })
                                            })),
                                    )
                                    .child(
                                        view()
                                            .flex_col()
                                            .gap(px(2.0))
                                            .child(
                                                text(props.time_text)
                                                    .font_family(FONT_DISPLAY)
                                                    .font_weight(FontWeight::LIGHT)
                                                    .text_size(px(54.0))
                                                    .line_height(px(58.0))
                                                    .tabular_nums()
                                                    .text_color(move || t.foreground()),
                                            )
                                            .child(
                                                subtitle(text(props.date_text))
                                                    .text_color(move || t.subtle()),
                                            ),
                                    )
                            },
                        ))
                        .child(
                            view()
                                .role(AccessibilityRole::Toolbar)
                                .label("Windows Charms bar")
                                .absolute()
                                .top_0()
                                .bottom_0()
                                .right_0()
                                .w(px(88.0))
                                .pointer_events(move || presence.pointer_events())
                                .bind_opacity(&presence.progress)
                                .bind_translate_x(&bar_slide_x)
                                .bg(move || t.chrome())
                                .text_color(move || t.foreground())
                                .border_l(px(tokens::BORDER))
                                .border_color(move || t.border())
                                .pt(move || safe_top(tokens::SPACE_4))
                                .pb(move || safe_bottom(tokens::SPACE_4))
                                .pr(move || safe_right(0.0))
                                .flex_col()
                                .items_stretch()
                                .justify_around()
                                .children(CharmKind::ALL.into_iter().map(move |kind| {
                                    let is_active = move || props.active_charm.get() == Some(kind);
                                    let fg = move || {
                                        if is_active() {
                                            t.on_accent()
                                        } else {
                                            t.foreground()
                                        }
                                    };
                                    let glyph = match kind {
                                        CharmKind::Search => icon(IconName::Search)
                                            .size(px(26.0))
                                            .text_color(fg)
                                            .into_element(),
                                        CharmKind::Share => icon(IconName::Share)
                                            .size(px(26.0))
                                            .text_color(fg)
                                            .into_element(),
                                        CharmKind::Start => view()
                                            .text_color(fg)
                                            .child(windows_logo().size(28.0))
                                            .into_element(),
                                        CharmKind::Devices => icon(IconName::Desktop)
                                            .size(px(26.0))
                                            .text_color(fg)
                                            .into_element(),
                                        CharmKind::Settings => icon(IconName::Settings)
                                            .size(px(26.0))
                                            .text_color(fg)
                                            .into_element(),
                                    };

                                    transition_colors(
                                        view()
                                            .role(AccessibilityRole::Button)
                                            .label(kind.label())
                                            .focusable(true)
                                            .cursor_pointer()
                                            .w_full()
                                            .min_h(px(72.0))
                                            .px(px(tokens::SPACE_2))
                                            .py(px(tokens::SPACE_2))
                                            .flex_col()
                                            .items_center()
                                            .justify_center()
                                            .gap(px(6.0))
                                            .bg(move || {
                                                if is_active() {
                                                    t.accent()
                                                } else {
                                                    AdaptiveColor::TRANSPARENT
                                                }
                                            })
                                            .text_color(fg)
                                            .accessibility_state(move || AccessibilityState {
                                                selected: is_active(),
                                                ..AccessibilityState::default()
                                            })
                                            .hover(move |s| {
                                                s.bg(move || {
                                                    if is_active() {
                                                        t.accent_light()
                                                    } else {
                                                        t.foreground().opacity(0.10)
                                                    }
                                                })
                                            })
                                            .active(|s| press_tilt(s, || false))
                                            .on_press(move || {
                                                if presence.closing.get_untracked() {
                                                    return;
                                                }
                                                play_sound(WpSound::Tap);
                                                trigger_haptic(WpHaptic::Selection);
                                                cx.emit(CharmsBarEvent::CharmClick(kind));
                                            }),
                                    )
                                    .child(glyph)
                                    .child(
                                        caption(text(kind.label()))
                                            .text_color(fg)
                                            .number_of_lines(1),
                                    )
                                    .into_element()
                                })),
                        ),
                )
        },
    )
}

// ===========================================================================
// 2. GlanceScreen (Nokia Lumia / WP8 Standby Glance Screen)
// ===========================================================================

/// Night-mode monochrome semantic tint for Nokia Lumia [`GlanceScreen`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, PropEnum)]
#[non_exhaustive]
pub enum GlanceNightColor {
    /// Standard high-contrast monochrome foreground tint (default).
    #[default]
    Default,
    /// Low-glare red night mode (mapped to theme `danger`).
    Red,
    /// Low-glare green night mode (mapped to theme `success`).
    Green,
    /// Low-glare blue night mode (mapped to theme `info`).
    Blue,
    /// Theme accent tint (mapped to theme `accent`).
    Accent,
}

impl GlanceNightColor {
    fn color(self, t: WpThemeHandle) -> AdaptiveColor {
        match self {
            Self::Default => t.foreground(),
            Self::Red => t.danger(),
            Self::Green => t.success(),
            Self::Blue => t.info(),
            Self::Accent => t.accent(),
        }
    }
}

/// Notification icon and counter badge displayed on [`GlanceScreen`].
#[derive(Debug, Clone, PartialEq, JsObject)]
pub struct GlanceNotification {
    /// Windows Phone monochrome icon representing the app or notification source.
    pub icon: IconName,
    /// Unread badge count displayed beside the icon (`tabular_nums`).
    pub count: u32,
    /// Optional accessible or descriptive label for this notification item.
    #[prop(skip_none)]
    pub label: Option<SharedString>,
}

impl GlanceNotification {
    /// Creates a new [`GlanceNotification`] with `icon` and unread `count`.
    pub fn new(icon: IconName, count: u32) -> Self {
        Self {
            icon,
            count,
            label: None,
        }
    }

    /// Attaches an optional accessible label to this notification badge.
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }
}

/// Props of [`GlanceScreen`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct GlanceScreenProps {
    /// Whether the Glance standby screen is currently displayed (default `false`).
    #[prop(default)]
    pub open: Prop<bool>,
    /// Oversized `72pt` Light standby clock string (default `"10:42"`).
    #[prop(default = "10:42".into())]
    pub time_text: Prop<SharedString>,
    /// Optional formatted date string displayed beneath the clock.
    pub date_text: Prop<Option<SharedString>>,
    /// Optional WP8.1 detailed status line (e.g. `"next: design review 11:00"`).
    pub status_text: Prop<Option<SharedString>>,
    /// Bottom notification icons with `tabular_nums` counters.
    #[prop(default)]
    pub notifications: Prop<Vec<GlanceNotification>>,
    /// Displays the charging indicator glyph when `true`.
    #[prop(default)]
    pub charging: Prop<bool>,
    /// Displays the muted / vibrate ringer indicator glyph when `true`.
    #[prop(default)]
    pub muted: Prop<bool>,
    /// Night-mode semantic monochrome tint (default [`GlanceNightColor::Default`]).
    #[prop(default)]
    pub night_color: Prop<GlanceNightColor>,
    /// OLED burn-in shift position step (`0` = top, `1` = center, `2` = bottom).
    #[prop(default)]
    pub shift_step: Prop<u32>,
    /// Dims the default-mode standby clock slightly for low-power OLED realism (default `true`).
    #[prop(default = true)]
    pub dimmed: Prop<bool>,
}

/// Events emitted by [`GlanceScreen`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum GlanceScreenEvent {
    /// Emitted when the user taps anywhere on the Glance screen to wake the device.
    Wake,
    /// Emitted when the Glance screen requests closing or opening.
    #[args(open)]
    OpenChange(bool),
}

/// Nokia Lumia / Windows Phone 8 low-power OLED Glance Screen with `72pt` Light
/// `tabular_nums` clock, semantic night-mode colors, OLED burn-in shift positioning
/// (`shift_step` `0..=2`), charging/muted glyphs, and notification counter strip.
#[component]
pub fn GlanceScreen(props: GlanceScreenProps, cx: Scope<GlanceScreenEvent>) -> impl IntoElement {
    let t = scoped_theme();
    let presence = WpPresence::with_default(move || props.open.get());

    let wake_up = Rc::new(move || {
        if presence.closing.get_untracked() {
            return;
        }
        play_sound(WpSound::Tap);
        trigger_haptic(WpHaptic::Light);
        cx.emit(GlanceScreenEvent::Wake);
        cx.emit(GlanceScreenEvent::OpenChange(false));
    });

    let wake_back = wake_up.clone();
    bind_system_back(
        move || props.open.get_untracked() && !presence.closing.get_untracked(),
        move || wake_back(),
    );

    when(
        move || presence.mounted.get(),
        move || {
            let wake_press = wake_up.clone();
            let wake_cancel = wake_up.clone();
            let wake_key = wake_up.clone();

            let tint = move || props.night_color.get().color(t);
            let standby_opacity = move || {
                if props.dimmed.get() && props.night_color.get() == GlanceNightColor::Default {
                    0.72_f32
                } else {
                    1.0_f32
                }
            };

            overlay()
                .absolute()
                .inset_0()
                .pointer_events(move || presence.pointer_events())
                .on_cancel(move || wake_cancel())
                .child(
                    reset_inherited(view())
                        .role(AccessibilityRole::Button)
                        .label("Glance screen — tap to wake")
                        .focusable(true)
                        .cursor_pointer()
                        .size_full()
                        .pointer_events(move || presence.pointer_events())
                        .bind_opacity(&presence.progress)
                        .bg(move || t.background())
                        .text_color(tint)
                        .px(px(tokens::SPACE_6))
                        .pt(move || safe_top(tokens::SPACE_6))
                        .pb(move || safe_bottom(tokens::SPACE_6))
                        .flex_col()
                        .items_center()
                        .style_when(move || props.shift_step.get() % 3 == 0, |s| {
                            s.justify_start().pt(move || safe_top(64.0))
                        })
                        .style_when(move || props.shift_step.get() % 3 == 1, |s| {
                            s.justify_center()
                        })
                        .style_when(move || props.shift_step.get() % 3 == 2, |s| {
                            s.justify_end().pb(move || safe_bottom(64.0))
                        })
                        .on_press(move || wake_press())
                        .on_key_down(move |ev: &KeyEvent| {
                            if matches!(ev.key.as_str(), "Enter" | " " | "Escape") {
                                wake_key();
                            }
                        })
                        .child(
                            view()
                                .flex_col()
                                .items_center()
                                .gap(px(tokens::SPACE_3))
                                .opacity(standby_opacity)
                                .child(
                                    view()
                                        .flex_row()
                                        .items_center()
                                        .gap(px(tokens::SPACE_3))
                                        .child(when(
                                            move || props.charging.get(),
                                            move || {
                                                view()
                                                    .accessible(true)
                                                    .label("Charging")
                                                    .child(
                                                        icon(IconName::BatteryCharging)
                                                            .size(px(18.0))
                                                            .text_color(tint),
                                                    )
                                            },
                                        ))
                                        .child(when(
                                            move || props.muted.get(),
                                            move || {
                                                view()
                                                    .accessible(true)
                                                    .label("Muted")
                                                    .child(
                                                        icon(IconName::Mute)
                                                            .size(px(18.0))
                                                            .text_color(tint),
                                                    )
                                            },
                                        )),
                                )
                                .child(
                                    text(props.time_text)
                                        .font_family(FONT_DISPLAY)
                                        .font_weight(FontWeight::LIGHT)
                                        .text_size(px(72.0))
                                        .line_height(px(78.0))
                                        .tabular_nums()
                                        .text_color(tint),
                                )
                                .child(dynamic(move || {
                                    props.date_text.get().map(|d| {
                                        subtitle(text(d))
                                            .text_color(move || tint().opacity(0.85))
                                            .into_element()
                                    })
                                }))
                                .child(dynamic(move || {
                                    props.status_text.get().map(|status| {
                                        body(text(status))
                                            .text_color(move || tint().opacity(0.75))
                                            .into_element()
                                    })
                                }))
                                .child(dynamic(move || {
                                    let items = props.notifications.get();
                                    if items.is_empty() {
                                        return None;
                                    }
                                    Some(
                                        view()
                                            .pt(px(tokens::SPACE_3))
                                            .flex_row()
                                            .flex_wrap()
                                            .items_center()
                                            .justify_center()
                                            .gap(px(tokens::SPACE_4))
                                            .children(items.into_iter().map(move |item| {
                                                let a11y = item.label.clone().unwrap_or_else(|| {
                                                    format!("{} notifications", item.count).into()
                                                });
                                                view()
                                                    .accessible(true)
                                                    .label(a11y)
                                                    .flex_row()
                                                    .items_center()
                                                    .gap(px(tokens::SPACE_2))
                                                    .child(
                                                        icon(item.icon)
                                                            .size(px(18.0))
                                                            .text_color(tint),
                                                    )
                                                    .child(
                                                        subtitle(text(item.count.to_string()))
                                                            .tabular_nums()
                                                            .text_color(tint),
                                                    )
                                                    .into_element()
                                            }))
                                            .into_element(),
                                    )
                                })),
                        ),
                )
        },
    )
}

// ===========================================================================
// 3. SplashScreen (Windows Phone / Windows 8 Launch & Extended Splash Screen)
// ===========================================================================

/// Props of [`SplashScreen`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SplashScreenProps {
    /// Whether the splash screen is currently visible (default `false`).
    #[prop(default)]
    pub open: Prop<bool>,
    /// Optional application brand title displayed beneath the centered emblem.
    pub title: Prop<Option<SharedString>>,
    /// Optional loading status subtitle (e.g. `"loading..."`).
    pub subtitle: Prop<Option<SharedString>>,
    /// Optional centered monochrome Windows Phone icon.
    pub icon: Prop<Option<IconName>>,
    /// Renders the tilted 4-pane [`WindowsLogo`](crate::WindowsLogo) centered when `true` (default `false`).
    #[prop(default)]
    pub use_windows_logo: Prop<bool>,
    /// Optional WP8 accent color override for the splash screen backdrop.
    pub accent: Prop<Option<WpAccent>>,
    /// Displays an extended-splash [`PerformanceProgressBar`] when `true` (default `true`).
    #[prop(default = true)]
    pub loading: Prop<bool>,
    /// Allows tapping or pressing Escape/Enter to dismiss the splash screen (default `false`).
    #[prop(default)]
    pub dismissible: Prop<bool>,
    /// Optional custom brand emblem rendered in the center of the splash screen.
    pub children: Prop<Children>,
}

/// Events emitted by [`SplashScreen`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SplashScreenEvent {
    /// Emitted when a dismissible splash screen is dismissed by the user.
    Dismiss,
    /// Emitted when the splash screen requests changing its `open` state.
    #[args(open)]
    OpenChange(bool),
}

/// Windows Phone / Windows 8 full-screen accent Splash Screen & extended splash screen
/// with [`splash_out`] zoom-fade exit transition and optional [`PerformanceProgressBar`].
#[component]
pub fn SplashScreen(props: SplashScreenProps, cx: Scope<SplashScreenEvent>) -> impl IntoElement {
    let t = scoped_theme();
    let presence = WpPresence::new(
        move || props.open.get(),
        tokens::DURATION_FAST,
        tokens::DURATION_NORMAL,
    );
    let try_dismiss = Rc::new(move || {
        if presence.closing.get_untracked() || !props.dismissible.get_untracked() {
            return;
        }
        play_sound(WpSound::Tap);
        cx.emit(SplashScreenEvent::Dismiss);
        cx.emit(SplashScreenEvent::OpenChange(false));
    });

    let dismiss_back = try_dismiss.clone();
    bind_system_back(
        move || {
            props.open.get_untracked()
                && !presence.closing.get_untracked()
                && props.dismissible.get_untracked()
        },
        move || dismiss_back(),
    );

    let bg = move || accent_pair(t, props.accent.get()).0;
    let fg = move || accent_pair(t, props.accent.get()).1;

    when(
        move || presence.mounted.get(),
        move || {
            let splash_motion = motion();
            let was_closing = stored(false);
            effect(move || {
                let closing = presence.closing.get();
                let prev = was_closing.replace(closing);
                if closing && !prev {
                    play_motion(&splash_motion, splash_out());
                } else if !closing && prev {
                    splash_motion.reset();
                }
            });

            let dismiss_press = try_dismiss.clone();
            let dismiss_cancel = try_dismiss.clone();
            let dismiss_key = try_dismiss.clone();

            overlay()
                .absolute()
                .inset_0()
                .pointer_events(move || presence.pointer_events())
                .on_cancel(move || dismiss_cancel())
                .child(
                    reset_inherited(view())
                        .role(AccessibilityRole::Region)
                        .label(move || {
                            if props.dismissible.get() {
                                "Splash screen — tap to continue"
                            } else {
                                "Splash screen"
                            }
                        })
                        .focusable(move || props.dismissible.get())
                        .style_when(move || props.dismissible.get(), |s| s.cursor_pointer())
                        .size_full()
                        .pointer_events(move || presence.pointer_events())
                        .bind_opacity(&presence.progress)
                        .bind_motion(&splash_motion)
                        .bg(bg)
                        .text_color(fg)
                        .px(px(tokens::SPACE_6))
                        .pt(move || safe_top(tokens::SPACE_6))
                        .pb(move || safe_bottom(tokens::SPACE_6))
                        .flex_col()
                        .items_center()
                        .justify_center()
                        .gap(px(tokens::SPACE_4))
                        .on_press(move || dismiss_press())
                        .on_key_down(move |ev: &KeyEvent| {
                            if matches!(ev.key.as_str(), "Enter" | " " | "Escape") {
                                dismiss_key();
                            }
                        })
                        .child(when(
                            move || props.use_windows_logo.get(),
                            move || view().text_color(fg).child(windows_logo().size(72.0)),
                        ))
                        .child(dynamic(move || {
                            if props.use_windows_logo.get() {
                                return None;
                            }
                            props.icon.get().map(|ic| {
                                icon(ic)
                                    .size(px(72.0))
                                    .text_color(fg)
                                    .into_element()
                            })
                        }))
                        .child(props.children)
                        .child(dynamic(move || {
                            props.title.get().map(|brand| {
                                text(brand)
                                    .font_family(FONT_DISPLAY)
                                    .font_weight(FontWeight::LIGHT)
                                    .text_size(px(34.0))
                                    .line_height(px(40.0))
                                    .text_color(fg)
                                    .into_element()
                            })
                        }))
                        .child(dynamic(move || {
                            props.subtitle.get().map(|sub| {
                                body(text(sub))
                                    .text_color(move || fg().opacity(0.85))
                                    .into_element()
                            })
                        }))
                        .child(when(
                            move || props.loading.get(),
                            move || {
                                view()
                                    .w(px(220.0))
                                    .mt(px(tokens::SPACE_3))
                                    .p(px(3.0))
                                    .bg(move || t.chrome().opacity(0.88))
                                    .child(
                                        performance_progress_bar()
                                            .loading(Some(true))
                                            .accessibility_label(Some("Loading application".into())),
                                    )
                            },
                        )),
                )
        },
    )
}

// ===========================================================================
// 4. SnapView (Windows 8 Metro Side-Docked / Split Container)
// ===========================================================================

/// Layout mode for a Windows 8 Metro [`SnapView`] split container.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, PropEnum)]
#[non_exhaustive]
pub enum SnapMode {
    /// Primary content fills 100% of the viewport; snapped pane is hidden.
    Full,
    /// Classic Windows 8 narrow snapped pane docked on the left edge (default).
    #[default]
    SnappedLeft,
    /// Classic Windows 8 narrow snapped pane docked on the right edge.
    SnappedRight,
    /// Equal 50/50 split between snapped and primary panes.
    Split50,
}

impl SnapMode {
    const fn next_cycle(self) -> Self {
        match self {
            Self::SnappedLeft => Self::Split50,
            Self::Split50 => Self::SnappedRight,
            Self::SnappedRight => Self::Full,
            Self::Full => Self::SnappedLeft,
        }
    }
}

/// Props of [`SnapView`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SnapViewProps {
    /// Controlled snap layout mode; write back in `onModeChange`.
    pub mode: Prop<Option<SnapMode>>,
    /// Initial snap mode when uncontrolled (default [`SnapMode::SnappedLeft`]).
    #[prop(default)]
    pub default_mode: Prop<SnapMode>,
    /// Width of the classic Windows 8 narrow snapped pane in points (default `320.0`).
    #[prop(default = 320.0)]
    pub snapped_width: Prop<f32>,
    /// Displays quick-switch controls on the `22pt` vertical divider bar (default `true`).
    #[prop(default = true)]
    pub show_divider_controls: Prop<bool>,
    /// Optional header title rendered at the top of the primary fill view.
    pub primary_title: Prop<Option<SharedString>>,
    /// Optional header title rendered at the top of the side-docked snapped view.
    pub snapped_title: Prop<Option<SharedString>>,
    /// Content slot rendered inside the side-docked snapped pane.
    pub snapped: Prop<Option<Slot>>,
    /// Primary fill-view content children.
    pub children: Prop<Children>,
}

/// Events emitted by [`SnapView`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SnapViewEvent {
    /// Emitted when the user switches or drags the divider into a new [`SnapMode`].
    #[args(mode)]
    ModeChange(SnapMode),
}

/// Windows 8 Metro side-docked / split container featuring a `22pt` `PhoneChromeBrush`
/// vertical divider with a centered 3-dot Metro grab handle, pointer drag-to-snap,
/// and quick mode toggles across `SnappedLeft`, `Split50`, `SnappedRight`, and `Full`.
#[component]
pub fn SnapView(props: SnapViewProps, cx: Scope<SnapViewEvent>) -> impl IntoElement {
    let t = scoped_theme();
    let own_mode = signal(props.default_mode.get_untracked());
    let current_mode = computed(move || props.mode.get().unwrap_or_else(|| own_mode.get()));
    let container_bounds = signal((0.0_f32, 800.0_f32));
    let dragging = stored(false);
    let drag_moved = stored(false);
    let drag_start_x = stored(0.0_f32);

    let set_mode = Rc::new(move |next: SnapMode| {
        if current_mode.get_untracked() == next {
            return;
        }
        trigger_wp_layout_spring();
        if props.mode.get_untracked().is_none() {
            own_mode.set(next);
        }
        play_sound(WpSound::Tap);
        trigger_haptic(WpHaptic::Selection);
        cx.emit(SnapViewEvent::ModeChange(next));
    });

    let divider_btn = {
        let set_mode = set_mode.clone();
        move |target: SnapMode, a11y: &'static str, glyph: &'static str| {
            let set_m = set_mode.clone();
            let active = move || current_mode.get() == target;
            transition_colors(
                view()
                    .role(AccessibilityRole::Button)
                    .label(a11y)
                    .focusable(true)
                    .cursor_pointer()
                    .w(px(20.0))
                    .h(px(28.0))
                    .items_center()
                    .justify_center()
                    .bg(move || {
                        if active() {
                            t.accent()
                        } else {
                            AdaptiveColor::TRANSPARENT
                        }
                    })
                    .text_color(move || {
                        if active() {
                            t.on_accent()
                        } else {
                            t.subtle()
                        }
                    })
                    .accessibility_state(move || AccessibilityState {
                        selected: active(),
                        ..AccessibilityState::default()
                    })
                    .hover(move |s| {
                        s.bg(move || {
                            if active() {
                                t.accent_light()
                            } else {
                                t.foreground().opacity(0.10)
                            }
                        })
                    })
                    .on_press(move || set_m(target)),
            )
            .child(caption(text(glyph)).font_weight(FontWeight::BOLD))
        }
    };

    let set_drag_mode = set_mode.clone();
    let set_cycle_mode = set_mode.clone();

    let snapped_pane = view()
        .h_full()
        .min_h(px(0.0))
        .flex_col()
        .overflow_hidden()
        .bg(move || t.surface())
        .text_color(move || t.foreground())
        .style_when(move || current_mode.get() == SnapMode::Full, |s| s.hidden())
        .style_when(
            move || current_mode.get() == SnapMode::Split50,
            |s| s.flex_1().min_w(px(0.0)),
        )
        .style_when(
            move || {
                matches!(
                    current_mode.get(),
                    SnapMode::SnappedLeft | SnapMode::SnappedRight
                )
            },
            |s| {
                s.flex_shrink_0().w(move || {
                    let (_, cw) = container_bounds.get();
                    let max_w = (cw - 140.0).max(160.0);
                    px(props.snapped_width.get().clamp(160.0, max_w))
                })
            },
        )
        .child(dynamic(move || {
            props.snapped_title.get().map(|title_str| {
                view()
                    .w_full()
                    .px(px(tokens::SPACE_4))
                    .py(px(tokens::SPACE_2))
                    .border_b(px(tokens::HAIRLINE))
                    .border_color(move || t.border())
                    .bg(move || t.chrome())
                    .child(
                        body(text(title_str))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(move || t.foreground())
                            .number_of_lines(1),
                    )
                    .into_element()
            })
        }))
        .child(
            view()
                .w_full()
                .flex_1()
                .min_h(px(0.0))
                .flex_col()
                .child(props.snapped.place(|s| s)),
        );

    let divider = view()
        .w(px(22.0))
        .h_full()
        .flex_shrink_0()
        .bg(move || t.chrome())
        .border_x(px(tokens::HAIRLINE))
        .border_color(move || t.border())
        .flex_col()
        .items_center()
        .justify_center()
        .gap(px(tokens::SPACE_2))
        .style_when(
            move || current_mode.get() == SnapMode::Full && !props.show_divider_controls.get(),
            |s| s.hidden(),
        )
        .on_touch(move |ev: &TouchEvent| {
            let Some(pt) = ev.points.first() else {
                return;
            };
            let px_x = f32::from(pt.page.x);
            match ev.phase {
                TouchPhase::Start => {
                    claim_pointer(pt.id);
                    dragging.replace(true);
                    drag_moved.replace(false);
                    drag_start_x.replace(px_x);
                }
                TouchPhase::Move => {
                    if dragging.get() && (px_x - drag_start_x.get()).abs() > 10.0 {
                        drag_moved.replace(true);
                    }
                }
                TouchPhase::End | TouchPhase::Cancel => {
                    release_pointer(pt.id);
                    let was_dragging = dragging.replace(false);
                    let moved = drag_moved.replace(false);
                    if was_dragging && moved {
                        let (ox, cw) = container_bounds.get_untracked();
                        let ratio = ((px_x - ox) / cw.max(1.0)).clamp(0.0, 1.0);
                        let target = if ratio < 0.12 || ratio > 0.88 {
                            SnapMode::Full
                        } else if ratio < 0.42 {
                            SnapMode::SnappedLeft
                        } else if ratio <= 0.58 {
                            SnapMode::Split50
                        } else {
                            SnapMode::SnappedRight
                        };
                        set_drag_mode(target);
                    }
                }
            }
        })
        .child(when(
            move || props.show_divider_controls.get(),
            {
                let make_btn = divider_btn.clone();
                move || {
                    view()
                        .flex_col()
                        .items_center()
                        .gap(px(4.0))
                        .child(make_btn(SnapMode::SnappedLeft, "Snap left", "L"))
                        .child(make_btn(SnapMode::Split50, "Split 50/50", "="))
                }
            },
        ))
        .child(
            view()
                .role(AccessibilityRole::Button)
                .label("Cycle snap mode")
                .focusable(true)
                .cursor_pointer()
                .w(px(20.0))
                .py(px(tokens::SPACE_2))
                .hit_slop(touch_hit_slop(20.0, 32.0))
                .flex_col()
                .items_center()
                .justify_center()
                .gap(px(4.0))
                .hover(|s| s.bg(move || t.foreground().opacity(0.08)))
                .on_press(move || {
                    set_cycle_mode(current_mode.get_untracked().next_cycle());
                })
                .child(view().size(px(4.0)).bg(move || t.contrast_bg().opacity(0.75)))
                .child(view().size(px(4.0)).bg(move || t.contrast_bg().opacity(0.75)))
                .child(view().size(px(4.0)).bg(move || t.contrast_bg().opacity(0.75))),
        )
        .child(when(
            move || props.show_divider_controls.get(),
            {
                let make_btn = divider_btn;
                move || {
                    view()
                        .flex_col()
                        .items_center()
                        .gap(px(4.0))
                        .child(make_btn(SnapMode::SnappedRight, "Snap right", "R"))
                        .child(make_btn(SnapMode::Full, "Full view", "F"))
                }
            },
        ));

    let primary_pane = view()
        .flex_1()
        .min_w(px(0.0))
        .min_h(px(0.0))
        .h_full()
        .flex_col()
        .overflow_hidden()
        .bg(move || t.background())
        .text_color(move || t.foreground())
        .child(dynamic(move || {
            props.primary_title.get().map(|title_str| {
                view()
                    .w_full()
                    .px(px(tokens::SPACE_4))
                    .py(px(tokens::SPACE_2))
                    .border_b(px(tokens::HAIRLINE))
                    .border_color(move || t.border())
                    .bg(move || t.chrome())
                    .child(
                        body(text(title_str))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(move || t.foreground())
                            .number_of_lines(1),
                    )
                    .into_element()
            })
        }))
        .child(
            view()
                .w_full()
                .flex_1()
                .min_h(px(0.0))
                .flex_col()
                .child(props.children),
        );

    view()
        .w_full()
        .flex_1()
        .min_h(px(0.0))
        .flex_row()
        .overflow_hidden()
        .bg(move || t.background())
        .text_color(move || t.foreground())
        .style_when(
            move || current_mode.get() == SnapMode::SnappedRight,
            |s| s.flex_row_reverse(),
        )
        .on_layout(move |b: &Bounds<Points>| {
            container_bounds.set((b.origin.x.0, b.size.width.0.max(1.0)));
        })
        .child(snapped_pane)
        .child(divider)
        .child(primary_pane)
}

// ===========================================================================
// 5. LiveFolder (Windows Phone 8.1 Reusable Start Screen Tile Folder)
// ===========================================================================

/// Child tile item rendered inside a [`LiveFolder`].
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
pub struct LiveFolderTile {
    /// Stable unique identifier emitted by [`LiveFolderEvent::TileClick`].
    pub id: SharedString,
    /// Display title rendered at the bottom of the tile in the expanded drawer.
    pub title: SharedString,
    /// Optional Windows Phone monochrome icon shown on the tile face.
    #[prop(skip_none)]
    pub icon: Option<IconName>,
    /// Optional `tabular_nums` numeric counter badge.
    #[prop(skip_none)]
    pub count: Option<u32>,
    /// Optional WP8 accent override for this child tile.
    #[prop(skip_none)]
    pub accent: Option<WpAccent>,
}

impl LiveFolderTile {
    /// Creates a new [`LiveFolderTile`] with unique `id` and display `title`.
    pub fn new(id: impl Into<SharedString>, title: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            icon: None,
            count: None,
            accent: None,
        }
    }

    /// Sets the monochrome icon displayed on this child tile.
    pub fn icon(mut self, icon: IconName) -> Self {
        self.icon = Some(icon);
        self
    }

    /// Sets the `tabular_nums` counter badge displayed on this child tile.
    pub fn count(mut self, count: u32) -> Self {
        self.count = Some(count);
        self
    }

    /// Sets an optional WP8 accent color override for this child tile.
    pub fn accent(mut self, accent: WpAccent) -> Self {
        self.accent = Some(accent);
        self
    }
}

/// Props of [`LiveFolder`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct LiveFolderProps {
    /// Folder display name (shown on the collapsed tile and editable when expanded).
    #[prop(default = "Folder".into())]
    pub name: Prop<SharedString>,
    /// Child tiles contained inside this Live Folder.
    #[prop(default)]
    pub tiles: Prop<Vec<LiveFolderTile>>,
    /// Controlled expanded state; write back in `onOpenChange`.
    pub expanded: Prop<Option<bool>>,
    /// Initial expanded state when uncontrolled (default `false`).
    #[prop(default)]
    pub default_expanded: Prop<bool>,
    /// Allows renaming the folder inline when expanded (default `true`).
    #[prop(default = true)]
    pub editable_name: Prop<bool>,
    /// Optional WP8 accent override for the collapsed folder tile and top indicator bar.
    pub accent: Prop<Option<WpAccent>>,
    /// Collapsed tile footprint size (default [`TileSize::Medium`]).
    #[prop(default)]
    pub size: Prop<TileSize>,
}

/// Events emitted by [`LiveFolder`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum LiveFolderEvent {
    /// Emitted when the folder expands (`true`) or collapses (`false`).
    #[args(open)]
    OpenChange(bool),
    /// Emitted when a child tile inside the expanded drawer is clicked (payload is tile `id`).
    #[args(id)]
    TileClick(SharedString),
    /// Emitted when the folder name is edited inline.
    #[args(name)]
    NameChange(SharedString),
}

/// Reusable Windows Phone 8.1 Start Screen Live Folder: renders a sharp-cornered
/// Metro tile with a 2x2 / 3x3 mini thumbnail mosaic when collapsed, and expands
/// in-place into a full-width `PhoneChromeBrush` drawer with a `3px` accent top bar,
/// editable folder title, and clickable child tiles.
#[component]
pub fn LiveFolder(props: LiveFolderProps, cx: Scope<LiveFolderEvent>) -> impl IntoElement {
    let t = scoped_theme();
    let own_expanded = signal(props.default_expanded.get_untracked());
    let is_expanded = computed(move || props.expanded.get().unwrap_or_else(|| own_expanded.get()));
    let draft_name = signal(props.name.get_untracked());
    let drawer_motion = motion();

    let prev_prop_name = stored(props.name.get_untracked());
    effect(move || {
        let external = props.name.get();
        if prev_prop_name.with(|prev| *prev != external) {
            prev_prop_name.replace(external.clone());
            draft_name.set(external);
        }
    });

    let was_expanded = stored(false);
    effect(move || {
        let exp = is_expanded.get();
        let prev = was_expanded.replace(exp);
        if exp && !prev {
            play_motion(&drawer_motion, escalator_in(false));
        }
    });

    let set_expanded = Rc::new(move |next: bool| {
        if is_expanded.get_untracked() == next {
            return;
        }
        trigger_wp_layout_spring();
        if props.expanded.get_untracked().is_none() {
            own_expanded.set(next);
        }
        play_sound(WpSound::Tap);
        trigger_haptic(WpHaptic::Selection);
        cx.emit(LiveFolderEvent::OpenChange(next));
    });

    let folder_bg = move || accent_pair(t, props.accent.get()).0;
    let folder_fg = move || accent_pair(t, props.accent.get()).1;

    let open_folder = set_expanded.clone();
    let close_folder = set_expanded.clone();

    view()
        .flex_col()
        .style_when(move || is_expanded.get(), |s| s.w_full())
        .child(when(
            move || !is_expanded.get(),
            move || {
                let open_it = open_folder.clone();
                transition_colors(
                    view()
                        .role(AccessibilityRole::Button)
                        .label(move || format!("Open folder {}", draft_name.get()))
                        .focusable(true)
                        .cursor_pointer()
                        .w(move || px(props.size.get().dimensions().0))
                        .h(move || px(props.size.get().dimensions().1))
                        .rounded(px(tokens::RADIUS))
                        .bg(folder_bg)
                        .text_color(folder_fg)
                        .border(px(tokens::BORDER))
                        .border_color(move || {
                            if t.is_high_contrast() {
                                t.control_border()
                            } else {
                                folder_bg()
                            }
                        })
                        .p(px(tokens::SPACE_2))
                        .flex_col()
                        .justify_between()
                        .gap(px(tokens::SPACE_2))
                        .active(|s| press_tilt(s, || false))
                        .on_press(move || open_it(true)),
                )
                .child(dynamic(move || {
                    let tiles = props.tiles.get();
                    let use_3x3 = tiles.len() > 4;
                    let cols = if use_3x3 { 3 } else { 2 };
                    let limit = if use_3x3 { 9 } else { 4 };
                    let glyph_sz = if use_3x3 { 12.0 } else { 18.0 };
                    view()
                        .flex_1()
                        .min_h(px(0.0))
                        .grid()
                        .grid_cols(cols)
                        .gap(px(3.0))
                        .children(tiles.into_iter().take(limit).map(move |tile| {
                            let mini_bg = move || match tile.accent {
                                Some(a) if !t.is_high_contrast() => {
                                    let c = Theme::dark(a).accent;
                                    AdaptiveColor::new(c, c)
                                }
                                _ => folder_fg().opacity(0.18),
                            };
                            let mini_fg = move || match tile.accent {
                                Some(a) if !t.is_high_contrast() => {
                                    let c = Theme::dark(a).on_accent;
                                    AdaptiveColor::new(c, c)
                                }
                                _ => folder_fg(),
                            };
                            view()
                                .bg(mini_bg)
                                .items_center()
                                .justify_center()
                                .child(
                                    icon(tile.icon.unwrap_or(IconName::Grid))
                                        .size(px(glyph_sz))
                                        .text_color(mini_fg),
                                )
                                .into_element()
                        }))
                        .into_element()
                }))
                .child(when(
                    move || props.size.get() != TileSize::Small,
                    move || {
                        view()
                            .w_full()
                            .flex_row()
                            .items_center()
                            .justify_between()
                            .gap(px(tokens::SPACE_1))
                            .child(
                                caption(text(move || draft_name.get()))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(folder_fg)
                                    .number_of_lines(1),
                            )
                            .child(
                                caption(text(move || props.tiles.with(|v| v.len().to_string())))
                                    .tabular_nums()
                                    .text_color(move || folder_fg().opacity(0.85)),
                            )
                    },
                ))
            },
        ))
        .child(when(
            move || is_expanded.get(),
            move || {
                let collapse_btn = close_folder.clone();
                view()
                    .w_full()
                    .bind_motion(&drawer_motion)
                    .bg(move || t.chrome())
                    .text_color(move || t.foreground())
                    .border_t(px(3.0))
                    .border_b(px(tokens::HAIRLINE))
                    .border_color(folder_bg)
                    .p(px(tokens::SPACE_4))
                    .flex_col()
                    .gap(px(tokens::SPACE_3))
                    .child(
                        view()
                            .w_full()
                            .flex_row()
                            .items_center()
                            .justify_between()
                            .gap(px(tokens::SPACE_3))
                            .child(dynamic(move || {
                                if props.editable_name.get() {
                                    view()
                                        .flex_1()
                                        .min_w(px(0.0))
                                        .px(px(tokens::SPACE_3))
                                        .py(px(tokens::SPACE_1))
                                        .bg(move || t.input_idle())
                                        .border(px(tokens::BORDER))
                                        .border_color(move || t.border())
                                        .child(
                                            input()
                                                .w_full()
                                                .label("Folder name")
                                                .placeholder("Name folder")
                                                .value(move || draft_name.get().to_string())
                                                .text_color(move || t.input_fg())
                                                .on_change(move |val: &str| {
                                                    let next: SharedString = val.to_owned().into();
                                                    draft_name.set(next.clone());
                                                    cx.emit(LiveFolderEvent::NameChange(next));
                                                })
                                                .on_submit(move |val: &str| {
                                                    let next: SharedString = val.to_owned().into();
                                                    draft_name.set(next.clone());
                                                    cx.emit(LiveFolderEvent::NameChange(next));
                                                }),
                                        )
                                        .into_element()
                                } else {
                                    subtitle(text(move || draft_name.get()))
                                        .flex_1()
                                        .min_w(px(0.0))
                                        .text_color(move || t.foreground())
                                        .number_of_lines(1)
                                        .into_element()
                                }
                            }))
                            .child(
                                transition_colors(
                                    view()
                                        .role(AccessibilityRole::Button)
                                        .label("Collapse folder")
                                        .focusable(true)
                                        .cursor_pointer()
                                        .size(px(36.0))
                                        .hit_slop(touch_hit_slop(36.0, 36.0))
                                        .border(px(tokens::BORDER))
                                        .border_color(move || t.border())
                                        .items_center()
                                        .justify_center()
                                        .text_color(move || t.foreground())
                                        .hover(|s| s.bg(move || t.foreground().opacity(0.10)))
                                        .active(|s| press_tilt(s, || false))
                                        .on_press(move || collapse_btn(false)),
                                )
                                .child(
                                    icon(IconName::Close)
                                        .size(px(16.0))
                                        .text_color(move || t.foreground()),
                                ),
                            ),
                    )
                    .child(dynamic(move || {
                        let tiles = props.tiles.get();
                        let cols = if tiles.len() <= 2 { 2 } else { 3 };
                        view()
                            .w_full()
                            .grid()
                            .grid_cols(cols)
                            .gap(px(tokens::SPACE_2))
                            .children(tiles.into_iter().map(move |tile| {
                                let tile_id = tile.id.clone();
                                let tile_title = tile.title.clone();
                                let tile_accent = tile.accent;
                                let tile_bg = move || {
                                    accent_pair(t, tile_accent.or_else(|| props.accent.get())).0
                                };
                                let tile_fg = move || {
                                    accent_pair(t, tile_accent.or_else(|| props.accent.get())).1
                                };
                                transition_colors(
                                    view()
                                        .role(AccessibilityRole::Button)
                                        .label(tile_title.clone())
                                        .focusable(true)
                                        .cursor_pointer()
                                        .relative()
                                        .h(px(96.0))
                                        .rounded(px(tokens::RADIUS))
                                        .bg(tile_bg)
                                        .text_color(tile_fg)
                                        .p(px(tokens::SPACE_2))
                                        .flex_col()
                                        .justify_between()
                                        .active(|s| press_tilt(s, || false))
                                        .on_press(move || {
                                            play_sound(WpSound::Tap);
                                            trigger_haptic(WpHaptic::Selection);
                                            cx.emit(LiveFolderEvent::TileClick(tile_id.clone()));
                                        }),
                                )
                                .child(
                                    view()
                                        .w_full()
                                        .flex_row()
                                        .items_start()
                                        .justify_between()
                                        .child(
                                            icon(tile.icon.unwrap_or(IconName::Grid))
                                                .size(px(28.0))
                                                .text_color(tile_fg),
                                        )
                                        .child(tile.count.map(|c| {
                                            subtitle(text(c.to_string()))
                                                .font_weight(FontWeight::BOLD)
                                                .tabular_nums()
                                                .text_color(tile_fg)
                                        })),
                                )
                                .child(
                                    caption(text(tile_title))
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_color(tile_fg)
                                        .number_of_lines(1),
                                )
                                .into_element()
                            }))
                            .into_element()
                    }))
            },
        ))
}

// ===========================================================================
// TSX Registration
// ===========================================================================

/// Registers Windows 8 & Windows Phone 8 Metro shell components for TSX.
pub(crate) fn register(registry: &mut Registry) {
    registry
        .register::<CharmsBar>()
        .register::<GlanceScreen>()
        .register::<SplashScreen>()
        .register::<SnapView>()
        .register::<LiveFolder>();
}

// ===========================================================================
// Headless Unit Tests
// ===========================================================================

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;
    use nsh_core::Size as Viewport;
    use nsh_engine::EngineConfig;
    use nsh_testing::Headless;

    fn start_harness<C: Component + 'static>(width: f32, height: f32) -> Headless
    where
        C::Props: Default,
    {
        let mut config = EngineConfig {
            viewport: Viewport::new(px(width), px(height)),
            clock: nsh_engine::Clock::manual(std::time::SystemTime::now()),
            ..EngineConfig::new(nsh_testing::windowed_root::<C>())
        };
        config.environment.os = nsh_core::platform::Os::Linux;
        let mut app = Headless::start(config).unwrap();
        app.first_render().unwrap();
        app.pause_clock().unwrap();
        app
    }

    // 1. CharmsBar test
    #[component]
    fn CharmsHarness() -> impl IntoElement {
        crate::init();
        let open = signal(true);
        let active = signal(None::<CharmKind>);
        let clicked = signal(SharedString::from("none"));
        let closed_count = signal(0_u32);
        let bg_clicks = signal(0_u32);

        view()
            .size_full()
            .flex_col()
            .gap(px(8.0))
            .child(text(move || format!("charm={}", clicked.get())))
            .child(text(move || format!("closed={}", closed_count.get())))
            .child(text(move || format!("bg={}", bg_clicks.get())))
            .child(crate::button("Underlying").on_press(move || bg_clicks.update(|n| *n += 1)))
            .child(
                charms_bar()
                    .open(move || open.get())
                    .active_charm(move || active.get())
                    .time_text("09:30")
                    .date_text("Tuesday, May 12")
                    .network_label(Some("Contoso-WiFi".into()))
                    .battery_percent(Some(92))
                    .on_charm_click(move |kind: &CharmKind| {
                        active.set(Some(*kind));
                        clicked.set(kind.label().into());
                    })
                    .on_open_change(move |v: &bool| open.set(*v))
                    .on_close(move || closed_count.update(|n| *n += 1)),
            )
    }

    #[test]
    fn charms_bar_clicks_all_five_charms_renders_clock_and_releases_background_on_close() {
        let mut app = start_harness::<CharmsHarness>(720.0, 560.0);
        app.run_for(Duration::from_millis(260)).unwrap();

        app.wait_for("text:09:30").unwrap();
        app.wait_for("text:Tuesday, May 12").unwrap();
        app.wait_for("text:Contoso-WiFi").unwrap();
        app.wait_for("text:92%").unwrap();

        for kind in CharmKind::ALL {
            app.press(&format!("role:button[{}]", kind.label())).unwrap();
            app.wait_for(&format!("text:charm={}", kind.label())).unwrap();
        }

        // Escape closes the Charms bar and stops blocking underlying buttons
        app.press_key("Escape").unwrap();
        app.run_for(Duration::from_millis(260)).unwrap();
        app.wait_for("text:closed=1").unwrap();
        app.wait_for_gone("text:09:30", Duration::from_millis(500)).unwrap();

        app.press("role:button[Underlying]").unwrap();
        app.wait_for("text:bg=1").unwrap();
    }

    // 2. GlanceScreen test
    #[component]
    fn GlanceHarness() -> impl IntoElement {
        crate::init();
        let open = signal(true);
        let night = signal(GlanceNightColor::Red);
        let shift = signal(2_u32);
        let wakes = signal(0_u32);
        let bg_clicks = signal(0_u32);

        let notifs = vec![
            GlanceNotification::new(IconName::Phone, 2).label("Missed calls"),
            GlanceNotification::new(IconName::Mail, 7).label("Unread email"),
        ];

        view()
            .size_full()
            .flex_col()
            .gap(px(8.0))
            .child(text(move || format!("wakes={}", wakes.get())))
            .child(text(move || format!("bg={}", bg_clicks.get())))
            .child(crate::button("UnderGlance").on_press(move || bg_clicks.update(|n| *n += 1)))
            .child(
                glance_screen()
                    .open(move || open.get())
                    .time_text("23:15")
                    .date_text(Some("Saturday, Oct 24".into()))
                    .status_text(Some("next: design review 11:00".into()))
                    .notifications(notifs)
                    .charging(true)
                    .muted(true)
                    .night_color(move || night.get())
                    .shift_step(move || shift.get())
                    .on_wake(move || wakes.update(|n| *n += 1))
                    .on_open_change(move |v: &bool| open.set(*v)),
            )
    }

    #[test]
    fn glance_screen_renders_clock_notifications_wakes_and_unblocks_underlying() {
        let mut app = start_harness::<GlanceHarness>(400.0, 720.0);
        app.run_for(Duration::from_millis(260)).unwrap();

        app.wait_for("text:23:15").unwrap();
        app.wait_for("text:Saturday, Oct 24").unwrap();
        app.wait_for("text:next: design review 11:00").unwrap();
        app.wait_for("text:7").unwrap();

        // Tap anywhere on GlanceScreen to wake
        app.press("label:Glance screen — tap to wake").unwrap();
        app.run_for(Duration::from_millis(260)).unwrap();
        app.wait_for("text:wakes=1").unwrap();
        app.wait_for_gone("text:23:15", Duration::from_millis(500)).unwrap();

        app.press("role:button[UnderGlance]").unwrap();
        app.wait_for("text:bg=1").unwrap();
    }

    // 3. SplashScreen test
    #[component]
    fn SplashHarness() -> impl IntoElement {
        crate::init();
        let open = signal(true);
        let dismissed = signal(0_u32);
        let bg_clicks = signal(0_u32);

        view()
            .size_full()
            .flex_col()
            .gap(px(8.0))
            .child(text(move || format!("dismissed={}", dismissed.get())))
            .child(text(move || format!("bg={}", bg_clicks.get())))
            .child(crate::button("UnderSplash").on_press(move || bg_clicks.update(|n| *n += 1)))
            .child(crate::button("ReopenSplash").on_press(move || open.set(true)))
            .child(
                splash_screen()
                    .open(move || open.get())
                    .title(Some("Contoso Mail".into()))
                    .subtitle(Some("loading mailbox...".into()))
                    .use_windows_logo(true)
                    .accent(Some(WpAccent::Cobalt))
                    .loading(true)
                    .dismissible(true)
                    .on_dismiss(move || dismissed.update(|n| *n += 1))
                    .on_open_change(move |v: &bool| open.set(*v)),
            )
    }

    #[test]
    fn splash_screen_renders_brand_dismisses_and_unblocks_underlying() {
        let mut app = start_harness::<SplashHarness>(400.0, 720.0);
        app.run_for(Duration::from_millis(200)).unwrap();

        app.wait_for("text:Contoso Mail").unwrap();
        app.wait_for("text:loading mailbox...").unwrap();
        app.wait_for("label:Loading application").unwrap();

        app.press("label:Splash screen — tap to continue").unwrap();
        app.run_for(Duration::from_millis(320)).unwrap();
        app.wait_for("text:dismissed=1").unwrap();
        app.wait_for_gone("text:Contoso Mail", Duration::from_millis(600))
            .unwrap();

        app.press("role:button[UnderSplash]").unwrap();
        app.wait_for("text:bg=1").unwrap();

        // Reopen a second time after full dismissal — must render visibly (not stuck at opacity 0)
        // and dismiss cleanly again.
        app.press("role:button[ReopenSplash]").unwrap();
        app.run_for(Duration::from_millis(200)).unwrap();
        app.wait_for("text:Contoso Mail").unwrap();
        app.press("label:Splash screen — tap to continue").unwrap();
        app.run_for(Duration::from_millis(320)).unwrap();
        app.wait_for("text:dismissed=2").unwrap();
        app.wait_for_gone("text:Contoso Mail", Duration::from_millis(600))
            .unwrap();

        app.press("role:button[UnderSplash]").unwrap();
        app.wait_for("text:bg=2").unwrap();
    }

    // 4. SnapView test
    #[component]
    fn SnapHarness() -> impl IntoElement {
        crate::init();
        let mode_label = signal(SharedString::from("SnappedLeft"));

        view()
            .size_full()
            .flex_col()
            .child(text(move || format!("mode={}", mode_label.get())))
            .child(
                snap_view()
                    .default_mode(SnapMode::SnappedLeft)
                    .snapped_width(240.0)
                    .snapped_title(Some("Messaging".into()))
                    .primary_title(Some("Browser".into()))
                    .snapped(view().child(text("Snapped chat body")))
                    .on_mode_change(move |m: &SnapMode| {
                        mode_label.set(format!("{m:?}").into());
                    })
                    .child(text("Primary web page")),
            )
    }

    #[test]
    fn snap_view_switches_between_all_four_modes_and_renders_panes() {
        let mut app = start_harness::<SnapHarness>(800.0, 500.0);

        app.wait_for("text:mode=SnappedLeft").unwrap();
        app.wait_for("text:Messaging").unwrap();
        app.wait_for("text:Snapped chat body").unwrap();
        app.wait_for("text:Browser").unwrap();
        app.wait_for("text:Primary web page").unwrap();

        // Switch via divider controls across Split50 -> SnappedRight -> Full -> SnappedLeft
        app.press("role:button[Split 50/50]").unwrap();
        app.wait_for("text:mode=Split50").unwrap();
        assert!(app.shows("Snapped chat body"));
        assert!(app.shows("Primary web page"));

        app.press("role:button[Snap right]").unwrap();
        app.wait_for("text:mode=SnappedRight").unwrap();
        assert!(app.shows("Snapped chat body"));
        assert!(app.shows("Primary web page"));

        app.press("role:button[Full view]").unwrap();
        app.wait_for("text:mode=Full").unwrap();
        assert!(app.shows("Primary web page"));

        // Cycle grip button brings back SnappedLeft
        app.press("role:button[Cycle snap mode]").unwrap();
        app.wait_for("text:mode=SnappedLeft").unwrap();
        assert!(app.shows("Snapped chat body"));
    }

    // 5. LiveFolder test
    #[component]
    fn LiveFolderHarness() -> impl IntoElement {
        crate::init();
        let folder_name = signal(SharedString::from("Social"));
        let last_tile = signal(SharedString::from("none"));
        let open_state = signal(false);

        let tiles = vec![
            LiveFolderTile::new("mail", "Outlook")
                .icon(IconName::Mail)
                .count(4),
            LiveFolderTile::new("msg", "Messaging")
                .icon(IconName::Message)
                .count(1)
                .accent(WpAccent::Green),
            LiveFolderTile::new("people", "People").icon(IconName::Phone),
        ];

        view()
            .size_full()
            .flex_col()
            .gap(px(8.0))
            .p(px(12.0))
            .child(text(move || format!("tile={}", last_tile.get())))
            .child(text(move || format!("open={}", open_state.get())))
            .child(text(move || format!("name={}", folder_name.get())))
            .child(
                live_folder()
                    .name(move || folder_name.get())
                    .tiles(tiles)
                    .editable_name(true)
                    .on_open_change(move |v: &bool| open_state.set(*v))
                    .on_tile_click(move |id: &SharedString| last_tile.set(id.clone()))
                    .on_name_change(move |n: &SharedString| folder_name.set(n.clone())),
            )
    }

    #[test]
    fn live_folder_expands_clicks_tile_renames_and_collapses() {
        let mut app = start_harness::<LiveFolderHarness>(420.0, 640.0);

        // Collapsed tile shows folder name and count
        app.wait_for("text:Social").unwrap();
        app.wait_for("text:open=false").unwrap();

        // Expand folder
        app.press("role:button[Open folder Social]").unwrap();
        app.run_for(Duration::from_millis(220)).unwrap();
        app.wait_for("text:open=true").unwrap();
        app.wait_for("text:Outlook").unwrap();
        app.wait_for("text:Messaging").unwrap();

        // Click child tile
        app.press("role:button[Messaging]").unwrap();
        app.wait_for("text:tile=msg").unwrap();

        // Inline rename
        app.type_text("label:Folder name", " Hub").unwrap();
        app.wait_for("text:name=Social Hub").unwrap();

        // Collapse folder again
        app.press("role:button[Collapse folder]").unwrap();
        app.wait_for("text:open=false").unwrap();
        app.wait_for("role:button[Open folder Social Hub]").unwrap();
    }
}
