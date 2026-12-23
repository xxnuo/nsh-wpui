//! Windows Phone (Metro & Modern UI) picker controls: [`Select`] ([`ListPicker`]),
//! [`NativeSelect`], [`Calendar`], [`DatePicker`], and [`TimePicker`]
//! ([`TimeField`]).

use chrono::{Datelike, NaiveDate, NaiveTime, Timelike};
use nsh_base::{CalendarValue, calendar as base_calendar, select as base_select};
use nsh_core::{
    KeyEvent,
    element::{IntoProp, Style, StyleRefinement, TextPartStyle, locale_settings, overlay},
    prelude::*,
};

use crate::{
    foundation::{
        feedback::{WpHaptic, trigger_haptic},
        icons::{IconName, icon},
        interaction::{
            attach_drum_gestures, ime_bottom_inset, safe_left, safe_right, touch_hit_slop,
        },
        motion,
        shorthand::ControlSize,
    },
    theme::scoped_theme,
    tokens,
    ui::fields::{
        Controllable, clear_field_context, current_field, input, spoken_label,
    },
};

pub use crate::ui::fields::SelectItem;
pub use nsh_base::{
    CalendarEntry, CalendarItemKind, Date, DatePickerValue, DateTime, HourCycle, Matcher,
    PickedDate, SelectValue, TimeOfDay, TimePrecision, YearRange,
};

const LIST_PICKER_BORDER: f32 = 2.5;

fn picker_height(size: ControlSize) -> f32 {
    match size {
        ControlSize::Small => 32.0,
        ControlSize::Medium => tokens::TOUCH_TARGET,
        ControlSize::Large => 48.0,
    }
}

fn today_naive() -> NaiveDate {
    let ms = nsh_core::time::unix_ms();
    let utc = chrono::DateTime::from_timestamp_millis(ms as i64).unwrap_or_default();
    #[cfg(not(target_arch = "wasm32"))]
    {
        use chrono::TimeZone;
        chrono::Local
            .from_utc_datetime(&utc.naive_utc())
            .date_naive()
    }
    #[cfg(target_arch = "wasm32")]
    {
        utc.date_naive()
    }
}

fn days_in_month(year: i32, month: u32) -> u32 {
    let (ny, nm) = if month >= 12 {
        (year + 1, 1)
    } else {
        (year, month + 1)
    };
    NaiveDate::from_ymd_opt(ny, nm, 1)
        .and_then(|d| d.pred_opt())
        .map(|d| d.day())
        .unwrap_or(30)
}

fn effective_hour_cycle(hc: Option<HourCycle>) -> HourCycle {
    hc.unwrap_or_else(|| {
        if locale_settings().hour_cycle.twelve_hour() {
            HourCycle::H12
        } else {
            HourCycle::H23
        }
    })
}

/// Circular AppBar icon button used in full-screen Metro DatePicker / TimePicker / ListPicker.
fn metro_appbar_circle_button(
    t: crate::theme::WpThemeHandle,
    icon_name: IconName,
    label_fn: impl Fn() -> SharedString + 'static,
    on_click: impl Fn() + 'static,
) -> View {
    motion::transition_colors(
        view()
            .role(AccessibilityRole::Button)
            .label(label_fn)
            .w(px(40.0))
            .h(px(40.0))
            .rounded_full()
            .border(px(tokens::BORDER))
            .border_color(move || t.control_border())
            .text_color(move || t.foreground())
            .items_center()
            .justify_center()
            .cursor(Cursor::Pointer)
            .hover(move |s| {
                s.bg(move || t.accent())
                    .border_color(move || t.accent())
                    .text_color(move || t.on_accent())
            })
            .active(move |s| {
                s.bg(move || t.contrast_bg())
                    .border_color(move || t.contrast_bg())
                    .text_color(move || t.contrast_fg())
            })
            .on_press(on_click),
    )
    .child(icon(icon_name).size(px(20.0)))
}

// ===========================================================================
// Select / ListPicker
// ===========================================================================

/// Presentation mode for [`Select`] (`ListPicker`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, PropEnum)]
#[non_exhaustive]
pub enum SelectMode {
    /// Inline dropdown when `<= 5` items, full-screen Metro modal when `> 5` items.
    #[default]
    Auto,
    /// Always open as an inline dropdown anchored to the trigger.
    Inline,
    /// Always open as a full-screen Windows Phone `ListPicker` overlay.
    FullScreen,
}

/// Props for [`Select`] (`ListPicker`).
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SelectProps {
    /// Selectable options.
    #[prop(default)]
    pub items: Prop<Vec<SelectItem>>,
    /// Controlled selected value (`null` for none; omit for uncontrolled).
    #[prop(default)]
    pub value: Prop<SelectValue>,
    /// Initial selected value when uncontrolled.
    pub default_value: Prop<Option<SharedString>>,
    /// Controlled open state.
    pub open: Prop<Option<bool>>,
    /// Initial open state when uncontrolled.
    #[prop(default)]
    pub default_open: Prop<bool>,
    /// Presentation mode (`auto`, `inline`, `full-screen`).
    #[prop(default)]
    pub mode: Prop<SelectMode>,
    /// Maximum item count that expands inline in `Auto` mode before switching to full-screen `ListPickerPage` (WPToolkit `ItemCountThreshold`, default `5`).
    pub expansion_threshold: Prop<Option<usize>>,
    /// Optional WPToolkit `Header` label rendered in `PhoneTextSubtleStyle` above the trigger (takes precedence over `label` when set).
    pub header: Prop<Option<SharedString>>,
    /// Optional uppercase header shown on the full-screen `ListPickerPage` overlay (WPToolkit `FullModeHeader`).
    pub full_mode_header: Prop<Option<SharedString>>,
    /// Optional header label shown above the trigger and in full-screen picker mode when `header` is omitted.
    pub label: Prop<Option<SharedString>>,
    /// Placeholder text shown when nothing is selected.
    pub placeholder: Prop<Option<SharedString>>,
    /// Adds a search input inside the dropdown or full-screen picker.
    #[prop(default)]
    pub searchable: Prop<bool>,
    /// Size tier (`sm`, `md`, `lg`).
    #[prop(default)]
    pub size: Prop<ControlSize>,
    /// Disables opening and selection.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Draws the `3px` red WP validation error bar.
    #[prop(default)]
    pub invalid: Prop<bool>,
    /// Accessible name read by screen readers.
    pub accessibility_label: Prop<Option<SharedString>>,
}

/// Events emitted by [`Select`] (`ListPicker`).
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SelectEvent {
    /// Fired when the selected option changes.
    #[args(value)]
    Change(Option<SharedString>),
    /// Fired when the picker opens or closes.
    #[args(open)]
    OpenChange(bool),
}

/// Windows Phone `ListPicker` (`Select`): renders an inline Metro dropdown when
/// `items.len() <= 5` (or `mode = Inline`) and a full-screen Metro picker overlay
/// when `items.len() > 5` (or `mode = FullScreen`).
///
/// Preferred Windows Phone control for compact single-choice settings where
/// an iOS-style segmented control would otherwise be used. For 2-7 choices that
/// should remain visible simultaneously, consider
/// [`RadioGroup`](crate::ui::choices::RadioGroup).
#[component]
pub fn Select(props: SelectProps, cx: Scope<SelectEvent>) -> impl IntoElement {
    let t = scoped_theme();
    let field_cx = current_field();
    let disabled = computed(move || {
        props.disabled.get() || field_cx.is_some_and(|f| f.disabled.get())
    });
    let invalid = computed(move || props.invalid.get() || field_cx.is_some_and(|f| f.invalid.get()));
    let own_val = signal(props.default_value.get_untracked());
    let current_val = computed(move || match props.value.get() {
        SelectValue::Uncontrolled => own_val.get(),
        SelectValue::Controlled(v) => v,
    });
    let own_open = signal(props.default_open.get_untracked());
    let is_open = move || props.open.get().unwrap_or_else(|| own_open.get());

    let set_open = move |next: bool| {
        if next && disabled.get_untracked() {
            return;
        }
        if props.open.get_untracked().is_none() {
            own_open.set(next);
        }
        cx.emit(SelectEvent::OpenChange(next));
    };

    let choose_value = move |next: Option<SharedString>| {
        if props.value.get_untracked() == SelectValue::Uncontrolled {
            own_val.set(next.clone());
        }
        cx.emit(SelectEvent::Change(next));
        set_open(false);
    };

    let shown_label = computed(move || {
        let cur = current_val.get()?;
        props.items.with(|items| {
            items
                .iter()
                .find(|item| item.value == cur)
                .map(|item| item.label.clone())
        })
    });

    let effective_header = move || {
        props
            .header
            .get()
            .filter(|s| !s.is_empty())
            .or_else(|| props.label.get().filter(|s| !s.is_empty()))
    };

    let use_fullscreen = move || {
        let threshold = props.expansion_threshold.get().unwrap_or(5);
        match props.mode.get() {
            SelectMode::Inline => false,
            SelectMode::FullScreen => true,
            SelectMode::Auto => props.items.with(|v| v.len() > threshold),
        }
    };

    let a11y_label = spoken_label(props.accessibility_label);
    let size = props.size;

    let build_trigger = move || {
        let has_val = move || shown_label.with(Option::is_some);
        motion::transition_colors(
            view()
                .flex_row()
                .items_center()
                .justify_between()
                .gap(px(tokens::SPACE_2))
                .w_full()
                .h(move || px(picker_height(size.get())))
                .px(px(tokens::SPACE_3))
                .rounded(px(tokens::RADIUS))
                .border(move || {
                    if is_open() || invalid.get() {
                        px(LIST_PICKER_BORDER)
                    } else {
                        px(tokens::HAIRLINE)
                    }
                })
                .border_l(move || {
                    if invalid.get() {
                        px(tokens::ACCENT_BAR)
                    } else if is_open() {
                        px(LIST_PICKER_BORDER)
                    } else {
                        px(tokens::HAIRLINE)
                    }
                })
                .border_color(move || {
                    if invalid.get() {
                        t.danger()
                    } else if disabled.get() {
                        t.disabled()
                    } else if is_open() {
                        t.accent()
                    } else {
                        t.input_idle_border()
                    }
                })
                .bg(move || {
                    if disabled.get() {
                        t.inset()
                    } else if is_open() {
                        t.input_bg()
                    } else {
                        t.input_idle()
                    }
                })
                .focus_visible(move |s| {
                    s.border_color(move || if invalid.get() { t.danger() } else { t.accent() })
                }),
        )
        .child(
            text(move || {
                shown_label
                    .get()
                    .or_else(|| props.placeholder.get())
                    .unwrap_or_else(|| SharedString::from("Select an option"))
            })
            .flex_1()
            .min_w(px(0.0))
            .number_of_lines(1)
            .font_family(tokens::font_body())
            .text_size(px(tokens::TYPE_BODY))
            .text_color(move || {
                if disabled.get() {
                    t.disabled()
                } else if has_val() {
                    t.foreground()
                } else {
                    t.subtle()
                }
            }),
        )
        .child(dynamic(move || {
            icon(if is_open() {
                IconName::ChevronUp
            } else {
                IconName::ChevronDown
            })
            .size(px(16.0))
            .text_color(move || {
                if disabled.get() {
                    t.disabled()
                } else {
                    t.foreground()
                }
            })
        }))
    };

    let search_query = signal(SharedString::default());

    let inline_view = move || {
        view()
            .w_full()
            .flex_col()
            .child(
                build_trigger()
                    .role(AccessibilityRole::Combobox)
                    .disabled(move || disabled.get())
                    .focusable(move || !disabled.get())
                    .optional_label(move || a11y_label().or_else(effective_header))
                    .accessibility_described_by_target(move || {
                        field_cx.and_then(|f| f.described_by.get())
                    })
                    .accessibility_state(move || AccessibilityState {
                        expanded: Some(is_open()),
                        has_popup: true,
                        disabled: disabled.get(),
                        ..AccessibilityState::default()
                    })
                    .on_press(move || {
                        if !untracked(|| disabled.get()) {
                            let opening = !untracked(is_open);
                            if opening {
                                search_query.set(SharedString::default());
                            }
                            set_open(opening);
                        }
                    }),
            )
            .child(when(is_open, move || {
                on_key("escape", move |_| {
                    if is_open() {
                        set_open(false);
                    }
                });
                let active_idx = signal(0_usize);
                let filtered_items = move || -> Vec<SelectItem> {
                    let q = search_query.get_untracked().trim().to_lowercase();
                    props.items.with_untracked(|all| {
                        all.iter()
                            .filter(|i| {
                                !i.disabled
                                    && (q.is_empty()
                                        || i.label.to_lowercase().contains(&q)
                                        || i.value.to_lowercase().contains(&q))
                            })
                            .cloned()
                            .collect()
                    })
                };
                view()
                    .w_full()
                    .mt(px(-tokens::HAIRLINE))
                    .focusable(true)
                    .flex_col()
                    .rounded(px(tokens::RADIUS))
                    .border(px(tokens::HAIRLINE))
                    .border_color(move || if invalid.get() { t.danger() } else { t.accent() })
                    .bg(move || t.chrome())
                    .overflow_hidden()
                    .on_key_down(move |ev: &KeyEvent| {
                        let items = filtered_items();
                        if items.is_empty() {
                            return;
                        }
                        let cur = active_idx.get_untracked().min(items.len() - 1);
                        match ev.key.as_str() {
                            "ArrowDown" => active_idx.set((cur + 1).min(items.len() - 1)),
                            "ArrowUp" => active_idx.set(cur.saturating_sub(1)),
                            "Home" => active_idx.set(0),
                            "End" => active_idx.set(items.len() - 1),
                            "Enter" => {
                                trigger_haptic(WpHaptic::Selection);
                                choose_value(Some(items[cur].value.clone()));
                            }
                            "Escape" => set_open(false),
                            _ => {}
                        }
                    })
                    .child(when(props.searchable, move || {
                        input()
                            .value(move || Some(search_query.get()))
                            .placeholder("Search items...")
                            .return_key_type(ReturnKeyType::Search)
                            .on_change(move |q: &SharedString| {
                                search_query.set(q.clone());
                                active_idx.set(0);
                            })
                    }))
                    .child(
                        crate::foundation::drag_scroll::wp_scroll()
                            .w_full()
                            .max_h(px(260.0))
                            .child(dynamic(move || {
                                let q = search_query.get().trim().to_lowercase();
                                let selected = current_val.get();
                                let filtered: Vec<SelectItem> = props.items.with(|all| {
                                    all.iter()
                                        .filter(|i| {
                                            q.is_empty()
                                                || i.label.to_lowercase().contains(&q)
                                                || i.value.to_lowercase().contains(&q)
                                        })
                                        .cloned()
                                        .collect()
                                });
                                if filtered.is_empty() {
                                    return view()
                                        .w_full()
                                        .px(px(tokens::SPACE_3))
                                        .py(px(tokens::SPACE_2))
                                        .child(
                                            text("No matching items")
                                                .font_family(tokens::font_body())
                                                .text_size(px(tokens::TYPE_BODY))
                                                .text_color(move || t.subtle()),
                                        )
                                        .into_element();
                                }

                                let mut rows: Vec<AnyElement> = Vec::new();
                                let mut last_group: Option<SharedString> = None;
                                for item in filtered {
                                    if let Some(grp) = &item.group
                                        && last_group.as_ref() != Some(grp)
                                    {
                                        last_group = Some(grp.clone());
                                        rows.push(
                                            view()
                                                .w_full()
                                                .px(px(tokens::SPACE_3))
                                                .pt(px(tokens::SPACE_2))
                                                .pb(px(tokens::SPACE_1))
                                                .child(
                                                    text(grp.clone())
                                                        .font_family(tokens::font_body())
                                                        .text_size(px(tokens::TYPE_CAPTION))
                                                        .font_weight(FontWeight::SEMIBOLD)
                                                        .text_color(move || t.accent()),
                                                )
                                                .into_element(),
                                        );
                                    }

                                    let val = item.value.clone();
                                    let label = item.label.clone();
                                    let item_disabled = item.disabled;
                                    let is_sel = selected.as_ref() == Some(&val);
                                    rows.push(
                                        motion::transition_colors(
                                            view()
                                                .role(AccessibilityRole::Option)
                                                .label(label.clone())
                                                .disabled(item_disabled)
                                                .focusable(!item_disabled)
                                                .accessibility_state(move || AccessibilityState {
                                                    selected: is_sel,
                                                    disabled: item_disabled,
                                                    ..AccessibilityState::default()
                                                })
                                                .w_full()
                                                .min_h(move || {
                                                    px(if size.get() == ControlSize::Small {
                                                        34.0
                                                    } else {
                                                        tokens::TOUCH_TARGET
                                                    })
                                                })
                                                .px(px(tokens::SPACE_3))
                                                .flex_row()
                                                .items_center()
                                                .justify_between()
                                                .gap(px(tokens::SPACE_2))
                                                .bg(move || {
                                                    if is_sel {
                                                        t.accent()
                                                    } else {
                                                        AdaptiveColor::TRANSPARENT
                                                    }
                                                })
                                                .hover(move |s| {
                                                    s.bg(move || {
                                                        if item_disabled {
                                                            AdaptiveColor::TRANSPARENT
                                                        } else if is_sel {
                                                            t.accent_dark()
                                                        } else {
                                                            t.foreground().opacity(0.08)
                                                        }
                                                    })
                                                })
                                                .on_press(move || {
                                                    if !item_disabled {
                                                        trigger_haptic(WpHaptic::Selection);
                                                        choose_value(Some(val.clone()));
                                                    }
                                                }),
                                        )
                                        .child(
                                            text(label)
                                                .flex_1()
                                                .min_w(px(0.0))
                                                .number_of_lines(1)
                                                .font_family(tokens::font_body())
                                                .text_size(px(tokens::TYPE_BODY))
                                                .text_color(move || {
                                                    if item_disabled {
                                                        t.disabled()
                                                    } else if is_sel {
                                                        t.on_accent()
                                                    } else {
                                                        t.foreground()
                                                    }
                                                }),
                                        )
                                        .child(when(
                                            move || is_sel,
                                            move || {
                                                icon(IconName::Check)
                                                    .size(px(16.0))
                                                    .text_color(move || t.on_accent())
                                            },
                                        ))
                                        .into_element(),
                                    );
                                }

                                view()
                                    .role(AccessibilityRole::Listbox)
                                    .w_full()
                                    .flex_col()
                                    .children(rows)
                                    .into_element()
                            })),
                    )
            }))
            .into_element()
    };

    let fullscreen_view = move || {
        view()
            .w_full()
            .child(
                build_trigger()
                    .role(AccessibilityRole::Combobox)
                    .disabled(move || disabled.get())
                    .optional_label(move || a11y_label().or_else(effective_header))
                    .on_press(move || {
                        if !untracked(|| disabled.get()) {
                            search_query.set(SharedString::default());
                            set_open(true);
                        }
                    }),
            )
            .child(when(is_open, move || {
                clear_field_context();
                let active_idx = signal(0_usize);
                let filtered_fs = move || -> Vec<SelectItem> {
                    let q = search_query.get_untracked().trim().to_lowercase();
                    props.items.with_untracked(|all| {
                        all.iter()
                            .filter(|i| {
                                !i.disabled
                                    && (q.is_empty() || i.label.to_lowercase().contains(&q))
                            })
                            .cloned()
                            .collect()
                    })
                };
                overlay()
                    .absolute()
                    .inset_0()
                    .on_cancel(move || set_open(false))
                    .child(
                        view()
                            .w_full()
                            .h_full()
                            .focusable(true)
                            .pt(move || px(safe_area().top.0))
                            .pb(move || ime_bottom_inset(0.0))
                            .pl(move || safe_left(0.0))
                            .pr(move || safe_right(0.0))
                            .flex_col()
                            .bg(move || t.chrome())
                            .on_key_down(move |ev: &KeyEvent| {
                                let items = filtered_fs();
                                if items.is_empty() {
                                    return;
                                }
                                let cur = active_idx.get_untracked().min(items.len() - 1);
                                match ev.key.as_str() {
                                    "ArrowDown" => active_idx.set((cur + 1).min(items.len() - 1)),
                                    "ArrowUp" => active_idx.set(cur.saturating_sub(1)),
                                    "Home" => active_idx.set(0),
                                    "End" => active_idx.set(items.len() - 1),
                                    "Enter" => {
                                        trigger_haptic(WpHaptic::Selection);
                                        choose_value(Some(items[cur].value.clone()));
                                    }
                                    "Escape" => set_open(false),
                                    _ => {}
                                }
                            })
                            .child(
                                view()
                                    .flex_1()
                                    .flex_col()
                                    .p(px(tokens::SPACE_6))
                                    .gap(px(tokens::SPACE_4))
                                    .child(
                                        text(move || {
                                            props
                                                .full_mode_header
                                                .get()
                                                .filter(|s| !s.is_empty())
                                                .or_else(effective_header)
                                                .or_else(|| a11y_label())
                                                .unwrap_or_else(|| {
                                                    SharedString::from("CHOOSE AN ITEM")
                                                })
                                        })
                                        .uppercase()
                                        .font_family(tokens::font_body())
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_size(px(tokens::TYPE_BODY))
                                        .text_color(move || t.foreground()),
                                    )
                                    .child(when(props.searchable, move || {
                                        input()
                                            .value(move || Some(search_query.get()))
                                            .placeholder("Search items...")
                                            .return_key_type(ReturnKeyType::Search)
                                            .on_change(move |q: &SharedString| {
                                                search_query.set(q.clone());
                                                active_idx.set(0);
                                            })
                                    }))
                                    .child(
                                        crate::foundation::drag_scroll::wp_scroll().flex_1().w_full().child(dynamic(move || {
                                            let q = search_query.get().trim().to_lowercase();
                                            let selected = current_val.get();
                                            let filtered: Vec<SelectItem> = props.items.with(|all| {
                                                all.iter()
                                                    .filter(|i| {
                                                        q.is_empty()
                                                            || i.label.to_lowercase().contains(&q)
                                                    })
                                                    .cloned()
                                                    .collect()
                                            });
                                            view()
                                                .flex_col()
                                                .gap(px(tokens::SPACE_1))
                                                .children(filtered.into_iter().map(move |item| {
                                                    let val = item.value.clone();
                                                    let is_sel = selected.as_ref() == Some(&val);
                                                    let item_disabled = item.disabled;
                                                    view()
                                                        .role(AccessibilityRole::Button)
                                                        .disabled(item_disabled)
                                                        .min_h(px(48.0))
                                                        .px(px(tokens::SPACE_2))
                                                        .flex_row()
                                                        .items_center()
                                                        .justify_between()
                                                        .cursor(if item_disabled {
                                                            Cursor::Default
                                                        } else {
                                                            Cursor::Pointer
                                                        })
                                                        .hover(move |s| {
                                                            s.bg(move || {
                                                                if item_disabled {
                                                                    AdaptiveColor::TRANSPARENT
                                                                } else {
                                                                    t.surface()
                                                                }
                                                            })
                                                        })
                                                        .on_press(move || {
                                                            if !item_disabled {
                                                                trigger_haptic(WpHaptic::Selection);
                                                                choose_value(Some(val.clone()));
                                                            }
                                                        })
                                                        .child(
                                                            text(item.label)
                                                                .font_family(tokens::font_display())
                                                                .font_weight(FontWeight::LIGHT)
                                                                .text_size(px(tokens::TYPE_TITLE))
                                                                .text_color(move || {
                                                                    if item_disabled {
                                                                        t.disabled()
                                                                    } else if is_sel {
                                                                        t.accent()
                                                                    } else {
                                                                        t.foreground()
                                                                    }
                                                                }),
                                                        )
                                                        .child(when(
                                                            move || is_sel,
                                                            move || {
                                                                icon(IconName::Check)
                                                                    .size(px(18.0))
                                                                    .text_color(move || t.accent())
                                                            },
                                                        ))
                                                }))
                                                .into_element()
                                        })),
                                    ),
                            )
                            .child(
                                view()
                                    .w_full()
                                    .h(px(tokens::APPBAR_H))
                                    .bg(move || t.chrome())
                                    .flex_row()
                                    .items_center()
                                    .justify_center()
                                    .gap(px(tokens::SPACE_6))
                                    .child(metro_appbar_circle_button(
                                        t,
                                        IconName::Close,
                                        || crate::wp_text("cancel"),
                                        move || set_open(false),
                                    )),
                            ),
                    )
                    .into_element()
            }))
            .into_element()
    };

    view()
        .w_full()
        .flex_col()
        .gap(px(tokens::SPACE_1))
        .child(dynamic(move || {
            effective_header().map(|hdr| {
                text(hdr)
                    .font_family(tokens::font_body())
                    .text_size(px(tokens::TYPE_BODY))
                    .text_color(move || {
                        if disabled.get() {
                            t.disabled()
                        } else if invalid.get() {
                            t.danger()
                        } else {
                            t.subtle()
                        }
                    })
                    .into_element()
            })
        }))
        .child(dynamic(move || {
            if use_fullscreen() {
                fullscreen_view()
            } else {
                inline_view()
            }
        }))
}

/// Rust alias for [`Select`] (Windows Phone `ListPicker`).
///
/// Expands inline for `<= 5` items and opens a full-screen picker overlay for
/// `> 5` items; preferred for compact single-choice settings.
pub type ListPicker = Select;
/// Rust alias for [`SelectElement`].
pub type ListPickerElement = SelectElement;

/// Rust alias constructor for [`select`] (`ListPicker`).
///
/// Expands inline for `<= 5` items and opens a full-screen picker overlay for
/// `> 5` items; preferred for compact single-choice settings.
pub fn list_picker<M>(items: impl IntoProp<Vec<SelectItem>, M>) -> SelectElement {
    select().items(items)
}

crate::wp_sizable!(SelectElement);

// ===========================================================================
// NativeSelect
// ===========================================================================

/// Props for [`NativeSelect`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct NativeSelectProps {
    /// Selectable options (defaults to selecting the first option when uncontrolled).
    #[prop(default)]
    pub options: Prop<Vec<SelectItem>>,
    /// Controlled selected option value.
    pub value: Prop<Option<SharedString>>,
    /// Initial selected option value when uncontrolled.
    pub default_value: Prop<Option<SharedString>>,
    /// Size tier (`sm`, `md`, `lg`).
    #[prop(default)]
    pub size: Prop<ControlSize>,
    /// Disables opening and selection.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Draws the `3px` red WP validation error bar.
    #[prop(default)]
    pub invalid: Prop<bool>,
    /// Accessible name read by screen readers.
    pub accessibility_label: Prop<Option<SharedString>>,
}

/// Events emitted by [`NativeSelect`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum NativeSelectEvent {
    /// Fired when an option is selected.
    #[args(value)]
    Change(SharedString),
}

/// Compact sharp-edged native-style select matching `nsh-shadcn` `NativeSelect`
/// with Windows Phone `2px` border and `0px` corners.
#[component]
pub fn NativeSelect(props: NativeSelectProps, cx: Scope<NativeSelectEvent>) -> impl IntoElement {
    let t = scoped_theme();
    let field_cx = current_field();
    let disabled = computed(move || {
        props.disabled.get() || field_cx.is_some_and(|f| f.disabled.get())
    });
    let invalid = computed(move || props.invalid.get() || field_cx.is_some_and(|f| f.invalid.get()));

    let first_val = props
        .options
        .get_untracked()
        .first()
        .map(|o| o.value.clone())
        .unwrap_or_default();
    let state = Controllable::new(
        props.value,
        props.default_value.get_untracked().unwrap_or(first_val),
    );

    let shown = computed(move || {
        let cur = state.get();
        props.options.with(|opts| {
            opts.iter()
                .find(|o| o.value == cur)
                .map(|o| o.label.clone())
                .unwrap_or(cur)
        })
    });

    let base_items = computed(move || {
        props
            .options
            .with(|opts| opts.iter().map(SelectItem::to_base).collect::<Vec<_>>())
    });

    let size = props.size;
    let trigger = motion::transition_colors(
        view()
            .flex_row()
            .items_center()
            .justify_between()
            .gap(px(tokens::SPACE_2))
            .min_w(px(140.0))
            .h(move || px(picker_height(size.get())))
            .px(px(tokens::SPACE_3))
            .rounded(px(tokens::RADIUS))
            .border(px(tokens::BORDER))
            .border_l(move || {
                if invalid.get() {
                    px(tokens::ACCENT_BAR)
                } else {
                    px(tokens::BORDER)
                }
            })
            .border_color(move || {
                if invalid.get() {
                    t.danger()
                } else if disabled.get() {
                    t.border()
                } else {
                    t.control_border()
                }
            })
            .bg(move || if disabled.get() { t.inset() } else { t.background() })
            .cursor(Cursor::Pointer)
            .focus_visible(move |s| {
                s.border_color(move || if invalid.get() { t.danger() } else { t.accent() })
            }),
    )
    .child(
        text(move || shown.get())
            .flex_1()
            .min_w(px(0.0))
            .number_of_lines(1)
            .font_family(tokens::font_body())
            .text_size(px(tokens::TYPE_BODY))
            .text_color(move || {
                if disabled.get() {
                    t.disabled()
                } else {
                    t.foreground()
                }
            }),
    )
    .child(
        icon(IconName::ChevronDown)
            .size(px(14.0))
            .text_color(move || {
                if disabled.get() {
                    t.disabled()
                } else {
                    t.subtle()
                }
            }),
    );

    let mut root = base_select()
        .items(Prop::from(base_items))
        .value(move || SelectValue::Controlled(Some(state.get())))
        .disabled(move || disabled.get())
        .accessibility_label(spoken_label(props.accessibility_label))
        .accessibility_described_by(move || field_cx.and_then(|f| f.described_by.get()))
        .offset(px(tokens::SPACE_1))
        .trigger(trigger)
        .on_change(move |next: &Option<SharedString>| {
            if let Some(next) = next {
                state.set(next.clone());
                cx.emit(NativeSelectEvent::Change(next.clone()));
            }
        });

    let popup_style = move || {
        Style::from(
            StyleRefinement::default()
                .rounded(px(tokens::RADIUS))
                .border(px(tokens::BORDER))
                .border_color(t.control_border())
                .bg(t.chrome())
                .text_color(t.foreground()),
        )
    };
    let item_style = move || {
        Style::from(
            StyleRefinement::default()
                .flex_row()
                .items_center()
                .min_h(px(36.0))
                .px(px(tokens::SPACE_3))
                .text_size(px(tokens::TYPE_BODY))
                .text_color(t.foreground())
                .selected(|s| s.bg(t.accent()).text_color(t.on_accent())),
        )
    };

    {
        let parts = root.__element().__props_mut();
        parts.popup_style = Prop::from(IntoReactive::<Style>::into_reactive(popup_style));
        parts.item_class = Prop::from(Some(SharedString::from(
            "focus:bg-foreground/10 disabled:opacity-40",
        )));
        parts.item_style = Prop::from(IntoReactive::<TextPartStyle>::into_reactive(move || {
            TextPartStyle::from(item_style())
        }));
    }

    root
}

crate::wp_sizable!(NativeSelectElement);

// ===========================================================================
// Calendar
// ===========================================================================

/// Props for [`Calendar`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct CalendarProps {
    /// Controlled date or date range (accepts `chrono::NaiveDate` or ISO string).
    #[prop(default)]
    pub value: Prop<CalendarValue>,
    /// Initial date when uncontrolled.
    #[prop(default)]
    pub default_value: Prop<Date>,
    /// Enables picking a start/end range.
    #[prop(default)]
    pub range: Prop<bool>,
    /// Earliest selectable date.
    pub min: Prop<Option<Date>>,
    /// Latest selectable date.
    pub max: Prop<Option<Date>>,
    /// Disables selecting days while keeping month navigation active.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// First day of the week (`0` = Sunday .. `6` = Saturday).
    pub first_day_of_week: Prop<Option<u32>>,
    /// Number of adjacent months rendered side-by-side (default `1`).
    #[prop(default = 1)]
    pub number_of_months: Prop<u32>,
    /// Allowed year span in the year view.
    pub year_range: Prop<Option<YearRange>>,
}

/// Events emitted by [`Calendar`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CalendarEvent {
    /// Fired when a date or completed range is selected.
    #[args(value)]
    Change(Date),
}

/// Windows Phone sharp `0px` month/year [`Calendar`] grid with accent selected
/// cell, `tabular_nums` day numbers, and controlled/uncontrolled `NaiveDate` support.
#[component]
pub fn Calendar(props: CalendarProps, cx: Scope<CalendarEvent>) -> impl IntoElement {
    let t = scoped_theme();
    let own = signal(props.default_value.get_untracked());
    let current = computed(move || match props.value.get() {
        CalendarValue::Uncontrolled => own.get(),
        CalendarValue::Controlled(d) => d,
    });

    let all_disabled = Matcher::custom(|_| true);
    let matcher = move || {
        if props.disabled.get() {
            return Some(all_disabled.clone());
        }
        let min_d = props.min.get().and_then(|d| d.start());
        let max_d = props.max.get().and_then(|d| d.start());
        (min_d.is_some() || max_d.is_some()).then(|| Matcher::interval(min_d, max_d))
    };

    let render_item = move |entry: &CalendarEntry| {
        let kind = entry.kind;
        let val = entry.value;
        let today = entry.today;
        let outside = entry.outside;
        let label_fn = move || -> SharedString {
            match kind {
                CalendarItemKind::Weekday => {
                    crate::format_weekday_header(val.rem_euclid(7) as usize).into()
                }
                CalendarItemKind::MonthToggle => {
                    crate::format_month_full((val as u32).clamp(1, 12)).into()
                }
                CalendarItemKind::Month => {
                    crate::format_month_short((val as u32).clamp(1, 12)).into()
                }
                CalendarItemKind::Previous | CalendarItemKind::Next => SharedString::default(),
                _ => val.to_string().into(),
            }
        };

        let is_nav = matches!(kind, CalendarItemKind::Previous | CalendarItemKind::Next);
        let is_toggle = matches!(
            kind,
            CalendarItemKind::MonthToggle | CalendarItemKind::YearToggle
        );

        view()
            .when(is_nav, |v| v.w(px(40.0)).flex_shrink_0())
            .when(is_toggle, |v| v.flex_shrink_0().px(px(tokens::SPACE_2)))
            .when(!is_nav && !is_toggle, |v| v.flex_1())
            .h(px(40.0))
            .hit_slop(touch_hit_slop(40.0, 40.0))
            .items_center()
            .justify_center()
            .rounded(px(tokens::RADIUS))
            .border(px(if today && kind == CalendarItemKind::Day {
                tokens::BORDER
            } else {
                0.0
            }))
            .border_color(move || t.accent())
            .when(is_nav, |v| {
                v.child(
                    icon(if kind == CalendarItemKind::Previous {
                        IconName::ChevronLeft
                    } else {
                        IconName::ChevronRight
                    })
                    .size(px(16.0))
                    .text_color(move || t.foreground()),
                )
            })
            .when(!is_nav, |v| {
                v.child(
                    text(label_fn)
                        .whitespace_nowrap()
                        .number_of_lines(1)
                        .tabular_nums()
                        .font_family(tokens::font_body())
                        .text_size(px(if kind == CalendarItemKind::Weekday {
                            tokens::TYPE_CAPTION
                        } else {
                            tokens::TYPE_BODY
                        }))
                        .font_weight(if today || is_toggle {
                            FontWeight::SEMIBOLD
                        } else {
                            FontWeight::NORMAL
                        })
                        .text_color(move || {
                            if outside || kind == CalendarItemKind::Weekday {
                                t.subtle()
                            } else {
                                t.foreground()
                            }
                        }),
                )
            })
    };

    let mut cal = base_calendar()
        .value(move || CalendarValue::Controlled(current.get()))
        .range(props.range)
        .number_of_months(props.number_of_months)
        .first_day_of_week(move || props.first_day_of_week.get().unwrap_or(0))
        .year_range(props.year_range)
        .disabled_matcher(matcher)
        .previous_accessibility_label("Previous month")
        .next_accessibility_label("Next month")
        .on_change(move |picked: &Date| {
            trigger_haptic(WpHaptic::Selection);
            if props.value.get_untracked() == CalendarValue::Uncontrolled {
                own.set(*picked);
            }
            cx.emit(CalendarEvent::Change(*picked));
        })
        .w(px(308.0))
        .min_w(px(308.0))
        .p(px(tokens::SPACE_3))
        .gap(px(tokens::SPACE_2))
        .rounded(px(tokens::RADIUS))
        .border(px(tokens::BORDER))
        .border_color(move || t.border())
        .bg(move || t.surface())
        .text_color(move || t.foreground())
        .render_item(render_item);

    let item_style = move || {
        TextPartStyle::from(Style::from(
            StyleRefinement::default()
                .min_w(px(40.0))
                .h(px(40.0))
                .flex_row()
                .items_stretch()
                .rounded(px(tokens::RADIUS))
                .selected(|s| s.bg(t.accent()).text_color(t.on_accent())),
        ))
    };

    {
        let parts = cal.__element().__props_mut();
        parts.header_style = Prop::from(Style::from(
            StyleRefinement::default()
                .flex_row()
                .items_center()
                .justify_between()
                .gap(px(tokens::SPACE_1)),
        ));
        parts.row_style = Prop::from(Style::from(StyleRefinement::default().flex_row()));
        parts.item_class = Prop::from(Some(SharedString::from(
            "hover:bg-foreground/10 selected:bg-wp-accent selected:text-on-accent disabled:opacity-40",
        )));
        parts.item_style = Prop::from(IntoReactive::<TextPartStyle>::into_reactive(item_style));
    }

    cal
}

// ===========================================================================
// DatePicker (Trigger + 3-Column Looping Metro Overlay + AppBar Confirm/Cancel)
// ===========================================================================

/// Props for [`DatePicker`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct DatePickerProps {
    /// Controlled selected date (accepts `chrono::NaiveDate` or ISO string).
    #[prop(default)]
    pub value: Prop<DatePickerValue>,
    /// Initial date when uncontrolled.
    #[prop(default)]
    pub default_value: Prop<DateTime>,
    /// Minimum selectable date.
    pub min: Prop<Option<Date>>,
    /// Maximum selectable date.
    pub max: Prop<Option<Date>>,
    /// Controlled open state of the Metro picker overlay.
    pub open: Prop<Option<bool>>,
    /// Initial open state when uncontrolled.
    #[prop(default)]
    pub default_open: Prop<bool>,
    /// Optional WPToolkit `Header` label displayed above the trigger in `PhoneTextSubtleStyle` (takes precedence over `label` when set).
    pub header: Prop<Option<SharedString>>,
    /// Optional header label shown above trigger and in the picker overlay when `header` is omitted.
    pub label: Prop<Option<SharedString>>,
    /// Placeholder text shown when no date is selected.
    pub placeholder: Prop<Option<SharedString>>,
    /// `chrono` format string for trigger display (default `"%b %-d, %Y"`).
    pub date_format: Prop<Option<SharedString>>,
    /// Size tier (`sm`, `md`, `lg`).
    #[prop(default)]
    pub size: Prop<ControlSize>,
    /// Disables opening the picker.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Draws the `3px` red WP validation error bar.
    #[prop(default)]
    pub invalid: Prop<bool>,
    /// Accessible name read by screen readers.
    pub accessibility_label: Prop<Option<SharedString>>,
}

/// Events emitted by [`DatePicker`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum DatePickerEvent {
    /// Fired when the user confirms a date in the Metro picker.
    #[args(value)]
    Change(PickedDate),
    /// Fired when the Metro picker overlay opens or closes.
    #[args(open)]
    OpenChange(bool),
}

/// Renders one looping Metro drum column matching WPToolkit `LoopingSelector` /
/// `DatePickerPage.xaml` & `TimePickerPage.xaml` (prev item, accent center tile
/// with large Semibold value + subtle sub-label, next item).
fn metro_loop_column(
    t: crate::theme::WpThemeHandle,
    prev_label: impl Fn() -> SharedString + Copy + 'static,
    curr_label: impl Fn() -> SharedString + Copy + 'static,
    curr_sub: impl Fn() -> SharedString + Copy + 'static,
    next_label: impl Fn() -> SharedString + Copy + 'static,
    on_prev: impl Fn() + Copy + 'static,
    on_next: impl Fn() + Copy + 'static,
    column_name: &'static str,
) -> View {
    let step_prev = move || {
        trigger_haptic(WpHaptic::Selection);
        on_prev();
    };
    let step_next = move || {
        trigger_haptic(WpHaptic::Selection);
        on_next();
    };
    attach_drum_gestures(
        view()
            .flex_1()
            .min_w(px(84.0))
            .focusable(true)
            .label(column_name)
            .flex_col()
            .items_stretch()
            .gap(px(tokens::SPACE_1)),
        44.0,
        move |delta| {
            let steps = delta.unsigned_abs().min(10);
            for _ in 0..steps {
                if delta > 0 {
                    on_next();
                } else {
                    on_prev();
                }
            }
        },
    )
    .child(
        view()
            .role(AccessibilityRole::Button)
            .label(format!("Previous {column_name}"))
            .h(px(36.0))
            .hit_slop(touch_hit_slop(44.0, 36.0))
            .items_center()
            .justify_center()
            .cursor(Cursor::Pointer)
            .hover(move |s| s.bg(move || t.surface()))
            .on_press(step_prev)
            .child(
                icon(IconName::ChevronUp)
                    .size(px(16.0))
                    .text_color(move || t.subtle()),
            ),
    )
    .child(
        view()
            .role(AccessibilityRole::Button)
            .focusable(false)
            .h(px(52.0))
            .items_center()
            .justify_center()
            .border(px(tokens::ACCENT_BAR))
            .border_color(move || t.subtle().opacity(0.45))
            .cursor(Cursor::Pointer)
            .on_press(step_prev)
            .child(
                text(prev_label)
                    .tabular_nums()
                    .font_family(tokens::font_display())
                    .font_weight(FontWeight::LIGHT)
                    .text_size(px(tokens::TYPE_SUBTITLE))
                    .text_color(move || t.dim()),
            ),
    )
    .child(
        view()
            .h(px(84.0))
            .px(px(tokens::SPACE_2))
            .flex_col()
            .items_start()
            .justify_end()
            .pb(px(tokens::SPACE_2))
            .border(px(tokens::ACCENT_BAR))
            .border_color(move || t.accent())
            .bg(move || t.accent())
            .child(
                text(curr_label)
                    .tabular_nums()
                    .font_family(tokens::font_body())
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_size(px(32.0))
                    .line_height(px(36.0))
                    .text_color(move || t.on_accent()),
            )
            .child(dynamic(move || {
                let sub = curr_sub();
                (!sub.is_empty()).then(|| {
                    text(sub)
                        .font_family(tokens::font_body())
                        .text_size(px(tokens::TYPE_CAPTION))
                        .line_height(px(16.0))
                        .text_color(move || t.on_accent().opacity(0.85))
                        .into_element()
                })
            })),
    )
    .child(
        view()
            .role(AccessibilityRole::Button)
            .focusable(false)
            .h(px(52.0))
            .items_center()
            .justify_center()
            .border(px(tokens::ACCENT_BAR))
            .border_color(move || t.subtle().opacity(0.45))
            .cursor(Cursor::Pointer)
            .on_press(step_next)
            .child(
                text(next_label)
                    .tabular_nums()
                    .font_family(tokens::font_display())
                    .font_weight(FontWeight::LIGHT)
                    .text_size(px(tokens::TYPE_SUBTITLE))
                    .text_color(move || t.dim()),
            ),
    )
    .child(
        view()
            .role(AccessibilityRole::Button)
            .label(format!("Next {column_name}"))
            .h(px(36.0))
            .hit_slop(touch_hit_slop(44.0, 36.0))
            .items_center()
            .justify_center()
            .cursor(Cursor::Pointer)
            .hover(move |s| s.bg(move || t.surface()))
            .on_press(step_next)
            .child(
                icon(IconName::ChevronDown)
                    .size(px(16.0))
                    .text_color(move || t.subtle()),
            ),
    )
}

/// Windows Phone `DatePicker`: trigger showing the formatted date and opening a
/// full-screen looping 3-column Metro date picker with bottom AppBar confirm/cancel.
#[component]
pub fn DatePicker(props: DatePickerProps, cx: Scope<DatePickerEvent>) -> impl IntoElement {
    let t = scoped_theme();
    let field_cx = current_field();
    let disabled = computed(move || {
        props.disabled.get() || field_cx.is_some_and(|f| f.disabled.get())
    });
    let invalid = computed(move || props.invalid.get() || field_cx.is_some_and(|f| f.invalid.get()));

    let own_val = signal(props.default_value.get_untracked());
    let current_dt = computed(move || match props.value.get() {
        DatePickerValue::Uncontrolled => own_val.get(),
        DatePickerValue::Controlled(dt) => dt,
    });

    let own_open = signal(props.default_open.get_untracked());
    let is_open = move || props.open.get().unwrap_or_else(|| own_open.get());

    let fallback_date = move || {
        current_dt
            .get_untracked()
            .start()
            .map(|dt| dt.date())
            .unwrap_or_else(today_naive)
    };
    let draft_year = signal(fallback_date().year());
    let draft_month = signal(fallback_date().month());
    let draft_day = signal(fallback_date().day());

    let prev_open = signal(is_open());
    effect(move || {
        let cur_open = is_open();
        if cur_open && !prev_open.get_untracked() {
            let d = untracked(fallback_date);
            draft_year.set(d.year());
            draft_month.set(d.month());
            draft_day.set(d.day());
        }
        prev_open.set(cur_open);
    });

    let set_open = move |next: bool| {
        if next && disabled.get_untracked() {
            return;
        }
        if next {
            let d = fallback_date();
            draft_year.set(d.year());
            draft_month.set(d.month());
            draft_day.set(d.day());
        }
        if props.open.get_untracked().is_none() {
            own_open.set(next);
        }
        cx.emit(DatePickerEvent::OpenChange(next));
    };

    let clamp_date = move |y: i32, m: u32, d: u32| -> NaiveDate {
        let max_d = days_in_month(y, m);
        let mut date = NaiveDate::from_ymd_opt(y, m, d.min(max_d)).unwrap_or_else(today_naive);
        if let Some(min_d) = props.min.get_untracked().and_then(|v| v.start()) {
            date = date.max(min_d);
        }
        if let Some(max_d_bound) = props.max.get_untracked().and_then(|v| v.start()) {
            date = date.min(max_d_bound);
        }
        date
    };

    let confirm_pick = move || {
        let date = clamp_date(
            draft_year.get_untracked(),
            draft_month.get_untracked(),
            draft_day.get_untracked(),
        );
        let dt = DateTime::from(date);
        if props.value.get_untracked() == DatePickerValue::Uncontrolled {
            own_val.set(dt);
        }
        let mut picked = PickedDate::default();
        picked.value = dt;
        cx.emit(DatePickerEvent::Change(picked));
        set_open(false);
    };

    let date_fmt = move || {
        props.date_format.get().unwrap_or_else(|| {
            if crate::is_chinese() {
                SharedString::from("%Y年%-m月%-d日")
            } else {
                SharedString::from("%b %-d, %Y")
            }
        })
    };
    let formatted = computed(move || current_dt.get().format(&date_fmt()));
    let has_value = move || formatted.with(Option::is_some);
    let a11y_label = spoken_label(props.accessibility_label);

    let min_year = move || {
        props
            .min
            .get()
            .and_then(|d| d.start())
            .map(|d| d.year())
            .unwrap_or(1920)
    };
    let max_year = move || {
        props
            .max
            .get()
            .and_then(|d| d.start())
            .map(|d| d.year())
            .unwrap_or(2100)
    };

    let step_month = move |delta: i32| {
        let cur = draft_month.get_untracked() as i32 - 1;
        let next = (cur + delta).rem_euclid(12) as u32 + 1;
        draft_month.set(next);
        let max_d = days_in_month(draft_year.get_untracked(), next);
        if draft_day.get_untracked() > max_d {
            draft_day.set(max_d);
        }
    };

    let step_day = move |delta: i32| {
        let max_d = days_in_month(draft_year.get_untracked(), draft_month.get_untracked()) as i32;
        let cur = draft_day.get_untracked() as i32 - 1;
        let next = (cur + delta).rem_euclid(max_d) as u32 + 1;
        draft_day.set(next);
    };

    let step_year = move |delta: i32| {
        let lo = min_year();
        let hi = max_year().max(lo);
        let span = hi - lo + 1;
        let cur = draft_year.get_untracked() - lo;
        let next = lo + (cur + delta).rem_euclid(span);
        draft_year.set(next);
        let max_d = days_in_month(next, draft_month.get_untracked());
        if draft_day.get_untracked() > max_d {
            draft_day.set(max_d);
        }
    };

    let size = props.size;
    let effective_header = move || {
        props
            .header
            .get()
            .filter(|s| !s.is_empty())
            .or_else(|| props.label.get().filter(|s| !s.is_empty()))
    };

    view()
        .w_full()
        .flex_col()
        .gap(px(tokens::SPACE_1))
        .child(dynamic(move || {
            effective_header().map(|hdr| {
                text(hdr)
                    .font_family(tokens::font_body())
                    .text_size(px(tokens::TYPE_BODY))
                    .text_color(move || {
                        if disabled.get() {
                            t.disabled()
                        } else if invalid.get() {
                            t.danger()
                        } else {
                            t.subtle()
                        }
                    })
                    .into_element()
            })
        }))
        .child(
            motion::transition_colors(
                view()
                    .role(AccessibilityRole::Button)
                    .disabled(move || disabled.get())
                    .optional_label(move || a11y_label().or_else(effective_header))
                    .accessibility_described_by_target(move || field_cx.and_then(|f| f.described_by.get()))
                    .flex_row()
                    .items_center()
                    .justify_between()
                    .gap(px(tokens::SPACE_2))
                    .w_full()
                    .h(move || px(picker_height(size.get())))
                    .px(px(tokens::SPACE_3))
                    .rounded(px(tokens::RADIUS))
                    .border(px(LIST_PICKER_BORDER))
                    .border_l(move || {
                        if invalid.get() {
                            px(tokens::ACCENT_BAR)
                        } else {
                            px(LIST_PICKER_BORDER)
                        }
                    })
                    .border_color(move || {
                        if invalid.get() {
                            t.danger()
                        } else if disabled.get() {
                            t.border()
                        } else if is_open() {
                            t.accent()
                        } else {
                            t.control_border()
                        }
                    })
                    .bg(move || {
                        if disabled.get() {
                            t.inset()
                        } else if is_open() {
                            t.surface()
                        } else {
                            t.background()
                        }
                    })
                    .cursor(Cursor::Pointer)
                    .on_press(move || set_open(true)),
            )
            .child(
                text(move || {
                    formatted.get().unwrap_or_else(|| {
                        props
                            .placeholder
                            .get()
                            .unwrap_or_else(|| SharedString::from("Choose a date"))
                    })
                })
                .tabular_nums()
                .flex_1()
                .min_w(px(0.0))
                .number_of_lines(1)
                .font_family(tokens::font_body())
                .text_size(px(tokens::TYPE_BODY))
                .text_color(move || {
                    if disabled.get() {
                        t.disabled()
                    } else if has_value() {
                        t.foreground()
                    } else {
                        t.subtle()
                    }
                }),
            )
            .child(
                icon(IconName::Calendar)
                    .size(px(18.0))
                    .text_color(move || {
                        if disabled.get() {
                            t.disabled()
                        } else {
                            t.foreground()
                        }
                    }),
            ),
        )
        .child(when(is_open, move || {
            clear_field_context();
            overlay()
                .absolute()
                .inset_0()
                .on_cancel(move || set_open(false))
                .child(
                    view()
                        .w_full()
                        .h_full()
                        .pt(move || px(safe_area().top.0))
                        .pb(move || px(safe_area().bottom.0))
                        .pl(move || safe_left(0.0))
                        .pr(move || safe_right(0.0))
                        .flex_col()
                        .bg(move || t.chrome())
                        .child(
                            view()
                                .flex_1()
                                .flex_col()
                                .p(px(tokens::SPACE_6))
                                .gap(px(tokens::SPACE_4))
                                .child(
                                    text(move || {
                                        effective_header()
                                            .or_else(|| a11y_label())
                                            .unwrap_or_else(|| SharedString::from("CHOOSE DATE"))
                                    })
                                    .uppercase()
                                    .font_family(tokens::font_body())
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_size(px(tokens::TYPE_BODY))
                                    .text_color(move || t.foreground()),
                                )
                                .child(
                                    text(move || {
                                        let d = clamp_date(
                                            draft_year.get(),
                                            draft_month.get(),
                                            draft_day.get(),
                                        );
                                        SharedString::from(d.format("%A, %b %-d, %Y").to_string())
                                    })
                                    .tabular_nums()
                                    .font_family(tokens::font_display())
                                    .font_weight(FontWeight::LIGHT)
                                    .text_size(px(tokens::TYPE_TITLE))
                                    .text_color(move || t.accent()),
                                )
                                .child(
                                    view()
                                        .flex_1()
                                        .flex_row()
                                        .items_center()
                                        .justify_center()
                                        .gap(px(tokens::SPACE_3))
                                        .child(metro_loop_column(
                                            t,
                                            move || {
                                                let m = ((draft_month.get() as i32 - 2).rem_euclid(12) + 1) as u32;
                                                crate::format_month_short(m).into()
                                            },
                                            move || format!("{:02}", draft_month.get()).into(),
                                            move || {
                                                let m = ((draft_month.get() as i32 - 1).rem_euclid(12) + 1) as u32;
                                                crate::format_month_full(m).into()
                                            },
                                            move || {
                                                let m = ((draft_month.get() as i32).rem_euclid(12) + 1) as u32;
                                                crate::format_month_short(m).into()
                                            },
                                            move || step_month(-1),
                                            move || step_month(1),
                                            "month",
                                        ))
                                        .child(metro_loop_column(
                                            t,
                                            move || {
                                                let max_d = days_in_month(draft_year.get(), draft_month.get()) as i32;
                                                let prev = (draft_day.get() as i32 - 2).rem_euclid(max_d) + 1;
                                                format!("{prev:02}").into()
                                            },
                                            move || format!("{:02}", draft_day.get()).into(),
                                            move || {
                                                let d = clamp_date(
                                                    draft_year.get(),
                                                    draft_month.get(),
                                                    draft_day.get(),
                                                );
                                                SharedString::from(crate::format_weekday_full(
                                                    d.weekday().num_days_from_sunday() as usize,
                                                ))
                                            },
                                            move || {
                                                let max_d = days_in_month(draft_year.get(), draft_month.get()) as i32;
                                                let next = (draft_day.get() as i32).rem_euclid(max_d) + 1;
                                                format!("{next:02}").into()
                                            },
                                            move || step_day(-1),
                                            move || step_day(1),
                                            "day",
                                        ))
                                        .child(metro_loop_column(
                                            t,
                                            move || {
                                                let lo = min_year();
                                                let hi = max_year().max(lo);
                                                let span = hi - lo + 1;
                                                let prev = lo + (draft_year.get() - lo - 1).rem_euclid(span);
                                                prev.to_string().into()
                                            },
                                            move || draft_year.get().to_string().into(),
                                            move || SharedString::from("year"),
                                            move || {
                                                let lo = min_year();
                                                let hi = max_year().max(lo);
                                                let span = hi - lo + 1;
                                                let next = lo + (draft_year.get() - lo + 1).rem_euclid(span);
                                                next.to_string().into()
                                            },
                                            move || step_year(-1),
                                            move || step_year(1),
                                            "year",
                                        )),
                                ),
                        )
                        .child(
                            view()
                                .w_full()
                                .h(px(tokens::APPBAR_H))
                                .border_t(px(tokens::HAIRLINE))
                                .border_color(move || t.border())
                                .bg(move || t.chrome())
                                .flex_row()
                                .items_center()
                                .justify_center()
                                .gap(px(tokens::SPACE_6))
                                .child(metro_appbar_circle_button(
                                    t,
                                    IconName::Check,
                                    || crate::wp_text("done"),
                                    confirm_pick,
                                ))
                                .child(metro_appbar_circle_button(
                                    t,
                                    IconName::Close,
                                    || crate::wp_text("cancel"),
                                    move || set_open(false),
                                )),
                        ),
                )
                .into_element()
        }))
}

crate::wp_sizable!(DatePickerElement);

// ===========================================================================
// TimePicker (plus Rust alias TimeField)
// ===========================================================================

/// Props for [`TimePicker`] (`TimeField`).
#[derive(Debug, Clone, PartialEq, Props)]
pub struct TimePickerProps {
    /// Controlled time value (accepts `chrono::NaiveTime` or `"HH:MM"`).
    pub value: Prop<Option<TimeOfDay>>,
    /// Initial time when uncontrolled (default `00:00`).
    #[prop(default)]
    pub default_value: Prop<TimeOfDay>,
    /// Time precision (`minute` or `second`).
    #[prop(default)]
    pub precision: Prop<TimePrecision>,
    /// Hour cycle (`h12` or `h23`; defaults to user locale).
    pub hour_cycle: Prop<Option<HourCycle>>,
    /// Earliest selectable time.
    pub min: Prop<Option<TimeOfDay>>,
    /// Latest selectable time.
    pub max: Prop<Option<TimeOfDay>>,
    /// Controlled open state of the Metro time picker overlay.
    pub open: Prop<Option<bool>>,
    /// Initial open state when uncontrolled.
    #[prop(default)]
    pub default_open: Prop<bool>,
    /// Optional WPToolkit `Header` label displayed above the trigger in `PhoneTextSubtleStyle` (takes precedence over `label` when set).
    pub header: Prop<Option<SharedString>>,
    /// Optional header label shown above trigger and in the picker overlay when `header` is omitted.
    pub label: Prop<Option<SharedString>>,
    /// Size tier (`sm`, `md`, `lg`).
    #[prop(default)]
    pub size: Prop<ControlSize>,
    /// Disables opening the picker.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Draws the `3px` red WP validation error bar.
    #[prop(default)]
    pub invalid: Prop<bool>,
    /// Accessible name read by screen readers.
    pub accessibility_label: Prop<Option<SharedString>>,
}

/// Events emitted by [`TimePicker`] (`TimeField`).
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TimePickerEvent {
    /// Fired when the user confirms a time in the Metro picker.
    #[args(value)]
    Change(TimeOfDay),
    /// Fired when the Metro time picker overlay opens or closes.
    #[args(open)]
    OpenChange(bool),
}

/// Windows Phone `TimePicker` (`TimeField`): trigger showing the formatted time
/// and opening a looping Hour / Minute (/ Second) / AM-PM Metro overlay with
/// bottom AppBar confirm/cancel buttons.
#[component]
pub fn TimePicker(props: TimePickerProps, cx: Scope<TimePickerEvent>) -> impl IntoElement {
    let t = scoped_theme();
    let field_cx = current_field();
    let disabled = computed(move || {
        props.disabled.get() || field_cx.is_some_and(|f| f.disabled.get())
    });
    let invalid = computed(move || props.invalid.get() || field_cx.is_some_and(|f| f.invalid.get()));

    let state = Controllable::new(props.value, props.default_value.get_untracked());
    let own_open = signal(props.default_open.get_untracked());
    let is_open = move || props.open.get().unwrap_or_else(|| own_open.get());

    let initial_t = state.get_untracked().0;
    let draft_hour24 = signal(initial_t.hour());
    let draft_minute = signal(initial_t.minute());
    let draft_second = signal(initial_t.second());

    let prev_open = signal(is_open());
    effect(move || {
        let cur_open = is_open();
        if cur_open && !prev_open.get_untracked() {
            let cur = state.get_untracked().0;
            draft_hour24.set(cur.hour());
            draft_minute.set(cur.minute());
            draft_second.set(cur.second());
        }
        prev_open.set(cur_open);
    });

    let set_open = move |next: bool| {
        if next && disabled.get_untracked() {
            return;
        }
        if next {
            let cur = state.get_untracked().0;
            draft_hour24.set(cur.hour());
            draft_minute.set(cur.minute());
            draft_second.set(cur.second());
        }
        if props.open.get_untracked().is_none() {
            own_open.set(next);
        }
        cx.emit(TimePickerEvent::OpenChange(next));
    };

    let clamp_time = move |h: u32, m: u32, s: u32| -> NaiveTime {
        let mut nt = NaiveTime::from_hms_opt(h % 24, m % 60, s % 60).unwrap_or(NaiveTime::MIN);
        nt = props.precision.get_untracked().truncate(nt);
        if let Some(min_t) = props.min.get_untracked() {
            nt = nt.max(min_t.0);
        }
        if let Some(max_t) = props.max.get_untracked() {
            nt = nt.min(max_t.0);
        }
        nt
    };

    let confirm_pick = move || {
        let nt = clamp_time(
            draft_hour24.get_untracked(),
            draft_minute.get_untracked(),
            draft_second.get_untracked(),
        );
        let tod = TimeOfDay(nt);
        state.set(tod);
        cx.emit(TimePickerEvent::Change(tod));
        set_open(false);
    };

    let cycle = move || effective_hour_cycle(props.hour_cycle.get());
    let is_12h = move || cycle() == HourCycle::H12;
    let show_sec = move || props.precision.get() == TimePrecision::Second;

    let display_time = move |nt: NaiveTime| -> SharedString {
        let fmt = props.precision.get().format(cycle());
        SharedString::from(nt.format(fmt).to_string())
    };

    let step_hour = move |delta: i32| {
        if is_12h() {
            let h24 = draft_hour24.get_untracked();
            let pm = h24 >= 12;
            let h12 = (h24 % 12) as i32;
            let next_h12 = (h12 + delta).rem_euclid(12) as u32;
            draft_hour24.set(next_h12 + if pm { 12 } else { 0 });
        } else {
            let cur = draft_hour24.get_untracked() as i32;
            draft_hour24.set((cur + delta).rem_euclid(24) as u32);
        }
    };

    let step_minute = move |delta: i32| {
        let cur = draft_minute.get_untracked() as i32;
        draft_minute.set((cur + delta).rem_euclid(60) as u32);
    };

    let step_second = move |delta: i32| {
        let cur = draft_second.get_untracked() as i32;
        draft_second.set((cur + delta).rem_euclid(60) as u32);
    };

    let toggle_ampm = move || {
        let h24 = draft_hour24.get_untracked();
        draft_hour24.set(if h24 >= 12 { h24 - 12 } else { h24 + 12 });
    };

    let a11y_label = spoken_label(props.accessibility_label);
    let size = props.size;
    let effective_header = move || {
        props
            .header
            .get()
            .filter(|s| !s.is_empty())
            .or_else(|| props.label.get().filter(|s| !s.is_empty()))
    };

    view()
        .w_full()
        .flex_col()
        .gap(px(tokens::SPACE_1))
        .child(dynamic(move || {
            effective_header().map(|hdr| {
                text(hdr)
                    .font_family(tokens::font_body())
                    .text_size(px(tokens::TYPE_BODY))
                    .text_color(move || {
                        if disabled.get() {
                            t.disabled()
                        } else if invalid.get() {
                            t.danger()
                        } else {
                            t.subtle()
                        }
                    })
                    .into_element()
            })
        }))
        .child(
            motion::transition_colors(
                view()
                    .role(AccessibilityRole::Button)
                    .disabled(move || disabled.get())
                    .optional_label(move || a11y_label().or_else(effective_header))
                    .accessibility_described_by_target(move || field_cx.and_then(|f| f.described_by.get()))
                    .flex_row()
                    .items_center()
                    .justify_between()
                    .gap(px(tokens::SPACE_2))
                    .w_full()
                    .h(move || px(picker_height(size.get())))
                    .px(px(tokens::SPACE_3))
                    .rounded(px(tokens::RADIUS))
                    .border(px(LIST_PICKER_BORDER))
                    .border_l(move || {
                        if invalid.get() {
                            px(tokens::ACCENT_BAR)
                        } else {
                            px(LIST_PICKER_BORDER)
                        }
                    })
                    .border_color(move || {
                        if invalid.get() {
                            t.danger()
                        } else if disabled.get() {
                            t.border()
                        } else if is_open() {
                            t.accent()
                        } else {
                            t.control_border()
                        }
                    })
                    .bg(move || {
                        if disabled.get() {
                            t.inset()
                        } else if is_open() {
                            t.surface()
                        } else {
                            t.background()
                        }
                    })
                    .cursor(Cursor::Pointer)
                    .on_press(move || set_open(true)),
            )
            .child(
                text(move || display_time(state.get().0))
                    .tabular_nums()
                    .flex_1()
                    .min_w(px(0.0))
                    .number_of_lines(1)
                    .font_family(tokens::font_body())
                    .text_size(px(tokens::TYPE_BODY))
                    .text_color(move || {
                        if disabled.get() {
                            t.disabled()
                        } else {
                            t.foreground()
                        }
                    }),
            )
            .child(
                icon(IconName::Clock)
                    .size(px(18.0))
                    .text_color(move || {
                        if disabled.get() {
                            t.disabled()
                        } else {
                            t.foreground()
                        }
                    }),
            ),
        )
        .child(when(is_open, move || {
            clear_field_context();
            overlay()
                .absolute()
                .inset_0()
                .on_cancel(move || set_open(false))
                .child(
                    view()
                        .w_full()
                        .h_full()
                        .pt(move || px(safe_area().top.0))
                        .pb(move || px(safe_area().bottom.0))
                        .pl(move || safe_left(0.0))
                        .pr(move || safe_right(0.0))
                        .flex_col()
                        .bg(move || t.chrome())
                        .child(
                            view()
                                .flex_1()
                                .flex_col()
                                .p(px(tokens::SPACE_6))
                                .gap(px(tokens::SPACE_4))
                                .child(
                                    text(move || {
                                        effective_header()
                                            .or_else(|| a11y_label())
                                            .unwrap_or_else(|| SharedString::from("CHOOSE TIME"))
                                    })
                                    .uppercase()
                                    .font_family(tokens::font_body())
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_size(px(tokens::TYPE_BODY))
                                    .text_color(move || t.foreground()),
                                )
                                .child(
                                    text(move || {
                                        let nt = clamp_time(
                                            draft_hour24.get(),
                                            draft_minute.get(),
                                            draft_second.get(),
                                        );
                                        display_time(nt)
                                    })
                                    .tabular_nums()
                                    .font_family(tokens::font_display())
                                    .font_weight(FontWeight::LIGHT)
                                    .text_size(px(tokens::TYPE_TITLE))
                                    .text_color(move || t.accent()),
                                )
                                .child(
                                    view()
                                        .flex_1()
                                        .flex_row()
                                        .items_center()
                                        .justify_center()
                                        .gap(px(tokens::SPACE_3))
                                        .child(metro_loop_column(
                                            t,
                                            move || {
                                                let h = draft_hour24.get() as i32;
                                                if is_12h() {
                                                    let p = ((h % 12 - 1).rem_euclid(12) + 11) % 12 + 1;
                                                    format!("{p:02}").into()
                                                } else {
                                                    format!("{:02}", (h - 1).rem_euclid(24)).into()
                                                }
                                            },
                                            move || {
                                                let h = draft_hour24.get();
                                                if is_12h() {
                                                    let h12 = (h + 11) % 12 + 1;
                                                    format!("{h12:02}").into()
                                                } else {
                                                    format!("{h:02}").into()
                                                }
                                            },
                                            move || SharedString::from("hour"),
                                            move || {
                                                let h = draft_hour24.get() as i32;
                                                if is_12h() {
                                                    let n = ((h % 12 + 1).rem_euclid(12) + 11) % 12 + 1;
                                                    format!("{n:02}").into()
                                                } else {
                                                    format!("{:02}", (h + 1).rem_euclid(24)).into()
                                                }
                                            },
                                            move || step_hour(-1),
                                            move || step_hour(1),
                                            "hour",
                                        ))
                                        .child(metro_loop_column(
                                            t,
                                            move || {
                                                let p = (draft_minute.get() as i32 - 1).rem_euclid(60);
                                                format!("{p:02}").into()
                                            },
                                            move || format!("{:02}", draft_minute.get()).into(),
                                            move || SharedString::from("minute"),
                                            move || {
                                                let n = (draft_minute.get() as i32 + 1).rem_euclid(60);
                                                format!("{n:02}").into()
                                            },
                                            move || step_minute(-1),
                                            move || step_minute(1),
                                            "minute",
                                        ))
                                        .child(when(show_sec, move || {
                                            metro_loop_column(
                                                t,
                                                move || {
                                                    let p = (draft_second.get() as i32 - 1).rem_euclid(60);
                                                    format!("{p:02}").into()
                                                },
                                                move || format!("{:02}", draft_second.get()).into(),
                                                move || SharedString::from("second"),
                                                move || {
                                                    let n = (draft_second.get() as i32 + 1).rem_euclid(60);
                                                    format!("{n:02}").into()
                                                },
                                                move || step_second(-1),
                                                move || step_second(1),
                                                "second",
                                            )
                                        }))
                                        .child(when(is_12h, move || {
                                            let is_pm = move || draft_hour24.get() >= 12;
                                            metro_loop_column(
                                                t,
                                                move || crate::format_meridiem(!is_pm(), false).into(),
                                                move || crate::format_meridiem(is_pm(), false).into(),
                                                move || SharedString::default(),
                                                move || crate::format_meridiem(!is_pm(), false).into(),
                                                toggle_ampm,
                                                toggle_ampm,
                                                "period",
                                            )
                                        })),
                                ),
                        )
                        .child(
                            view()
                                .w_full()
                                .h(px(tokens::APPBAR_H))
                                .border_t(px(tokens::HAIRLINE))
                                .border_color(move || t.border())
                                .bg(move || t.chrome())
                                .flex_row()
                                .items_center()
                                .justify_center()
                                .gap(px(tokens::SPACE_6))
                                .child(metro_appbar_circle_button(
                                    t,
                                    IconName::Check,
                                    || crate::wp_text("done"),
                                    confirm_pick,
                                ))
                                .child(metro_appbar_circle_button(
                                    t,
                                    IconName::Close,
                                    || crate::wp_text("cancel"),
                                    move || set_open(false),
                                )),
                        ),
                )
                .into_element()
        }))
}

/// Rust alias for [`TimePicker`] (`TimeField`).
pub type TimeField = TimePicker;
/// Rust alias for [`TimePickerElement`].
pub type TimeFieldElement = TimePickerElement;

/// Rust alias constructor for [`time_picker`] (`TimeField`).
pub fn time_field() -> TimePickerElement {
    time_picker()
}

crate::wp_sizable!(TimePickerElement);

// ===========================================================================
// TSX Registration
// ===========================================================================

/// Registers all picker components for TSX.
pub(crate) fn register(registry: &mut Registry) {
    registry
        .register::<Select>()
        .register::<NativeSelect>()
        .register::<Calendar>()
        .register::<DatePicker>()
        .register::<TimePicker>();
}

#[cfg(test)]
mod tests {
    use super::*;
    use nsh_core::Size as Viewport;
    use nsh_engine::EngineConfig;
    use nsh_testing::Headless;
    use std::time::Duration;

    #[component]
    fn PickerCalibrationHarness() -> impl IntoElement {
        crate::init();
        let val = signal(Some(SharedString::from("a")));
        let date_val = signal(DateTime::from(NaiveDate::from_ymd_opt(2026, 6, 15).unwrap()));
        let time_val = signal(TimeOfDay(NaiveTime::from_hms_opt(9, 30, 0).unwrap()));

        let four_items = vec![
            SelectItem::new("a", "Alpha"),
            SelectItem::new("b", "Beta"),
            SelectItem::new("c", "Gamma"),
            SelectItem::new("d", "Delta"),
        ];

        view()
            .w_full()
            .h_full()
            .p(px(tokens::SPACE_4))
            .flex_col()
            .gap(px(tokens::SPACE_3))
            .child(text(move || format!("sel={}", val.get().unwrap_or_default())))
            .child(
                list_picker(four_items)
                    .header("Region")
                    .full_mode_header("PICK A REGION")
                    .expansion_threshold(Some(3))
                    .value(move || val.get())
                    .on_change(move |v: &Option<SharedString>| val.set(v.clone())),
            )
            .child(
                date_picker()
                    .header("Birthday")
                    .value(move || DatePickerValue::Controlled(date_val.get()))
                    .on_change(move |p: &PickedDate| date_val.set(p.value)),
            )
            .child(
                time_picker()
                    .header("Alarm")
                    .hour_cycle(Some(HourCycle::H12))
                    .value(move || Some(time_val.get()))
                    .on_change(move |v: &TimeOfDay| time_val.set(*v)),
            )
    }

    #[test]
    fn list_picker_threshold_and_date_time_picker_pages_match_xaml() {
        let mut config = EngineConfig {
            viewport: Viewport::new(px(412.0), px(800.0)),
            clock: nsh_engine::Clock::manual(std::time::SystemTime::now()),
            ..EngineConfig::new(nsh_testing::windowed_root::<PickerCalibrationHarness>())
        };
        config.environment.os = nsh_core::platform::Os::Linux;
        let mut app = Headless::start(config).unwrap();
        app.first_render().unwrap();

        app.wait_for("text:Region").unwrap();
        // 4 items with expansion_threshold=3 should open full-screen overlay with full_mode_header
        app.press("role:combobox[Region]").unwrap();
        app.wait_for("text:PICK A REGION").unwrap();
        app.wait_for("role:button[cancel]").unwrap();
        app.press("text:Delta").unwrap();
        app.wait_for_gone("role:button[cancel]", Duration::from_millis(500))
            .unwrap();
        app.wait_for("text:sel=d").unwrap();

        // DatePicker opens full-screen page with 3-column drum selectors and done/cancel AppBar buttons
        app.press("role:button[Birthday]").unwrap();
        app.wait_for("role:button[Next day]").unwrap();
        app.wait_for("role:button[done]").unwrap();
        app.press("role:button[Next day]").unwrap();
        app.press("role:button[done]").unwrap();
        app.wait_for_gone("role:button[done]", Duration::from_millis(500))
            .unwrap();

        // TimePicker opens full-screen page with hour/minute/period drums and done/cancel AppBar buttons
        app.press("role:button[Alarm]").unwrap();
        app.wait_for("role:button[Next minute]").unwrap();
        app.wait_for("role:button[done]").unwrap();
        app.press("role:button[cancel]").unwrap();
        app.wait_for_gone("role:button[done]", Duration::from_millis(500))
            .unwrap();
    }
}
