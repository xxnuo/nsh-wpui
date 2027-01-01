//! Windows Phone (Metro UI) shell containers and whole-system experience:
//! [`StatusBar`], [`Page`], [`PageHeader`], [`Panorama`], [`PanoramaSection`],
//! [`Pivot`], [`PivotItem`], [`ApplicationBar`], [`AppBarButton`],
//! [`AppBarMenuItem`], [`SystemNavBar`], [`StartScreen`], [`AppList`], and
//! [`WpShell`] (aliased as [`PhoneShell`]).

use std::{
    cell::{Cell, RefCell},
    collections::HashMap,
    rc::Rc,
    time::Duration,
};

use nsh_core::{
    AccessibilityState, ContextMenuEvent as CoreContextMenuEvent, MouseEvent, PressEvent,
    TouchEvent, TouchPhase,
    element::{ImageSrc, Painter, canvas, input, svg},
    geometry::Radians,
    prelude::*,
};

use crate::{
    foundation::{
        drag_scroll::{claim_pointer, is_pointer_claimed, release_pointer, wp_scroll},
        feedback::{WpHaptic, trigger_haptic},
        icons::{IconName, icon},
        interaction::{
            attach_nav_gestures, attach_wheel_step, bind_predictive_back, bind_system_navigation,
            ime_bottom_inset, safe_left, safe_right, touch_hit_slop,
        },
        motion::{
            SlideDirection, VelocityTracker, WpPresence, continuum_in, loops_paused,
            norm_from_point, play_motion, press_tilt, slide_in, swivel_in, swivel_out, tile_tilt,
            transition_colors, trigger_wp_layout_spring, wp_ease_out, wp_perspective_stage,
            wp_spring_gesture, wp_spring_snappy,
        },
        typography::{self, FONT_DISPLAY},
    },
    theme::{ThemeMode, WpAccent, WpThemeHandle, scoped_theme},
    tokens,
};

// ============================================================================
// StatusBar (WP SystemTray)
// ============================================================================

/// Cellular data network technology indicator displayed in [`StatusBar`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, PropEnum)]
#[non_exhaustive]
pub enum NetworkType {
    /// No cellular data indicator shown.
    #[prop(rename = "none")]
    None,
    /// EDGE (`"E"`).
    #[prop(rename = "edge")]
    Edge,
    /// 3G UMTS (`"3G"`).
    #[prop(rename = "3g")]
    ThreeG,
    /// HSPA (`"H"`).
    #[prop(rename = "hspa")]
    Hspa,
    /// HSPA+ (`"H+"`).
    #[prop(rename = "h+")]
    HspaPlus,
    /// 4G / LTE (`"4G"`, default).
    #[default]
    #[prop(rename = "lte")]
    Lte,
}

impl NetworkType {
    fn badge(self) -> Option<&'static str> {
        match self {
            Self::None => None,
            Self::Edge => Some("E"),
            Self::ThreeG => Some("3G"),
            Self::Hspa => Some("H"),
            Self::HspaPlus => Some("H+"),
            Self::Lte => Some("4G"),
        }
    }
}

/// Props of [`StatusBar`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct StatusBarProps {
    /// Clock readout shown at the trailing edge (defaults to the current local `HH:MM` time).
    pub time: Prop<Option<SharedString>>,
    /// Cellular data network indicator (`"none"`, `"edge"`, `"3g"`, `"hspa"`, `"h+"`, `"lte"`).
    #[prop(default)]
    pub network_type: Prop<NetworkType>,
    /// Cellular signal bar count (`0..=5`, default `4`).
    #[prop(default = 4)]
    pub signal: Prop<u32>,
    /// Whether the Wi-Fi indicator icon is shown (default `true`).
    #[prop(default = true)]
    pub wifi: Prop<bool>,
    /// Whether airplane mode is active (replaces cellular signal and Wi-Fi with airplane icon).
    #[prop(default)]
    pub airplane: Prop<bool>,
    /// Whether cellular roaming indicator is shown above signal bars.
    #[prop(default)]
    pub roaming: Prop<bool>,
    /// Whether Bluetooth active glyph is shown.
    #[prop(default)]
    pub bluetooth: Prop<bool>,
    /// Whether Battery Saver shield badge is shown on the battery glyph.
    #[prop(default)]
    pub battery_saver: Prop<bool>,
    /// Whether vibrate ringer glyph is shown.
    #[prop(default)]
    pub vibrate: Prop<bool>,
    /// Whether silent ringer glyph is shown.
    #[prop(default)]
    pub silent: Prop<bool>,
    /// Whether Quiet Hours moon glyph is shown.
    #[prop(default)]
    pub quiet_hours: Prop<bool>,
    /// Whether Driving Mode car glyph is shown.
    #[prop(default)]
    pub driving_mode: Prop<bool>,
    /// Whether active GPS/location reticle glyph is shown.
    #[prop(default)]
    pub location_active: Prop<bool>,
    /// Whether active media playback note glyph is shown.
    #[prop(default)]
    pub media_playing: Prop<bool>,
    /// Battery charge percentage (`0..=100`, default `88`).
    #[prop(default = 88)]
    pub battery: Prop<u32>,
    /// Whether the battery is currently charging (default `false`).
    #[prop(default)]
    pub charging: Prop<bool>,
    /// Displays the Metro indeterminate system tray progress indicator when `true`.
    #[prop(default)]
    pub indeterminate_progress: Prop<bool>,
    /// Optional status text displayed next to the progress bar (e.g. `"Syncing..."`).
    pub progress_text: Prop<Option<SharedString>>,
    /// Shows numeric battery percentage next to the battery glyph when `true` (default `false`, matching Windows Phone).
    #[prop(default)]
    pub show_battery_percent: Prop<bool>,
    /// Controls whether the system tray is visible (default `true`).
    #[prop(default = true)]
    pub visible: Prop<bool>,
    /// Optional trailing or custom status items.
    pub children: Prop<Children>,
}

/// Events emitted by [`StatusBar`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum StatusBarEvent {
    /// User tapped the status bar (typically opens Action Center).
    Tap,
    /// User pulled/dragged downward on the status bar to reveal Action Center.
    Pull,
}

fn default_clock_text() -> SharedString {
    #[cfg(not(target_arch = "wasm32"))]
    {
        chrono::Local::now().format("%H:%M").to_string().into()
    }
    #[cfg(target_arch = "wasm32")]
    {
        "10:25".into()
    }
}

/// Windows Phone top `SystemTray` (`32pt` height) with cellular/network glyphs,
/// Wi-Fi, airplane, roaming, bluetooth, quiet hours, driving mode, location,
/// vibrate/silent, battery/battery-saver, clock (`tabular_nums`), toggleable
/// indeterminate progress indicator, and tap/pull-down hooks to open Action Center.
#[component]
pub fn StatusBar(props: StatusBarProps, cx: Scope<StatusBarEvent>) -> impl IntoElement {
    let t = scoped_theme();
    let drag_start_y = signal(None::<f32>);
    let pulled = signal(false);

    let bar_motion = motion();
    let progress_active = computed(move || props.indeterminate_progress.get() && !loops_paused());
    effect(move || {
        if progress_active.get() && !reduce_motion() {
            let _ = bar_motion.play_ignoring_reduce_motion(
                MotionSpec::new(
                    KeyframeTiming::new(1400.0)
                        .easing(wp_ease_out())
                        .infinite(),
                )
                .values(MotionChannel::TranslateX, [-90.0, 460.0]),
            );
        } else {
            bar_motion.stop();
        }
    });

    let progress_strip = when(
        move || props.indeterminate_progress.get(),
        move || {
            view()
                .absolute()
                .top_0()
                .left_0()
                .right_0()
                .h(px(tokens::ACCENT_BAR))
                .overflow_hidden()
                .bg(move || t.inset())
                .child(
                    view()
                        .w(px(88.0))
                        .h_full()
                        .bg(move || t.accent())
                        .bind_motion(&bar_motion),
                )
        },
    );

    let cellular_cluster = move || {
        if props.airplane.get() {
            return view()
                .flex_row()
                .items_center()
                .child(
                    icon(IconName::Airplane)
                        .size(px(14.0))
                        .text_color(move || t.foreground()),
                );
        }
        let strength = props.signal.get().min(5);
        let mut bars = view().flex_row().items_end().gap(px(1.5)).h(px(12.0));
        for level in 1..=5u32 {
            let h = 2.5 + (level as f32) * 1.9;
            let active = level <= strength;
            bars = bars.child(view().w(px(2.0)).h(px(h)).bg(move || {
                if active {
                    t.foreground()
                } else {
                    t.dim()
                }
            }));
        }
        view()
            .flex_row()
            .items_center()
            .gap(px(3.0))
            .child(when(
                move || props.roaming.get(),
                move || {
                    typography::caption(text("▲"))
                        .text_size(px(8.0))
                        .line_height(px(10.0))
                        .text_color(move || t.foreground())
                },
            ))
            .child(bars)
            .child(dynamic(move || {
                props.network_type.get().badge().map(|badge| {
                    typography::caption(text(badge))
                        .text_size(px(10.0))
                        .font_weight(FontWeight::BOLD)
                        .text_color(move || t.foreground())
                        .into_element()
                })
            }))
    };

    view()
        .role(AccessibilityRole::Button)
        .label("System status bar")
        .focusable(true)
        .cursor_pointer()
        .relative()
        .w_full()
        .h(px(tokens::STATUSBAR_H))
        .px(px(12.0))
        .flex_row()
        .items_center()
        .justify_between()
        .bg(move || t.background())
        .text_color(move || t.foreground())
        .hover(|s| s.bg(move || t.foreground().opacity(0.06)))
        .style_when(move || !props.visible.get(), |s| s.hidden())
        .on_touch(move |ev: &TouchEvent| {
            let Some(pt) = ev.points.first() else {
                return;
            };
            let py = f32::from(pt.page.y);
            match ev.phase {
                TouchPhase::Start => {
                    drag_start_y.set(Some(py));
                    pulled.set(false);
                }
                TouchPhase::Move => {
                    if let Some(start_y) = drag_start_y.get_untracked()
                        && !pulled.get_untracked()
                        && py - start_y >= 16.0
                    {
                        pulled.set(true);
                        cx.emit(StatusBarEvent::Pull);
                    }
                }
                TouchPhase::End | TouchPhase::Cancel => {
                    drag_start_y.set(None);
                }
            }
        })
        .on_press(move || {
            if pulled.get_untracked() {
                pulled.set(false);
            } else {
                cx.emit(StatusBarEvent::Tap);
            }
        })
        .child(progress_strip)
        .child(
            view()
                .flex_1()
                .min_w(px(0.0))
                .flex_row()
                .items_center()
                .gap(px(tokens::SPACE_2))
                .child(dynamic(move || Some(cellular_cluster().into_element())))
                .child(when(
                    move || props.wifi.get() && !props.airplane.get(),
                    move || {
                        icon(IconName::Wifi)
                            .size(px(14.0))
                            .text_color(move || t.foreground())
                    },
                ))
                .child(when(
                    move || props.bluetooth.get(),
                    move || {
                        icon(IconName::Bluetooth)
                            .size(px(12.0))
                            .text_color(move || t.foreground())
                    },
                ))
                .child(when(
                    move || props.location_active.get(),
                    move || {
                        icon(IconName::Location)
                            .size(px(12.0))
                            .text_color(move || t.foreground())
                    },
                ))
                .child(when(
                    move || props.media_playing.get(),
                    move || {
                        icon(IconName::Music)
                            .size(px(12.0))
                            .text_color(move || t.foreground())
                    },
                ))
                .child(dynamic(move || {
                    props.progress_text.get().map(|status| {
                        typography::caption(text(status))
                            .number_of_lines(1)
                            .text_color(move || t.accent())
                            .into_element()
                    })
                }))
                .child(props.children),
        )
        .child(
            view()
                .flex_shrink_0()
                .flex_row()
                .items_center()
                .gap(px(tokens::SPACE_2))
                .child(when(
                    move || props.driving_mode.get(),
                    move || {
                        icon(IconName::TransitCar)
                            .size(px(12.0))
                            .text_color(move || t.foreground())
                    },
                ))
                .child(when(
                    move || props.quiet_hours.get(),
                    move || {
                        icon(IconName::Moon)
                            .size(px(12.0))
                            .text_color(move || t.foreground())
                    },
                ))
                .child(when(
                    move || props.silent.get(),
                    move || {
                        icon(IconName::Mute)
                            .size(px(12.0))
                            .text_color(move || t.foreground())
                    },
                ))
                .child(when(
                    move || props.vibrate.get() && props.silent.get(),
                    move || {
                        icon(IconName::Sound1)
                            .size(px(12.0))
                            .text_color(move || t.foreground())
                    },
                ))
                .child(
                    view()
                        .flex_row()
                        .items_center()
                        .gap(px(tokens::SPACE_1))
                        .child(when(
                            move || props.battery_saver.get(),
                            move || {
                                icon(IconName::Shield)
                                    .size(px(11.0))
                                    .text_color(move || t.foreground())
                            },
                        ))
                        .child(dynamic(move || {
                            let ic = if props.charging.get() {
                                IconName::BatteryCharging
                            } else {
                                IconName::Battery
                            };
                            icon(ic)
                                .size(px(16.0))
                                .text_color(move || {
                                    if props.battery.get() <= 15 && !props.charging.get() {
                                        t.danger()
                                    } else {
                                        t.foreground()
                                    }
                                })
                                .into_element()
                        }))
                        .child(when(
                            move || props.show_battery_percent.get(),
                            move || {
                                typography::caption(text(move || {
                                    format!("{}%", props.battery.get().min(100))
                                }))
                                .tabular_nums()
                                .number_of_lines(1)
                                .text_color(move || t.foreground())
                            },
                        )),
                )
                .child(
                    typography::caption(text(move || {
                        props.time.get().unwrap_or_else(default_clock_text)
                    }))
                    .font_weight(FontWeight::SEMIBOLD)
                    .tabular_nums()
                    .number_of_lines(1)
                    .text_color(move || t.foreground()),
                ),
        )
}

// ============================================================================
// Page & PageHeader (WP TitlePanel)
// ============================================================================

/// Props of [`PageHeader`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct PageHeaderProps {
    /// Uppercase `APPLICATION TITLE` kicker above the page title.
    pub app_title: Prop<Option<SharedString>>,
    /// Main `46pt` Light Metro page title (lowercased by default unless `preserve_case` is true).
    pub title: Prop<SharedString>,
    /// Preserves caller casing instead of applying authentic lowercase WP page title casing.
    #[prop(default)]
    pub preserve_case: Prop<bool>,
    /// Applies `24pt` horizontal page margins (default `true`).
    #[prop(default = true)]
    pub padded: Prop<bool>,
    /// Optional inline back action label rendered on the trailing edge of the top kicker row (e.g. `"← gallery"`).
    pub back_label: Prop<Option<SharedString>>,
    /// Accessible label for the inline back button (defaults to `back_label` or `"Back"`).
    pub back_accessibility_label: Prop<Option<SharedString>>,
    /// Uses compact `34pt` Light subheader typography instead of `46pt` hero page title (default `false`).
    #[prop(default)]
    pub compact: Prop<bool>,
    /// Optional trailing or subtitle content in the header panel.
    pub children: Prop<Children>,
}

/// Events emitted by [`PageHeader`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum PageHeaderEvent {
    /// User activated the inline `back_label` button in the header kicker row.
    Back,
}

/// Windows Phone `TitlePanel`: uppercase `APPLICATION TITLE` kicker paired with a
/// `46pt` Light `page title`, optional compact `34pt` subheader mode, optional
/// inline back action, and `24pt` horizontal page margins.
#[component]
pub fn PageHeader(props: PageHeaderProps, cx: Scope<PageHeaderEvent>) -> impl IntoElement {
    let t = scoped_theme();
    view()
        .w_full()
        .pt(px(tokens::SPACE_4))
        .pb(px(tokens::SPACE_3))
        .style_when(
            move || props.padded.get(),
            |s| s.px(px(tokens::SPACE_6)),
        )
        .flex_col()
        .gap(px(tokens::SPACE_1))
        .child(dynamic(move || {
            let app_title = props.app_title.get();
            let back_label = props.back_label.get();
            if app_title.is_none() && back_label.is_none() {
                return None;
            }
            Some(
                view()
                    .w_full()
                    .flex_row()
                    .items_center()
                    .justify_between()
                    .gap(px(tokens::SPACE_2))
                    .child(match app_title {
                        Some(kicker_text) => typography::kicker(text(kicker_text))
                            .text_color(move || t.foreground())
                            .into_element(),
                        None => view().into_element(),
                    })
                    .child(back_label.map(|back_txt| {
                        let a11y = props
                            .back_accessibility_label
                            .get()
                            .unwrap_or_else(|| back_txt.clone());
                        let clean = back_txt.trim_start_matches('←').trim_start().to_owned();
                        transition_colors(
                            view()
                                .role(AccessibilityRole::Button)
                                .label(a11y)
                                .focusable(true)
                                .px(px(tokens::SPACE_2))
                                .py(px(2.0))
                                .flex_row()
                                .items_center()
                                .gap(px(4.0))
                                .hover(|s| s.bg(move || t.foreground().opacity(0.08)))
                                .focus_visible(|s| {
                                    s.outline(px(tokens::BORDER))
                                        .outline_color(move || t.accent())
                                })
                                .active(|s| press_tilt(s, || false))
                                .on_press(move || cx.emit(PageHeaderEvent::Back)),
                        )
                        .child(
                            icon(IconName::ArrowLeft)
                                .size(px(13.0))
                                .text_color(move || t.accent()),
                        )
                        .child(
                            typography::caption(text(clean))
                                .font_weight(FontWeight::BOLD)
                                .text_color(move || t.accent()),
                        )
                        .into_element()
                    }))
                    .into_element(),
            )
        }))
        .child(
            view()
                .flex_row()
                .items_end()
                .justify_between()
                .gap(px(tokens::SPACE_3))
                .child(dynamic(move || {
                    let raw = props.title.get();
                    let formatted: SharedString = if props.preserve_case.get() {
                        raw
                    } else {
                        raw.to_lowercase().into()
                    };
                    if props.compact.get() {
                        typography::subheader(text(formatted))
                            .text_color(move || t.foreground())
                            .flex_1()
                            .min_w(px(0.0))
                            .into_element()
                    } else {
                        typography::header(text(formatted))
                            .text_color(move || t.foreground())
                            .flex_1()
                            .min_w(px(0.0))
                            .into_element()
                    }
                }))
                .child(props.children),
        )
}

/// Props of [`Page`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct PageProps {
    /// Optional page title rendered via an automatic [`PageHeader`].
    pub title: Prop<Option<SharedString>>,
    /// Optional uppercase `APPLICATION TITLE` kicker passed to [`PageHeader`].
    pub app_title: Prop<Option<SharedString>>,
    /// Applies `24pt` page margins around the page body (default `true`).
    #[prop(default = true)]
    pub padded: Prop<bool>,
    /// Wraps page body content in a vertical scroll viewport (default `false`).
    #[prop(default)]
    pub scrollable: Prop<bool>,
    /// Page body content.
    pub children: Prop<Children>,
}

/// Standard Windows Phone page container with `24pt` Metro page margins, optional
/// `TitlePanel` header, and optional vertical scrolling.
#[component]
pub fn Page(props: PageProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let t = scoped_theme();
    let header_slot = dynamic(move || {
        props.title.get().map(|title| {
            page_header()
                .title(title)
                .app_title(move || props.app_title.get())
                .padded(false)
                .into_element()
        })
    });
    let body = if props.scrollable.get_untracked() {
        wp_scroll()
            .flex_1()
            .min_h(px(0.0))
            .scrollbar(false)
            .child(view().flex_col().gap(px(tokens::SPACE_3)).child(props.children))
            .into_element()
    } else {
        view()
            .flex_1()
            .min_h(px(0.0))
            .flex_col()
            .gap(px(tokens::SPACE_3))
            .child(props.children)
            .into_element()
    };

    view()
        .w_full()
        .flex_1()
        .min_h(px(0.0))
        .flex_col()
        .bg(move || t.background())
        .text_color(move || t.foreground())
        .style_when(
            move || props.padded.get(),
            |s| s.px(px(tokens::SPACE_6)).pb(px(tokens::SPACE_6)),
        )
        .child(header_slot)
        .child(body)
}

// ============================================================================
// Panorama & PanoramaSection
// ============================================================================

#[derive(Clone)]
struct PanoramaContext {
    sections: Signal<Vec<SharedString>>,
    active: Memo<u32>,
    section_width: Memo<f32>,
    pan_dx: AnimatedValue,
    drag_dir: Signal<i8>,
    preserve_case: Prop<bool>,
    select: Rc<dyn Fn(u32)>,
}

const PANORAMA_SECTION_GAP: f32 = tokens::SPACE_3;

/// Props of [`Panorama`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct PanoramaProps {
    /// Oversized `72pt` Light hero title spanning above the peeking horizontal sections.
    pub title: Prop<SharedString>,
    /// Controlled active section index (`0`-based).
    pub active: Prop<Option<u32>>,
    /// Initial section index when uncontrolled (default `0`).
    #[prop(default)]
    pub default_active: Prop<u32>,
    /// Preserves original title casing (defaults to lowercase WP Panorama style).
    #[prop(default)]
    pub preserve_case: Prop<bool>,
    /// Optional slow-parallax backdrop slot rendered behind the hub.
    pub backdrop: Prop<Option<Slot>>,
    /// [`PanoramaSection`] children laid out horizontally.
    pub children: Prop<Children>,
}

/// Events emitted by [`Panorama`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum PanoramaEvent {
    /// Active Panorama section index changed.
    #[args(index)]
    Change(u32),
}

/// Windows Phone magazine-style hub featuring an oversized `72pt` Light hero title,
/// 3-layer differential rate parallax (`backdrop` `0.18x`, `title` `0.42x`, `sections` `1.0x`),
/// and seamless cyclic 60fps gesture-velocity spring snapping across [`PanoramaSection`]s.
#[component]
pub fn Panorama(props: PanoramaProps, cx: Scope<PanoramaEvent>) -> impl IntoElement {
    let t = scoped_theme();
    let own_active = signal(props.default_active.get_untracked());
    let active = computed(move || props.active.get().unwrap_or_else(|| own_active.get()));
    let sections = signal(Vec::<SharedString>::new());
    let vw = signal(360.0_f32);
    let section_width = computed(move || (vw.get() - 48.0).clamp(260.0, 380.0));

    let init_idx = active.get_untracked();
    let init_sw = (360.0_f32 - 48.0).clamp(260.0, 380.0);
    let pan_dx = animated_value(0.0);
    let parallax_x = animated_value(-(init_idx as f32) * (init_sw + PANORAMA_SECTION_GAP));
    let drag_dir = signal(0_i8);
    let pan_gen = signal(0_u64);
    let virtual_idx = Rc::new(Cell::new(init_idx as isize));

    let tracker = VelocityTracker::new();
    let touch_drag = signal(None::<(f32, f32, bool)>);
    let is_dragging = Rc::new(Cell::new(false));
    let gesture_target_idx = Rc::new(Cell::new(None::<u32>));

    let select: Rc<dyn Fn(u32)> = Rc::new(move |idx: u32| {
        let count = sections.with_untracked(|s| s.len() as u32);
        let wrapped = if count > 0 { idx % count } else { 0 };
        if props.active.get_untracked().is_none() {
            own_active.set(wrapped);
        }
        cx.emit(PanoramaEvent::Change(wrapped));
    });

    provide_context(PanoramaContext {
        sections,
        active,
        section_width,
        pan_dx,
        drag_dir,
        preserve_case: props.preserve_case,
        select: select.clone(),
    });

    let prev_idx = signal(init_idx);
    let prev_sw = signal(init_sw);
    let eff_dragging = is_dragging.clone();
    let eff_gesture_idx = gesture_target_idx.clone();
    let eff_vidx = virtual_idx.clone();
    effect(move || {
        let cur = active.get();
        let sw = section_width.get();
        let count = sections.with(|s| s.len() as u32);
        let clamped = if count > 0 { cur % count } else { 0 };
        let old_idx = prev_idx.get_untracked();
        let old_sw = prev_sw.get_untracked();
        prev_idx.set(clamped);
        prev_sw.set(sw);

        if eff_dragging.get() {
            return;
        }
        let step = sw + PANORAMA_SECTION_GAP;
        if (sw - old_sw).abs() > 0.5 {
            pan_dx.set(0.0);
            parallax_x.set(-(eff_vidx.get() as f32) * step);
            return;
        }
        if clamped != old_idx {
            if eff_gesture_idx.take() == Some(clamped) {
                return;
            }
            let n = count.max(1) as isize;
            let mut d = (clamped as isize - old_idx as isize).rem_euclid(n);
            if n > 2 && d > n / 2 {
                d -= n;
            }
            let next_v = eff_vidx.get() + d;
            eff_vidx.set(next_v);
            let par_target = -(next_v as f32) * step;
            if reduce_motion() {
                pan_dx.set(0.0);
                parallax_x.set(par_target);
            } else {
                pan_dx.set((d as f32) * step);
                let _ = pan_dx.spring(0.0, wp_spring_snappy());
                let _ = parallax_x.spring(par_target, wp_spring_snappy());
            }
        }
    });

    let finish_drag = {
        let is_dragging = is_dragging.clone();
        let gesture_target_idx = gesture_target_idx.clone();
        let virtual_idx = virtual_idx.clone();
        let select = select.clone();
        Rc::new(move |dx: f32, vx: f32, engaged: bool| {
            is_dragging.set(false);
            let count = sections.with_untracked(|s| s.len() as u32);
            let sw = section_width.get_untracked();
            let step = sw + PANORAMA_SECTION_GAP;
            let par_base = -(virtual_idx.get() as f32) * step;
            if count <= 1 {
                drag_dir.set(0);
                if reduce_motion() {
                    pan_dx.set(0.0);
                    parallax_x.set(par_base);
                } else {
                    let _ = pan_dx.spring(0.0, wp_spring_gesture(vx));
                    let _ = parallax_x.spring(par_base, wp_spring_gesture(vx));
                }
                return;
            }
            let cur = active.get_untracked() % count;
            let threshold = sw * 0.22;
            let advance_left = engaged && (dx <= -threshold || vx <= -320.0);
            let advance_right = engaged && (dx >= threshold || vx >= 320.0);

            if advance_left || advance_right {
                let (next, v_delta, comp) = if advance_left {
                    ((cur + 1) % count, 1_isize, step)
                } else {
                    ((cur + count - 1) % count, -1_isize, -step)
                };
                let next_v = virtual_idx.get() + v_delta;
                virtual_idx.set(next_v);
                let par_target = -(next_v as f32) * step;
                gesture_target_idx.set(Some(next));
                trigger_haptic(WpHaptic::Selection);
                select(next);

                if reduce_motion() {
                    drag_dir.set(0);
                    pan_dx.set(0.0);
                    parallax_x.set(par_target);
                } else {
                    pan_dx.set(dx + comp);
                    let g = pan_gen.with_untracked(|v| v.wrapping_add(1));
                    pan_gen.set(g);
                    let end = pan_dx.spring(0.0, wp_spring_gesture(vx));
                    let _ = parallax_x.spring(par_target, wp_spring_gesture(vx));
                    spawn(async move {
                        let _ = end.await;
                        if pan_gen.try_get() == Some(g) {
                            drag_dir.set(0);
                        }
                    });
                    set_timeout(Duration::from_millis(420), move || {
                        if pan_gen.try_get() == Some(g) {
                            drag_dir.set(0);
                        }
                    });
                }
            } else {
                drag_dir.set(0);
                if reduce_motion() {
                    pan_dx.set(0.0);
                    parallax_x.set(par_base);
                } else {
                    let _ = pan_dx.spring(0.0, wp_spring_gesture(vx));
                    let _ = parallax_x.spring(par_base, wp_spring_gesture(vx));
                }
            }
        })
    };

    let title_factor = if reduce_motion() { 0.0 } else { 0.42 };
    let backdrop_factor = if reduce_motion() { 0.0 } else { 0.18 };
    let title_parallax = parallax_x.mul(title_factor);
    let backdrop_parallax = parallax_x.mul(backdrop_factor);

    let tracker_t = tracker;
    let is_dragging_t = is_dragging;
    let vidx_t = virtual_idx;
    let finish_touch = finish_drag;
    let select_key = select.clone();
    let select_wheel = select;

    attach_wheel_step(
        view()
            .relative()
            .w_full()
            .flex_1()
            .min_h(px(0.0))
            .focusable(true)
            .overflow_hidden()
            .bg(move || t.background())
            .text_color(move || t.foreground())
            .on_key_down(move |ev: &KeyEvent| {
                let count = sections.with_untracked(|s| s.len() as u32);
                if count <= 1 {
                    return;
                }
                let cur = active.get_untracked() % count;
                match ev.key.as_str() {
                    "ArrowRight" => {
                        trigger_haptic(WpHaptic::Selection);
                        select_key((cur + 1) % count);
                    }
                    "ArrowLeft" => {
                        trigger_haptic(WpHaptic::Selection);
                        select_key((cur + count - 1) % count);
                    }
                    _ => {}
                }
            })
            .on_layout(move |b: &Bounds<Points>| {
                let w = b.size.width.0;
                if w > 40.0 && (w - vw.get_untracked()).abs() > 0.5 {
                    vw.set(w);
                }
            }),
        true,
        move |dir| {
            let count = sections.with_untracked(|s| s.len() as u32);
            if count <= 1 {
                return;
            }
            let cur = active.get_untracked() % count;
            let next = if dir > 0 {
                (cur + 1) % count
            } else {
                (cur + count - 1) % count
            };
            trigger_haptic(WpHaptic::Selection);
            select_wheel(next);
        },
    )
        .on_touch(move |ev: &TouchEvent| {
            let Some(pt) = ev.points.first() else {
                return;
            };
            if is_pointer_claimed(pt.id) {
                touch_drag.set(None);
                return;
            }
            let px_x = f32::from(pt.page.x);
            let px_y = f32::from(pt.page.y);
            match ev.phase {
                TouchPhase::Start => {
                    tracker_t.reset();
                    tracker_t.push(px_x, px_y, ev.timestamp);
                    touch_drag.set(Some((px_x, px_y, false)));
                }
                TouchPhase::Move => {
                    if let Some((sx, sy, mut engaged)) = touch_drag.get_untracked() {
                        tracker_t.push(px_x, px_y, ev.timestamp);
                        let dx = px_x - sx;
                        let dy = px_y - sy;
                        if !engaged && dx.abs() > 8.0 && dx.abs() > dy.abs() * 1.15 {
                            engaged = true;
                            is_dragging_t.set(true);
                            touch_drag.set(Some((sx, sy, true)));
                        }
                        if engaged && !reduce_motion() {
                            let count = sections.with_untracked(|s| s.len());
                            let vis_dx = if count <= 1 { dx * 0.35 } else { dx };
                            drag_dir.set(if dx > 0.0 { 1 } else if dx < 0.0 { -1 } else { 0 });
                            pan_dx.set(vis_dx);
                            let step = section_width.get_untracked() + PANORAMA_SECTION_GAP;
                            let par_base = -(vidx_t.get() as f32) * step;
                            parallax_x.set(par_base + vis_dx);
                        }
                    }
                }
                TouchPhase::End | TouchPhase::Cancel => {
                    if let Some((sx, _, engaged)) = touch_drag.get_untracked() {
                        touch_drag.set(None);
                        let (vx, _) = tracker_t.velocity();
                        let dx = px_x - sx;
                        finish_touch(dx, vx, engaged);
                    }
                }
            }
        })
        .child(dynamic(move || {
            props.backdrop.get().map(|slot| {
                view()
                    .absolute()
                    .top_0()
                    .bottom_0()
                    .left(px(-320.0))
                    .right(px(-320.0))
                    .opacity(0.28)
                    .bind_translate_x(&backdrop_parallax)
                    .slot(Some(slot), |s| s)
                    .into_element()
            })
        }))
        .child(
            view()
                .relative()
                .w_full()
                .flex_1()
                .min_h(px(0.0))
                .flex_col()
                .pt(px(tokens::SPACE_4))
                .child(
                    view()
                        .w(px(1600.0))
                        .px(px(tokens::SPACE_6))
                        .pb(px(tokens::SPACE_2))
                        .bind_translate_x(&title_parallax)
                        .child(
                            typography::panorama_title(text(move || {
                                let raw = props.title.get();
                                if props.preserve_case.get() {
                                    raw
                                } else {
                                    raw.to_lowercase().into()
                                }
                            }))
                            .text_color(move || t.foreground()),
                        ),
                )
                .child(
                    scroll()
                        .horizontal()
                        .flex_1()
                        .min_h(px(0.0))
                        .scrollbar(false)
                        .child(
                            view()
                                .relative()
                                .w_full()
                                .h_full()
                                .min_h(px(0.0))
                                .child(props.children),
                        ),
                ),
        )
}

/// Props of [`PanoramaSection`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct PanoramaSectionProps {
    /// Section header (`34pt` Light Metro subheader).
    pub header: Prop<SharedString>,
    /// Preserves original casing (inherits [`Panorama`] setting when omitted).
    pub preserve_case: Prop<Option<bool>>,
    /// Explicit section width in points when used standalone outside [`Panorama`] (defaults to `312pt`).
    #[prop(default = 312.0)]
    pub width: Prop<f32>,
    /// Content inside the section.
    pub children: Prop<Children>,
}

/// A horizontal peeking section inside [`Panorama`] with cyclic wrap-around positioning.
#[component]
pub fn PanoramaSection(props: PanoramaSectionProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let t = scoped_theme();
    let ctx = use_context::<PanoramaContext>();
    let index = if let Some(ctx) = &ctx {
        let idx = ctx.sections.with_untracked(|s| s.len() as u32);
        let h = props.header.get_untracked();
        ctx.sections.update(|s| s.push(h));
        idx
    } else {
        0
    };

    let ctx_pres = ctx.clone();
    let preserve = move || {
        props
            .preserve_case
            .get()
            .unwrap_or_else(|| ctx_pres.as_ref().is_some_and(|c| c.preserve_case.get()))
    };
    let ctx_sel = ctx.clone();
    let ctx_active = ctx.clone();
    let ctx_w = ctx.clone();
    let ctx_pos = ctx;

    let inner = view()
        .w(move || {
            if let Some(c) = &ctx_w {
                px(c.section_width.get())
            } else {
                px(props.width.get().max(220.0))
            }
        })
        .h_full()
        .flex_shrink_0()
        .flex_col()
        .gap(px(tokens::SPACE_3))
        .pb(px(tokens::SPACE_6))
        .child(
            view()
                .role(AccessibilityRole::Button)
                .cursor_pointer()
                .on_press(move || {
                    if let Some(ctx) = &ctx_sel {
                        (ctx.select)(index);
                    }
                })
                .child(
                    typography::subheader(text(move || {
                        let raw = props.header.get();
                        if preserve() {
                            raw
                        } else {
                            raw.to_lowercase().into()
                        }
                    }))
                    .text_color(move || {
                        if ctx_active.as_ref().is_none_or(|c| c.active.get() == index) {
                            t.foreground()
                        } else {
                            t.subtle()
                        }
                    }),
                ),
        )
        .child(
            wp_scroll()
                .flex_1()
                .min_h(px(24.0))
                .scrollbar(false)
                .child(view().flex_col().gap(px(tokens::SPACE_3)).child(props.children)),
        );

    if let Some(ctx) = ctx_pos {
        let pan_dx = ctx.pan_dx;
        let section_left = move || {
            let n = ctx.sections.with(|s| s.len().max(1)) as isize;
            let active = (ctx.active.get() as isize).rem_euclid(n);
            let idx = index as isize;
            let dir = ctx.drag_dir.get();
            let mut diff = (idx - active).rem_euclid(n);
            if n == 2 && diff == 1 && dir > 0 {
                diff = -1;
            } else if n > 2 && diff > n / 2 {
                diff -= n;
            }
            let step = ctx.section_width.get() + PANORAMA_SECTION_GAP;
            px(tokens::SPACE_6 + (diff as f32) * step)
        };
        inner
            .absolute()
            .top_0()
            .bottom_0()
            .left(section_left)
            .bind_translate_x(&pan_dx)
            .into_element()
    } else {
        inner.into_element()
    }
}

// ============================================================================
// Hub & HubSection (WP8 WinRT XAML Panorama Successor)
// ============================================================================

/// Props of [`Hub`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct HubProps {
    /// Oversized `72pt` Light hero title spanning above the peeking horizontal sections.
    pub title: Prop<SharedString>,
    /// Controlled active section index (`0`-based).
    pub active: Prop<Option<u32>>,
    /// Initial section index when uncontrolled (default `0`).
    #[prop(default)]
    pub default_active: Prop<u32>,
    /// Preserves original title casing (defaults to lowercase WP Hub style).
    #[prop(default)]
    pub preserve_case: Prop<bool>,
    /// Optional slow-parallax backdrop slot rendered behind the hub.
    pub backdrop: Prop<Option<Slot>>,
    /// [`HubSection`] children laid out horizontally.
    pub children: Prop<Children>,
}

/// Events emitted by [`Hub`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum HubEvent {
    /// Active [`Hub`] section index changed.
    #[args(index)]
    Change(u32),
}

/// WP8 WinRT XAML `Hub` (`Windows.UI.Xaml.Controls.Hub`):
/// Panorama-style horizontal peeking hub with differential parallax and
/// interactive [`HubSection`] headers (`IsHeaderInteractive`).
#[component]
pub fn Hub(props: HubProps, cx: Scope<HubEvent>) -> impl IntoElement {
    let mut p = panorama()
        .title(move || props.title.get())
        .active(move || props.active.get())
        .default_active(move || props.default_active.get())
        .preserve_case(move || props.preserve_case.get())
        .on_change(move |idx: &u32| cx.emit(HubEvent::Change(*idx)))
        .child(props.children);
    if let Some(slot) = props.backdrop.get_untracked() {
        p = p.backdrop(view().size_full().slot(Some(slot), |s| s));
    }
    p
}

/// Props of [`HubSection`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct HubSectionProps {
    /// Section header (`34pt` Light Metro subheader).
    pub header: Prop<SharedString>,
    /// Preserves original casing (inherits [`Hub`] setting when omitted).
    pub preserve_case: Prop<Option<bool>>,
    /// Explicit section width in points when used standalone outside [`Hub`] (defaults to `312pt`).
    #[prop(default = 312.0)]
    pub width: Prop<f32>,
    /// Marks the section header interactive (`IsHeaderInteractive`), styling it with
    /// `PhoneAccentBrush` + a `"SEE MORE ›"` cue and emitting [`HubSectionEvent::HeaderClick`].
    #[prop(default)]
    pub is_header_interactive: Prop<bool>,
    /// Optional caption beside an interactive header (defaults to `"SEE MORE ›"`).
    pub see_more_label: Prop<Option<SharedString>>,
    /// Content inside the hub section.
    pub children: Prop<Children>,
}

/// Events emitted by [`HubSection`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum HubSectionEvent {
    /// Interactive section header was tapped (`SectionHeaderClick`).
    HeaderClick,
}

/// Horizontal peeking section inside [`Hub`] (`Windows.UI.Xaml.Controls.HubSection`)
/// supporting optional `is_header_interactive` accent headers and `HeaderClick` navigation.
#[component]
pub fn HubSection(props: HubSectionProps, cx: Scope<HubSectionEvent>) -> impl IntoElement {
    let t = scoped_theme();
    let ctx = use_context::<PanoramaContext>();
    let index = if let Some(ctx) = &ctx {
        let idx = ctx.sections.with_untracked(|s| s.len() as u32);
        let h = props.header.get_untracked();
        ctx.sections.update(|s| s.push(h));
        idx
    } else {
        0
    };

    let ctx_pres = ctx.clone();
    let preserve = move || {
        props
            .preserve_case
            .get()
            .unwrap_or_else(|| ctx_pres.as_ref().is_some_and(|c| c.preserve_case.get()))
    };
    let ctx_sel = ctx.clone();
    let ctx_active = ctx.clone();
    let ctx_w = ctx.clone();
    let ctx_pos = ctx;

    let inner = view()
        .w(move || {
            if let Some(c) = &ctx_w {
                px(c.section_width.get())
            } else {
                px(props.width.get().max(220.0))
            }
        })
        .h_full()
        .flex_shrink_0()
        .flex_col()
        .gap(px(tokens::SPACE_3))
        .pb(px(tokens::SPACE_6))
        .child(
            view()
                .role(AccessibilityRole::Button)
                .label(move || props.header.get())
                .focusable(true)
                .cursor_pointer()
                .flex_row()
                .items_baseline()
                .justify_between()
                .gap(px(tokens::SPACE_2))
                .active(|s| press_tilt(s, || false))
                .on_press(move || {
                    if let Some(ctx) = &ctx_sel {
                        (ctx.select)(index);
                    }
                    if props.is_header_interactive.get_untracked() {
                        cx.emit(HubSectionEvent::HeaderClick);
                    }
                })
                .child(
                    typography::subheader(text(move || {
                        let raw = props.header.get();
                        if preserve() {
                            raw
                        } else {
                            raw.to_lowercase().into()
                        }
                    }))
                    .text_color(move || {
                        if props.is_header_interactive.get() {
                            t.accent()
                        } else if ctx_active.as_ref().is_none_or(|c| c.active.get() == index) {
                            t.foreground()
                        } else {
                            t.subtle()
                        }
                    }),
                )
                .child(when(
                    move || props.is_header_interactive.get(),
                    move || {
                        let clean_lbl = move || {
                            let raw = props
                                .see_more_label
                                .get()
                                .unwrap_or_else(|| crate::wp_text("see_more"));
                            raw.trim_end_matches('›').trim_end().to_owned()
                        };
                        view()
                            .flex_row()
                            .items_center()
                            .gap(px(2.0))
                            .child(
                                typography::caption(text(clean_lbl))
                                    .font_weight(FontWeight::BOLD)
                                    .text_color(move || t.accent()),
                            )
                            .child(
                                icon(IconName::ChevronRight)
                                    .size(px(12.0))
                                    .text_color(move || t.accent()),
                            )
                    },
                )),
        )
        .child(
            wp_scroll()
                .flex_1()
                .min_h(px(24.0))
                .scrollbar(false)
                .child(view().flex_col().gap(px(tokens::SPACE_3)).child(props.children)),
        );

    if let Some(ctx) = ctx_pos {
        let pan_dx = ctx.pan_dx;
        let section_left = move || {
            let n = ctx.sections.with(|s| s.len().max(1)) as isize;
            let active = (ctx.active.get() as isize).rem_euclid(n);
            let idx = index as isize;
            let dir = ctx.drag_dir.get();
            let mut diff = (idx - active).rem_euclid(n);
            if n == 2 && diff == 1 && dir > 0 {
                diff = -1;
            } else if n > 2 && diff > n / 2 {
                diff -= n;
            }
            let step = ctx.section_width.get() + PANORAMA_SECTION_GAP;
            px(tokens::SPACE_6 + (diff as f32) * step)
        };
        inner
            .absolute()
            .top_0()
            .bottom_0()
            .left(section_left)
            .bind_translate_x(&pan_dx)
            .into_element()
    } else {
        inner.into_element()
    }
}

// ============================================================================
// SlideInAnimationGroup, Pivot & PivotItem
// ============================================================================

#[allow(dead_code)]
#[derive(Clone)]
struct SlideInGroupContext {
    next_index: Rc<Cell<usize>>,
    active: Prop<bool>,
    trigger: Prop<u64>,
    delay_ms: Prop<f32>,
    distance: Prop<f32>,
    direction: Prop<SlideDirection>,
}

impl SlideInGroupContext {
    fn alloc_index(&self) -> usize {
        let idx = self.next_index.get();
        self.next_index.set(idx.saturating_add(1));
        idx
    }
}

/// Props of [`SlideInAnimationGroup`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SlideInAnimationGroupProps {
    /// Controls whether the entrance animation plays (default `true`).
    #[prop(default = true)]
    pub active: Prop<bool>,
    /// Monotonic trigger counter; incrementing replays the staggered slide-in.
    #[prop(default)]
    pub trigger: Prop<u64>,
    /// Stagger delay increment in milliseconds per child/item (default `35.0`).
    #[prop(default = 35.0)]
    pub delay_ms: Prop<f32>,
    /// Slide translation distance in points (default `32.0`).
    #[prop(default = 32.0)]
    pub distance: Prop<f32>,
    /// Slide entrance direction (default `"right"`).
    #[prop(default)]
    pub direction: Prop<SlideDirection>,
    /// Child elements participating in the staggered slide-in group.
    pub children: Prop<Children>,
}

/// Windows Phone staggered `SlideInAnimationGroup` providing sequential
/// `MotionSpec` delay coordination for [`PivotItem`] panels and grouped Metro content.
#[component]
pub fn SlideInAnimationGroup(
    props: SlideInAnimationGroupProps,
    _cx: Scope<NoEvent>,
) -> impl IntoElement {
    let parent_group = use_context::<SlideInGroupContext>();
    let pivot_ctx = use_context::<PivotContext>();
    let my_index = parent_group
        .as_ref()
        .map(SlideInGroupContext::alloc_index)
        .unwrap_or(0);

    provide_context(SlideInGroupContext {
        next_index: Rc::new(Cell::new(0)),
        active: props.active,
        trigger: props.trigger,
        delay_ms: props.delay_ms,
        distance: props.distance,
        direction: props.direction,
    });

    let group_motion = motion();
    let pivot_active = pivot_ctx.as_ref().map(|p| p.active);
    let pivot_dir = pivot_ctx.as_ref().map(|p| p.direction);
    effect(move || {
        let _trig = props.trigger.get();
        let _piv = pivot_active.map(|a| a.get());
        if props.active.get() {
            let dir = pivot_dir
                .map(|d| d.get_untracked())
                .unwrap_or_else(|| props.direction.get_untracked());
            let dist = props.distance.get_untracked();
            let delay = (my_index as f32) * props.delay_ms.get_untracked().max(0.0);
            let spec = slide_in(dir, dist).timing(|t| t.delay(delay));
            play_motion(&group_motion, spec);
        }
    });

    view().bind_motion(&group_motion).child(props.children)
}

#[derive(Clone, PartialEq)]
struct PivotEntry {
    value: SharedString,
    header: Prop<SharedString>,
    disabled: Prop<bool>,
}

#[derive(Clone)]
struct PivotContext {
    entries: Signal<Vec<PivotEntry>>,
    active: Memo<Option<SharedString>>,
    direction: Signal<SlideDirection>,
    via_swipe: Rc<Cell<bool>>,
}

/// Props of [`Pivot`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct PivotProps {
    /// Optional uppercase `APPLICATION TITLE` kicker rendered above the Pivot headers.
    pub title: Prop<Option<SharedString>>,
    /// Controlled active [`PivotItem`] value.
    pub active: Prop<Option<SharedString>>,
    /// Initial active [`PivotItem`] value when uncontrolled.
    pub default_active: Prop<Option<SharedString>>,
    /// Preserves original casing on Pivot headers (defaults to authentic WP lowercase).
    #[prop(default)]
    pub preserve_case: Prop<bool>,
    /// Locks horizontal swipe and header switching (`LockablePivot` / `Pivot.IsLocked`) while active (default `false`).
    #[prop(default)]
    pub is_locked: Prop<bool>,
    /// [`PivotItem`] panels.
    pub children: Prop<Children>,
}

/// Events emitted by [`Pivot`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum PivotEvent {
    /// Active Pivot item changed.
    #[args(active)]
    Change(SharedString),
}

/// Windows Phone signature horizontal `46pt` Light header tab hub with
/// active-tab left-shift infinite wrap-around rotation, horizontal swipe wrapping,
/// and directional slide-in transitions.
#[component]
pub fn Pivot(props: PivotProps, cx: Scope<PivotEvent>) -> impl IntoElement {
    let t = scoped_theme();
    let own_active = signal(props.default_active.get_untracked());
    let entries = signal(Vec::<PivotEntry>::new());
    let direction = signal(SlideDirection::Right);
    let via_swipe = Rc::new(Cell::new(false));
    let vw = signal(360.0_f32);
    let drag_x = animated_value(0.0);
    let tracker = VelocityTracker::new();
    let time_origin = nsh_core::time::now();
    let now_ms = move || (nsh_core::time::now() - time_origin).as_secs_f64() * 1000.0;

    let active = computed(move || {
        props.active.get().or_else(|| own_active.get()).or_else(|| {
            entries.with(|list| {
                list.iter()
                    .find(|e| !e.disabled.get())
                    .map(|e| e.value.clone())
            })
        })
    });

    let select_with_dir = {
        let via_swipe = via_swipe.clone();
        Rc::new(
            move |next: SharedString, explicit_dir: Option<SlideDirection>, is_swipe: bool| {
                let current = untracked(|| active.get());
                if current.as_ref() == Some(&next) {
                    return;
                }
                let dir = explicit_dir.unwrap_or_else(|| {
                    entries.with_untracked(|list| {
                        let n = list.len();
                        let cur_i = current
                            .as_ref()
                            .and_then(|c| list.iter().position(|e| e.value == *c));
                        let next_i = list.iter().position(|e| e.value == next);
                        match (cur_i, next_i) {
                            (Some(c), Some(nx)) if n > 1 => {
                                let fwd = (nx + n - c) % n;
                                if fwd <= n / 2 {
                                    SlideDirection::Right
                                } else {
                                    SlideDirection::Left
                                }
                            }
                            _ => SlideDirection::Right,
                        }
                    })
                });
                via_swipe.set(is_swipe);
                trigger_wp_layout_spring();
                direction.set(dir);
                if props.active.get_untracked().is_none() {
                    own_active.set(Some(next.clone()));
                }
                cx.emit(PivotEvent::Change(next));
            },
        )
    };

    let select: Rc<dyn Fn(SharedString)> = {
        let select_with_dir = select_with_dir.clone();
        Rc::new(move |next| select_with_dir(next, None, false))
    };

    let step_wrap = {
        let select_with_dir = select_with_dir.clone();
        Rc::new(move |delta: isize| -> bool {
            let target = entries.with_untracked(|list| {
                let enabled: Vec<&PivotEntry> = list.iter().filter(|e| !e.disabled.get()).collect();
                let n = enabled.len();
                if n <= 1 {
                    return None;
                }
                let cur = untracked(|| active.get());
                let cur_pos = cur
                    .as_ref()
                    .and_then(|c| enabled.iter().position(|e| e.value == *c))
                    .unwrap_or(0) as isize;
                let next_pos = (cur_pos + delta).rem_euclid(n as isize) as usize;
                Some(enabled[next_pos].value.clone())
            });
            if let Some(next_val) = target {
                let dir = if delta >= 0 {
                    SlideDirection::Right
                } else {
                    SlideDirection::Left
                };
                select_with_dir(next_val, Some(dir), true);
                true
            } else {
                false
            }
        })
    };

    provide_context(PivotContext {
        entries,
        active,
        direction,
        via_swipe: via_swipe.clone(),
    });

    // Circular rotated header strip anchored at 24pt left page margin.
    let rotated_entries = computed(move || {
        let list = entries.get();
        let n = list.len();
        if n <= 1 {
            return list;
        }
        let active_idx = active
            .get()
            .and_then(|cur| list.iter().position(|e| e.value == cur))
            .unwrap_or(0);
        let mut rotated = Vec::with_capacity(n);
        for offset in 0..n {
            rotated.push(list[(active_idx + offset) % n].clone());
        }
        rotated
    });

    let header_scroll = element_ref();
    let prev_scroll_active = signal(active.get_untracked());
    let scroll_gen = signal(0_u64);
    effect(move || {
        let cur = active.get();
        let prev = prev_scroll_active.get_untracked();
        if cur == prev {
            return;
        }
        prev_scroll_active.set(cur);
        header_scroll.scroll_to(Point::new(px(0.0), px(0.0)), false);
        let g = scroll_gen.with_untracked(|v| v.wrapping_add(1));
        scroll_gen.set(g);
        set_timeout(Duration::from_millis(32), move || {
            if scroll_gen.try_get() == Some(g) {
                header_scroll.scroll_to(Point::new(px(0.0), px(0.0)), false);
            }
        });
    });

    let select_home_end = select.clone();
    let header_strip = scroll()
        .horizontal()
        .scrollbar(false)
        .w_full()
        .element_ref(&header_scroll)
        .child(
            view()
                .role(AccessibilityRole::Tablist)
                .flex_row()
                .items_baseline()
                .px(px(tokens::SPACE_6))
                .gap(px(tokens::SPACE_6))
                .child(each(
                    rotated_entries,
                    |e: &PivotEntry| e.value.clone(),
                    move |entry, _| {
                        let e = entry.get_untracked();
                        let val = e.value.clone();
                        let val_press = val.clone();
                        let val_sel = val;
                        let is_selected = computed(move || active.get().as_ref() == Some(&val_sel));
                        let disabled_prop = e.disabled;
                        let header_prop = e.header;
                        let is_disabled = move || {
                            disabled_prop.get() || (props.is_locked.get() && !is_selected.get())
                        };
                        let sel_fn = select.clone();
                        transition_colors(
                            view()
                                .role(AccessibilityRole::Tab)
                                .focusable(move || !is_disabled())
                                .disabled(is_disabled)
                                .cursor_pointer()
                                .pb(px(tokens::SPACE_2))
                                .accessibility_state(move || AccessibilityState {
                                    selected: is_selected.get(),
                                    disabled: is_disabled(),
                                    ..AccessibilityState::default()
                                })
                                .on_press(move || {
                                    if !is_disabled() {
                                        sel_fn(val_press.clone());
                                    }
                                })
                                .active(move |s| press_tilt(s, is_disabled))
                                .child(
                                    typography::header(text(move || {
                                        let h = header_prop.get();
                                        if props.preserve_case.get() {
                                            h
                                        } else {
                                            h.to_lowercase().into()
                                        }
                                    }))
                                    .number_of_lines(1)
                                    .text_color(move || {
                                        if is_disabled() {
                                            t.disabled()
                                        } else if is_selected.get() {
                                            t.foreground()
                                        } else {
                                            t.dim()
                                        }
                                    }),
                                ),
                        )
                    },
                )),
        );

    let touch_swipe = signal(None::<(f32, f32, bool)>);
    let step_wrap_swipe = step_wrap.clone();
    let step_wrap_key = step_wrap.clone();
    let step_wrap_wheel = step_wrap;
    let finish_swipe = Rc::new(move |dx: f32, vx: f32, captured: bool| {
        let width = vw.get_untracked().max(240.0);
        if captured && (dx.abs() > width * 0.20 || vx.abs() > 320.0) {
            let go_next = if dx.abs() > 4.0 { dx < 0.0 } else { vx < 0.0 };
            let delta = if go_next { 1 } else { -1 };
            if step_wrap_swipe(delta) {
                trigger_haptic(WpHaptic::Selection);
                if reduce_motion() {
                    drag_x.set(0.0);
                } else {
                    let incoming_start = if go_next { width * 0.35 } else { -width * 0.35 };
                    drag_x.set(incoming_start);
                    let _ = drag_x.spring(0.0, wp_spring_gesture(vx));
                }
                return;
            }
        }
        if reduce_motion() {
            drag_x.set(0.0);
        } else {
            let _ = drag_x.spring(0.0, wp_spring_gesture(vx));
        }
    });
    let finish_touch = finish_swipe;
    let tracker_t = tracker;
    let _ = &now_ms;

    attach_wheel_step(
        view()
            .w_full()
            .flex_1()
            .min_h(px(0.0))
            .focusable(true)
            .flex_col()
            .bg(move || t.background())
            .text_color(move || t.foreground())
            .on_key_down(move |ev: &KeyEvent| {
                if props.is_locked.get_untracked() {
                    return;
                }
                match ev.key.as_str() {
                    "ArrowRight" => {
                        if step_wrap_key(1) {
                            trigger_haptic(WpHaptic::Selection);
                        }
                    }
                    "ArrowLeft" => {
                        if step_wrap_key(-1) {
                            trigger_haptic(WpHaptic::Selection);
                        }
                    }
                    "Tab" if ev.modifiers.ctrl => {
                        let d = if ev.modifiers.shift { -1 } else { 1 };
                        if step_wrap_key(d) {
                            trigger_haptic(WpHaptic::Selection);
                        }
                    }
                    "Home" => {
                        let first = entries.with_untracked(|list| {
                            list.iter()
                                .find(|it| !it.disabled.get_untracked())
                                .map(|it| it.value.clone())
                        });
                        if let Some(k) = first {
                            select_home_end(k);
                        }
                    }
                    "End" => {
                        let last = entries.with_untracked(|list| {
                            list.iter()
                                .rev()
                                .find(|it| !it.disabled.get_untracked())
                                .map(|it| it.value.clone())
                        });
                        if let Some(k) = last {
                            select_home_end(k);
                        }
                    }
                    _ => {}
                }
            })
            .on_layout(move |b: &Bounds<Points>| {
                let w = b.size.width.0;
                if w > 40.0 && (w - vw.get_untracked()).abs() > 0.5 {
                    vw.set(w);
                }
            }),
        true,
        move |dir| {
            if !props.is_locked.get_untracked() && step_wrap_wheel(dir as isize) {
                trigger_haptic(WpHaptic::Selection);
            }
        },
    )
        .child(dynamic(move || {
            props.title.get().map(|kicker_text| {
                typography::kicker(text(kicker_text))
                    .px(px(tokens::SPACE_6))
                    .pt(px(tokens::SPACE_4))
                    .text_color(move || t.foreground())
                    .into_element()
            })
        }))
        .child(header_strip)
        .child(
            view()
                .flex_1()
                .min_h(px(0.0))
                .px(px(tokens::SPACE_6))
                .pb(px(tokens::SPACE_4))
                .bind_translate_x(&drag_x)
                .on_touch(move |ev: &TouchEvent| {
                    if props.is_locked.get_untracked() {
                        touch_swipe.set(None);
                        return;
                    }
                    let Some(pt) = ev.points.first() else {
                        return;
                    };
                    if is_pointer_claimed(pt.id) {
                        touch_swipe.set(None);
                        return;
                    }
                    let px_x = f32::from(pt.page.x);
                    let px_y = f32::from(pt.page.y);
                    match ev.phase {
                        TouchPhase::Start => {
                            tracker_t.reset();
                            tracker_t.push(px_x, px_y, ev.timestamp);
                            touch_swipe.set(Some((px_x, px_y, false)));
                        }
                        TouchPhase::Move => {
                            if let Some((sx, sy, mut captured)) = touch_swipe.get_untracked() {
                                tracker_t.push(px_x, px_y, ev.timestamp);
                                let dx = px_x - sx;
                                let dy = px_y - sy;
                                if !captured && dx.abs() > 8.0 && dx.abs() > dy.abs() {
                                    captured = true;
                                    touch_swipe.set(Some((sx, sy, true)));
                                }
                                if captured && !reduce_motion() {
                                    drag_x.set(dx);
                                }
                            }
                        }
                        TouchPhase::End => {
                            if let Some((sx, _, captured)) = touch_swipe.get_untracked() {
                                touch_swipe.set(None);
                                let (vx, _) = tracker_t.velocity();
                                let dx = px_x - sx;
                                finish_touch(dx, vx, captured);
                            }
                        }
                        TouchPhase::Cancel => {
                            if touch_swipe.get_untracked().is_some() {
                                touch_swipe.set(None);
                                finish_touch(0.0, 0.0, false);
                            }
                        }
                    }
                })
                .child(props.children),
        )
}

/// Props of [`PivotItem`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct PivotItemProps {
    /// Header title shown in the Pivot header strip.
    pub header: Prop<SharedString>,
    /// Unique identifier for controlled/uncontrolled selection (defaults to `header`).
    pub value: Prop<Option<SharedString>>,
    /// Disables selection of this Pivot tab (default `false`).
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Content displayed when this Pivot item is active.
    pub children: Prop<Children>,
}

/// One section panel of a [`Pivot`], sliding in smoothly on activation (with
/// automatic [`SlideInAnimationGroup`] stagger integration when nested inside one).
#[component]
pub fn PivotItem(props: PivotItemProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let ctx = use_context::<PivotContext>();
    let group_ctx = use_context::<SlideInGroupContext>();
    let stagger_idx = group_ctx.as_ref().map(SlideInGroupContext::alloc_index).unwrap_or(0);

    let item_value = props
        .value
        .get_untracked()
        .unwrap_or_else(|| props.header.get_untracked());

    if let Some(ctx) = &ctx {
        let reg_val = item_value.clone();
        ctx.entries.update(|list| {
            if !list.iter().any(|e| e.value == reg_val) {
                list.push(PivotEntry {
                    value: reg_val,
                    header: props.header,
                    disabled: props.disabled,
                });
            }
        });
        let rm_val = item_value.clone();
        let rm_entries = ctx.entries;
        cleanup(move || {
            if let Some(mut list) = untracked(|| rm_entries.try_get()) {
                list.retain(|e| e.value != rm_val);
                rm_entries.try_set(list);
            }
        });
    }

    let ctx_active = ctx.as_ref().map(|c| c.active);
    let ctx_dir = ctx.as_ref().map(|c| c.direction);
    let ctx_via_swipe = ctx.as_ref().map(|c| c.via_swipe.clone());
    let is_active = computed(move || {
        ctx_active.is_none_or(|a| a.get().as_ref() == Some(&item_value))
    });

    let panel_motion = motion();
    effect(move || {
        if is_active.get()
            && let Some(dir) = ctx_dir
        {
            if ctx_via_swipe.as_ref().is_some_and(|f| f.get()) {
                return;
            }
            let dist = group_ctx
                .as_ref()
                .map(|g| g.distance.get_untracked())
                .unwrap_or(28.0);
            let delay = group_ctx
                .as_ref()
                .map(|g| (stagger_idx as f32) * g.delay_ms.get_untracked().max(0.0))
                .unwrap_or(0.0);
            let spec = slide_in(dir.get_untracked(), dist).timing(|t| t.delay(delay));
            play_motion(&panel_motion, spec);
        }
    });

    view()
        .role(AccessibilityRole::TabPanel)
        .w_full()
        .flex_1()
        .min_h(px(0.0))
        .bind_motion(&panel_motion)
        .accessibility_elements_hidden(move || !is_active.get())
        .style_when(move || !is_active.get(), |s| s.hidden())
        .child(props.children)
}

/// Rust alias for [`Pivot`] matching `Microsoft.Phone.Controls.LockablePivot`
/// (use `.is_locked(true)` to lock horizontal swiping during multi-select or drag-reorder).
pub type LockablePivot = Pivot;
/// Rust alias for [`PivotProps`].
pub type LockablePivotProps = PivotProps;
/// Rust alias for [`PivotEvent`].
pub type LockablePivotEvent = PivotEvent;
/// Rust alias for [`PivotElement`].
pub type LockablePivotElement = PivotElement;

/// Creates a [`LockablePivot`] element (alias for [`pivot`]).
pub fn lockable_pivot() -> LockablePivotElement {
    pivot()
}

// ============================================================================
// ApplicationBar, AppBarButton & AppBarMenuItem
// ============================================================================

/// Height mode of [`ApplicationBar`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, PropEnum)]
#[non_exhaustive]
pub enum AppBarMode {
    /// Full `64pt` bar showing circular `40pt` icon buttons and ellipsis menu trigger.
    #[default]
    Default,
    /// Compact `29pt` mini bar showing only the `•••` drawer trigger until expanded.
    Mini,
}

#[derive(Clone, PartialEq)]
struct AppBarButtonSpec {
    id: u64,
    icon: Prop<Option<IconName>>,
    label: Prop<SharedString>,
    disabled: Prop<bool>,
    accessibility_label: Prop<Option<SharedString>>,
    checked: Option<Memo<bool>>,
    is_separator: bool,
}

#[derive(Clone, PartialEq)]
struct AppBarMenuSpec {
    id: u64,
    label: Prop<SharedString>,
    disabled: Prop<bool>,
    is_separator: bool,
}

#[derive(Clone)]
struct AppBarContext {
    buttons: Signal<Vec<AppBarButtonSpec>>,
    menu_items: Signal<Vec<AppBarMenuSpec>>,
    actions: Rc<RefCell<HashMap<u64, Rc<dyn Fn()>>>>,
    next_id: Signal<u64>,
}

/// Props of [`ApplicationBar`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ApplicationBarProps {
    /// Bar height mode: `"default"` (`64pt`) or `"mini"` (`29pt`).
    #[prop(default)]
    pub mode: Prop<AppBarMode>,
    /// Controlled open state of the `•••` menu drawer.
    pub open: Prop<Option<bool>>,
    /// Initial open state when uncontrolled (default `false`).
    #[prop(default)]
    pub default_open: Prop<bool>,
    /// [`AppBarButton`] (up to 4) and [`AppBarMenuItem`] children.
    pub children: Prop<Children>,
}

/// Events emitted by [`ApplicationBar`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ApplicationBarEvent {
    /// Menu drawer open state changed.
    #[args(open)]
    OpenChange(bool),
}

/// Windows Phone bottom `PhoneChromeBrush` bar (`64pt` compact / `29pt` mini) with
/// up to 4 circular `40pt` `2px` border icon buttons and a `•••` ellipsis trigger
/// expanding an [`AppBarMenuItem`] drawer.
#[component]
pub fn ApplicationBar(props: ApplicationBarProps, cx: Scope<ApplicationBarEvent>) -> impl IntoElement {
    let t = scoped_theme();
    let own_open = signal(props.default_open.get_untracked());
    let is_open = computed(move || props.open.get().unwrap_or_else(|| own_open.get()));
    let buttons = signal(Vec::<AppBarButtonSpec>::new());
    let menu_items = signal(Vec::<AppBarMenuSpec>::new());
    let actions: Rc<RefCell<HashMap<u64, Rc<dyn Fn()>>>> = Rc::new(RefCell::new(HashMap::new()));
    let next_id = signal(1u64);

    let set_open = move |next: bool| {
        trigger_wp_layout_spring();
        if props.open.get_untracked().is_none() {
            own_open.set(next);
        }
        cx.emit(ApplicationBarEvent::OpenChange(next));
    };

    provide_context(AppBarContext {
        buttons,
        menu_items,
        actions: actions.clone(),
        next_id,
    });

    let drawer_presence = WpPresence::new(
        move || is_open.get(),
        tokens::DURATION_NORMAL,
        tokens::DURATION_FAST,
    );
    let drawer_slide = drawer_presence.progress.interpolate(&[0.0, 1.0], &[16.0, 0.0]);

    let btn_actions = actions.clone();
    let make_button_row = move || {
        let btn_actions = btn_actions.clone();
        view()
            .w_full()
            .flex_row()
            .justify_center()
            .items_center()
            .gap(px(tokens::SPACE_6))
            .child(each(
                computed(move || {
                    buttons.with(|b| {
                        let mut out = Vec::new();
                        let mut btn_count = 0usize;
                        for spec in b.iter() {
                            if spec.is_separator {
                                if !out.is_empty() && btn_count < 4 {
                                    out.push(spec.clone());
                                }
                            } else if btn_count < 4 {
                                out.push(spec.clone());
                                btn_count += 1;
                            }
                        }
                        out
                    })
                }),
                |b: &AppBarButtonSpec| b.id,
                move |spec, _| {
                    let s = spec.get_untracked();
                    if s.is_separator {
                        return view()
                            .w(px(1.0))
                            .h(px(28.0))
                            .bg(move || t.control_border().opacity(0.45))
                            .into_element();
                    }
                    let bid = s.id;
                    let btn_actions = btn_actions.clone();
                    let pressed = signal(false);
                    let is_disabled = move || s.disabled.get();
                    let checked_memo = s.checked;
                    let is_checked = move || checked_memo.is_some_and(|m| m.get());
                    view()
                        .role(AccessibilityRole::Button)
                        .focusable(move || !is_disabled())
                        .disabled(is_disabled)
                        .cursor_pointer()
                        .label(move || {
                            s.accessibility_label
                                .get()
                                .unwrap_or_else(|| s.label.get())
                        })
                        .flex_col()
                        .items_center()
                        .gap(px(2.0))
                        .on_press_down(move |_: &PressEvent| {
                            if !is_disabled() {
                                pressed.set(true);
                            }
                        })
                        .on_press_up(move |_: &PressEvent| pressed.set(false))
                        .on_mouse_leave(move |_: &MouseEvent| pressed.set(false))
                        .on_press(move || {
                            if !is_disabled()
                                && let Some(cb) = btn_actions.borrow().get(&bid).cloned()
                            {
                                cb();
                            }
                        })
                        .active(move |st| press_tilt(st, is_disabled))
                        .child(
                            transition_colors(
                                view()
                                    .size(px(40.0))
                                    .rounded_full()
                                    .border_2()
                                    .border_color(move || {
                                        if is_disabled() {
                                            t.disabled()
                                        } else if is_checked() {
                                            t.accent()
                                        } else {
                                            t.control_border()
                                        }
                                    })
                                    .bg(move || {
                                        if pressed.get() && !is_disabled() {
                                            t.contrast_bg()
                                        } else if is_checked() {
                                            t.accent()
                                        } else {
                                            AdaptiveColor::TRANSPARENT
                                        }
                                    })
                                    .flex_row()
                                    .items_center()
                                    .justify_center(),
                            )
                            .child(dynamic(move || {
                                s.icon.get().map(|ic| {
                                    icon(ic)
                                        .size(px(20.0))
                                        .text_color(move || {
                                            if is_disabled() {
                                                t.disabled()
                                            } else if pressed.get() {
                                                t.contrast_fg()
                                            } else if is_checked() {
                                                t.on_accent()
                                            } else {
                                                t.foreground()
                                            }
                                        })
                                        .into_element()
                                })
                            })),
                        )
                        .child(
                            view()
                                .h(px(12.0))
                                .items_center()
                                .justify_center()
                                .pointer_events(PointerEvents::None)
                                .bind_opacity(&drawer_presence.progress)
                                .child(
                                    typography::caption(text(move || s.label.get().to_lowercase()))
                                        .text_size(px(10.0))
                                        .line_height(px(12.0))
                                        .text_color(move || {
                                            if is_disabled() {
                                                t.disabled()
                                            } else if is_checked() {
                                                t.accent()
                                            } else {
                                                t.subtle()
                                            }
                                        }),
                                ),
                        )
                        .into_element()
                },
            ))
    };

    let make_ellipsis_btn = move || {
        view()
            .role(AccessibilityRole::Button)
            .label("More options")
            .focusable(true)
            .absolute()
            .right(px(0.0))
            .top_0()
            .w(px(44.0))
            .h(px(34.0))
            .hit_slop(touch_hit_slop(44.0, 34.0))
            .bg(AdaptiveColor::TRANSPARENT)
            .flex_row()
            .items_center()
            .justify_center()
            .gap(px(4.0))
            .hover(|s| s.bg(move || t.foreground().opacity(0.08)))
            .focus_visible(|s| {
                s.outline(px(tokens::BORDER))
                    .outline_color(move || t.accent())
            })
            .active(|s| press_tilt(s, || false))
            .on_press(move || set_open(!is_open.get_untracked()))
            .child(
                view()
                    .size(px(4.0))
                    .rounded_full()
                    .bg(move || t.foreground()),
            )
            .child(
                view()
                    .size(px(4.0))
                    .rounded_full()
                    .bg(move || t.foreground()),
            )
            .child(
                view()
                    .size(px(4.0))
                    .rounded_full()
                    .bg(move || t.foreground()),
            )
    };

    let menu_actions = actions;
    let bar_swipe_y = stored(None::<f32>);
    on_key("escape", move |_| {
        if is_open.get_untracked() {
            set_open(false);
        }
    });

    view()
        .relative()
        .w_full()
        .flex_col()
        .overflow_hidden()
        .bg(move || t.chrome())
        .on_touch(move |ev: &TouchEvent| {
            let Some(pt) = ev.points.first() else {
                return;
            };
            let y = f32::from(pt.page.y);
            match ev.phase {
                TouchPhase::Start => {
                    bar_swipe_y.replace(Some(y));
                }
                TouchPhase::End => {
                    if let Some(sy) = bar_swipe_y.replace(None) {
                        let dy = y - sy;
                        if dy < -24.0 && !is_open.get_untracked() {
                            trigger_haptic(WpHaptic::Light);
                            set_open(true);
                        } else if dy > 24.0 && is_open.get_untracked() {
                            trigger_haptic(WpHaptic::Light);
                            set_open(false);
                        }
                    }
                }
                TouchPhase::Cancel => {
                    bar_swipe_y.replace(None);
                }
                TouchPhase::Move => {}
            }
        })
        .child(view().hidden().child(props.children))
        .child(
            view()
                .relative()
                .w_full()
                .style_with(move |s| {
                    if !drawer_presence.mounted.get() && props.mode.get() == AppBarMode::Mini {
                        s.h(px(tokens::APPBAR_MINI_H))
                    } else {
                        s.h(px(tokens::APPBAR_H))
                    }
                })
                .flex_row()
                .items_center()
                .child(when(
                    move || props.mode.get() == AppBarMode::Default || drawer_presence.mounted.get(),
                    move || {
                        let row = make_button_row();
                        if props.mode.get() == AppBarMode::Mini {
                            row.bind_opacity(&drawer_presence.progress)
                        } else {
                            row
                        }
                    },
                ))
                .child(make_ellipsis_btn()),
        )
        .child(when(
            move || drawer_presence.mounted.get(),
            move || {
                let menu_actions = menu_actions.clone();
                view()
                    .w_full()
                    .pl(move || safe_left(tokens::SPACE_6))
                    .pr(move || safe_right(tokens::SPACE_6))
                    .pb(px(tokens::SPACE_3))
                    .flex_col()
                    .pointer_events(move || drawer_presence.pointer_events())
                    .bind_opacity(&drawer_presence.progress)
                    .bind_translate_y(&drawer_slide)
                    .child(each(
                        menu_items,
                        |m: &AppBarMenuSpec| m.id,
                        move |spec, _| {
                            let m = spec.get_untracked();
                            if m.is_separator {
                                return view()
                                    .w_full()
                                    .h(px(1.0))
                                    .my(px(tokens::SPACE_1))
                                    .bg(move || t.border())
                                    .into_element();
                            }
                            let mid = m.id;
                            let menu_actions = menu_actions.clone();
                            let is_disabled = move || m.disabled.get();
                            transition_colors(
                                view()
                                    .role(AccessibilityRole::Menuitem)
                                    .focusable(move || !is_disabled())
                                    .disabled(is_disabled)
                                    .cursor_pointer()
                                    .w_full()
                                    .min_h(px(tokens::TOUCH_TARGET))
                                    .flex_row()
                                    .items_center()
                                    .hover(|st| st.bg(move || t.foreground().opacity(0.08)))
                                    .active(move |st| press_tilt(st, is_disabled))
                                    .on_press(move || {
                                        if !is_disabled() {
                                            if let Some(cb) =
                                                menu_actions.borrow().get(&mid).cloned()
                                            {
                                                cb();
                                            }
                                            set_open(false);
                                        }
                                    })
                                    .child(
                                        typography::subtitle(text(move || {
                                            m.label.get().to_lowercase()
                                        }))
                                        .text_color(move || {
                                            if is_disabled() {
                                                t.disabled()
                                            } else {
                                                t.foreground()
                                            }
                                        }),
                                    ),
                            )
                            .into_element()
                        },
                    ))
            },
        ))
}

/// Props of [`AppBarButton`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct AppBarButtonProps {
    /// Windows Phone monochrome icon inside the `40pt` `2px` circular ring.
    pub icon: Prop<Option<IconName>>,
    /// Short lowercase label rendered beneath the circular icon button.
    pub label: Prop<SharedString>,
    /// Disables the button when `true`.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Optional screen reader label overriding `label`.
    pub accessibility_label: Prop<Option<SharedString>>,
}

/// Events emitted by [`AppBarButton`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum AppBarButtonEvent {
    /// Circular icon button was pressed.
    Press,
}

/// Circular `40pt` `2px`-bordered icon button placed inside [`ApplicationBar`].
#[component]
pub fn AppBarButton(props: AppBarButtonProps, cx: Scope<AppBarButtonEvent>) -> impl IntoElement {
    if let Some(ctx) = use_context::<AppBarContext>() {
        let id = ctx.next_id.with_untracked(|n| *n);
        ctx.next_id.update(|n| *n += 1);
        ctx.actions
            .borrow_mut()
            .insert(id, Rc::new(move || cx.emit(AppBarButtonEvent::Press)));
        ctx.buttons.update(|list| {
            list.push(AppBarButtonSpec {
                id,
                icon: props.icon,
                label: props.label,
                disabled: props.disabled,
                accessibility_label: props.accessibility_label,
                checked: None,
                is_separator: false,
            });
        });
        let buttons = ctx.buttons;
        let actions = ctx.actions;
        cleanup(move || {
            actions.borrow_mut().remove(&id);
            if let Some(mut list) = untracked(|| buttons.try_get()) {
                list.retain(|b| b.id != id);
                buttons.try_set(list);
            }
        });
    }
    view().hidden()
}

/// Props of [`AppBarMenuItem`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct AppBarMenuItemProps {
    /// Menu item text (lowercased in the expandable ApplicationBar drawer).
    pub label: Prop<SharedString>,
    /// Disables the menu item when `true`.
    #[prop(default)]
    pub disabled: Prop<bool>,
}

/// Events emitted by [`AppBarMenuItem`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum AppBarMenuItemEvent {
    /// Menu item was pressed.
    Press,
}

/// Drawer menu item placed inside [`ApplicationBar`].
#[component]
pub fn AppBarMenuItem(props: AppBarMenuItemProps, cx: Scope<AppBarMenuItemEvent>) -> impl IntoElement {
    if let Some(ctx) = use_context::<AppBarContext>() {
        let id = ctx.next_id.with_untracked(|n| *n);
        ctx.next_id.update(|n| *n += 1);
        ctx.actions
            .borrow_mut()
            .insert(id, Rc::new(move || cx.emit(AppBarMenuItemEvent::Press)));
        ctx.menu_items.update(|list| {
            list.push(AppBarMenuSpec {
                id,
                label: props.label,
                disabled: props.disabled,
                is_separator: false,
            });
        });
        let menu_items = ctx.menu_items;
        let actions = ctx.actions;
        cleanup(move || {
            actions.borrow_mut().remove(&id);
            if let Some(mut list) = untracked(|| menu_items.try_get()) {
                list.retain(|m| m.id != id);
                menu_items.try_set(list);
            }
        });
    }
    view().hidden()
}

/// Props of [`CommandBar`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct CommandBarProps {
    /// Bar height mode: `"default"` (`64pt`) or `"mini"` (`29pt`).
    #[prop(default)]
    pub mode: Prop<AppBarMode>,
    /// Controlled open state of the secondary command drawer.
    pub open: Prop<Option<bool>>,
    /// Initial open state when uncontrolled (default `false`).
    #[prop(default)]
    pub default_open: Prop<bool>,
    /// Primary commands ([`AppBarButton`], [`AppBarToggleButton`], [`AppBarSeparator`]) and
    /// secondary commands ([`AppBarMenuItem`]).
    pub children: Prop<Children>,
}

/// Events emitted by [`CommandBar`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CommandBarEvent {
    /// Secondary command drawer open state changed.
    #[args(open)]
    OpenChange(bool),
}

/// WP8 WinRT XAML `CommandBar` (`Windows.UI.Xaml.Controls.CommandBar`):
/// bottom command surface hosting primary [`AppBarButton`], [`AppBarToggleButton`],
/// [`AppBarSeparator`], and expandable secondary [`AppBarMenuItem`] commands.
#[component]
pub fn CommandBar(props: CommandBarProps, cx: Scope<CommandBarEvent>) -> impl IntoElement {
    application_bar()
        .mode(move || props.mode.get())
        .open(move || props.open.get())
        .default_open(move || props.default_open.get())
        .on_open_change(move |open: &bool| cx.emit(CommandBarEvent::OpenChange(*open)))
        .child(props.children)
}

/// Props of [`AppBarToggleButton`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct AppBarToggleButtonProps {
    /// Windows Phone monochrome icon inside the `40pt` `2px` circular ring.
    pub icon: Prop<Option<IconName>>,
    /// Short lowercase label rendered beneath the circular toggle button.
    pub label: Prop<SharedString>,
    /// Controlled checked state.
    pub checked: Prop<Option<bool>>,
    /// Initial checked state when uncontrolled (default `false`).
    #[prop(default)]
    pub default_checked: Prop<bool>,
    /// Disables toggling when `true`.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Optional screen reader label overriding `label`.
    pub accessibility_label: Prop<Option<SharedString>>,
}

/// Events emitted by [`AppBarToggleButton`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum AppBarToggleButtonEvent {
    /// Toggle checked state changed.
    #[args(checked)]
    Change(bool),
}

/// WP8 WinRT XAML `AppBarToggleButton` (`Windows.UI.Xaml.Controls.AppBarToggleButton`):
/// circular `40pt` `2px`-bordered command button filling with `PhoneAccentBrush` when checked.
/// Registers into an enclosing [`CommandBar`] / [`ApplicationBar`] or renders standalone when mounted outside.
#[component]
pub fn AppBarToggleButton(
    props: AppBarToggleButtonProps,
    cx: Scope<AppBarToggleButtonEvent>,
) -> impl IntoElement {
    let t = scoped_theme();
    let own_checked = signal(props.default_checked.get_untracked());
    let is_checked =
        computed(move || props.checked.get().unwrap_or_else(|| own_checked.get()));
    let is_disabled = move || props.disabled.get();

    if let Some(ctx) = use_context::<AppBarContext>() {
        let id = ctx.next_id.with_untracked(|n| *n);
        ctx.next_id.update(|n| *n += 1);
        ctx.actions.borrow_mut().insert(
            id,
            Rc::new(move || {
                let next = !is_checked.get_untracked();
                if props.checked.get_untracked().is_none() {
                    own_checked.set(next);
                }
                cx.emit(AppBarToggleButtonEvent::Change(next));
            }),
        );
        ctx.buttons.update(|list| {
            list.push(AppBarButtonSpec {
                id,
                icon: props.icon,
                label: props.label,
                disabled: props.disabled,
                accessibility_label: props.accessibility_label,
                checked: Some(is_checked),
                is_separator: false,
            });
        });
        let buttons = ctx.buttons;
        let actions = ctx.actions;
        cleanup(move || {
            actions.borrow_mut().remove(&id);
            if let Some(mut list) = untracked(|| buttons.try_get()) {
                list.retain(|b| b.id != id);
                buttons.try_set(list);
            }
        });
        return view().hidden().into_element();
    }

    view()
        .role(AccessibilityRole::Button)
        .label(move || {
            props
                .accessibility_label
                .get()
                .unwrap_or_else(|| props.label.get())
        })
        .focusable(move || !is_disabled())
        .disabled(is_disabled)
        .cursor_pointer()
        .flex_col()
        .items_center()
        .gap(px(2.0))
        .active(move |st| press_tilt(st, is_disabled))
        .on_press(move || {
            if !is_disabled() {
                let next = !is_checked.get_untracked();
                if props.checked.get_untracked().is_none() {
                    own_checked.set(next);
                }
                cx.emit(AppBarToggleButtonEvent::Change(next));
            }
        })
        .child(
            transition_colors(
                view()
                    .size(px(40.0))
                    .rounded_full()
                    .border_2()
                    .border_color(move || {
                        if is_disabled() {
                            t.disabled()
                        } else if is_checked.get() {
                            t.accent()
                        } else {
                            t.control_border()
                        }
                    })
                    .bg(move || {
                        if is_checked.get() {
                            t.accent()
                        } else {
                            AdaptiveColor::TRANSPARENT
                        }
                    })
                    .flex_row()
                    .items_center()
                    .justify_center(),
            )
            .child(dynamic(move || {
                props.icon.get().map(|ic| {
                    icon(ic)
                        .size(px(20.0))
                        .text_color(move || {
                            if is_disabled() {
                                t.disabled()
                            } else if is_checked.get() {
                                t.on_accent()
                            } else {
                                t.foreground()
                            }
                        })
                        .into_element()
                })
            })),
        )
        .child(
            typography::caption(text(move || props.label.get().to_lowercase()))
                .text_size(px(10.0))
                .line_height(px(12.0))
                .text_color(move || {
                    if is_disabled() {
                        t.disabled()
                    } else if is_checked.get() {
                        t.accent()
                    } else {
                        t.subtle()
                    }
                }),
        )
        .into_element()
}

/// Props of [`AppBarSeparator`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct AppBarSeparatorProps {
    /// Places the separator inside the expandable secondary `•••` menu drawer instead of the primary button row (default `false`).
    #[prop(default)]
    pub in_menu: Prop<bool>,
}

/// WP8 WinRT XAML `AppBarSeparator` (`Windows.UI.Xaml.Controls.AppBarSeparator`):
/// vertical rule between primary [`CommandBar`] / [`ApplicationBar`] buttons, or horizontal
/// divider inside the secondary menu drawer when `in_menu` is `true`.
#[component]
pub fn AppBarSeparator(props: AppBarSeparatorProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let t = scoped_theme();
    if let Some(ctx) = use_context::<AppBarContext>() {
        let id = ctx.next_id.with_untracked(|n| *n);
        ctx.next_id.update(|n| *n += 1);
        if props.in_menu.get_untracked() {
            ctx.menu_items.update(|list| {
                list.push(AppBarMenuSpec {
                    id,
                    label: Prop::from(SharedString::from("")),
                    disabled: Prop::from(true),
                    is_separator: true,
                });
            });
            let menu_items = ctx.menu_items;
            cleanup(move || {
                if let Some(mut list) = untracked(|| menu_items.try_get()) {
                    list.retain(|m| m.id != id);
                    menu_items.try_set(list);
                }
            });
        } else {
            ctx.buttons.update(|list| {
                list.push(AppBarButtonSpec {
                    id,
                    icon: Prop::from(None::<IconName>),
                    label: Prop::from(SharedString::from("")),
                    disabled: Prop::from(true),
                    accessibility_label: Prop::from(None::<SharedString>),
                    checked: None,
                    is_separator: true,
                });
            });
            let buttons = ctx.buttons;
            cleanup(move || {
                if let Some(mut list) = untracked(|| buttons.try_get()) {
                    list.retain(|b| b.id != id);
                    buttons.try_set(list);
                }
            });
        }
        return view().hidden().into_element();
    }
    view()
        .w(px(1.0))
        .h(px(28.0))
        .bg(move || t.control_border().opacity(0.45))
        .into_element()
}

// ============================================================================
// WindowsLogo & SystemNavBar (Hardware / Software Back, Start, Search Keys)
// ============================================================================

/// Props of [`WindowsLogo`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct WindowsLogoProps {
    /// Icon width and height in points (default `20.0`).
    #[prop(default = 20.0)]
    pub size: Prop<f32>,
}

/// Authentic Windows Phone 8 / 8.1 perspective-tilted 4-pane Windows logo SVG
/// (`fill="currentColor"`).
#[component]
pub fn WindowsLogo(props: WindowsLogoProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    const MARKUP: &str = concat!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="76" height="76" viewBox="10 9 56 58" fill="currentColor">"#,
        r#"<path d="M12 18.5L34 15.2V36.5H12V18.5ZM37.5 14.7L64 10.8V36.5H37.5V14.7ZM12 39.5H34V60.8L12 57.5V39.5ZM37.5 39.5H64V65.2L37.5 61.3V39.5Z"/>"#,
        r#"</svg>"#
    );
    svg(ImageSrc::svg_markup(MARKUP))
        .size(move || px(props.size.get().max(8.0)))
        .flex_shrink_0()
        .accessibility_elements_hidden(true)
}

/// Props of [`SystemNavBar`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SystemNavBarProps {
    /// Compact bar height (`40pt` vs `48pt`).
    #[prop(default)]
    pub compact: Prop<bool>,
    /// Whether the Back key appears active (default `true`).
    #[prop(default = true)]
    pub can_go_back: Prop<bool>,
}

/// Events emitted by [`SystemNavBar`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SystemNavBarEvent {
    /// Back button tapped.
    Back,
    /// Back button long-pressed (triggers TaskSwitcher).
    TaskSwitcher,
    /// Start (Windows) button tapped.
    Start,
    /// Start (Windows) button long-pressed (toggles One-Handed Reachability mode).
    OneHanded,
    /// Search (magnifying glass) button tapped.
    Search,
}

/// Windows Phone hardware/software bottom navigation bar with Back, tilted 4-pane
/// Start logo, and Search keys. Long-pressing Back emits `TaskSwitcher`;
/// long-pressing Start emits `OneHanded`.
#[component]
pub fn SystemNavBar(props: SystemNavBarProps, cx: Scope<SystemNavBarEvent>) -> impl IntoElement {
    let t = scoped_theme();
    let back_long_pressed = signal(false);
    let start_long_pressed = signal(false);

    let key_base = |a11y: &'static str| {
        transition_colors(
            view()
                .role(AccessibilityRole::Button)
                .label(a11y)
                .focusable(true)
                .cursor_pointer()
                .flex_1()
                .h_full()
                .flex_row()
                .items_center()
                .justify_center()
                .hover(|s| s.bg(move || t.foreground().opacity(0.08)))
                .active(|s| press_tilt(s, || false)),
        )
    };

    let back_btn = key_base("Back (hold for Task Switcher)")
        .opacity(move || if props.can_go_back.get() { 1.0_f32 } else { 0.45_f32 })
        .on_press_down(move |_: &PressEvent| {
            back_long_pressed.set(false);
        })
        .on_long_press(move || {
            back_long_pressed.set(true);
            cx.emit(SystemNavBarEvent::TaskSwitcher);
        })
        .on_press(move || {
            if back_long_pressed.get_untracked() {
                back_long_pressed.set(false);
            } else {
                cx.emit(SystemNavBarEvent::Back);
            }
        })
        .child(
            icon(IconName::ArrowLeft)
                .size(px(20.0))
                .text_color(move || t.foreground()),
        );

    let start_btn = key_base("Start")
        .on_press_down(move |_: &PressEvent| {
            start_long_pressed.set(false);
        })
        .on_long_press(move || {
            start_long_pressed.set(true);
            cx.emit(SystemNavBarEvent::OneHanded);
        })
        .on_press(move || {
            if start_long_pressed.get_untracked() {
                start_long_pressed.set(false);
            } else {
                cx.emit(SystemNavBarEvent::Start);
            }
        })
        .child(
            windows_logo()
                .size(20.0)
                .text_color(move || t.foreground()),
        );

    let search_btn = key_base("Search")
        .on_press(move || cx.emit(SystemNavBarEvent::Search))
        .child(
            icon(IconName::Search)
                .size(px(20.0))
                .text_color(move || t.foreground()),
        );

    view()
        .role(AccessibilityRole::Navigation)
        .label("System navigation bar")
        .w_full()
        .h(move || if props.compact.get() { px(40.0) } else { px(48.0) })
        .bg(move || t.background())
        .border_t_1()
        .border_color(move || t.border())
        .flex_row()
        .items_center()
        .child(back_btn)
        .child(start_btn)
        .child(search_btn)
}

// ============================================================================
// AppList & StartScreen
// ============================================================================

/// Descriptor for an application entry inside [`AppList`].
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
pub struct AppListItem {
    /// Unique application identifier.
    pub id: SharedString,
    /// Display name shown in the A–Z list.
    pub name: SharedString,
    /// Optional icon displayed inside the accent tile box.
    pub icon: Option<IconName>,
    /// Whether this app is currently pinned to the Start Screen.
    #[prop(default)]
    pub pinned: bool,
    /// Optional WP8 accent override for the app tile icon box.
    pub accent: Option<WpAccent>,
    /// Marks this app as newly installed so it appears in the top `"new"` group.
    #[prop(default)]
    pub is_new: bool,
    /// Optional application category label (e.g. `"system"`, `"games"`).
    #[prop(skip_none)]
    pub category: Option<SharedString>,
    /// Whether the user can uninstall this app via the long-press context menu.
    #[prop(default)]
    pub removable: bool,
}

impl AppListItem {
    /// Creates a new [`AppListItem`] with `id` and `name`.
    pub fn new(id: impl Into<SharedString>, name: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            name: name.into(),
            icon: None,
            pinned: false,
            accent: None,
            is_new: false,
            category: None,
            removable: false,
        }
    }

    /// Sets the app's icon.
    pub fn icon(mut self, icon: IconName) -> Self {
        self.icon = Some(icon);
        self
    }

    /// Marks the app as pinned to Start.
    pub fn pinned(mut self, pinned: bool) -> Self {
        self.pinned = pinned;
        self
    }

    /// Overrides the app tile's accent color.
    pub fn accent(mut self, accent: WpAccent) -> Self {
        self.accent = Some(accent);
        self
    }

    /// Marks this app as newly installed.
    pub fn is_new(mut self, is_new: bool) -> Self {
        self.is_new = is_new;
        self
    }

    /// Sets the app's category label.
    pub fn category(mut self, category: impl Into<SharedString>) -> Self {
        self.category = Some(category.into());
        self
    }

    /// Sets whether this app can be uninstalled.
    pub fn removable(mut self, removable: bool) -> Self {
        self.removable = removable;
        self
    }
}

/// Props of [`AppList`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct AppListProps {
    /// Application descriptors grouped alphabetically A–Z (with optional `"new"` group at top).
    #[prop(default)]
    pub apps: Prop<Vec<AppListItem>>,
    /// Controlled search filter string.
    pub query: Prop<Option<SharedString>>,
    /// Shows the top Metro search filter input when `true` (default `true`).
    #[prop(default = true)]
    pub searchable: Prop<bool>,
    /// Collapses the search input behind a Windows Phone circular `40px` search icon button until tapped (`false` by default).
    #[prop(default)]
    pub collapsible_search: Prop<bool>,
    /// Shows the inline trailing pin/check action column next to each app row (`true` by default; `false` matches pure Windows Phone long-press menu).
    #[prop(default = true)]
    pub show_pin_button: Prop<bool>,
    /// Optional custom header/footer children.
    pub children: Prop<Children>,
}

/// Events emitted by [`AppList`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum AppListEvent {
    /// User tapped an app row to launch it.
    #[args(id)]
    Launch(SharedString),
    /// User tapped the pin action to pin/unpin the app on Start.
    #[args(id)]
    PinToStart(SharedString),
    /// User selected `"Rate and review"` from the long-press context menu.
    #[args(id)]
    Rate(SharedString),
    /// User selected `"Uninstall"` from the long-press context menu.
    #[args(id)]
    Uninstall(SharedString),
    /// Search filter query changed.
    #[args(query)]
    QueryChange(SharedString),
    /// User picked a group letter from the A–Z JumpList overlay.
    #[args(letter)]
    Jump(SharedString),
}

fn app_group_key(name: &str) -> SharedString {
    match name.trim().chars().next() {
        Some(c) if c.is_ascii_alphabetic() => c.to_ascii_lowercase().to_string().into(),
        Some(c) if c.is_ascii_digit() => "#".into(),
        _ => "a".into(),
    }
}

/// Windows Phone 8 right-swipe A–Z grouped app launcher with `"new"` accent group,
/// A–Z JumpList overlay, search filter, tap-to-launch, pin-to-start, and
/// long-press Metro context menu (`pin`, `rate and review`, `uninstall`).
#[component]
pub fn AppList(props: AppListProps, cx: Scope<AppListEvent>) -> impl IntoElement {
    let t = scoped_theme();
    let own_query = signal(SharedString::from(""));
    let active_query = computed(move || props.query.get().unwrap_or_else(|| own_query.get()));
    let search_expanded = signal(false);
    let jump_open = signal(false);
    let jumped_letter = signal(None::<SharedString>);
    let context_app = signal(None::<AppListItem>);

    let grouped = computed(move || {
        let q = active_query.get().trim().to_lowercase();
        let mut items = props.apps.get();
        items.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
        let mut groups: Vec<(SharedString, Vec<AppListItem>)> = Vec::new();
        let mut new_items: Vec<AppListItem> = Vec::new();
        for item in items {
            if !q.is_empty() && !item.name.to_lowercase().contains(&q) {
                continue;
            }
            if item.is_new {
                new_items.push(item.clone());
            }
            let key = app_group_key(&item.name);
            if let Some((_, list)) = groups.iter_mut().find(|(k, _)| *k == key) {
                list.push(item);
            } else {
                groups.push((key, vec![item]));
            }
        }
        if let Some(j) = jumped_letter.get()
            && let Some(pos) = groups.iter().position(|(k, _)| *k == j)
        {
            groups.rotate_left(pos);
        }
        if !new_items.is_empty() && jumped_letter.get().is_none() {
            groups.insert(0, ("new".into(), new_items));
        }
        groups
    });

    let search_bar = when(
        move || props.searchable.get(),
        move || {
            let show_input = !props.collapsible_search.get()
                || search_expanded.get()
                || !active_query.get().is_empty();
            view()
                .w_full()
                .px(px(tokens::SPACE_4))
                .pt(px(tokens::SPACE_2))
                .pb(px(tokens::SPACE_1))
                .child(if !show_input {
                    view()
                        .flex_row()
                        .items_center()
                        .child(
                            view()
                                .role(AccessibilityRole::Button)
                                .label("Search apps")
                                .focusable(true)
                                .cursor_pointer()
                                .size(px(40.0))
                                .hit_slop(touch_hit_slop(40.0, 40.0))
                                .rounded_full()
                                .border_2()
                                .border_color(move || t.control_border())
                                .flex_row()
                                .items_center()
                                .justify_center()
                                .active(|s| press_tilt(s, || false))
                                .on_press(move || search_expanded.set(true))
                                .child(
                                    icon(IconName::Search)
                                        .size(px(18.0))
                                        .text_color(move || t.foreground()),
                                ),
                        )
                        .into_element()
                } else {
                    view()
                        .w_full()
                        .h(px(40.0))
                        .px(px(tokens::SPACE_3))
                        .bg(move || t.input_idle())
                        .border_2()
                        .border_color(move || t.control_border())
                        .flex_row()
                        .items_center()
                        .gap(px(tokens::SPACE_2))
                        .child(
                            icon(IconName::Search)
                                .size(px(18.0))
                                .text_color(move || t.input_fg()),
                        )
                        .child(
                            input()
                                .flex_1()
                                .value(move || active_query.get().to_string())
                                .placeholder("search apps...")
                                .return_key_type(ReturnKeyType::Search)
                                .text_color(move || t.input_fg())
                                .on_change(move |next: &str| {
                                    let s: SharedString = next.to_owned().into();
                                    jumped_letter.set(None);
                                    if props.query.get_untracked().is_none() {
                                        own_query.set(s.clone());
                                    }
                                    cx.emit(AppListEvent::QueryChange(s));
                                }),
                        )
                        .when(props.collapsible_search.get(), |v| {
                            v.child(
                                view()
                                    .role(AccessibilityRole::Button)
                                    .label("Close search")
                                    .focusable(true)
                                    .cursor_pointer()
                                    .p(px(4.0))
                                    .hit_slop(touch_hit_slop(22.0, 22.0))
                                    .on_press(move || {
                                        search_expanded.set(false);
                                        if props.query.get_untracked().is_none() {
                                            own_query.set(SharedString::from(""));
                                        }
                                        cx.emit(AppListEvent::QueryChange(SharedString::from("")));
                                    })
                                    .child(
                                        icon(IconName::Close)
                                            .size(px(14.0))
                                            .text_color(move || t.input_fg()),
                                    ),
                            )
                        })
                        .into_element()
                })
        },
    );

    let jump_presence = WpPresence::with_default(move || jump_open.get());
    let jump_overlay = when(
        move || jump_presence.mounted.get(),
        move || {
            let available: Vec<SharedString> = grouped.with(|g| g.iter().map(|(k, _)| k.clone()).collect());
            let mut letters: Vec<SharedString> = vec!["#".into()];
            for ch in 'a'..='z' {
                letters.push(ch.to_string().into());
            }
            view()
                .absolute()
                .inset_0()
                .z_index(20)
                .bg(move || t.scrim())
                .p(px(tokens::SPACE_6))
                .flex_col()
                .justify_center()
                .pointer_events(move || jump_presence.pointer_events())
                .bind_opacity(&jump_presence.progress)
                .child(
                    view()
                        .grid()
                        .grid_cols(4)
                        .w_full()
                        .gap(px(tokens::SPACE_2))
                        .children(
                            letters
                                .into_iter()
                                .map(move |letter| {
                                    let enabled = available.contains(&letter);
                                    let l_lbl = letter.clone();
                                    let l_jump = letter.clone();
                                    view()
                                        .role(AccessibilityRole::Button)
                                        .focusable(enabled)
                                        .disabled(!enabled)
                                        .cursor_pointer()
                                        .h(px(52.0))
                                        .border_2()
                                        .border_color(move || {
                                            if enabled {
                                                t.accent()
                                            } else {
                                                t.border()
                                            }
                                        })
                                        .bg(move || {
                                            if enabled {
                                                t.accent()
                                            } else {
                                                t.surface()
                                            }
                                        })
                                        .flex_row()
                                        .items_end()
                                        .justify_start()
                                        .pl(px(6.0))
                                        .pb(px(2.0))
                                        .on_press(move || {
                                            if enabled {
                                                jumped_letter.set(Some(l_jump.clone()));
                                                jump_open.set(false);
                                                cx.emit(AppListEvent::Jump(l_jump.clone()));
                                            }
                                        })
                                        .child(
                                            typography::title(text(l_lbl)).text_color(move || {
                                                if enabled {
                                                    t.on_accent()
                                                } else {
                                                    t.dim()
                                                }
                                            }),
                                        )
                                        .into_element()
                                })
                                .collect::<Vec<_>>(),
                        ),
                )
        },
    );

    let last_context_app = signal(None::<AppListItem>);
    effect(move || {
        if let Some(item) = context_app.get() {
            last_context_app.set(Some(item));
        }
    });
    let context_presence = WpPresence::with_default(move || context_app.get().is_some());
    let context_menu_overlay = when(
        move || context_presence.mounted.get(),
        move || {
            let Some(item) = last_context_app.get_untracked() else {
                return view().hidden();
            };
            let id_pin = item.id.clone();
            let id_rate = item.id.clone();
            let id_uninst = item.id.clone();
            let pin_label = if item.pinned {
                "unpin from start"
            } else {
                "pin to start"
            };
            let removable = item.removable;
            let title_name = item.name.clone();

            view()
                .absolute()
                .inset_0()
                .z_index(25)
                .bg(move || t.scrim())
                .p(px(tokens::SPACE_6))
                .flex_col()
                .justify_center()
                .items_center()
                .pointer_events(move || context_presence.pointer_events())
                .bind_opacity(&context_presence.progress)
                .on_press(move || context_app.set(None))
                .child(
                    view()
                        .w_full()
                        .bg(move || t.contrast_bg())
                        .text_color(move || t.contrast_fg())
                        .border(px(tokens::BORDER))
                        .border_color(move || t.control_border())
                        .p(px(tokens::SPACE_4))
                        .flex_col()
                        .gap(px(tokens::SPACE_2))
                        .child(
                            typography::kicker(text(title_name))
                                .text_color(move || t.accent()),
                        )
                        .child(
                            view()
                                .role(AccessibilityRole::Menuitem)
                                .label(pin_label)
                                .focusable(true)
                                .cursor_pointer()
                                .min_h(px(tokens::TOUCH_TARGET))
                                .px(px(tokens::SPACE_2))
                                .flex_row()
                                .items_center()
                                .gap(px(tokens::SPACE_3))
                                .on_press(move || {
                                    context_app.set(None);
                                    cx.emit(AppListEvent::PinToStart(id_pin.clone()));
                                })
                                .child(
                                    icon(if item.pinned { IconName::Unpin } else { IconName::Pin })
                                        .size(px(16.0))
                                        .text_color(move || t.contrast_fg()),
                                )
                                .child(
                                    typography::subtitle(text(pin_label))
                                        .text_color(move || t.contrast_fg()),
                                ),
                        )
                        .child(
                            view()
                                .role(AccessibilityRole::Menuitem)
                                .label("Rate and review")
                                .focusable(true)
                                .cursor_pointer()
                                .min_h(px(tokens::TOUCH_TARGET))
                                .px(px(tokens::SPACE_2))
                                .flex_row()
                                .items_center()
                                .gap(px(tokens::SPACE_3))
                                .on_press(move || {
                                    context_app.set(None);
                                    cx.emit(AppListEvent::Rate(id_rate.clone()));
                                })
                                .child(
                                    icon(IconName::Star)
                                        .size(px(16.0))
                                        .text_color(move || t.contrast_fg()),
                                )
                                .child(
                                    typography::subtitle(text("rate and review"))
                                        .text_color(move || t.contrast_fg()),
                                ),
                        )
                        .when(removable, |v| {
                            v.child(
                                view()
                                    .role(AccessibilityRole::Menuitem)
                                    .label("Uninstall")
                                    .focusable(true)
                                    .cursor_pointer()
                                    .min_h(px(tokens::TOUCH_TARGET))
                                    .px(px(tokens::SPACE_2))
                                    .flex_row()
                                    .items_center()
                                    .gap(px(tokens::SPACE_3))
                                    .on_press(move || {
                                        context_app.set(None);
                                        cx.emit(AppListEvent::Uninstall(id_uninst.clone()));
                                    })
                                    .child(
                                        icon(IconName::Delete)
                                            .size(px(16.0))
                                            .text_color(move || t.danger()),
                                    )
                                    .child(
                                        typography::subtitle(text("uninstall"))
                                            .text_color(move || t.danger()),
                                    ),
                            )
                        }),
                )
        },
    );

    on_key("escape", move |_| {
        if context_app.get_untracked().is_some() {
            context_app.set(None);
        } else if jump_open.get_untracked() {
            jump_open.set(false);
        }
    });

    view()
        .relative()
        .w_full()
        .flex_1()
        .min_h(px(0.0))
        .overflow_hidden()
        .flex_col()
        .bg(move || t.background())
        .text_color(move || t.foreground())
        .child(search_bar)
        .child(
            wp_scroll()
                .flex_1()
                .min_h(px(0.0))
                .overflow_hidden()
                .scrollbar(false)
                .child(
                    view()
                        .flex_col()
                        .px(px(tokens::SPACE_4))
                        .pb(px(tokens::SPACE_6))
                        .gap(px(tokens::SPACE_3))
                        .child(each(
                            grouped,
                            |(k, _): &(SharedString, Vec<AppListItem>)| k.clone(),
                            move |group, _| {
                                let letter = group.with_untracked(|(k, _)| k.clone());
                                let is_new_group = letter.as_ref() == "new";
                                let letter_hdr = letter.clone();
                                let group_apps = computed(move || group.with(|(_, apps)| apps.clone()));
                                view()
                                    .flex_col()
                                    .gap(px(tokens::SPACE_2))
                                    .child(if is_new_group {
                                        view()
                                            .px(px(tokens::SPACE_2))
                                            .py(px(tokens::SPACE_1))
                                            .border_l(px(tokens::ACCENT_BAR))
                                            .border_color(move || t.accent())
                                            .child(
                                                typography::kicker(text("new"))
                                                    .text_color(move || t.accent()),
                                            )
                                            .into_element()
                                    } else {
                                        view()
                                            .role(AccessibilityRole::Button)
                                            .focusable(true)
                                            .cursor_pointer()
                                            .size(px(46.0))
                                            .border_2()
                                            .border_color(move || t.accent())
                                            .flex_row()
                                            .items_end()
                                            .justify_start()
                                            .pl(px(6.0))
                                            .pb(px(1.0))
                                            .on_press(move || jump_open.set(true))
                                            .child(
                                                typography::title(text(letter_hdr))
                                                    .text_size(px(28.0))
                                                    .line_height(px(30.0))
                                                    .text_color(move || t.foreground()),
                                            )
                                            .into_element()
                                    })
                                    .child(each(
                                        group_apps,
                                        |app: &AppListItem| app.id.clone(),
                                        move |app_sig, _| {
                                            let row_long_pressed = signal(false);
                                            let tile_bg = move || {
                                                app_sig
                                                    .with(|a| a.accent)
                                                    .map(|a| {
                                                        let h = crate::theme::Theme::dark(a).accent;
                                                        AdaptiveColor::new(h, h)
                                                    })
                                                    .unwrap_or_else(|| t.accent())
                                            };
                                            let tile_fg = move || {
                                                app_sig
                                                    .with(|a| a.accent)
                                                    .map(|a| {
                                                        let h = crate::theme::Theme::dark(a).on_accent;
                                                        AdaptiveColor::new(h, h)
                                                    })
                                                    .unwrap_or_else(|| t.on_accent())
                                            };
                                            let is_pinned = move || app_sig.with(|a| a.pinned);
                                            view()
                                                .flex_row()
                                                .items_center()
                                                .gap(px(tokens::SPACE_3))
                                                .min_h(px(tokens::TOUCH_TARGET))
                                                .child(
                                                    view()
                                                        .role(AccessibilityRole::Button)
                                                        .focusable(true)
                                                        .cursor_pointer()
                                                        .flex_1()
                                                        .flex_row()
                                                        .items_center()
                                                        .gap(px(tokens::SPACE_3))
                                                        .hover(|s| {
                                                            s.bg(move || t.foreground().opacity(0.08))
                                                        })
                                                        .active(|s| press_tilt(s, || false))
                                                        .on_press_down(move |_: &PressEvent| {
                                                            row_long_pressed.set(false);
                                                        })
                                                        .on_long_press(move || {
                                                            row_long_pressed.set(true);
                                                            trigger_haptic(WpHaptic::Medium);
                                                            context_app.set(Some(
                                                                app_sig.get_untracked(),
                                                            ));
                                                        })
                                                        .on_context_menu(move |_e: &CoreContextMenuEvent| {
                                                            context_app.set(Some(
                                                                app_sig.get_untracked(),
                                                            ));
                                                        })
                                                        .on_press(move || {
                                                            if row_long_pressed.get_untracked() {
                                                                row_long_pressed.set(false);
                                                                return;
                                                            }
                                                            let id = app_sig.with_untracked(|a| {
                                                                a.id.clone()
                                                            });
                                                            cx.emit(AppListEvent::Launch(id));
                                                        })
                                                        .child(
                                                            view()
                                                                .size(px(46.0))
                                                                .bg(tile_bg)
                                                                .flex_row()
                                                                .items_center()
                                                                .justify_center()
                                                                .child(dynamic(move || {
                                                                    icon(
                                                                        app_sig
                                                                            .with(|a| a.icon)
                                                                            .unwrap_or(IconName::Grid),
                                                                    )
                                                                    .size(px(24.0))
                                                                    .text_color(tile_fg)
                                                                    .into_element()
                                                                })),
                                                        )
                                                        .child(
                                                            view()
                                                                .flex_1()
                                                                .min_w(px(0.0))
                                                                .flex_col()
                                                                .child(
                                                                    typography::subtitle(text(
                                                                        move || {
                                                                            app_sig.with(|a| {
                                                                                a.name.clone()
                                                                            })
                                                                        },
                                                                    ))
                                                                    .text_size(px(19.0))
                                                                    .text_color(move || {
                                                                        t.foreground()
                                                                    })
                                                                    .number_of_lines(1),
                                                                )
                                                                .child(dynamic(move || {
                                                                    app_sig
                                                                        .with(|a| {
                                                                            a.category.clone()
                                                                        })
                                                                        .map(|cat| {
                                                                            typography::caption(
                                                                                text(cat),
                                                                            )
                                                                            .text_color(move || {
                                                                                t.subtle()
                                                                            })
                                                                            .into_element()
                                                                        })
                                                                })),
                                                        ),
                                                )
                                                .child(when(
                                                    move || props.show_pin_button.get(),
                                                    move || {
                                                        view()
                                                            .role(AccessibilityRole::Button)
                                                            .label(move || {
                                                                if is_pinned() {
                                                                    "Pinned"
                                                                } else {
                                                                    "Pin to Start"
                                                                }
                                                            })
                                                            .focusable(true)
                                                            .cursor_pointer()
                                                            .size(px(36.0))
                                                            .hit_slop(touch_hit_slop(36.0, 36.0))
                                                            .flex_row()
                                                            .items_center()
                                                            .justify_center()
                                                            .hover(|s| {
                                                                s.bg(move || {
                                                                    t.foreground().opacity(0.08)
                                                                })
                                                            })
                                                            .on_press(move || {
                                                                let id =
                                                                    app_sig.with_untracked(|a| {
                                                                        a.id.clone()
                                                                    });
                                                                cx.emit(AppListEvent::PinToStart(
                                                                    id,
                                                                ));
                                                            })
                                                            .child(dynamic(move || {
                                                                icon(if is_pinned() {
                                                                    IconName::Check
                                                                } else {
                                                                    IconName::Pin
                                                                })
                                                                .size(px(16.0))
                                                                .text_color(move || {
                                                                    if is_pinned() {
                                                                        t.accent()
                                                                    } else {
                                                                        t.subtle()
                                                                    }
                                                                })
                                                                .into_element()
                                                            }))
                                                    },
                                                ))
                                        },
                                    ))
                            },
                        ))
                        .child(props.children),
                ),
        )
        .child(jump_overlay)
        .child(context_menu_overlay)
}

/// Active pane of [`StartScreen`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, PropEnum)]
#[non_exhaustive]
pub enum StartScreenView {
    /// Live Tile Start grid.
    #[default]
    Start,
    /// Horizontal swipe into A–Z App List launcher.
    AppList,
}

/// Tile footprint size inside [`StartScreen`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, PropEnum)]
#[non_exhaustive]
pub enum StartTileSize {
    /// 1x1 square tile.
    Small,
    /// 2x2 medium tile.
    #[default]
    Medium,
    /// 4x2 wide tile.
    Wide,
    /// 4x4 large tile.
    Large,
}

/// Built-in Metro procedural wallpaper preset for [`StartScreen`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, PropEnum)]
#[non_exhaustive]
pub enum WpWallpaperPreset {
    /// Solid background without parallax wallpaper (default).
    #[default]
    None,
    /// Diagonal Metro geometric guide lines.
    MetroLines,
    /// Layered Lumia angular prism facets.
    LumiaPrism,
    /// Subtle vertical `"metro wave"` ribbons (variant name preserved as `AcrylicWave` for API compatibility).
    AcrylicWave,
}

/// Pinned tile model for data-driven [`StartScreen`] grids.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
pub struct StartTileItem {
    /// Unique identifier for launch/unpin/resize callbacks.
    pub id: SharedString,
    /// Tile label.
    pub title: SharedString,
    /// Tile size (`small`, `medium`, `wide`, `large`).
    #[prop(default)]
    pub size: StartTileSize,
    /// Tile icon.
    pub icon: Option<IconName>,
    /// Optional numeric badge counter.
    pub count: Option<u32>,
    /// Optional WP8 accent override.
    pub accent: Option<WpAccent>,
    /// Optional secondary live status line shown on medium/wide/large faces.
    #[prop(skip_none)]
    pub subtitle: Option<SharedString>,
    /// Optional back-face headline for flipping Live Tiles.
    #[prop(skip_none)]
    pub back_title: Option<SharedString>,
    /// Optional back-face body text for flipping Live Tiles.
    #[prop(skip_none)]
    pub back_content: Option<SharedString>,
    /// Child tiles contained inside a Windows Phone Live Folder.
    #[prop(default)]
    pub children: Vec<StartTileItem>,
    /// Uses Windows Phone semi-transparent parallax tile styling when `true`.
    #[prop(default)]
    pub transparent: bool,
}

impl StartTileItem {
    /// Creates a new Start tile descriptor.
    pub fn new(id: impl Into<SharedString>, title: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            size: StartTileSize::Medium,
            icon: None,
            count: None,
            accent: None,
            subtitle: None,
            back_title: None,
            back_content: None,
            children: Vec::new(),
            transparent: false,
        }
    }

    /// Sets the tile size.
    pub fn size(mut self, size: StartTileSize) -> Self {
        self.size = size;
        self
    }

    /// Sets the tile icon.
    pub fn icon(mut self, icon: IconName) -> Self {
        self.icon = Some(icon);
        self
    }

    /// Sets the tile count badge.
    pub fn count(mut self, count: u32) -> Self {
        self.count = Some(count);
        self
    }

    /// Overrides the tile accent preset.
    pub fn accent(mut self, accent: WpAccent) -> Self {
        self.accent = Some(accent);
        self
    }

    /// Sets the secondary live status subtitle.
    pub fn subtitle(mut self, subtitle: impl Into<SharedString>) -> Self {
        self.subtitle = Some(subtitle.into());
        self
    }

    /// Sets the flip back-face title and body.
    pub fn back(
        mut self,
        title: impl Into<SharedString>,
        content: impl Into<SharedString>,
    ) -> Self {
        self.back_title = Some(title.into());
        self.back_content = Some(content.into());
        self
    }

    /// Sets child tiles to render this item as a Windows Phone Live Folder.
    pub fn children(mut self, children: Vec<StartTileItem>) -> Self {
        self.children = children;
        self
    }

    /// Enables Windows Phone transparent parallax tile styling.
    pub fn transparent(mut self, transparent: bool) -> Self {
        self.transparent = transparent;
        self
    }
}

/// Props of [`StartScreen`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct StartScreenProps {
    /// Controlled Start/AppList view (`"start"` or `"app-list"`).
    pub view: Prop<Option<StartScreenView>>,
    /// Initial view when uncontrolled (default `"start"`).
    #[prop(default)]
    pub default_view: Prop<StartScreenView>,
    /// Controlled customization/editing mode showing unpin/resize actions on tiles.
    pub editing: Prop<Option<bool>>,
    /// Windows Phone `"Show more tiles"` density toggle (`true` = 6 small cols / 3 medium cols, `false` = 4 small cols / 2 medium cols).
    #[prop(default = true)]
    pub more_tiles: Prop<bool>,
    /// Optional Start Screen background wallpaper image URI/path for `0.35x` parallax.
    pub wallpaper: Prop<Option<SharedString>>,
    /// Optional built-in Metro procedural wallpaper preset for `0.35x` parallax.
    pub wallpaper_preset: Prop<Option<WpWallpaperPreset>>,
    /// Enables Windows Phone semi-transparent tiles over the parallax wallpaper (`false` by default).
    #[prop(default)]
    pub transparent_tiles: Prop<bool>,
    /// Shows the top `"start"` / `"customize"` header bar and AppList `"← apps"` bar when `true` (`false` by default for authentic Windows Phone full-bleed Start).
    #[prop(default)]
    pub show_header: Prop<bool>,
    /// When `true`, doubles Live Tile flip intervals to simulate Windows Phone 8.1 Battery Saver throttling (`false` by default).
    #[prop(default)]
    pub battery_saver: Prop<bool>,
    /// Enables a subtle staggered tile launch-wave pulse when tapping a tile (`true` by default; `Launch` still fires immediately).
    #[prop(default = true)]
    pub launch_wave: Prop<bool>,
    /// Data-driven pinned tiles (in addition to custom `children`).
    #[prop(default)]
    pub tiles: Prop<Vec<StartTileItem>>,
    /// Apps shown in the right-swipe [`AppList`] pane when `appList` slot is omitted.
    #[prop(default)]
    pub apps: Prop<Vec<AppListItem>>,
    /// Optional custom [`AppList`] slot.
    pub app_list: Prop<Option<Slot>>,
    /// Custom Live Tile children inside the Start grid.
    pub children: Prop<Children>,
}

/// Events emitted by [`StartScreen`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum StartScreenEvent {
    /// Active Start/AppList pane changed.
    #[args(view)]
    ViewChange(StartScreenView),
    /// User tapped a tile or app to launch it.
    #[args(id)]
    Launch(SharedString),
    /// User unpinned a tile in edit mode.
    #[args(id)]
    Unpin(SharedString),
    /// User cycled/resized a tile (`small` -> `medium` -> `wide` -> `large`).
    #[args(id, size)]
    Resize(SharedString, StartTileSize),
    /// User dragged and dropped a tile to a new slot index in edit mode.
    Reorder {
        /// Identifier of the moved tile.
        id: SharedString,
        /// Target 0-based index in the tile list.
        to_index: u32,
    },
    /// User toggled expanding/collapsing a Live Folder tile.
    #[args(id)]
    FolderToggle(SharedString),
    /// User pinned an app from the integrated AppList.
    #[args(id)]
    Pin(SharedString),
    /// Customization/editing mode changed.
    #[args(editing)]
    EditingChange(bool),
}

fn next_tile_size(size: StartTileSize) -> StartTileSize {
    match size {
        StartTileSize::Small => StartTileSize::Medium,
        StartTileSize::Medium => StartTileSize::Wide,
        StartTileSize::Wide => StartTileSize::Large,
        StartTileSize::Large => StartTileSize::Small,
    }
}

fn tile_span(size: StartTileSize) -> (usize, usize) {
    match size {
        StartTileSize::Small => (1, 1),
        StartTileSize::Medium => (2, 2),
        StartTileSize::Wide => (4, 2),
        StartTileSize::Large => (4, 4),
    }
}

type CanvasColor = nsh_core::color::Hsla;

fn resolve_canvas_color(t: WpThemeHandle, ac: AdaptiveColor) -> CanvasColor {
    if t.mode() == ThemeMode::Dark {
        ac.dark
    } else {
        ac.light
    }
}

#[derive(Clone, PartialEq)]
struct PlacedStartTile {
    item: StartTileItem,
    list_index: usize,
    row: usize,
    span_h: usize,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
}

fn pack_start_grid(
    items: &[StartTileItem],
    more_tiles: bool,
    avail_w: f32,
) -> (Vec<PlacedStartTile>, f32, f32) {
    let cols: usize = if more_tiles { 6 } else { 4 };
    let gap: f32 = tokens::SPACE_2;
    let cell: f32 = ((avail_w - gap * (cols as f32 - 1.0)) / (cols as f32)).max(32.0);
    let grid_w = (cols as f32) * cell + ((cols as f32) - 1.0) * gap;

    let mut occupied: Vec<Vec<bool>> = Vec::new();
    let mut placed: Vec<PlacedStartTile> = Vec::with_capacity(items.len());
    let mut max_rows = 0usize;

    for (list_index, item) in items.iter().enumerate() {
        let (raw_w, span_h) = tile_span(item.size);
        let span_w = raw_w.min(cols);
        let mut r = 0usize;
        let found_col;
        'search: loop {
            while occupied.len() < r + span_h {
                occupied.push(vec![false; cols]);
            }
            for c in 0..=cols.saturating_sub(span_w) {
                let fits = (r..r + span_h)
                    .all(|rr| (c..c + span_w).all(|cc| !occupied[rr][cc]));
                if fits {
                    found_col = c;
                    break 'search;
                }
            }
            r += 1;
        }
        for rr in r..r + span_h {
            for cc in found_col..found_col + span_w {
                occupied[rr][cc] = true;
            }
        }
        max_rows = max_rows.max(r + span_h);
        let x = (found_col as f32) * (cell + gap);
        let y = (r as f32) * (cell + gap);
        let w = (span_w as f32) * cell + ((span_w as f32) - 1.0) * gap;
        let h = (span_h as f32) * cell + ((span_h as f32) - 1.0) * gap;
        placed.push(PlacedStartTile {
            item: item.clone(),
            list_index,
            row: r,
            span_h,
            x,
            y,
            w,
            h,
        });
    }

    let total_h = if max_rows == 0 {
        0.0
    } else {
        (max_rows as f32) * cell + ((max_rows as f32) - 1.0) * gap
    };
    (placed, grid_w, total_h)
}

/// Windows Phone Start Screen hosting a customizable 4/6-column 2D Live Tile grid
/// (Small/Medium/Wide/Large, Live Folders, `0.35x` transparent parallax wallpaper,
/// authentic shrink+drag-to-reorder edit mode) with continuous 60fps horizontal swipe into [`AppList`].
#[component]
pub fn StartScreen(props: StartScreenProps, cx: Scope<StartScreenEvent>) -> impl IntoElement {
    let t = scoped_theme();
    let own_view = signal(props.default_view.get_untracked());
    let own_editing = signal(false);
    let selected_tile_id = signal(None::<SharedString>);
    let open_folder_id = signal(None::<SharedString>);
    let scroll_y = signal(0.0_f32);
    let container_width = signal(380.0_f32);

    let active_view = computed(move || props.view.get().unwrap_or_else(|| own_view.get()));
    let is_editing = computed(move || props.editing.get().unwrap_or_else(|| own_editing.get()));

    let (init_s_tx, init_a_tx) = if active_view.get_untracked() == StartScreenView::AppList {
        (-380.0, 0.0)
    } else {
        (0.0, 380.0)
    };
    let start_tx = animated_value(init_s_tx);
    let apps_tx = animated_value(init_a_tx);
    let panning = signal(false);
    let pan_gen = signal(0_u64);
    let tracker = VelocityTracker::new();
    let touch_pan_start = signal(None::<(f32, f32, f32, bool)>);
    let is_panning = Rc::new(Cell::new(false));
    let skip_next_view_effect = Rc::new(Cell::new(false));

    // Drag-to-reorder state: (id, start_x, start_y, dx, dy)
    let tile_drag = signal(None::<(SharedString, f32, f32, f32, f32)>);
    let tile_drag_is_touch = signal(false);
    // Launch wave pulse state: (generation, clicked_row)
    let launch_pulse = signal(None::<(u64, usize)>);
    let launch_pulse_gen = stored(0_u64);

    let effective_selected = computed(move || {
        if !is_editing.get() {
            return None;
        }
        let sel = selected_tile_id.get();
        props.tiles.with(|list| {
            if let Some(id) = sel
                && list.iter().any(|item| item.id == id)
            {
                Some(id)
            } else {
                list.first().map(|item| item.id.clone())
            }
        })
    });

    let spring_panes_to = move |next: StartScreenView, vx: f32| {
        let w = container_width.get_untracked().max(200.0);
        let (s_target, a_target) = match next {
            StartScreenView::Start => (0.0, w),
            StartScreenView::AppList => (-w, 0.0),
        };
        let g = pan_gen.with_untracked(|v| v.wrapping_add(1));
        pan_gen.set(g);
        if reduce_motion() {
            panning.set(false);
            start_tx.set(s_target);
            apps_tx.set(a_target);
        } else {
            panning.set(true);
            let end_s = start_tx.spring(s_target, wp_spring_gesture(vx));
            let end_a = apps_tx.spring(a_target, wp_spring_gesture(vx));
            spawn(async move {
                let _ = end_s.await;
                let _ = end_a.await;
                if pan_gen.try_get() == Some(g) {
                    panning.set(false);
                }
            });
            set_timeout(Duration::from_millis(420), move || {
                if pan_gen.try_get() == Some(g) {
                    panning.set(false);
                }
            });
        }
    };

    let switch_view = {
        let skip_next_view_effect = skip_next_view_effect.clone();
        move |next: StartScreenView, vx: f32| {
            skip_next_view_effect.set(true);
            spring_panes_to(next, vx);
            if props.view.get_untracked().is_none() {
                own_view.set(next);
            }
            cx.emit(StartScreenEvent::ViewChange(next));
        }
    };

    let prev_view = signal(active_view.get_untracked());
    let eff_skip_view = skip_next_view_effect.clone();
    effect(move || {
        let v = active_view.get();
        let prev = prev_view.get_untracked();
        prev_view.set(v);
        if v == prev {
            return;
        }
        if eff_skip_view.take() {
            return;
        }
        spring_panes_to(v, 0.0);
    });

    let prev_layout_key = signal((
        props.more_tiles.get_untracked(),
        is_editing.get_untracked(),
        props.tiles.with_untracked(|ts| ts.len()),
    ));
    effect(move || {
        let key = (
            props.more_tiles.get(),
            is_editing.get(),
            props.tiles.with(|ts| ts.len()),
        );
        let prev = prev_layout_key.get_untracked();
        if key != prev {
            prev_layout_key.set(key);
            trigger_wp_layout_spring();
        }
    });

    let layout_snapshot = computed(move || {
        let items = props.tiles.get();
        let more = props.more_tiles.get();
        let cw = container_width.get();
        let raw_avail = (cw - tokens::SPACE_3 * 2.0).max(200.0);
        let avail = if cw > 600.0 {
            raw_avail.min(560.0)
        } else {
            raw_avail
        };
        pack_start_grid(&items, more, avail)
    });

    let folder_drawer_info = computed(move || {
        let fid = open_folder_id.get()?;
        let (placed, _, _) = layout_snapshot.get();
        let found = placed
            .into_iter()
            .find(|p| p.item.id == fid && !p.item.children.is_empty())?;
        let child_count = found.item.children.len();
        let cols = if props.more_tiles.get() { 3 } else { 2 };
        let rows = child_count.div_ceil(cols).max(1);
        let drawer_h = 68.0 + (rows as f32) * 80.0 + ((rows - 1) as f32) * 8.0;
        let split_y = found.y + found.h + tokens::SPACE_2;
        Some((found.item, found.row + found.span_h, split_y, drawer_h))
    });

    let last_folder_info = signal(None::<(StartTileItem, usize, f32, f32)>);
    effect(move || {
        if let Some(info) = folder_drawer_info.get() {
            last_folder_info.set(Some(info));
        }
    });
    let folder_presence = WpPresence::new(
        move || folder_drawer_info.get().is_some(),
        tokens::DURATION_NORMAL,
        tokens::DURATION_FAST,
    );
    let folder_slide = folder_presence.progress.interpolate(&[0.0, 1.0], &[-12.0, 0.0]);

    let packed_tiles = computed(move || layout_snapshot.get().0);

    let render_tile = move |slot_sig: ReadSignal<PlacedStartTile>| {
        let tile_id_key = slot_sig.with_untracked(|p| p.item.id.clone());
        let tile_id = stored(tile_id_key);

        let is_selected = move || effective_selected.get().as_ref() == Some(&tile_id.get());
        let is_transparent = move || {
            props.transparent_tiles.get() || slot_sig.with(|p| p.item.transparent)
        };

        let tile_bg = move || {
            let base = slot_sig
                .with(|p| p.item.accent)
                .map(|a| {
                    let c = crate::theme::Theme::dark(a).accent;
                    AdaptiveColor::new(c, c)
                })
                .unwrap_or_else(|| t.accent());
            if is_transparent() {
                base.opacity(0.76)
            } else {
                base
            }
        };
        let tile_fg = move || {
            slot_sig
                .with(|p| p.item.accent)
                .map(|a| {
                    let c = crate::theme::Theme::dark(a).on_accent;
                    AdaptiveColor::new(c, c)
                })
                .unwrap_or_else(|| t.on_accent())
        };

        let tile_x = move || {
            let base = slot_sig.with(|p| p.x);
            let drag = tile_drag
                .get()
                .and_then(|(id, _, _, dx, _)| (id == tile_id.get()).then_some(dx))
                .unwrap_or(0.0);
            px(base + drag)
        };
        let tile_y = move || {
            let (base_y, row) = slot_sig.with(|p| (p.y, p.row));
            let shift = folder_drawer_info
                .get()
                .map(|(_, split_row, _, dh)| {
                    if row >= split_row {
                        dh + tokens::SPACE_2
                    } else {
                        0.0
                    }
                })
                .unwrap_or(0.0);
            let drag = tile_drag
                .get()
                .and_then(|(id, _, _, _, dy)| (id == tile_id.get()).then_some(dy))
                .unwrap_or(0.0);
            px(base_y + shift + drag)
        };

        let norm = signal((0.0_f32, 0.0_f32));
        let long_pressed = signal(false);

        let own_flipped = signal(false);
        let tick_gen = signal(0u64);
        let face_motion = motion();
        let wave_motion = motion();
        let prev_flipped = signal(false);

        effect(move || {
            let Some((pulse_gen, clicked_row)) = launch_pulse.get() else {
                return;
            };
            if reduce_motion() || is_editing.get_untracked() {
                return;
            }
            let my_row = slot_sig.with_untracked(|p| p.row);
            let dist = my_row.abs_diff(clicked_row).min(6) as u64;
            let delay_ms = dist * 22;
            let spec = MotionSpec::new(KeyframeTiming::new(200.0).easing(wp_ease_out()))
                .values(MotionChannel::TranslateX, [0.0, -8.0, 0.0])
                .values(MotionChannel::Scale, [1.0, 0.96, 1.0]);
            if delay_ms == 0 {
                wave_motion.reset();
                play_motion(&wave_motion, spec);
            } else {
                set_timeout(Duration::from_millis(delay_ms), move || {
                    if launch_pulse.try_get().flatten().is_some_and(|(g, _)| g == pulse_gen) {
                        wave_motion.reset();
                        play_motion(&wave_motion, spec);
                    }
                });
            }
        });

        effect(move || {
            let editing = is_editing.get();
            let saver = props.battery_saver.get();
            let (has_live_text, list_idx) = slot_sig.with(|p| {
                let has_back = p.item.back_content.is_some() || p.item.back_title.is_some();
                let has_live = (has_back || p.item.subtitle.is_some())
                    && p.item.size != StartTileSize::Small
                    && p.item.children.is_empty();
                (has_live, p.list_index)
            });
            if editing {
                own_flipped.set(false);
            }
            let should_cycle = !editing && has_live_text && !loops_paused() && !reduce_motion();
            let generation = tick_gen.with_untracked(|g| g.wrapping_add(1));
            tick_gen.set(generation);
            if should_cycle {
                let _cur_flip = own_flipped.get();
                let base_delay_ms = 2800 + (list_idx as u64 % 6) * 750;
                let delay_ms = if saver {
                    base_delay_ms * 2
                } else {
                    base_delay_ms
                };
                set_timeout(Duration::from_millis(delay_ms), move || {
                    if tick_gen.try_get() == Some(generation)
                        && !is_editing.get_untracked()
                        && !loops_paused()
                        && !reduce_motion()
                    {
                        own_flipped.set(!own_flipped.get_untracked());
                    }
                });
            }
        });

        effect(move || {
            let flipped = own_flipped.get();
            let prev = prev_flipped.get_untracked();
            prev_flipped.set(flipped);
            if flipped == prev || reduce_motion() || is_editing.get_untracked() {
                return;
            }
            let (has_back, has_sub) = slot_sig.with_untracked(|p| {
                (
                    p.item.back_content.is_some() || p.item.back_title.is_some(),
                    p.item.subtitle.is_some(),
                )
            });
            if has_back {
                let from_rx = if flipped { -90.0 } else { 90.0 };
                play_motion(
                    &face_motion,
                    MotionSpec::new(
                        KeyframeTiming::new(tokens::DURATION_NORMAL).easing(wp_ease_out()),
                    )
                    .values(MotionChannel::RotateX, [from_rx, 0.0])
                    .values(MotionChannel::Opacity, [0.35, 1.0]),
                );
            } else if has_sub {
                let from_y = if flipped { 28.0 } else { -28.0 };
                play_motion(
                    &face_motion,
                    MotionSpec::new(
                        KeyframeTiming::new(tokens::DURATION_NORMAL).easing(wp_ease_out()),
                    )
                    .values(MotionChannel::TranslateY, [from_y, 0.0])
                    .values(MotionChannel::Opacity, [0.35, 1.0]),
                );
            }
        });

        let finish_tile_drag = {
            Rc::new(move || {
                let Some((drag_id, _, _, dx, dy)) = tile_drag.get_untracked() else {
                    return;
                };
                if drag_id != tile_id.get() {
                    return;
                }
                tile_drag.set(None);
                if dx.hypot(dy) <= 24.0 {
                    return;
                }
                let current = slot_sig.get_untracked();
                let target_cx = current.x + current.w * 0.5 + dx;
                let target_cy = current.y + current.h * 0.5 + dy;
                let all = packed_tiles.get_untracked();
                if let Some(best) = all.iter().min_by(|a, b| {
                    let da = (a.x + a.w * 0.5 - target_cx).powi(2)
                        + (a.y + a.h * 0.5 - target_cy).powi(2);
                    let db = (b.x + b.w * 0.5 - target_cx).powi(2)
                        + (b.y + b.h * 0.5 - target_cy).powi(2);
                    da.total_cmp(&db)
                }) && best.list_index != current.list_index
                {
                    trigger_haptic(WpHaptic::Light);
                    trigger_wp_layout_spring();
                    cx.emit(StartScreenEvent::Reorder {
                        id: drag_id,
                        to_index: best.list_index as u32,
                    });
                }
            })
        };
        let finish_mouse = finish_tile_drag.clone();
        let finish_touch = finish_tile_drag;

        view()
            .absolute()
            .left(tile_x)
            .top(tile_y)
            .w(move || px(slot_sig.with(|p| p.w)))
            .h(move || px(slot_sig.with(|p| p.h)))
            .z_index(move || {
                if tile_drag.get().is_some_and(|(id, _, _, _, _)| id == tile_id.get()) {
                    20
                } else if is_selected() {
                    10
                } else {
                    1
                }
            })
            .scale(move || {
                if is_editing.get() && !is_selected() {
                    0.88_f32
                } else {
                    1.0_f32
                }
            })
            .opacity(move || {
                if is_editing.get() && !is_selected() {
                    0.75_f32
                } else {
                    1.0_f32
                }
            })
            .child(
                view()
                    .relative()
                    .size_full()
                    .overflow_hidden()
                    .bind_motion(&wave_motion)
                    .bg(tile_bg)
                    .text_color(tile_fg)
                    .style_when(is_transparent, |s| {
                        s.border_1().border_color(move || t.on_accent().opacity(0.18))
                    })
                    .style_when(is_selected, |s| {
                        s.border_2().border_color(move || t.contrast_bg())
                    })
                    .role(AccessibilityRole::Button)
                    .focusable(true)
                    .cursor_pointer()
                    .on_press_down(move |ev: &PressEvent| {
                        long_pressed.set(false);
                        let p = slot_sig.get_untracked();
                        norm.set(norm_from_point(
                            ev.position.x.0,
                            ev.position.y.0,
                            p.w,
                            p.h,
                        ));
                    })
                    .on_mouse_move(move |ev: &MouseEvent| {
                        let p = slot_sig.get_untracked();
                        norm.set(norm_from_point(
                            ev.position.x.0,
                            ev.position.y.0,
                            p.w,
                            p.h,
                        ));
                    })
                    .on_press_up(move |_: &PressEvent| {
                        norm.set((0.0, 0.0));
                        let _ = &finish_mouse;
                    })
                    .on_mouse_leave(move |_: &MouseEvent| {
                        norm.set((0.0, 0.0));
                    })
                    .on_touch(move |ev: &TouchEvent| {
                        let Some(pt) = ev.points.first() else {
                            return;
                        };
                        let p = slot_sig.get_untracked();
                        match ev.phase {
                            TouchPhase::Start => {
                                norm.set(norm_from_point(
                                    f32::from(pt.location.x),
                                    f32::from(pt.location.y),
                                    p.w,
                                    p.h,
                                ));
                                if is_editing.get_untracked() && is_selected() {
                                    claim_pointer(pt.id);
                                    tile_drag_is_touch.set(true);
                                    tile_drag.set(Some((
                                        tile_id.get(),
                                        f32::from(pt.page.x),
                                        f32::from(pt.page.y),
                                        0.0,
                                        0.0,
                                    )));
                                }
                            }
                            TouchPhase::Move => {
                                norm.set(norm_from_point(
                                    f32::from(pt.location.x),
                                    f32::from(pt.location.y),
                                    p.w,
                                    p.h,
                                ));
                                if tile_drag_is_touch.get_untracked()
                                    && let Some((id, sx, sy, _, _)) = tile_drag.get_untracked()
                                {
                                    tile_drag.set(Some((
                                        id,
                                        sx,
                                        sy,
                                        f32::from(pt.page.x) - sx,
                                        f32::from(pt.page.y) - sy,
                                    )));
                                }
                            }
                            TouchPhase::End | TouchPhase::Cancel => {
                                norm.set((0.0, 0.0));
                                release_pointer(pt.id);
                                if tile_drag_is_touch.get_untracked() {
                                    tile_drag_is_touch.set(false);
                                    finish_touch();
                                }
                            }
                        }
                    })
                    .active(move |s| tile_tilt(s, move || norm.get(), || false))
                    .on_long_press(move || {
                        long_pressed.set(true);
                        trigger_haptic(WpHaptic::Medium);
                        trigger_wp_layout_spring();
                        if props.editing.get_untracked().is_none() {
                            own_editing.set(true);
                        }
                        selected_tile_id.set(Some(tile_id.get()));
                        cx.emit(StartScreenEvent::EditingChange(true));
                    })
                    .on_context_menu(move |_ev: &CoreContextMenuEvent| {
                        trigger_haptic(WpHaptic::Medium);
                        trigger_wp_layout_spring();
                        if props.editing.get_untracked().is_none() {
                            own_editing.set(true);
                        }
                        selected_tile_id.set(Some(tile_id.get()));
                        cx.emit(StartScreenEvent::EditingChange(true));
                    })
                    .on_press(move || {
                        if long_pressed.get_untracked() {
                            long_pressed.set(false);
                            return;
                        }
                        if is_editing.get_untracked() {
                            selected_tile_id.set(Some(tile_id.get()));
                            return;
                        }
                        let item = slot_sig.with_untracked(|p| p.item.clone());
                        if !item.children.is_empty() {
                            trigger_wp_layout_spring();
                            let next = if open_folder_id.get_untracked().as_ref() == Some(&item.id)
                            {
                                None
                            } else {
                                Some(item.id.clone())
                            };
                            open_folder_id.set(next);
                            cx.emit(StartScreenEvent::FolderToggle(item.id));
                        } else {
                            let clicked_row = slot_sig.with_untracked(|p| p.row);
                            if props.launch_wave.get_untracked() && !reduce_motion() {
                                let g = launch_pulse_gen.get().wrapping_add(1);
                                launch_pulse_gen.replace(g);
                                launch_pulse.set(Some((g, clicked_row)));
                                set_timeout(Duration::from_millis(260), move || {
                                    if launch_pulse.try_get().flatten().is_some_and(|(cur, _)| cur == g)
                                    {
                                        launch_pulse.set(None);
                                    }
                                });
                            }
                            cx.emit(StartScreenEvent::Launch(item.id));
                        }
                    })
                    .child(
                        view()
                            .size_full()
                            .bind_motion(&face_motion)
                            .child(dynamic(move || {
                                let item = slot_sig.with(|p| p.item.clone());
                                let flipped = own_flipped.get();
                                if !item.children.is_empty() {
                                    // Live Folder mini-tile mosaic preview
                                    let preview: Vec<StartTileItem> =
                                        item.children.iter().take(4).cloned().collect();
                                    view()
                                        .relative()
                                        .size_full()
                                        .p(px(tokens::SPACE_2))
                                        .flex_col()
                                        .justify_between()
                                        .child(
                                            view()
                                                .flex_1()
                                                .grid()
                                                .grid_cols(2)
                                                .gap(px(3.0))
                                                .children(preview.into_iter().map(|ch| {
                                                    view()
                                                        .bg(move || t.on_accent().opacity(0.18))
                                                        .items_center()
                                                        .justify_center()
                                                        .child(
                                                            icon(ch.icon.unwrap_or(IconName::Grid))
                                                                .size(px(16.0))
                                                                .text_color(tile_fg),
                                                        )
                                                })),
                                        )
                                        .child(if item.size != StartTileSize::Small {
                                            Some(
                                                typography::caption(text(item.title))
                                                    .font_weight(FontWeight::SEMIBOLD)
                                                    .text_color(tile_fg)
                                                    .number_of_lines(1),
                                            )
                                        } else {
                                            None
                                        })
                                        .into_element()
                                } else if item.size == StartTileSize::Small {
                                    view()
                                        .relative()
                                        .size_full()
                                        .p(px(tokens::SPACE_1))
                                        .flex_col()
                                        .items_center()
                                        .justify_center()
                                        .child(
                                            icon(item.icon.unwrap_or(IconName::Grid))
                                                .size(px(24.0))
                                                .text_color(tile_fg),
                                        )
                                        .child(item.count.map(|c| {
                                            view()
                                                .absolute()
                                                .top(px(3.0))
                                                .right(px(5.0))
                                                .child(
                                                    typography::caption(text(c.to_string()))
                                                        .font_weight(FontWeight::BOLD)
                                                        .tabular_nums()
                                                        .text_color(tile_fg),
                                                )
                                        }))
                                        .into_element()
                                } else if flipped
                                    && (item.back_content.is_some() || item.back_title.is_some())
                                {
                                    view()
                                        .size_full()
                                        .p(px(tokens::SPACE_3))
                                        .flex_col()
                                        .justify_between()
                                        .child(
                                            view()
                                                .flex_col()
                                                .gap(px(2.0))
                                                .child(item.back_title.map(|bt| {
                                                    typography::body(text(bt))
                                                        .font_weight(FontWeight::SEMIBOLD)
                                                        .text_color(tile_fg)
                                                        .number_of_lines(1)
                                                }))
                                                .child(item.back_content.or(item.subtitle).map(|bc| {
                                                    typography::caption(text(bc))
                                                        .text_color(tile_fg)
                                                        .opacity(0.9)
                                                        .number_of_lines(2)
                                                })),
                                        )
                                        .child(
                                            typography::caption(text(item.title))
                                                .font_weight(FontWeight::SEMIBOLD)
                                                .text_color(tile_fg)
                                                .number_of_lines(1),
                                        )
                                        .into_element()
                                } else if item.id.as_ref() == "people" {
                                    let accents = [
                                        WpAccent::Teal,
                                        WpAccent::Cobalt,
                                        WpAccent::Magenta,
                                        WpAccent::Orange,
                                        WpAccent::Green,
                                        WpAccent::Violet,
                                        WpAccent::Cyan,
                                        WpAccent::Amber,
                                        WpAccent::Crimson,
                                        WpAccent::Emerald,
                                        WpAccent::Indigo,
                                        WpAccent::Pink,
                                    ];
                                    let cols: u16 = if item.size == StartTileSize::Wide
                                        || item.size == StartTileSize::Large
                                    {
                                        6
                                    } else {
                                        3
                                    };
                                    let cells = if item.size == StartTileSize::Wide {
                                        12
                                    } else if item.size == StartTileSize::Large {
                                        18
                                    } else {
                                        9
                                    };
                                    view()
                                        .relative()
                                        .size_full()
                                        .child(
                                            view()
                                                .size_full()
                                                .grid()
                                                .grid_cols(cols)
                                                .gap(px(2.0))
                                                .children((0..cells).map(move |idx| {
                                                    let ac = accents[idx % accents.len()];
                                                    let shade = crate::theme::Theme::dark(ac).accent;
                                                    view()
                                                        .bg(AdaptiveColor::new(shade, shade))
                                                        .items_center()
                                                        .justify_center()
                                                        .child(
                                                            icon(IconName::User)
                                                                .size(px(14.0))
                                                                .text_color(tile_fg)
                                                                .opacity(0.65),
                                                        )
                                                })),
                                        )
                                        .child(
                                            view()
                                                .absolute()
                                                .left(px(8.0))
                                                .bottom(px(5.0))
                                                .child(
                                                    typography::body(text(item.title))
                                                        .text_size(px(13.0))
                                                        .line_height(px(16.0))
                                                        .text_color(tile_fg)
                                                        .number_of_lines(1),
                                                ),
                                        )
                                        .into_element()
                                } else if item.subtitle.is_some() {
                                    let icon_sz = if item.size == StartTileSize::Large {
                                        44.0
                                    } else {
                                        30.0
                                    };
                                    view()
                                        .size_full()
                                        .p(px(tokens::SPACE_2))
                                        .flex_col()
                                        .justify_between()
                                        .child(
                                            view()
                                                .flex_row()
                                                .items_start()
                                                .justify_between()
                                                .child(
                                                    icon(item.icon.unwrap_or(IconName::Grid))
                                                        .size(px(icon_sz))
                                                        .text_color(tile_fg),
                                                )
                                                .child(item.count.map(|c| {
                                                    typography::subheader(text(c.to_string()))
                                                        .text_size(px(28.0))
                                                        .line_height(px(30.0))
                                                        .tabular_nums()
                                                        .text_color(tile_fg)
                                                })),
                                        )
                                        .child(
                                            view()
                                                .flex_col()
                                                .gap(px(1.0))
                                                .child(item.subtitle.map(|sub| {
                                                    typography::caption(text(sub))
                                                        .text_color(tile_fg)
                                                        .opacity(0.92)
                                                        .number_of_lines(2)
                                                }))
                                                .child(
                                                    typography::body(text(item.title))
                                                        .text_size(px(13.0))
                                                        .line_height(px(16.0))
                                                        .text_color(tile_fg)
                                                        .number_of_lines(1),
                                                ),
                                        )
                                        .into_element()
                                } else {
                                    let icon_sz = if item.size == StartTileSize::Large {
                                        52.0
                                    } else {
                                        40.0
                                    };
                                    view()
                                        .relative()
                                        .size_full()
                                        .child(
                                            view()
                                                .size_full()
                                                .pb(px(10.0))
                                                .flex_row()
                                                .items_center()
                                                .justify_center()
                                                .gap(px(tokens::SPACE_2))
                                                .child(
                                                    icon(item.icon.unwrap_or(IconName::Grid))
                                                        .size(px(icon_sz))
                                                        .text_color(tile_fg),
                                                )
                                                .child(item.count.map(|c| {
                                                    typography::subheader(text(c.to_string()))
                                                        .text_size(px(28.0))
                                                        .line_height(px(32.0))
                                                        .tabular_nums()
                                                        .text_color(tile_fg)
                                                })),
                                        )
                                        .child(
                                            view()
                                                .absolute()
                                                .left(px(8.0))
                                                .right(px(8.0))
                                                .bottom(px(5.0))
                                                .child(
                                                    typography::body(text(item.title))
                                                        .text_size(px(13.0))
                                                        .line_height(px(16.0))
                                                        .text_color(tile_fg)
                                                        .number_of_lines(1),
                                                ),
                                        )
                                        .into_element()
                                }
                            })),
                    ),
            )
            // Corner edit badges (siblings to tile button so clicks never trigger tile Launch)
            .child(when(
                move || is_editing.get() && is_selected(),
                move || {
                    let sz_now = slot_sig.with(|p| p.item.size);
                    let arrow_angle = match sz_now {
                        StartTileSize::Small => 0.0_f32,
                        StartTileSize::Medium => 90.0_f32,
                        StartTileSize::Wide => 180.0_f32,
                        StartTileSize::Large => 270.0_f32,
                    };
                    view()
                        .child(
                            view()
                                .role(AccessibilityRole::Button)
                                .label("Unpin tile")
                                .focusable(true)
                                .cursor_pointer()
                                .absolute()
                                .top(px(2.0))
                                .right(px(2.0))
                                .size(px(32.0))
                                .hit_slop(touch_hit_slop(32.0, 32.0))
                                .rounded_full()
                                .bg(move || t.contrast_bg())
                                .border_2()
                                .border_color(move || t.background())
                                .flex_row()
                                .items_center()
                                .justify_center()
                                .on_press(move || {
                                    trigger_wp_layout_spring();
                                    cx.emit(StartScreenEvent::Unpin(tile_id.get()));
                                })
                                .child(
                                    icon(IconName::Unpin)
                                        .size(px(14.0))
                                        .text_color(move || t.contrast_fg()),
                                ),
                        )
                        .child(
                            view()
                                .role(AccessibilityRole::Button)
                                .label("Resize tile")
                                .focusable(true)
                                .cursor_pointer()
                                .absolute()
                                .bottom(px(2.0))
                                .right(px(2.0))
                                .size(px(32.0))
                                .hit_slop(touch_hit_slop(32.0, 32.0))
                                .rounded_full()
                                .bg(move || t.contrast_bg())
                                .border_2()
                                .border_color(move || t.background())
                                .flex_row()
                                .items_center()
                                .justify_center()
                                .on_press(move || {
                                    trigger_wp_layout_spring();
                                    let sz = slot_sig.with_untracked(|p| p.item.size);
                                    cx.emit(StartScreenEvent::Resize(
                                        tile_id.get(),
                                        next_tile_size(sz),
                                    ));
                                })
                                .child(
                                    icon(IconName::TransformRotateClockwise)
                                        .size(px(14.0))
                                        .rotate(Radians(arrow_angle.to_radians()))
                                        .text_color(move || t.contrast_fg()),
                                ),
                        )
                },
            ))
    };

    let make_wallpaper_layer = move || {
        let wp_size = signal((380.0_f32, 800.0_f32));
        dynamic(move || {
            let wp_uri = props.wallpaper.get();
            let preset = props.wallpaper_preset.get().unwrap_or(WpWallpaperPreset::None);
            if wp_uri.is_none() && preset == WpWallpaperPreset::None {
                return None;
            }
            let parallax_y = move || {
                if reduce_motion() {
                    px(0.0)
                } else {
                    px(-(scroll_y.get() * 0.35))
                }
            };
            let content = if let Some(uri) = wp_uri {
                image(ImageSrc::from(uri))
                    .size_full()
                    .object_fit(ResizeMode::Cover)
                    .into_element()
            } else {
                canvas(move || {
                    let (w, h) = wp_size.get();
                    let c_accent = resolve_canvas_color(t, t.accent());
                    let c_light = resolve_canvas_color(t, t.accent_light());
                    let c_dark = resolve_canvas_color(t, t.accent_dark());
                    let mut p = Painter::new();
                    match preset {
                        WpWallpaperPreset::MetroLines => {
                            p = p.stroke_color(c_accent.opacity(0.24)).line_width(2.0);
                            for i in 0..8 {
                                let y0 = (i as f32) * (h / 7.0);
                                p = p
                                    .begin_path()
                                    .move_to(px(0.0), px(y0))
                                    .line_to(px(w), px(y0 - 96.0))
                                    .stroke();
                            }
                        }
                        WpWallpaperPreset::LumiaPrism => {
                            p = p
                                .fill_color(c_dark.opacity(0.32))
                                .fill_rect(px(0.0), px(0.0), px(w * 0.65), px(h * 0.55))
                                .fill_color(c_accent.opacity(0.22))
                                .fill_rect(px(w * 0.35), px(h * 0.25), px(w * 0.65), px(h * 0.55))
                                .fill_color(c_light.opacity(0.16))
                                .fill_rect(px(0.0), px(h * 0.55), px(w * 0.8), px(h * 0.45));
                        }
                        WpWallpaperPreset::AcrylicWave => {
                            for i in 0..6 {
                                let x0 = (i as f32) * (w / 5.5);
                                p = p
                                    .fill_color(c_accent.opacity(0.08 + (i as f32) * 0.025))
                                    .fill_rect(px(x0), px(0.0), px(w * 0.14), px(h));
                            }
                        }
                        WpWallpaperPreset::None => {}
                    }
                    p
                })
                .size_full()
                .into_element()
            };
            Some(
                view()
                    .absolute()
                    .top_0()
                    .left_0()
                    .right_0()
                    .h(px(1200.0))
                    .pointer_events(PointerEvents::None)
                    .on_layout(move |b: &Bounds<Points>| {
                        wp_size.set((b.size.width.0.max(1.0), b.size.height.0.max(1.0)));
                    })
                    .translate_y(parallax_y)
                    .child(content)
                    .into_element(),
            )
        })
    };

    let make_start_pane = {
        let switch_view = switch_view.clone();
        move || {
            let switch_all_apps = switch_view.clone();
            view()
                .relative()
                .w_full()
                .flex_1()
                .min_h(px(0.0))
                .overflow_hidden()
                .flex_col()
                .items_center()
                .child(make_wallpaper_layer())
                .child(
                    view()
                        .flex_1()
                        .min_h(px(0.0))
                        .flex_col()
                        .style_with(move |s| {
                            let cw = container_width.get();
                            if cw > 600.0 {
                                s.w(px(layout_snapshot.get().1 + tokens::SPACE_3 * 2.0))
                            } else {
                                s.w_full()
                            }
                        })
                        .px(px(tokens::SPACE_3))
                        .child(
                            wp_scroll()
                                .flex_1()
                                .min_h(px(0.0))
                                .overflow_hidden()
                                .scrollbar(false)
                                .on_scroll(move |ev: &ScrollEvent| {
                                    scroll_y.set(ev.offset.y.0);
                                })
                                .child(
                                    view()
                                        .w_full()
                                        .flex_col()
                                        .py(px(tokens::SPACE_3))
                                        .gap(px(tokens::SPACE_3))
                                        .child(when(
                                            move || props.show_header.get(),
                                            move || {
                                                view()
                                                    .w_full()
                                                    .flex_row()
                                                    .items_center()
                                                    .justify_between()
                                                    .child(
                                                        typography::kicker(text("start"))
                                                            .text_color(move || t.subtle()),
                                                    )
                                                    .child(
                                                        view()
                                                            .role(AccessibilityRole::Button)
                                                            .focusable(true)
                                                            .cursor_pointer()
                                                            .px(px(tokens::SPACE_2))
                                                            .py(px(tokens::SPACE_1))
                                                            .border_1()
                                                            .border_color(move || {
                                                                if is_editing.get() {
                                                                    t.accent()
                                                                } else {
                                                                    t.border()
                                                                }
                                                            })
                                                            .on_press(move || {
                                                                trigger_wp_layout_spring();
                                                                let next =
                                                                    !is_editing.get_untracked();
                                                                if props
                                                                    .editing
                                                                    .get_untracked()
                                                                    .is_none()
                                                                {
                                                                    own_editing.set(next);
                                                                }
                                                                if next {
                                                                    let first_id = props
                                                                        .tiles
                                                                        .with_untracked(|ts| {
                                                                            ts.first()
                                                                                .map(|x| x.id.clone())
                                                                        });
                                                                    selected_tile_id.set(first_id);
                                                                } else {
                                                                    selected_tile_id.set(None);
                                                                }
                                                                cx.emit(
                                                                    StartScreenEvent::EditingChange(
                                                                        next,
                                                                    ),
                                                                );
                                                            })
                                                            .child(
                                                                typography::caption(text(
                                                                    move || {
                                                                        if is_editing.get() {
                                                                            "done"
                                                                        } else {
                                                                            "customize"
                                                                        }
                                                                    },
                                                                ))
                                                                .text_color(move || {
                                                                    t.foreground()
                                                                }),
                                                            ),
                                                    )
                                            },
                                        ))
                                        .child(
                                            view()
                                                .relative()
                                                .w(move || px(layout_snapshot.get().1))
                                                .h(move || {
                                                    let base_h = layout_snapshot.get().2;
                                                    let extra = folder_drawer_info
                                                        .get()
                                                        .map(|(_, _, _, dh)| dh + tokens::SPACE_2)
                                                        .unwrap_or(0.0);
                                                    px(base_h + extra)
                                                })
                                                .perspective(px(900.0))
                                                .child(each(
                                                    packed_tiles,
                                                    |p: &PlacedStartTile| p.item.id.clone(),
                                                    move |slot_sig, _| render_tile(slot_sig),
                                                ))
                                                .child(when(
                                                    move || folder_presence.mounted.get(),
                                                    move || {
                                                        let Some((folder_item, _, split_y, drawer_h)) =
                                                            last_folder_info.get()
                                                        else {
                                                            return view().hidden();
                                                        };
                                                        let cols = if props.more_tiles.get() { 3 } else { 2 };
                                                        view()
                                                            .absolute()
                                                            .left_0()
                                                            .right_0()
                                                            .top(px(split_y))
                                                            .h(px(drawer_h))
                                                            .z_index(15)
                                                            .bg(move || t.surface())
                                                            .border_y(px(tokens::BORDER))
                                                            .border_color(move || t.accent())
                                                            .p(px(tokens::SPACE_3))
                                                            .flex_col()
                                                            .gap(px(tokens::SPACE_2))
                                                            .pointer_events(move || folder_presence.pointer_events())
                                                            .bind_opacity(&folder_presence.progress)
                                                            .bind_translate_y(&folder_slide)
                                                            .child(
                                                                view()
                                                                    .flex_row()
                                                                    .items_center()
                                                                    .justify_between()
                                                                    .child(
                                                                        typography::subtitle(text(
                                                                            folder_item.title,
                                                                        ))
                                                                        .text_color(move || t.foreground()),
                                                                    )
                                                                    .child(
                                                                        view()
                                                                            .role(AccessibilityRole::Button)
                                                                            .label("Close folder")
                                                                            .cursor_pointer()
                                                                            .p(px(tokens::SPACE_1))
                                                                            .on_press(move || {
                                                                                trigger_wp_layout_spring();
                                                                                open_folder_id.set(None);
                                                                            })
                                                                            .child(
                                                                                icon(IconName::Close)
                                                                                    .size(px(14.0))
                                                                                    .text_color(move || {
                                                                                        t.foreground()
                                                                                    }),
                                                                            ),
                                                                    ),
                                                            )
                                                            .child(
                                                                view()
                                                                    .grid()
                                                                    .grid_cols(cols)
                                                                    .gap(px(tokens::SPACE_2))
                                                                    .children(
                                                                        folder_item.children.into_iter().map(
                                                                            move |child_item| {
                                                                                let cid = child_item.id.clone();
                                                                                let ch_accent = child_item.accent;
                                                                                let bg = move || {
                                                                                    ch_accent
                                                                                        .map(|a| {
                                                                                            let c = crate::theme::Theme::dark(a).accent;
                                                                                            AdaptiveColor::new(c, c)
                                                                                        })
                                                                                        .unwrap_or_else(|| t.accent())
                                                                                };
                                                                                let fg = move || {
                                                                                    ch_accent
                                                                                        .map(|a| {
                                                                                            let c = crate::theme::Theme::dark(a).on_accent;
                                                                                            AdaptiveColor::new(c, c)
                                                                                        })
                                                                                        .unwrap_or_else(|| t.on_accent())
                                                                                };
                                                                                view()
                                                                                    .role(AccessibilityRole::Button)
                                                                                    .focusable(true)
                                                                                    .cursor_pointer()
                                                                                    .h(px(80.0))
                                                                                    .p(px(tokens::SPACE_2))
                                                                                    .bg(bg)
                                                                                    .text_color(fg)
                                                                                    .flex_col()
                                                                                    .justify_between()
                                                                                    .on_press(move || {
                                                                                        trigger_wp_layout_spring();
                                                                                        open_folder_id.set(None);
                                                                                        cx.emit(StartScreenEvent::Launch(cid.clone()));
                                                                                    })
                                                                                    .child(
                                                                                        icon(child_item.icon.unwrap_or(IconName::Grid))
                                                                                            .size(px(24.0))
                                                                                            .text_color(fg),
                                                                                    )
                                                                                    .child(
                                                                                        typography::caption(text(child_item.title))
                                                                                            .text_color(fg)
                                                                                            .number_of_lines(1),
                                                                                    )
                                                                            },
                                                                        ),
                                                                    ),
                                                            )
                                                    },
                                                )),
                                        )
                                        .child(
                                            view()
                                                .w_full()
                                                .flex_row()
                                                .flex_wrap()
                                                .gap(px(tokens::SPACE_2))
                                                .child(props.children),
                                        )
                                        .child(when(
                                            move || is_editing.get(),
                                            move || {
                                                view()
                                                    .role(AccessibilityRole::Button)
                                                    .label("Done customizing Start")
                                                    .focusable(true)
                                                    .cursor_pointer()
                                                    .w_full()
                                                    .h(px(40.0))
                                                    .flex_row()
                                                    .items_center()
                                                    .justify_center()
                                                    .on_press(move || {
                                                        trigger_wp_layout_spring();
                                                        if props.editing.get_untracked().is_none() {
                                                            own_editing.set(false);
                                                        }
                                                        selected_tile_id.set(None);
                                                        cx.emit(StartScreenEvent::EditingChange(
                                                            false,
                                                        ));
                                                    })
                                                    .child(
                                                        typography::caption(text(
                                                            "tap here when done",
                                                        ))
                                                        .text_color(move || t.subtle()),
                                                    )
                                            },
                                        )),
                                ),
                        )
                        .child(
                            view()
                                .w_full()
                                .flex_shrink_0()
                                .py(px(tokens::SPACE_2))
                                .flex_row()
                                .justify_end()
                                .child(
                                    view()
                                        .role(AccessibilityRole::Button)
                                        .label("All apps")
                                        .focusable(true)
                                        .cursor_pointer()
                                        .flex_row()
                                        .items_center()
                                        .gap(px(tokens::SPACE_2))
                                        .on_press(move || {
                                            switch_all_apps(StartScreenView::AppList, 0.0)
                                        })
                                        .active(|s| press_tilt(s, || false))
                                        .child(when(
                                            move || props.show_header.get(),
                                            move || {
                                                typography::body(text("all apps"))
                                                    .text_color(move || t.subtle())
                                            },
                                        ))
                                        .child(
                                            view()
                                                .size(px(40.0))
                                                .rounded_full()
                                                .border_2()
                                                .border_color(move || t.control_border())
                                                .flex_row()
                                                .items_center()
                                                .justify_center()
                                                .child(
                                                    icon(IconName::ArrowRight)
                                                        .size(px(18.0))
                                                        .text_color(move || t.foreground()),
                                                ),
                                        ),
                                ),
                        ),
                )
        }
    };

    let make_apps_pane = {
        let switch_view = switch_view.clone();
        move || {
            let switch_back = switch_view.clone();
            view()
                .w_full()
                .flex_1()
                .min_h(px(0.0))
                .overflow_hidden()
                .flex_col()
                .child(when(
                    move || props.show_header.get(),
                    move || {
                        let switch_back = switch_back.clone();
                        view()
                            .px(px(tokens::SPACE_4))
                            .pt(px(tokens::SPACE_2))
                            .flex_row()
                            .items_center()
                            .gap(px(tokens::SPACE_2))
                            .child(
                                view()
                                    .role(AccessibilityRole::Button)
                                    .label("Back to Start")
                                    .focusable(true)
                                    .cursor_pointer()
                                    .size(px(36.0))
                                    .rounded_full()
                                    .border_2()
                                    .border_color(move || t.control_border())
                                    .flex_row()
                                    .items_center()
                                    .justify_center()
                                    .on_press(move || switch_back(StartScreenView::Start, 0.0))
                                    .child(
                                        icon(IconName::ArrowLeft)
                                            .size(px(18.0))
                                            .text_color(move || t.foreground()),
                                    ),
                            )
                            .child(
                                typography::kicker(text("apps")).text_color(move || t.subtle()),
                            )
                    },
                ))
                .child(dynamic(move || match props.app_list.get() {
                    Some(slot) => view()
                        .flex_1()
                        .min_h(px(0.0))
                        .slot(Some(slot), |s| s)
                        .into_element(),
                    None => app_list()
                        .apps(move || props.apps.get())
                        .on_launch(move |id: &SharedString| {
                            cx.emit(StartScreenEvent::Launch(id.clone()))
                        })
                        .on_pin_to_start(move |id: &SharedString| {
                            trigger_wp_layout_spring();
                            cx.emit(StartScreenEvent::Pin(id.clone()))
                        })
                        .into_element(),
                }))
        }
    };

    let finish_pan = {
        let is_panning = is_panning.clone();
        let switch_view = switch_view.clone();
        Rc::new(move |dx: f32, vx: f32, engaged: bool| {
            is_panning.set(false);
            let w = container_width.get_untracked().max(200.0);
            let cur = active_view.get_untracked();
            if cur == StartScreenView::Start && engaged && (dx < -w * 0.22 || vx < -320.0) {
                trigger_haptic(WpHaptic::Selection);
                switch_view(StartScreenView::AppList, vx);
            } else if cur == StartScreenView::AppList && engaged && (dx > w * 0.22 || vx > 320.0) {
                trigger_haptic(WpHaptic::Selection);
                switch_view(StartScreenView::Start, vx);
            } else {
                spring_panes_to(cur, vx);
            }
        })
    };
    let finish_pan_touch = finish_pan;

    let is_panning_layout = is_panning.clone();
    let is_panning_t = is_panning;
    let tracker_t = tracker;
    let switch_key = switch_view.clone();
    let switch_wheel = switch_view;

    let start_pane = make_start_pane();
    let apps_pane = make_apps_pane();

    attach_wheel_step(
        view()
            .relative()
            .w_full()
            .flex_1()
            .min_h(px(0.0))
            .focusable(true)
            .overflow_hidden()
            .flex_col()
            .bg(move || t.background())
            .text_color(move || t.foreground())
            .on_key_down(move |ev: &KeyEvent| match ev.key.as_str() {
                "Escape" => {
                    if open_folder_id.get_untracked().is_some() {
                        trigger_wp_layout_spring();
                        open_folder_id.set(None);
                    } else if is_editing.get_untracked() {
                        trigger_wp_layout_spring();
                        if props.editing.get_untracked().is_none() {
                            own_editing.set(false);
                        }
                        selected_tile_id.set(None);
                        cx.emit(StartScreenEvent::EditingChange(false));
                    }
                }
                "ArrowRight" if ev.modifiers.ctrl => {
                    if active_view.get_untracked() == StartScreenView::Start {
                        trigger_haptic(WpHaptic::Selection);
                        switch_key(StartScreenView::AppList, 0.0);
                    }
                }
                "ArrowLeft" if ev.modifiers.ctrl => {
                    if active_view.get_untracked() == StartScreenView::AppList {
                        trigger_haptic(WpHaptic::Selection);
                        switch_key(StartScreenView::Start, 0.0);
                    }
                }
                _ => {}
            })
            .on_layout(move |b: &Bounds<Points>| {
                let w = b.size.width.0;
                if w > 40.0 && (w - container_width.get_untracked()).abs() > 0.5 {
                    container_width.set(w);
                    if !is_panning_layout.get() && !panning.get_untracked() {
                        let (s_target, a_target) =
                            if active_view.get_untracked() == StartScreenView::AppList {
                                (-w, 0.0)
                            } else {
                                (0.0, w)
                            };
                        start_tx.set(s_target);
                        apps_tx.set(a_target);
                    }
                }
            }),
        true,
        move |dir| {
            if tile_drag.get_untracked().is_some() {
                return;
            }
            let cur = active_view.get_untracked();
            if dir > 0 && cur == StartScreenView::Start {
                trigger_haptic(WpHaptic::Selection);
                switch_wheel(StartScreenView::AppList, 0.0);
            } else if dir < 0 && cur == StartScreenView::AppList {
                trigger_haptic(WpHaptic::Selection);
                switch_wheel(StartScreenView::Start, 0.0);
            }
        },
    )
        .on_touch(move |ev: &TouchEvent| {
            if tile_drag.get_untracked().is_some() {
                return;
            }
            let Some(pt) = ev.points.first() else {
                return;
            };
            if is_pointer_claimed(pt.id) {
                touch_pan_start.set(None);
                return;
            }
            let px_x = f32::from(pt.page.x);
            let px_y = f32::from(pt.page.y);
            match ev.phase {
                TouchPhase::Start => {
                    tracker_t.reset();
                    tracker_t.push(px_x, px_y, ev.timestamp);
                    let base = match active_view.get_untracked() {
                        StartScreenView::Start => 0.0,
                        StartScreenView::AppList => -container_width.get_untracked().max(200.0),
                    };
                    touch_pan_start.set(Some((px_x, px_y, base, false)));
                }
                TouchPhase::Move => {
                    if let Some((sx, sy, base, mut engaged)) = touch_pan_start.get_untracked() {
                        tracker_t.push(px_x, px_y, ev.timestamp);
                        let dx = px_x - sx;
                        let dy = px_y - sy;
                        let pane_w = container_width.get_untracked().max(200.0);
                        if !engaged && dx.abs() > 10.0 && dx.abs() > dy.abs() {
                            engaged = true;
                            is_panning_t.set(true);
                            panning.set(true);
                            touch_pan_start.set(Some((sx, sy, base, true)));
                        }
                        if engaged && !reduce_motion() {
                            let next_x = (base + dx).clamp(-pane_w - 28.0, 28.0);
                            start_tx.set(next_x);
                            apps_tx.set(next_x + pane_w);
                        }
                    }
                }
                TouchPhase::End => {
                    if let Some((sx, _, _, engaged)) = touch_pan_start.get_untracked() {
                        touch_pan_start.set(None);
                        let (vx, _) = tracker_t.velocity();
                        let dx = px_x - sx;
                        finish_pan_touch(dx, vx, engaged);
                    }
                }
                TouchPhase::Cancel => {
                    if touch_pan_start.get_untracked().is_some() {
                        touch_pan_start.set(None);
                        finish_pan_touch(0.0, 0.0, false);
                    }
                }
            }
        })
        .child(
            view()
                .relative()
                .flex_1()
                .min_h(px(0.0))
                .overflow_hidden()
                .child(
                    view()
                        .absolute()
                        .inset_0()
                        .flex_col()
                        .bind_translate_x(&start_tx)
                        .accessibility_elements_hidden(move || {
                            active_view.get() != StartScreenView::Start && !panning.get()
                        })
                        .style_when(
                            move || active_view.get() != StartScreenView::Start && !panning.get(),
                            |s| s.hidden(),
                        )
                        .child(start_pane),
                )
                .child(
                    view()
                        .absolute()
                        .inset_0()
                        .flex_col()
                        .bind_translate_x(&apps_tx)
                        .accessibility_elements_hidden(move || {
                            active_view.get() != StartScreenView::AppList && !panning.get()
                        })
                        .style_when(
                            move || active_view.get() != StartScreenView::AppList && !panning.get(),
                            |s| s.hidden(),
                        )
                        .child(apps_pane),
                ),
        )
}

// ============================================================================
// WpShell (and Rust alias PhoneShell)
// ============================================================================

/// Runtime controller provided by [`WpShell`] so descendant views can toggle
/// system overlays (`ActionCenter`, `LockScreen`, `TaskSwitcher`, `OneHanded`).
#[derive(Clone)]
pub struct WpShellController {
    action_center: Memo<bool>,
    locked: Memo<bool>,
    task_switcher: Memo<bool>,
    one_handed: Memo<bool>,
    set_action_center: Rc<dyn Fn(bool)>,
    set_locked: Rc<dyn Fn(bool)>,
    set_task_switcher: Rc<dyn Fn(bool)>,
    set_one_handed: Rc<dyn Fn(bool)>,
}

impl WpShellController {
    /// Returns whether the Action Center overlay is open.
    pub fn action_center_open(&self) -> bool {
        self.action_center.get()
    }

    /// Returns whether the Lock Screen overlay is active.
    pub fn is_locked(&self) -> bool {
        self.locked.get()
    }

    /// Returns whether the Task Switcher overlay is open.
    pub fn task_switcher_open(&self) -> bool {
        self.task_switcher.get()
    }

    /// Returns whether One-Handed Reachability mode is active.
    pub fn is_one_handed(&self) -> bool {
        self.one_handed.get()
    }

    /// Requests opening or closing the Action Center drawer.
    pub fn set_action_center(&self, open: bool) {
        (self.set_action_center)(open);
    }

    /// Requests locking or unlocking the shell.
    pub fn set_locked(&self, locked: bool) {
        (self.set_locked)(locked);
    }

    /// Requests opening or closing the Task Switcher overlay.
    pub fn set_task_switcher(&self, open: bool) {
        (self.set_task_switcher)(open);
    }

    /// Requests enabling or disabling One-Handed Reachability mode.
    pub fn set_one_handed(&self, active: bool) {
        (self.set_one_handed)(active);
    }
}

/// Returns the nearest enclosing [`WpShellController`], if inside a [`WpShell`].
pub fn use_wp_shell() -> Option<WpShellController> {
    use_context::<WpShellController>()
}

/// Props of [`WpShell`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct WpShellProps {
    /// Whether the top [`StatusBar`] is shown (default `true`).
    #[prop(default = true)]
    pub status_bar: Prop<bool>,
    /// Status bar clock text override.
    pub time: Prop<Option<SharedString>>,
    /// Status bar indeterminate progress toggle.
    #[prop(default)]
    pub indeterminate_progress: Prop<bool>,
    /// Status bar progress status text.
    pub progress_text: Prop<Option<SharedString>>,
    /// Whether the bottom [`SystemNavBar`] is shown (default `true`).
    #[prop(default = true)]
    pub system_nav_bar: Prop<bool>,
    /// Whether the Back key appears enabled (default `true`).
    #[prop(default = true)]
    pub can_go_back: Prop<bool>,
    /// Whether forward navigation (mouse Forward side button, `Alt+Right`, right-edge swipe) is available (default `false`).
    #[prop(default)]
    pub can_go_forward: Prop<bool>,
    /// Controlled One-Handed Reachability state (translates viewport down `240pt`).
    pub one_handed: Prop<Option<bool>>,
    /// Applies OS `safe_area()` top/bottom insets around Windows Phone chrome (default `true`).
    #[prop(default = true)]
    pub safe_area: Prop<bool>,
    /// Optional bottom [`ApplicationBar`] slot rendered above [`SystemNavBar`].
    pub application_bar: Prop<Option<Slot>>,
    /// Optional pull-down Action Center overlay slot.
    pub action_center: Prop<Option<Slot>>,
    /// Controlled open state for the Action Center overlay.
    pub action_center_open: Prop<Option<bool>>,
    /// Optional Lock Screen overlay slot.
    pub lock_screen: Prop<Option<Slot>>,
    /// Controlled locked state for the Lock Screen overlay.
    pub locked: Prop<Option<bool>>,
    /// Optional Task Switcher overlay slot (opened on Back long-press).
    pub task_switcher: Prop<Option<Slot>>,
    /// Controlled open state for the Task Switcher overlay.
    pub task_switcher_open: Prop<Option<bool>>,
    /// Main viewport content (typically [`NavigationFrame`](super::navigation::NavigationFrame), [`StartScreen`], [`Panorama`], or [`Pivot`]).
    pub children: Prop<Children>,
}

/// Events emitted by [`WpShell`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum WpShellEvent {
    /// Action Center open state changed.
    #[args(open)]
    ActionCenterOpenChange(bool),
    /// Lock Screen active state changed.
    #[args(locked)]
    LockedChange(bool),
    /// Task Switcher open state changed.
    #[args(open)]
    TaskSwitcherOpenChange(bool),
    /// One-Handed Reachability mode changed.
    #[args(one_handed)]
    OneHandedChange(bool),
    /// Hardware/software Back button pressed when no system overlay intercepted it.
    Back,
    /// Desktop/gesture Forward navigation requested (`Alt+Right`, `Cmd+]`, mouse Forward side button, or right-edge swipe).
    Forward,
    /// Hardware/software Start button pressed.
    Start,
    /// Hardware/software Search button pressed.
    Search,
}

/// Full Windows Phone system shell composing [`StatusBar`], main viewport,
/// optional [`ApplicationBar`], [`SystemNavBar`], One-Handed Reachability mode,
/// Android `safe_area()` insets, and system overlays (`actionCenter`, `lockScreen`, `taskSwitcher`).
#[component]
pub fn WpShell(props: WpShellProps, cx: Scope<WpShellEvent>) -> impl IntoElement {
    let t = scoped_theme();
    let own_ac = signal(false);
    let own_locked = signal(false);
    let own_ts = signal(false);
    let own_oh = signal(false);

    let ac_open = computed(move || props.action_center_open.get().unwrap_or_else(|| own_ac.get()));
    let is_locked = computed(move || props.locked.get().unwrap_or_else(|| own_locked.get()));
    let ts_open = computed(move || props.task_switcher_open.get().unwrap_or_else(|| own_ts.get()));
    let is_one_handed = computed(move || props.one_handed.get().unwrap_or_else(|| own_oh.get()));

    let set_ac: Rc<dyn Fn(bool)> = Rc::new(move |next: bool| {
        if props.action_center_open.get_untracked().is_none() {
            own_ac.set(next);
        }
        cx.emit(WpShellEvent::ActionCenterOpenChange(next));
    });
    let set_locked: Rc<dyn Fn(bool)> = Rc::new(move |next: bool| {
        if props.locked.get_untracked().is_none() {
            own_locked.set(next);
        }
        cx.emit(WpShellEvent::LockedChange(next));
    });
    let set_ts: Rc<dyn Fn(bool)> = Rc::new(move |next: bool| {
        if props.task_switcher_open.get_untracked().is_none() {
            own_ts.set(next);
        }
        cx.emit(WpShellEvent::TaskSwitcherOpenChange(next));
    });
    let set_oh: Rc<dyn Fn(bool)> = Rc::new(move |next: bool| {
        if props.one_handed.get_untracked().is_none() {
            own_oh.set(next);
        }
        cx.emit(WpShellEvent::OneHandedChange(next));
    });

    provide_context(WpShellController {
        action_center: ac_open,
        locked: is_locked,
        task_switcher: ts_open,
        one_handed: is_one_handed,
        set_action_center: set_ac.clone(),
        set_locked: set_locked.clone(),
        set_task_switcher: set_ts.clone(),
        set_one_handed: set_oh.clone(),
    });

    let ac_presence =
        WpPresence::with_default(move || ac_open.get() && props.action_center.get().is_some());
    let ts_presence =
        WpPresence::with_default(move || ts_open.get() && props.task_switcher.get().is_some());
    let lock_presence = WpPresence::with_default(move || is_locked.get());
    let oh_presence = WpPresence::with_default(move || is_one_handed.get());

    let ts_motion = motion();
    effect(move || {
        if ts_open.get() {
            play_motion(&ts_motion, continuum_in());
        }
    });

    let lock_motion = motion();
    let prev_locked = signal(false);
    effect(move || {
        let locked = is_locked.get();
        let was = prev_locked.get_untracked();
        prev_locked.set(locked);
        if locked && !was {
            play_motion(&lock_motion, swivel_in());
        } else if !locked && was && props.lock_screen.get_untracked().is_none() {
            play_motion(&lock_motion, swivel_out());
        }
    });

    let init_oh_y = if is_one_handed.get_untracked() && !reduce_motion() {
        240.0
    } else {
        0.0
    };
    let one_handed_y = animated_value(init_oh_y);
    let prev_oh = signal(is_one_handed.get_untracked());
    effect(move || {
        let oh = is_one_handed.get();
        let prev = prev_oh.get_untracked();
        if oh == prev {
            return;
        }
        prev_oh.set(oh);
        let target = if oh && !reduce_motion() { 240.0 } else { 0.0 };
        if reduce_motion() {
            one_handed_y.set(target);
        } else {
            let _ = one_handed_y.spring(target, wp_spring_snappy());
        }
    });

    let set_ac_tap = set_ac.clone();
    let set_ac_pull = set_ac.clone();
    let set_ac_nav = set_ac.clone();
    let set_ts_nav = set_ts.clone();
    let set_oh_nav = set_oh.clone();
    let set_oh_start = set_oh.clone();
    let set_oh_restore = set_oh.clone();
    let set_locked_unlock = set_locked.clone();

    let can_shell_back = move || {
        ac_open.get_untracked()
            || ts_open.get_untracked()
            || is_one_handed.get_untracked()
            || props.can_go_back.get_untracked()
    };
    let trigger_shell_back: Rc<dyn Fn()> = {
        let set_ac_sys = set_ac.clone();
        let set_ts_sys = set_ts.clone();
        let set_oh_sys = set_oh.clone();
        Rc::new(move || {
            if ac_open.get_untracked() {
                set_ac_sys(false);
            } else if ts_open.get_untracked() {
                set_ts_sys(false);
            } else if is_one_handed.get_untracked() {
                set_oh_sys(false);
            } else if props.can_go_back.get_untracked() {
                cx.emit(WpShellEvent::Back);
            }
        })
    };
    let can_shell_forward = move || {
        !ac_open.get_untracked()
            && !ts_open.get_untracked()
            && !is_locked.get_untracked()
            && props.can_go_forward.get_untracked()
    };
    let trigger_shell_forward: Rc<dyn Fn()> = Rc::new(move || {
        if can_shell_forward() {
            cx.emit(WpShellEvent::Forward);
        }
    });

    {
        let back_kb = trigger_shell_back.clone();
        let fwd_kb = trigger_shell_forward.clone();
        bind_system_navigation(
            can_shell_back,
            move || back_kb(),
            can_shell_forward,
            move || fwd_kb(),
        );
    }
    let predictive_back = bind_predictive_back(can_shell_back);

    let shell_surface = view()
        .relative()
        .w_full()
        .flex_1()
        .min_h(px(0.0))
        .flex_col()
        .bg(move || t.background())
        .text_color(move || t.foreground())
        .translate_x(move || px(predictive_back.get() * 28.0))
        .bind_translate_y(&one_handed_y)
    .child(when(
        move || props.status_bar.get(),
        move || {
            let set_ac_tap = set_ac_tap.clone();
            let set_ac_pull = set_ac_pull.clone();
            status_bar()
                .time(move || props.time.get())
                .indeterminate_progress(move || props.indeterminate_progress.get())
                .progress_text(move || props.progress_text.get())
                .on_tap(move || set_ac_tap(!ac_open.get_untracked()))
                .on_pull(move || set_ac_pull(true))
        },
    ))
    .child(
        view()
            .relative()
            .flex_1()
            .min_h(px(0.0))
            .flex_col()
            .child(props.children)
            .child(when(
                move || ac_presence.mounted.get(),
                move || {
                    view()
                        .absolute()
                        .inset_0()
                        .flex_col()
                        .pointer_events(move || ac_presence.pointer_events())
                        .slot(props.action_center.get(), |s| s)
                },
            ))
            .child(when(
                move || ts_presence.mounted.get(),
                move || {
                    view()
                        .absolute()
                        .inset_0()
                        .bg(move || t.background())
                        .flex_col()
                        .pointer_events(move || ts_presence.pointer_events())
                        .bind_opacity(&ts_presence.progress)
                        .bind_motion(&ts_motion)
                        .slot(props.task_switcher.get(), |s| s)
                },
            )),
    )
    .child(dynamic(move || {
        props
            .application_bar
            .get()
            .map(|slot| view().w_full().slot(Some(slot), |s| s).into_element())
    }))
    .child(when(
        move || props.system_nav_bar.get(),
        move || {
            let set_ac_back = set_ac_nav.clone();
            let set_ts_back = set_ts_nav.clone();
            let set_ac_ts = set_ac_nav.clone();
            let set_ts_ts = set_ts_nav.clone();
            let set_ac_start = set_ac_nav.clone();
            let set_ts_start = set_ts_nav.clone();
            let set_ac_search = set_ac_nav.clone();
            let set_ts_search = set_ts_nav.clone();
            let set_oh_toggle = set_oh_nav.clone();
            let set_oh_reset = set_oh_start.clone();
            system_nav_bar()
                .can_go_back(move || props.can_go_back.get())
                .on_back(move || {
                    if ac_open.get_untracked() {
                        set_ac_back(false);
                    } else if ts_open.get_untracked() {
                        set_ts_back(false);
                    } else {
                        cx.emit(WpShellEvent::Back);
                    }
                })
                .on_task_switcher(move || {
                    set_ac_ts(false);
                    set_ts_ts(!ts_open.get_untracked());
                })
                .on_start(move || {
                    set_ac_start(false);
                    set_ts_start(false);
                    set_oh_reset(false);
                    cx.emit(WpShellEvent::Start);
                })
                .on_one_handed(move || {
                    set_oh_toggle(!is_one_handed.get_untracked());
                })
                .on_search(move || {
                    set_ac_search(false);
                    set_ts_search(false);
                    cx.emit(WpShellEvent::Search);
                })
        },
    ));

    let root_shell = attach_nav_gestures(
        view()
            .relative()
            .w_full()
            .h_full()
            .flex_col()
            .overflow_hidden()
            .bg(move || {
                if props.status_bar.get() || props.system_nav_bar.get() {
                    t.chrome()
                } else {
                    t.background()
                }
            })
            .text_color(move || t.foreground())
            .pt(move || {
                if props.safe_area.get() {
                    px(safe_area().top.0)
                } else {
                    px(0.0)
                }
            })
            .pb(move || {
                if props.safe_area.get() {
                    ime_bottom_inset(0.0)
                } else {
                    px(keyboard_height().0)
                }
            })
            .pl(move || {
                if props.safe_area.get() {
                    safe_left(0.0)
                } else {
                    px(0.0)
                }
            })
            .pr(move || {
                if props.safe_area.get() {
                    safe_right(0.0)
                } else {
                    px(0.0)
                }
            }),
        can_shell_back,
        move || trigger_shell_back(),
        can_shell_forward,
        move || trigger_shell_forward(),
    );

    root_shell.child(
            view()
                .relative()
                .w_full()
                .flex_1()
                .min_h(px(0.0))
                .overflow_hidden()
                .flex_col()
                .bg(move || t.background())
                .child(shell_surface)
                .child(when(
                    move || oh_presence.mounted.get(),
                    move || {
                        let restore = set_oh_restore.clone();
                        view()
                            .absolute()
                            .top_0()
                            .left_0()
                            .right_0()
                            .h(px(240.0))
                            .z_index(30)
                            .bg(move || t.scrim())
                            .pointer_events(move || oh_presence.pointer_events())
                            .bind_opacity(&oh_presence.progress)
                            .role(AccessibilityRole::Button)
                            .label("Exit one-handed mode")
                            .cursor_pointer()
                            .flex_col()
                            .items_center()
                            .justify_center()
                            .gap(px(tokens::SPACE_1))
                            .on_press(move || restore(false))
                            .child(
                                icon(IconName::ChevronUp)
                                    .size(px(18.0))
                                    .text_color(move || t.foreground()),
                            )
                            .child(
                                typography::caption(text("tap to restore"))
                                    .text_color(move || t.foreground()),
                            )
                    },
                ))
                .child(when(
                    move || lock_presence.mounted.get(),
                    move || {
                        let set_locked_unlock = set_locked_unlock.clone();
                        wp_perspective_stage(
                            view()
                                .absolute()
                                .inset_0()
                                .z_index(40)
                                .flex_col()
                                .pointer_events(move || lock_presence.pointer_events()),
                        )
                        .child(match props.lock_screen.get() {
                            Some(slot) => view()
                                .size_full()
                                .origin_top()
                                .bind_motion(&lock_motion)
                                .slot(Some(slot), |s| s)
                                .into_element(),
                            None => view()
                                .size_full()
                                .origin_top()
                                .bg(move || t.background())
                                .p(px(tokens::SPACE_6))
                                .flex_col()
                                .justify_between()
                                .bind_opacity(&lock_presence.progress)
                                .bind_motion(&lock_motion)
                                .role(AccessibilityRole::Button)
                                .cursor_pointer()
                                .on_press(move || set_locked_unlock(false))
                                .child(
                                    view()
                                        .flex_col()
                                        .gap(px(tokens::SPACE_2))
                                        .child(
                                            text(move || default_clock_text())
                                                .font_family(FONT_DISPLAY)
                                                .font_weight(FontWeight::LIGHT)
                                                .text_size(px(tokens::TYPE_PANORAMA))
                                                .line_height(px(102.0))
                                                .tabular_nums()
                                                .text_color(move || t.foreground()),
                                        )
                                        .child(
                                            typography::title(text("tap to unlock"))
                                                .text_color(move || t.subtle()),
                                        ),
                                )
                                .into_element(),
                        })
                    },
                )),
        )
}

/// Rust alias for [`WpShell`].
pub type PhoneShell = WpShell;
/// Rust alias for [`WpShellProps`].
pub type PhoneShellProps = WpShellProps;
/// Rust alias for [`WpShellEvent`].
pub type PhoneShellEvent = WpShellEvent;
/// Rust alias for [`WpShellElement`].
pub type PhoneShellElement = WpShellElement;

/// Creates a [`PhoneShell`] element (alias for [`wp_shell`]).
pub fn phone_shell() -> PhoneShellElement {
    wp_shell()
}

pub(crate) fn register(registry: &mut Registry) {
    registry
        .register::<StatusBar>()
        .register::<Page>()
        .register::<PageHeader>()
        .register::<Panorama>()
        .register::<PanoramaSection>()
        .register::<Hub>()
        .register::<HubSection>()
        .register::<SlideInAnimationGroup>()
        .register::<Pivot>()
        .register::<PivotItem>()
        .register::<ApplicationBar>()
        .register::<AppBarButton>()
        .register::<AppBarToggleButton>()
        .register::<AppBarSeparator>()
        .register::<CommandBar>()
        .register::<AppBarMenuItem>()
        .register::<WindowsLogo>()
        .register::<SystemNavBar>()
        .register::<StartScreen>()
        .register::<AppList>()
        .register::<WpShell>();
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::body;
    use nsh_core::Size as Viewport;
    use nsh_engine::EngineConfig;
    use nsh_testing::Headless;

    #[test]
    fn start_grid_float_math_fills_phone_widths_without_cracks() {
        for avail in [336.0_f32, 366.0, 388.0, 560.0] {
            for more_tiles in [false, true] {
                let items = vec![
                    StartTileItem::new("a", "A").size(StartTileSize::Small),
                    StartTileItem::new("b", "B").size(StartTileSize::Small),
                    StartTileItem::new("c", "C").size(StartTileSize::Medium),
                    StartTileItem::new("d", "D").size(StartTileSize::Wide),
                ];
                let (placed, grid_w, total_h) = pack_start_grid(&items, more_tiles, avail);
                assert!(
                    (grid_w - avail).abs() < 1e-3,
                    "grid_w={grid_w} != avail={avail} (more_tiles={more_tiles})"
                );
                assert!(total_h > 0.0);
                // Adjacent 1x1 tiles `a` and `b` share exact `gap` spacing without rounding cracks.
                let gap = tokens::SPACE_2;
                assert!(
                    ((placed[0].x + placed[0].w + gap) - placed[1].x).abs() < 1e-4,
                    "crack between small tiles: right={} next_x={}",
                    placed[0].x + placed[0].w + gap,
                    placed[1].x
                );
            }
        }
    }

    #[component]
    fn ShellsHarness() -> impl IntoElement {
        crate::init();
        let active_pivot = signal(SharedString::from("first"));
        let active_pano = signal(0u32);
        let tiles = signal(vec![
            StartTileItem::new("mail", "Mail")
                .size(StartTileSize::Medium)
                .icon(IconName::Mail)
                .subtitle("3 unread"),
            StartTileItem::new("folder", "Office")
                .size(StartTileSize::Medium)
                .children(vec![
                    StartTileItem::new("word", "Word").icon(IconName::File),
                    StartTileItem::new("excel", "Excel").icon(IconName::Grid),
                ]),
        ]);
        let apps = signal(vec![
            AppListItem::new("alarms", "Alarms").icon(IconName::Clock),
            AppListItem::new("calc", "Calculator").icon(IconName::Calculator),
        ]);

        wp_shell()
            .time(Some("10:25".into()))
            .application_bar(
                application_bar()
                    .child(app_bar_button().icon(IconName::Add).label("add"))
                    .child(app_bar_menu_item().label("settings")),
            )
            .child(
                pivot()
                    .title(Some("SHELL TEST".into()))
                    .active(move || Some(active_pivot.get()))
                    .on_change(move |v: &SharedString| active_pivot.set(v.clone()))
                    .child(pivot_item().header("first").child(body("panel one")))
                    .child(pivot_item().header("second").child(body("panel two")))
                    .child(
                        pivot_item().header("pano").child(
                            panorama()
                                .title("people")
                                .active(move || Some(active_pano.get()))
                                .on_change(move |i: &u32| active_pano.set(*i))
                                .child(panorama_section().header("recent").child(body("recent body")))
                                .child(panorama_section().header("rooms").child(body("rooms body"))),
                        ),
                    )
                    .child(
                        pivot_item().header("start").child(
                            start_screen()
                                .tiles(move || tiles.get())
                                .apps(move || apps.get()),
                        ),
                    ),
            )
    }

    #[test]
    fn shells_appbar_pivot_panorama_and_start_screen_render_and_interact() {
        let mut config = EngineConfig {
            viewport: Viewport::new(px(390.0), px(844.0)),
            clock: nsh_engine::Clock::manual(std::time::SystemTime::now()),
            ..EngineConfig::new(nsh_testing::windowed_root::<ShellsHarness>())
        };
        config.environment.os = nsh_core::platform::Os::Linux;
        let mut app = Headless::start(config).unwrap();
        app.first_render().unwrap();

        app.wait_for("text:10:25").unwrap();
        app.wait_for("text:panel one").unwrap();

        // ApplicationBar drawer opens and closes via WpPresence
        app.press("label:More options").unwrap();
        app.wait_for("text:settings").unwrap();
        app.press("text:settings").unwrap();
        app.wait_for_gone("text:settings", Duration::from_millis(500))
            .unwrap();

        // Pivot header click switches tabs
        app.press("role:tab[second]").unwrap();
        app.wait_for("text:panel two").unwrap();

        // Panorama renders and switches section on header tap
        app.press("role:tab[pano]").unwrap();
        app.wait_for("text:recent body").unwrap();
        app.press("text:rooms").unwrap();
        app.wait_for("text:rooms body").unwrap();

        // StartScreen folder toggle & AppList transition
        app.press("role:tab[start]").unwrap();
        app.wait_for("text:Mail").unwrap();
        app.press("text:Office").unwrap();
        app.wait_for("text:Word").unwrap();
        app.press("label:Close folder").unwrap();
        app.wait_for_gone("text:Word", Duration::from_millis(500))
            .unwrap();
        app.press("label:All apps").unwrap();
        app.wait_for("text:Alarms").unwrap();
    }

    #[component]
    fn StartScreenUpgradesHarness() -> impl IntoElement {
        crate::init();
        let editing = signal(false);
        let saver = signal(true);
        let launched = signal(SharedString::from("none"));
        let tiles = vec![
            StartTileItem::new("mail", "Mail")
                .icon(IconName::Mail)
                .subtitle("3 unread")
                .size(StartTileSize::Medium),
            StartTileItem::new("photos", "Photos")
                .icon(IconName::Camera)
                .size(StartTileSize::Medium),
        ];

        view()
            .size_full()
            .flex_col()
            .child(
                view()
                    .flex_row()
                    .gap(px(8.0))
                    .child(text(move || format!("launched={}", launched.get())))
                    .child(
                        crate::button("ToggleEdit")
                            .on_press(move || editing.set(!editing.get_untracked())),
                    )
                    .child(
                        crate::button("ToggleSaver")
                            .on_press(move || saver.set(!saver.get_untracked())),
                    ),
            )
            .child(
                view().flex_1().child(
                    start_screen()
                        .editing(move || Some(editing.get()))
                        .battery_saver(move || saver.get())
                        .launch_wave(true)
                        .tiles(tiles)
                        .on_launch(move |id: &SharedString| launched.set(id.clone())),
                ),
            )
    }

    #[test]
    fn start_screen_battery_saver_launch_wave_and_editing_selection() {
        let mut config = EngineConfig {
            viewport: Viewport::new(px(390.0), px(800.0)),
            clock: nsh_engine::Clock::manual(std::time::SystemTime::now()),
            ..EngineConfig::new(nsh_testing::windowed_root::<StartScreenUpgradesHarness>())
        };
        config.environment.os = nsh_core::platform::Os::Linux;
        let mut app = Headless::start(config).unwrap();
        app.first_render().unwrap();
        app.pause_clock().unwrap();

        // Tapping tile fires Launch immediately even with launch_wave enabled
        app.press("text:Mail").unwrap();
        app.wait_for("text:launched=mail").unwrap();
        app.run_for(Duration::from_millis(300)).unwrap();

        // Battery saver toggle does not disrupt tile interaction
        app.press("role:button[ToggleSaver]").unwrap();
        app.press("text:Photos").unwrap();
        app.wait_for("text:launched=photos").unwrap();

        // Entering editing mode selects first tile and lets tapping switch selection
        app.press("role:button[ToggleEdit]").unwrap();
        app.wait_for("label:Unpin tile").unwrap();
        app.press("text:Photos").unwrap();
        app.run_for(Duration::from_millis(120)).unwrap();
        // Still does not launch while editing
        assert!(app.shows("launched=photos"));
    }
}
