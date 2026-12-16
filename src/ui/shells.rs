//! Windows Phone (Metro) shell containers and whole-system experience:
//! [`StatusBar`], [`Page`], [`PageHeader`], [`Panorama`], [`PanoramaSection`],
//! [`Pivot`], [`PivotItem`], [`ApplicationBar`], [`AppBarButton`],
//! [`AppBarMenuItem`], [`SystemNavBar`], [`StartScreen`], [`AppList`], and
//! [`WpShell`] (aliased as [`PhoneShell`]).

use std::{cell::RefCell, collections::HashMap, rc::Rc};

use nsh_core::{
    AccessibilityState,
    element::input,
    prelude::*,
};

use crate::{
    foundation::{
        icons::{IconName, icon},
        motion::{
            SlideDirection, continuum_in, loops_paused, play_motion, press_tilt, slide_in,
            swivel_in, tile_tilt, timing_normal, transition_colors, wp_ease_out,
        },
        typography::{self, FONT_DISPLAY},
    },
    theme::{WpAccent, scoped_theme},
    tokens,
};

// ============================================================================
// StatusBar (WP SystemTray)
// ============================================================================

/// Props of [`StatusBar`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct StatusBarProps {
    /// Clock readout shown at the trailing edge (defaults to the current local `HH:MM` time).
    pub time: Prop<Option<SharedString>>,
    /// Cellular signal bar count (`0..=4`, default `4`).
    #[prop(default = 4)]
    pub signal: Prop<u32>,
    /// Whether the Wi-Fi indicator icon is shown (default `true`).
    #[prop(default = true)]
    pub wifi: Prop<bool>,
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

/// Windows Phone top `SystemTray` (`32pt` height) with signal, Wi-Fi, battery,
/// clock (`tabular_nums`), toggleable indeterminate progress indicator, and
/// tap/pull-down hooks to open Action Center.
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

    let signal_bars = move || {
        let strength = props.signal.get().min(4);
        let mut bars = view().flex_row().items_end().gap(px(2.0)).h(px(12.0));
        for level in 1..=4u32 {
            let h = 3.0 + (level as f32) * 2.2;
            let active = level <= strength;
            bars = bars.child(view().w(px(2.5)).h(px(h)).bg(move || {
                if active {
                    t.foreground()
                } else {
                    t.dim()
                }
            }));
        }
        bars
    };

    view()
        .role(AccessibilityRole::Button)
        .label("System status bar")
        .focusable(true)
        .cursor_pointer()
        .relative()
        .w_full()
        .h(px(tokens::STATUSBAR_H))
        .px(px(tokens::SPACE_4))
        .flex_row()
        .items_center()
        .justify_between()
        .bg(move || t.chrome())
        .text_color(move || t.foreground())
        .border_b_1()
        .border_color(move || t.border())
        .style_when(move || !props.visible.get(), |s| s.hidden())
        .on_press_down(move |ev: &PressEvent| {
            drag_start_y.set(Some(ev.position.y.0));
            pulled.set(false);
        })
        .on_mouse_move(move |ev: &MouseEvent| {
            if let Some(start_y) = drag_start_y.get_untracked()
                && !pulled.get_untracked()
                && ev.position.y.0 - start_y >= 16.0
            {
                pulled.set(true);
                cx.emit(StatusBarEvent::Pull);
            }
        })
        .on_press_up(move |_: &PressEvent| {
            drag_start_y.set(None);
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
                .flex_row()
                .items_center()
                .gap(px(tokens::SPACE_2))
                .child(dynamic(move || Some(signal_bars().into_element())))
                .child(when(
                    move || props.wifi.get(),
                    move || {
                        icon(IconName::Wifi)
                            .size(px(14.0))
                            .text_color(move || t.foreground())
                    },
                ))
                .child(dynamic(move || {
                    props.progress_text.get().map(|status| {
                        typography::caption(text(status))
                            .text_color(move || t.accent())
                            .into_element()
                    })
                }))
                .child(props.children),
        )
        .child(
            view()
                .flex_row()
                .items_center()
                .gap(px(tokens::SPACE_2))
                .child(
                    view()
                        .flex_row()
                        .items_center()
                        .gap(px(tokens::SPACE_1))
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
                        .child(
                            typography::caption(text(move || {
                                format!("{}%", props.battery.get().min(100))
                            }))
                            .tabular_nums()
                            .text_color(move || t.subtle()),
                        ),
                )
                .child(
                    typography::caption(text(move || {
                        props.time.get().unwrap_or_else(default_clock_text)
                    }))
                    .font_weight(FontWeight::SEMIBOLD)
                    .tabular_nums()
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
    /// Optional trailing or subtitle content in the header panel.
    pub children: Prop<Children>,
}

/// Windows Phone `TitlePanel`: uppercase `APPLICATION TITLE` kicker paired with a
/// `46pt` Light `page title` and `24pt` horizontal page margins.
#[component]
pub fn PageHeader(props: PageHeaderProps, _cx: Scope<NoEvent>) -> impl IntoElement {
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
            props.app_title.get().map(|kicker_text| {
                typography::kicker(text(kicker_text))
                    .text_color(move || t.foreground())
                    .into_element()
            })
        }))
        .child(
            view()
                .flex_row()
                .items_end()
                .justify_between()
                .gap(px(tokens::SPACE_3))
                .child(
                    typography::header(text(move || {
                        let raw = props.title.get();
                        if props.preserve_case.get() {
                            raw
                        } else {
                            raw.to_lowercase().into()
                        }
                    }))
                    .text_color(move || t.foreground())
                    .flex_1()
                    .min_w(px(0.0)),
                )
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
        scroll()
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
    preserve_case: Prop<bool>,
    select: Rc<dyn Fn(u32)>,
}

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
/// optional slow-parallax backdrop, and horizontally peeking [`PanoramaSection`]s.
#[component]
pub fn Panorama(props: PanoramaProps, cx: Scope<PanoramaEvent>) -> impl IntoElement {
    let t = scoped_theme();
    let own_active = signal(props.default_active.get_untracked());
    let active = computed(move || props.active.get().unwrap_or_else(|| own_active.get()));
    let sections = signal(Vec::<SharedString>::new());

    provide_context(PanoramaContext {
        sections,
        active,
        preserve_case: props.preserve_case,
        select: Rc::new(move |idx: u32| {
            if props.active.get_untracked().is_none() {
                own_active.set(idx);
            }
            cx.emit(PanoramaEvent::Change(idx));
        }),
    });

    let title_offset = move || {
        if reduce_motion() {
            px(0.0)
        } else {
            px(-(active.get() as f32) * 32.0)
        }
    };
    let backdrop_offset = move || {
        if reduce_motion() {
            px(0.0)
        } else {
            px(-(active.get() as f32) * 14.0)
        }
    };

    view()
        .relative()
        .w_full()
        .flex_1()
        .min_h(px(0.0))
        .overflow_hidden()
        .bg(move || t.background())
        .text_color(move || t.foreground())
        .child(dynamic(move || {
            props.backdrop.get().map(|slot| {
                timing_normal(
                    view()
                        .absolute()
                        .inset_0()
                        .opacity(0.28)
                        .translate_x(backdrop_offset)
                        .transition_transform(),
                )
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
                    timing_normal(
                        view()
                            .px(px(tokens::SPACE_6))
                            .pb(px(tokens::SPACE_2))
                            .translate_x(title_offset)
                            .transition_transform(),
                    )
                    .child(
                        typography::panorama_title(text(move || {
                            let raw = props.title.get();
                            if props.preserve_case.get() {
                                raw
                            } else {
                                raw.to_lowercase().into()
                            }
                        }))
                        .text_color(move || t.foreground())
                        .number_of_lines(1),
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
                                .flex_row()
                                .items_stretch()
                                .pl(px(tokens::SPACE_6))
                                .pr(px(tokens::SPACE_6 * 2.0))
                                .gap(px(tokens::SPACE_6))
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
    /// Explicit section width in points (defaults to `312pt` so the next section peeks in).
    #[prop(default = 312.0)]
    pub width: Prop<f32>,
    /// Content inside the section.
    pub children: Prop<Children>,
}

/// A horizontal peeking section inside [`Panorama`].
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

    view()
        .w(move || px(props.width.get().max(220.0)))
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
            scroll()
                .flex_1()
                .min_h(px(0.0))
                .scrollbar(false)
                .child(view().flex_col().gap(px(tokens::SPACE_3)).child(props.children)),
        )
}

// ============================================================================
// Pivot & PivotItem
// ============================================================================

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
/// `foreground` active / `dim` inactive headers and directional slide-in transitions.
#[component]
pub fn Pivot(props: PivotProps, cx: Scope<PivotEvent>) -> impl IntoElement {
    let t = scoped_theme();
    let own_active = signal(props.default_active.get_untracked());
    let entries = signal(Vec::<PivotEntry>::new());
    let direction = signal(SlideDirection::Right);

    let active = computed(move || {
        props.active.get().or_else(|| own_active.get()).or_else(|| {
            entries.with(|list| {
                list.iter()
                    .find(|e| !e.disabled.get())
                    .map(|e| e.value.clone())
            })
        })
    });

    let select: Rc<dyn Fn(SharedString)> = Rc::new(move |next: SharedString| {
        let current = untracked(|| active.get());
        if current.as_ref() == Some(&next) {
            return;
        }
        let dir = entries.with_untracked(|list| {
            let cur_i = current
                .as_ref()
                .and_then(|c| list.iter().position(|e| e.value == *c));
            let next_i = list.iter().position(|e| e.value == next);
            match (cur_i, next_i) {
                (Some(c), Some(n)) if n < c => SlideDirection::Left,
                _ => SlideDirection::Right,
            }
        });
        direction.set(dir);
        if props.active.get_untracked().is_none() {
            own_active.set(Some(next.clone()));
        }
        cx.emit(PivotEvent::Change(next));
    });

    provide_context(PivotContext {
        entries,
        active,
        direction,
    });

    let header_strip = scroll()
        .horizontal()
        .scrollbar(false)
        .w_full()
        .child(
            view()
                .role(AccessibilityRole::Tablist)
                .flex_row()
                .items_baseline()
                .px(px(tokens::SPACE_6))
                .gap(px(tokens::SPACE_6))
                .child(each(
                    entries,
                    |e: &PivotEntry| e.value.clone(),
                    move |entry, _| {
                        let e = entry.get_untracked();
                        let val = e.value.clone();
                        let val_press = val.clone();
                        let val_sel = val.clone();
                        let is_selected = computed(move || active.get().as_ref() == Some(&val_sel));
                        let disabled_prop = e.disabled;
                        let header_prop = e.header;
                        let is_disabled = move || disabled_prop.get();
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

    view()
        .w_full()
        .flex_1()
        .min_h(px(0.0))
        .flex_col()
        .bg(move || t.background())
        .text_color(move || t.foreground())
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

/// One section panel of a [`Pivot`], sliding in smoothly on activation.
#[component]
pub fn PivotItem(props: PivotItemProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let ctx = use_context::<PivotContext>();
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
    let is_active = computed(move || {
        ctx_active.is_none_or(|a| a.get().as_ref() == Some(&item_value))
    });

    let panel_motion = motion();
    effect(move || {
        if is_active.get()
            && let Some(dir) = ctx_dir
        {
            play_motion(&panel_motion, slide_in(dir.get_untracked(), 28.0));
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
}

#[derive(Clone, PartialEq)]
struct AppBarMenuSpec {
    id: u64,
    label: Prop<SharedString>,
    disabled: Prop<bool>,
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

    let drawer_motion = motion();
    effect(move || {
        if is_open.get() {
            play_motion(&drawer_motion, slide_in(SlideDirection::Bottom, 24.0));
        }
    });

    let btn_actions = actions.clone();
    let make_button_row = move || {
        let btn_actions = btn_actions.clone();
        view()
            .flex_row()
            .items_center()
            .justify_center()
            .gap(px(tokens::SPACE_6))
            .child(each(
                computed(move || buttons.with(|b| b.iter().take(4).cloned().collect::<Vec<_>>())),
                |b: &AppBarButtonSpec| b.id,
                move |spec, _| {
                    let s = spec.get_untracked();
                    let bid = s.id;
                    let btn_actions = btn_actions.clone();
                    let pressed = signal(false);
                    let is_disabled = move || s.disabled.get();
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
                                        } else {
                                            t.control_border()
                                        }
                                    })
                                    .bg(move || {
                                        if pressed.get() && !is_disabled() {
                                            t.contrast_bg()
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
                                            } else {
                                                t.foreground()
                                            }
                                        })
                                        .into_element()
                                })
                            })),
                        )
                        .child(
                            typography::caption(text(move || s.label.get().to_lowercase()))
                                .text_size(px(10.0))
                                .line_height(px(12.0))
                                .text_color(move || {
                                    if is_disabled() {
                                        t.disabled()
                                    } else {
                                        t.subtle()
                                    }
                                }),
                        )
                },
            ))
    };

    let make_ellipsis_btn = move || {
        view()
            .role(AccessibilityRole::Button)
            .label("More options")
            .focusable(true)
            .cursor_pointer()
            .px(px(tokens::SPACE_3))
            .min_h(px(40.0))
            .bg(AdaptiveColor::TRANSPARENT)
            .flex_row()
            .items_center()
            .justify_center()
            .hover(|s| s.bg(move || t.foreground().opacity(0.08)))
            .active(|s| press_tilt(s, || false))
            .on_press(move || set_open(!is_open.get_untracked()))
            .child(
                text("•••")
                    .text_size(px(16.0))
                    .font_weight(FontWeight::BOLD)
                    .text_color(move || t.foreground()),
            )
    };

    let expanded_btn_row = make_button_row.clone();
    let compact_btn_row = make_button_row;
    let menu_actions = actions.clone();

    view()
        .w_full()
        .flex_col()
        .bg(move || t.chrome())
        .border_t_1()
        .border_color(move || t.border())
        .child(view().hidden().child(props.children))
        .child(dynamic(move || {
            if is_open.get() {
                let menu_actions = menu_actions.clone();
                view()
                    .w_full()
                    .flex_col()
                    .bind_motion(&drawer_motion)
                    .child(
                        view()
                            .w_full()
                            .min_h(px(72.0))
                            .px(px(tokens::SPACE_4))
                            .py(px(tokens::SPACE_2))
                            .flex_row()
                            .items_center()
                            .justify_between()
                            .child(view().w(px(36.0)))
                            .child(expanded_btn_row())
                            .child(make_ellipsis_btn()),
                    )
                    .child(
                        view()
                            .w_full()
                            .px(px(tokens::SPACE_6))
                            .pb(px(tokens::SPACE_3))
                            .flex_col()
                            .child(each(
                                menu_items,
                                |m: &AppBarMenuSpec| m.id,
                                move |spec, _| {
                                    let m = spec.get_untracked();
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
                                },
                            )),
                    )
                    .into_element()
            } else {
                let compact_btn_row = compact_btn_row.clone();
                view()
                    .w_full()
                    .style_with(move |s| {
                        if props.mode.get() == AppBarMode::Mini {
                            s.h(px(tokens::APPBAR_MINI_H)).px(px(tokens::SPACE_4))
                        } else {
                            s.min_h(px(72.0))
                                .px(px(tokens::SPACE_4))
                                .py(px(tokens::SPACE_2))
                        }
                    })
                    .flex_row()
                    .items_center()
                    .justify_between()
                    .child(view().w(px(36.0)))
                    .child(when(
                        move || props.mode.get() == AppBarMode::Default,
                        move || compact_btn_row(),
                    ))
                    .child(make_ellipsis_btn())
                    .into_element()
            }
        }))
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

// ============================================================================
// SystemNavBar (Hardware / Software Back, Start, Search Keys)
// ============================================================================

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
    /// Search (magnifying glass) button tapped.
    Search,
}

/// Windows Phone hardware/software bottom navigation bar with Back, Start, and
/// Search keys. Long-pressing Back emits `TaskSwitcher`.
#[component]
pub fn SystemNavBar(props: SystemNavBarProps, cx: Scope<SystemNavBarEvent>) -> impl IntoElement {
    let t = scoped_theme();
    let long_pressed = signal(false);

    let key_btn = |ic: IconName, a11y: &'static str| {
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
        .child(icon(ic).size(px(20.0)).text_color(move || t.foreground()))
    };

    let back_btn = key_btn(IconName::ArrowLeft, "Back (hold for Task Switcher)")
        .opacity(move || if props.can_go_back.get() { 1.0_f32 } else { 0.45_f32 })
        .on_press_down(move |_: &PressEvent| {
            long_pressed.set(false);
        })
        .on_long_press(move || {
            long_pressed.set(true);
            cx.emit(SystemNavBarEvent::TaskSwitcher);
        })
        .on_press(move || {
            if long_pressed.get_untracked() {
                long_pressed.set(false);
            } else {
                cx.emit(SystemNavBarEvent::Back);
            }
        });

    let start_btn = key_btn(IconName::Grid, "Start")
        .on_press(move || cx.emit(SystemNavBarEvent::Start));

    let search_btn = key_btn(IconName::Search, "Search")
        .on_press(move || cx.emit(SystemNavBarEvent::Search));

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
}

/// Props of [`AppList`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct AppListProps {
    /// Application descriptors grouped alphabetically A–Z.
    #[prop(default)]
    pub apps: Prop<Vec<AppListItem>>,
    /// Controlled search filter string.
    pub query: Prop<Option<SharedString>>,
    /// Shows the top Metro search filter input when `true` (default `true`).
    #[prop(default = true)]
    pub searchable: Prop<bool>,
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

/// Windows Phone 8 right-swipe A–Z grouped app launcher with accent letter
/// square headers, search filter, and tap-to-launch / pin-to-start actions.
#[component]
pub fn AppList(props: AppListProps, cx: Scope<AppListEvent>) -> impl IntoElement {
    let t = scoped_theme();
    let own_query = signal(SharedString::from(""));
    let active_query = computed(move || props.query.get().unwrap_or_else(|| own_query.get()));
    let jump_open = signal(false);
    let jumped_letter = signal(None::<SharedString>);

    let grouped = computed(move || {
        let q = active_query.get().trim().to_lowercase();
        let mut items = props.apps.get();
        items.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
        let mut groups: Vec<(SharedString, Vec<AppListItem>)> = Vec::new();
        for item in items {
            if !q.is_empty() && !item.name.to_lowercase().contains(&q) {
                continue;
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
        groups
    });

    let search_bar = when(
        move || props.searchable.get(),
        move || {
            view()
                .w_full()
                .px(px(tokens::SPACE_4))
                .py(px(tokens::SPACE_2))
                .child(
                    view()
                        .w_full()
                        .h(px(40.0))
                        .px(px(tokens::SPACE_3))
                        .bg(move || t.input_idle())
                        .border_1()
                        .border_color(move || t.border())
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
                                .text_color(move || t.input_fg())
                                .on_change(move |next: &str| {
                                    let s: SharedString = next.to_owned().into();
                                    jumped_letter.set(None);
                                    if props.query.get_untracked().is_none() {
                                        own_query.set(s.clone());
                                    }
                                    cx.emit(AppListEvent::QueryChange(s));
                                }),
                        ),
                )
        },
    );

    let jump_overlay = when(
        move || jump_open.get(),
        move || {
            let available: Vec<SharedString> = grouped.with(|g| g.iter().map(|(k, _)| k.clone()).collect());
            let mut letters: Vec<SharedString> = vec!["#".into()];
            for ch in 'a'..='z' {
                letters.push(ch.to_string().into());
            }
            view()
                .absolute()
                .inset_0()
                .bg(move || t.scrim())
                .p(px(tokens::SPACE_6))
                .flex_col()
                .justify_center()
                .child(
                    view()
                        .grid()
                        .grid_cols(4)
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
            scroll()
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
                                let letter_hdr = letter.clone();
                                let group_apps = computed(move || group.with(|(_, apps)| apps.clone()));
                                view()
                                    .flex_col()
                                    .gap(px(tokens::SPACE_2))
                                    .child(
                                        view()
                                            .role(AccessibilityRole::Button)
                                            .focusable(true)
                                            .cursor_pointer()
                                            .size(px(44.0))
                                            .border_2()
                                            .border_color(move || t.accent())
                                            .flex_row()
                                            .items_end()
                                            .justify_start()
                                            .pl(px(6.0))
                                            .pb(px(2.0))
                                            .on_press(move || jump_open.set(true))
                                            .child(
                                                typography::title(text(letter_hdr))
                                                    .text_color(move || t.accent()),
                                            ),
                                    )
                                    .child(each(
                                        group_apps,
                                        |app: &AppListItem| app.id.clone(),
                                        move |app_sig, _| {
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
                                                        .on_press(move || {
                                                            let id = app_sig.with_untracked(|a| {
                                                                a.id.clone()
                                                            });
                                                            cx.emit(AppListEvent::Launch(id));
                                                        })
                                                        .child(
                                                            view()
                                                                .size(px(40.0))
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
                                                                    .size(px(22.0))
                                                                    .text_color(tile_fg)
                                                                    .into_element()
                                                                })),
                                                        )
                                                        .child(
                                                            typography::subtitle(text(move || {
                                                                app_sig.with(|a| a.name.clone())
                                                            }))
                                                            .text_color(move || t.foreground())
                                                            .number_of_lines(1),
                                                        ),
                                                )
                                                .child(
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
                                                        .flex_row()
                                                        .items_center()
                                                        .justify_center()
                                                        .hover(|s| {
                                                            s.bg(move || t.foreground().opacity(0.08))
                                                        })
                                                        .on_press(move || {
                                                            let id = app_sig.with_untracked(|a| {
                                                                a.id.clone()
                                                            });
                                                            cx.emit(AppListEvent::PinToStart(id));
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
                                                        })),
                                                )
                                        },
                                    ))
                            },
                        ))
                        .child(props.children),
                ),
        )
        .child(jump_overlay)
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
}

/// Pinned tile model for data-driven [`StartScreen`] grids.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
pub struct StartTileItem {
    /// Unique identifier for launch/unpin/resize callbacks.
    pub id: SharedString,
    /// Tile label.
    pub title: SharedString,
    /// Tile size (`small`, `medium`, `wide`).
    #[prop(default)]
    pub size: StartTileSize,
    /// Tile icon.
    pub icon: Option<IconName>,
    /// Optional numeric badge counter.
    pub count: Option<u32>,
    /// Optional WP8 accent override.
    pub accent: Option<WpAccent>,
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
    /// User cycled/resized a tile (`small` -> `medium` -> `wide`).
    #[args(id, size)]
    Resize(SharedString, StartTileSize),
    /// User pinned an app from the integrated AppList.
    #[args(id)]
    Pin(SharedString),
}

fn next_tile_size(size: StartTileSize) -> StartTileSize {
    match size {
        StartTileSize::Small => StartTileSize::Medium,
        StartTileSize::Medium => StartTileSize::Wide,
        StartTileSize::Wide => StartTileSize::Small,
    }
}

/// Windows Phone 8 Start Screen hosting a customizable Live Tile grid (pin/unpin/resize)
/// with horizontal toggle/swipe into the A–Z [`AppList`].
#[component]
pub fn StartScreen(props: StartScreenProps, cx: Scope<StartScreenEvent>) -> impl IntoElement {
    let t = scoped_theme();
    let own_view = signal(props.default_view.get_untracked());
    let own_editing = signal(false);
    let active_view = computed(move || props.view.get().unwrap_or_else(|| own_view.get()));
    let is_editing = computed(move || props.editing.get().unwrap_or_else(|| own_editing.get()));

    let switch_view = move |next: StartScreenView| {
        if props.view.get_untracked().is_none() {
            own_view.set(next);
        }
        cx.emit(StartScreenEvent::ViewChange(next));
    };

    let pane_motion = motion();
    effect(move || {
        let dir = match active_view.get() {
            StartScreenView::Start => SlideDirection::Left,
            StartScreenView::AppList => SlideDirection::Right,
        };
        play_motion(&pane_motion, slide_in(dir, 36.0));
    });

    #[derive(Clone, PartialEq)]
    enum StartMosaicSlot {
        Single(StartTileItem),
        SmallQuad(Vec<StartTileItem>),
    }

    fn slot_key(slot: &StartMosaicSlot) -> SharedString {
        match slot {
            StartMosaicSlot::Single(t) => format!("{}:{:?}", t.id, t.size).into(),
            StartMosaicSlot::SmallQuad(items) => items
                .iter()
                .map(|t| format!("{}:{:?}", t.id, t.size))
                .collect::<Vec<_>>()
                .join("|")
                .into(),
        }
    }

    let packed_slots = computed(move || {
        let items = props.tiles.get();
        let mut slots: Vec<StartMosaicSlot> = Vec::new();
        let mut small_buf: Vec<StartTileItem> = Vec::new();
        for item in items {
            if item.size == StartTileSize::Small {
                small_buf.push(item);
                if small_buf.len() == 4 {
                    slots.push(StartMosaicSlot::SmallQuad(std::mem::take(&mut small_buf)));
                }
            } else {
                if !small_buf.is_empty() {
                    slots.push(StartMosaicSlot::SmallQuad(std::mem::take(&mut small_buf)));
                }
                slots.push(StartMosaicSlot::Single(item));
            }
        }
        if !small_buf.is_empty() {
            slots.push(StartMosaicSlot::SmallQuad(small_buf));
        }
        slots
    });

    let render_tile = move |tile_sig: Memo<StartTileItem>, sz: StartTileSize| {
        let (w, h) = match sz {
            StartTileSize::Small => (84.0, 84.0),
            StartTileSize::Medium => (176.0, 176.0),
            StartTileSize::Wide => (360.0, 176.0),
        };
        let tile_bg = move || {
            tile_sig
                .with(|item| item.accent)
                .map(|a| {
                    let c = crate::theme::Theme::dark(a).accent;
                    AdaptiveColor::new(c, c)
                })
                .unwrap_or_else(|| t.accent())
        };
        let tile_fg = move || {
            tile_sig
                .with(|item| item.accent)
                .map(|a| {
                    let c = crate::theme::Theme::dark(a).on_accent;
                    AdaptiveColor::new(c, c)
                })
                .unwrap_or_else(|| t.on_accent())
        };
        let norm = signal((0.0_f32, 0.0_f32));
        view()
            .relative()
            .w(px(w))
            .h(px(h))
            .bg(tile_bg)
            .text_color(tile_fg)
            .role(AccessibilityRole::Button)
            .focusable(true)
            .cursor_pointer()
            .on_mouse_move(move |ev: &MouseEvent| {
                let nx = ((ev.position.x.0 / w) * 2.0 - 1.0).clamp(-1.0, 1.0);
                let ny = ((ev.position.y.0 / h) * 2.0 - 1.0).clamp(-1.0, 1.0);
                norm.set((nx, ny));
            })
            .active(move |s| tile_tilt(s, move || norm.get(), || false))
            .on_press(move || {
                let id = tile_sig.with_untracked(|item| item.id.clone());
                cx.emit(StartScreenEvent::Launch(id));
            })
            .child(if sz == StartTileSize::Small {
                view()
                    .relative()
                    .size_full()
                    .p(px(tokens::SPACE_2))
                    .flex_col()
                    .items_center()
                    .justify_center()
                    .child(dynamic(move || {
                        icon(tile_sig.with(|item| item.icon).unwrap_or(IconName::Grid))
                            .size(px(30.0))
                            .text_color(tile_fg)
                            .into_element()
                    }))
                    .child(dynamic(move || {
                        tile_sig.with(|item| item.count).map(|c| {
                            view()
                                .absolute()
                                .top(px(4.0))
                                .right(px(6.0))
                                .child(
                                    typography::caption(text(c.to_string()))
                                        .font_weight(FontWeight::BOLD)
                                        .tabular_nums()
                                        .text_color(tile_fg),
                                )
                                .into_element()
                        })
                    }))
                    .into_element()
            } else {
                view()
                    .size_full()
                    .p(px(tokens::SPACE_3))
                    .flex_col()
                    .justify_between()
                    .child(
                        view()
                            .flex_row()
                            .items_start()
                            .justify_between()
                            .child(dynamic(move || {
                                icon(tile_sig.with(|item| item.icon).unwrap_or(IconName::Grid))
                                    .size(px(36.0))
                                    .text_color(tile_fg)
                                    .into_element()
                            }))
                            .child(dynamic(move || {
                                tile_sig.with(|item| item.count).map(|c| {
                                    typography::title(text(c.to_string()))
                                        .tabular_nums()
                                        .text_color(tile_fg)
                                        .into_element()
                                })
                            })),
                    )
                    .child(
                        typography::body(text(move || tile_sig.with(|item| item.title.clone())))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(tile_fg)
                            .number_of_lines(1),
                    )
                    .into_element()
            })
            .child(when(
                move || is_editing.get(),
                move || {
                    view()
                        .absolute()
                        .top(px(4.0))
                        .right(px(4.0))
                        .flex_row()
                        .gap(px(4.0))
                        .child(
                            view()
                                .role(AccessibilityRole::Button)
                                .label("Resize tile")
                                .cursor_pointer()
                                .size(px(24.0))
                                .bg(move || t.background())
                                .border_1()
                                .border_color(move || t.control_border())
                                .flex_row()
                                .items_center()
                                .justify_center()
                                .on_press(move || {
                                    let id = tile_sig.with_untracked(|item| item.id.clone());
                                    cx.emit(StartScreenEvent::Resize(id, next_tile_size(sz)));
                                })
                                .child(
                                    icon(IconName::Maximize)
                                        .size(px(12.0))
                                        .text_color(move || t.foreground()),
                                ),
                        )
                        .child(
                            view()
                                .role(AccessibilityRole::Button)
                                .label("Unpin tile")
                                .cursor_pointer()
                                .size(px(24.0))
                                .bg(move || t.background())
                                .border_1()
                                .border_color(move || t.control_border())
                                .flex_row()
                                .items_center()
                                .justify_center()
                                .on_press(move || {
                                    let id = tile_sig.with_untracked(|item| item.id.clone());
                                    cx.emit(StartScreenEvent::Unpin(id));
                                })
                                .child(
                                    icon(IconName::Unpin)
                                        .size(px(12.0))
                                        .text_color(move || t.foreground()),
                                ),
                        )
                },
            ))
    };

    let make_start_pane = move || {
        view()
            .flex_1()
            .min_h(px(0.0))
            .overflow_hidden()
            .flex_col()
            .child(
                scroll()
                    .flex_1()
                    .min_h(px(0.0))
                    .overflow_hidden()
                    .scrollbar(false)
                    .child(
                        view()
                            .flex_col()
                            .p(px(tokens::SPACE_4))
                            .gap(px(tokens::SPACE_4))
                            .child(
                                view()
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
                                                if props.editing.get_untracked().is_none() {
                                                    own_editing.update(|e| *e = !*e);
                                                }
                                            })
                                            .child(
                                                typography::caption(text(move || {
                                                    if is_editing.get() {
                                                        "done"
                                                    } else {
                                                        "customize"
                                                    }
                                                }))
                                                .text_color(move || t.foreground()),
                                            ),
                                    ),
                            )
                            .child(
                                view()
                                    .w_full()
                                    .max_w(px(360.0))
                                    .flex_row()
                                    .flex_wrap()
                                    .gap(px(tokens::SPACE_2))
                                    .child(each(packed_slots, slot_key, move |slot_sig, _| {
                                        let slot_kind = slot_sig.get_untracked();
                                        match slot_kind {
                                            StartMosaicSlot::Single(initial_tile) => {
                                                let sz = initial_tile.size;
                                                let tile_memo = computed(move || match slot_sig.get() {
                                                    StartMosaicSlot::Single(item) => item,
                                                    _ => initial_tile.clone(),
                                                });
                                                render_tile(tile_memo, sz).into_element()
                                            }
                                            StartMosaicSlot::SmallQuad(_) => {
                                                let quad_items = computed(move || match slot_sig.get() {
                                                    StartMosaicSlot::SmallQuad(list) => list,
                                                    _ => Vec::new(),
                                                });
                                                view()
                                                    .w(px(176.0))
                                                    .grid()
                                                    .grid_cols(2)
                                                    .gap(px(tokens::SPACE_2))
                                                    .child(each(
                                                        quad_items,
                                                        |item: &StartTileItem| {
                                                            format!("{}:{:?}", item.id, item.size)
                                                        },
                                                        move |item_sig, _| {
                                                            let tile_memo = computed(move || {
                                                                item_sig.get()
                                                            });
                                                            render_tile(
                                                                tile_memo,
                                                                StartTileSize::Small,
                                                            )
                                                        },
                                                    ))
                                                    .into_element()
                                            }
                                        }
                                    }))
                                    .child(props.children),
                            ),
                    ),
            )
            .child(
                view()
                    .w_full()
                    .flex_shrink_0()
                    .px(px(tokens::SPACE_4))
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
                            .on_press(move || switch_view(StartScreenView::AppList))
                            .active(|s| press_tilt(s, || false))
                            .child(
                                typography::body(text("all apps"))
                                    .text_color(move || t.subtle()),
                            )
                            .child(
                                view()
                                    .size(px(36.0))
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
            )
    };

    let make_apps_pane = move || {
        view()
            .flex_1()
            .min_h(px(0.0))
            .overflow_hidden()
            .flex_col()
            .child(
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
                            .on_press(move || switch_view(StartScreenView::Start))
                            .child(
                                icon(IconName::ArrowLeft)
                                    .size(px(18.0))
                                    .text_color(move || t.foreground()),
                            ),
                    )
                    .child(typography::kicker(text("apps")).text_color(move || t.subtle())),
            )
            .child(dynamic(move || match props.app_list.get() {
                Some(slot) => view()
                    .flex_1()
                    .min_h(px(0.0))
                    .slot(Some(slot), |s| s)
                    .into_element(),
                None => app_list()
                    .apps(move || props.apps.get())
                    .on_launch(move |id: &SharedString| cx.emit(StartScreenEvent::Launch(id.clone())))
                    .on_pin_to_start(move |id: &SharedString| {
                        cx.emit(StartScreenEvent::Pin(id.clone()))
                    })
                    .into_element(),
            }))
    };

    view()
        .w_full()
        .flex_1()
        .min_h(px(0.0))
        .overflow_hidden()
        .flex_col()
        .bg(move || t.background())
        .text_color(move || t.foreground())
        .bind_motion(&pane_motion)
        .child(dynamic(move || match active_view.get() {
            StartScreenView::Start => make_start_pane().into_element(),
            StartScreenView::AppList => make_apps_pane().into_element(),
        }))
}

// ============================================================================
// WpShell (and Rust alias PhoneShell)
// ============================================================================

/// Runtime controller provided by [`WpShell`] so descendant views can toggle
/// system overlays (`ActionCenter`, `LockScreen`, `TaskSwitcher`).
#[derive(Clone)]
pub struct WpShellController {
    action_center: Memo<bool>,
    locked: Memo<bool>,
    task_switcher: Memo<bool>,
    set_action_center: Rc<dyn Fn(bool)>,
    set_locked: Rc<dyn Fn(bool)>,
    set_task_switcher: Rc<dyn Fn(bool)>,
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
    /// Hardware/software Back button pressed when no system overlay intercepted it.
    Back,
    /// Hardware/software Start button pressed.
    Start,
    /// Hardware/software Search button pressed.
    Search,
}

/// Full Windows Phone 8.1 system shell composing [`StatusBar`], main viewport,
/// optional [`ApplicationBar`], [`SystemNavBar`], and system overlays
/// (`actionCenter`, `lockScreen`, `taskSwitcher`).
#[component]
pub fn WpShell(props: WpShellProps, cx: Scope<WpShellEvent>) -> impl IntoElement {
    let t = scoped_theme();
    let own_ac = signal(false);
    let own_locked = signal(false);
    let own_ts = signal(false);

    let ac_open = computed(move || props.action_center_open.get().unwrap_or_else(|| own_ac.get()));
    let is_locked = computed(move || props.locked.get().unwrap_or_else(|| own_locked.get()));
    let ts_open = computed(move || props.task_switcher_open.get().unwrap_or_else(|| own_ts.get()));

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

    provide_context(WpShellController {
        action_center: ac_open,
        locked: is_locked,
        task_switcher: ts_open,
        set_action_center: set_ac.clone(),
        set_locked: set_locked.clone(),
        set_task_switcher: set_ts.clone(),
    });

    let ac_motion = motion();
    effect(move || {
        if ac_open.get() {
            play_motion(&ac_motion, slide_in(SlideDirection::Top, 48.0));
        }
    });

    let ts_motion = motion();
    effect(move || {
        if ts_open.get() {
            play_motion(&ts_motion, continuum_in());
        }
    });

    let lock_motion = motion();
    effect(move || {
        if is_locked.get() {
            play_motion(&lock_motion, swivel_in());
        }
    });

    let set_ac_tap = set_ac.clone();
    let set_ac_pull = set_ac.clone();
    let set_ac_nav = set_ac.clone();
    let set_ts_nav = set_ts.clone();
    let set_locked_unlock = set_locked.clone();

    view()
        .relative()
        .w_full()
        .h_full()
        .flex_col()
        .overflow_hidden()
        .bg(move || t.background())
        .text_color(move || t.foreground())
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
                    move || ac_open.get() && props.action_center.get().is_some(),
                    move || {
                        view()
                            .absolute()
                            .inset_0()
                            .bg(move || t.scrim())
                            .flex_col()
                            .bind_motion(&ac_motion)
                            .slot(props.action_center.get(), |s| s)
                    },
                ))
                .child(when(
                    move || ts_open.get() && props.task_switcher.get().is_some(),
                    move || {
                        view()
                            .absolute()
                            .inset_0()
                            .bg(move || t.background())
                            .flex_col()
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
                        cx.emit(WpShellEvent::Start);
                    })
                    .on_search(move || {
                        set_ac_search(false);
                        set_ts_search(false);
                        cx.emit(WpShellEvent::Search);
                    })
            },
        ))
        .child(when(
            move || is_locked.get(),
            move || {
                let set_locked_unlock = set_locked_unlock.clone();
                view()
                    .absolute()
                    .inset_0()
                    .bg(move || t.background())
                    .flex_col()
                    .bind_motion(&lock_motion)
                    .child(dynamic(move || match props.lock_screen.get() {
                        Some(slot) => view().size_full().slot(Some(slot), |s| s).into_element(),
                        None => {
                            let set_locked_unlock = set_locked_unlock.clone();
                            view()
                                .size_full()
                                .p(px(tokens::SPACE_6))
                                .flex_col()
                                .justify_between()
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
                                                .tabular_nums()
                                                .text_color(move || t.foreground()),
                                        )
                                        .child(
                                            typography::title(text("tap to unlock"))
                                                .text_color(move || t.subtle()),
                                        ),
                                )
                                .into_element()
                        }
                    }))
            },
        ))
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
        .register::<Pivot>()
        .register::<PivotItem>()
        .register::<ApplicationBar>()
        .register::<AppBarButton>()
        .register::<AppBarMenuItem>()
        .register::<SystemNavBar>()
        .register::<StartScreen>()
        .register::<AppList>()
        .register::<WpShell>();
}
